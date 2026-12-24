struct SceneParams {
    size: vec4<u32>,
    motion: vec4<f32>,
};

struct RaySample {
    meta: vec4<u32>,
    hit0: vec4<f32>,
    hit1: vec4<f32>,
};

struct RayBuffer {
    samples: array<RaySample>,
};

struct GlyphPatterns {
    values: array<vec4<f32>>,
};

struct OutputBuffer {
    cells: array<u32>,
};

@group(0) @binding(0) var<uniform> params: SceneParams;
@group(0) @binding(1) var<storage, read> ray_buffer: RayBuffer;
@group(0) @binding(2) var<storage, read> glyph_patterns: GlyphPatterns;
@group(0) @binding(3) var<storage, read_write> output_buffer: OutputBuffer;

const GLYPH_COUNT: u32 = 95u;
const TAU: f32 = 6.28318530718;
const GAS_CYCLE: f32 = 24.0;

fn hash_u32(value: u32) -> u32 {
    var h = value * 0x9E3779B9u + 0x85EBCA6Bu + 0xC2B2AE35u;
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    h *= 0x846CA68Bu;
    return h ^ (h >> 16u);
}

fn random01(value: u32) -> f32 {
    return f32(hash_u32(value) & 0x00FFFFFFu) / 16777215.0;
}

fn gas_line(row: f32, angle: f32) -> f32 {
    let radius = 2.6 + clamp(row, 0.0, 1.0) * (9.0 - 2.6);
    let ring = 0.85 + 0.15 * sin(radius * 9.0);
    var waves = 0.0;
    var norm_squared = 0.0;

    // Sixteen seamless orbital harmonics produce the clumpy gas filaments.
    for (var index = 0u; index < 16u; index += 1u) {
        let seed = index + 29u;
        let arm_count = 1.0 + f32(hash_u32(seed) % 14u);
        let radial_twist = random01(seed + 101u) * 5.0 - 2.5;
        let phase = random01(seed + 211u) * TAU;
        let amplitude = 0.4 + random01(seed + 307u) * 0.6;
        waves += amplitude * sin(arm_count * angle + radial_twist * radius + phase);
        norm_squared += amplitude * amplitude;
    }

    let normalized_waves = waves / sqrt(max(norm_squared * 0.5, 0.0001));
    return ring * clamp(1.0 + 0.38 * normalized_waves, 0.2, 1.7);
}

fn gas_texture(hit: vec4<f32>, time: f32) -> f32 {
    let first_time = fract(time / GAS_CYCLE) * GAS_CYCLE;
    let second_time = fract((first_time + GAS_CYCLE * 0.5) / GAS_CYCLE) * GAS_CYCLE;
    let blend = 1.0 - abs(2.0 * first_time / GAS_CYCLE - 1.0);
    let first = gas_line(hit.y, hit.z + hit.w * first_time);
    let second = gas_line(hit.y, hit.z + hit.w * second_time);
    return mix(second, first, blend);
}

fn shape_luminance(value: f32) -> f32 {
    return 1.05 * pow(max(1.0 - exp(-2.6 * max(value, 0.0)), 0.0), 0.55);
}

fn thermal_color(value: f32) -> vec3<f32> {
    let t = clamp(value, 0.0, 1.0);
    let deep_red = vec3<f32>(50.0, 8.0, 4.0) / 255.0;
    let orange_red = vec3<f32>(170.0, 45.0, 8.0) / 255.0;
    let orange = vec3<f32>(255.0, 125.0, 25.0) / 255.0;
    let gold = vec3<f32>(255.0, 205.0, 110.0) / 255.0;
    let white_hot = vec3<f32>(255.0, 250.0, 235.0) / 255.0;

    if t < 0.30 {
        return mix(deep_red, orange_red, t / 0.30);
    }
    if t < 0.55 {
        return mix(orange_red, orange, (t - 0.30) / 0.25);
    }
    if t < 0.80 {
        return mix(orange, gold, (t - 0.55) / 0.25);
    }
    return mix(gold, white_hot, (t - 0.80) / 0.20);
}

fn pack_cell(glyph: u32, color: vec3<f32>) -> u32 {
    let rgb = vec3<u32>(round(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0));
    return (glyph & 127u)
        | ((rgb.r & 255u) << 7u)
        | ((rgb.g & 255u) << 15u)
        | ((rgb.b & 255u) << 23u);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let width = params.size.x;
    let height = params.size.y;
    let sample_count = params.size.z;
    if id.x >= width || id.y >= height {
        return;
    }

    let cell_index = id.y * width + id.x;
    let previous_glyph = output_buffer.cells[cell_index] & 127u;
    var intensities: array<f32, 6>;
    var total_tone = 0.0;
    var max_tone = 0.0;
    var any_hit = false;
    var any_escape = false;

    for (var sample_index = 0u; sample_index < sample_count; sample_index += 1u) {
        let ray = ray_buffer.samples[cell_index * sample_count + sample_index];
        var energy = 0.0;

        if ray.meta.x > 0u {
            energy += ray.hit0.x * gas_texture(ray.hit0, params.motion.x);
        }
        if ray.meta.x > 1u {
            energy += ray.hit1.x * gas_texture(ray.hit1, params.motion.x);
        }

        let intensity = 1.0 - exp(-1.25 * energy);
        intensities[sample_index] = intensity;
        total_tone += intensity;
        max_tone = max(max_tone, intensity);
        any_hit = any_hit || ray.meta.x > 0u;
        any_escape = any_escape || ray.meta.y > 0u;
    }

    let average_tone = total_tone / max(f32(sample_count), 1.0);
    let star_hash = hash_u32(cell_index * 73u + 0x51F15E5Du);
    let star_roll = random01(star_hash);

    if !any_hit && any_escape && star_roll < 0.0035 {
        let star_glyph = select(14u, 10u, star_roll < 0.0009);
        let twinkle = 0.82 + 0.18 * sin(params.motion.x * 0.8 + random01(star_hash + 7u) * TAU);
        output_buffer.cells[cell_index] = pack_cell(
            star_glyph,
            vec3<f32>(0.58, 0.69, 0.90) * twinkle,
        );
        return;
    }

    if average_tone < 0.018 || max_tone < 0.035 {
        output_buffer.cells[cell_index] = 0u;
        return;
    }

    let maximum = max(max_tone, 0.0001);
    let target0 = vec4<f32>(
        shape_luminance(intensities[0] / maximum) * maximum,
        shape_luminance(intensities[1] / maximum) * maximum,
        shape_luminance(intensities[2] / maximum) * maximum,
        shape_luminance(intensities[3] / maximum) * maximum,
    );
    let target1 = vec2<f32>(
        shape_luminance(intensities[4] / maximum) * maximum,
        shape_luminance(intensities[5] / maximum) * maximum,
    );

    // A tiny stable dither avoids glyph-grid banding without temporal shimmer.
    let dither0 = (random01(star_hash + 13u) - 0.5) * 0.018;
    let dither1 = (random01(star_hash + 37u) - 0.5) * 0.018;
    let dither2 = (random01(star_hash + 61u) - 0.5) * 0.018;
    let dither3 = (random01(star_hash + 89u) - 0.5) * 0.018;
    let dither4 = (random01(star_hash + 113u) - 0.5) * 0.018;
    let dither5 = (random01(star_hash + 149u) - 0.5) * 0.018;
    let shaped0 = max(
        target0 + vec4<f32>(dither0, dither1, dither2, dither3),
        vec4<f32>(0.0),
    );
    let shaped1 = max(target1 + vec2<f32>(dither4, dither5), vec2<f32>(0.0));

    var best_error = 1.0e9;
    var best_glyph = 0u;
    for (var glyph = 0u; glyph < GLYPH_COUNT; glyph += 1u) {
        let base = glyph * 2u;
        let pattern0 = glyph_patterns.values[base];
        let pattern1 = glyph_patterns.values[base + 1u];
        let delta0 = pattern0 - shaped0;
        let delta1 = pattern1.xy - shaped1;
        let error = dot(delta0, delta0) + dot(delta1, delta1);
        if error < best_error {
            best_error = error;
            best_glyph = glyph;
        }
    }

    // Keep a previous glyph when its shape still fits almost as well. This
    // temporal hysteresis prevents small plasma fluctuations from making
    // neighbouring characters jitter between similar symbols every frame.
    if previous_glyph > 0u && previous_glyph < GLYPH_COUNT {
        let previous_base = previous_glyph * 2u;
        let previous0 = glyph_patterns.values[previous_base];
        let previous1 = glyph_patterns.values[previous_base + 1u];
        let previous_delta0 = previous0 - shaped0;
        let previous_delta1 = previous1.xy - shaped1;
        let previous_error = dot(previous_delta0, previous_delta0)
            + dot(previous_delta1, previous_delta1);
        if previous_error < best_error * 1.12 + 0.05 {
            best_glyph = previous_glyph;
        }
    }

    let color = thermal_color(average_tone);
    output_buffer.cells[cell_index] = pack_cell(best_glyph, color);
}
