struct SceneParams {
    size: vec4<u32>,
    motion: vec4<f32>,
};

struct RaySample {
    flags: vec4<u32>,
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

struct GasTexture {
    values: array<f32>,
};

@group(0) @binding(0) var<uniform> params: SceneParams;
@group(0) @binding(1) var<storage, read> ray_buffer: RayBuffer;
@group(0) @binding(2) var<storage, read> glyph_patterns: GlyphPatterns;
@group(0) @binding(3) var<storage, read_write> output_buffer: OutputBuffer;
@group(0) @binding(4) var<storage, read> gas_texture: GasTexture;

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

fn sample_gas_field(row: f32, angle: f32) -> f32 {
    // The 48x512 gas texture is built once on the CPU and reused every frame.
    // Bilinear sampling preserves radial and angular continuity.
    let radial = clamp(row, 0.0, 1.0) * 47.0;
    let row0 = u32(floor(radial));
    let row1 = min(row0 + 1u, 47u);
    let row_blend = fract(radial);

    let angular = fract(angle / TAU) * 512.0;
    let column0 = u32(floor(angular)) & 511u;
    let column1 = (column0 + 1u) & 511u;
    let column_blend = fract(angular);

    let a = gas_texture.values[row0 * 512u + column0];
    let b = gas_texture.values[row0 * 512u + column1];
    let c = gas_texture.values[row1 * 512u + column0];
    let d = gas_texture.values[row1 * 512u + column1];
    return mix(mix(a, b, column_blend), mix(c, d, column_blend), row_blend);
}

fn sample_rotating_gas(hit: vec4<f32>, time: f32) -> f32 {
    let first_time = fract(time / GAS_CYCLE) * GAS_CYCLE;
    let second_time = fract((first_time + GAS_CYCLE * 0.5) / GAS_CYCLE) * GAS_CYCLE;
    let blend = 1.0 - abs(2.0 * first_time / GAS_CYCLE - 1.0);
    let first = sample_gas_field(hit.y, hit.z + hit.w * first_time);
    let second = sample_gas_field(hit.y, hit.z + hit.w * second_time);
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
    var intensities: array<f32, 24>;
    var total_tone = 0.0;
    var total_energy = 0.0;
    var max_tone = 0.0;
    var inner_rim_energy = 0.0;
    var any_hit = false;
    var any_escape = false;

    for (var sample_index = 0u; sample_index < sample_count; sample_index += 1u) {
        let ray = ray_buffer.samples[cell_index * sample_count + sample_index];
        var energy = 0.0;

        if ray.flags.x > 0u {
            let contribution = ray.hit0.x * sample_rotating_gas(ray.hit0, params.motion.x);
            energy += contribution;
            let rim_offset = ray.hit0.y - 0.065;
            inner_rim_energy += contribution * exp(-(rim_offset * rim_offset) / 0.0030);
        }
        if ray.flags.x > 1u {
            let contribution = ray.hit1.x * sample_rotating_gas(ray.hit1, params.motion.x);
            energy += contribution;
            let rim_offset = ray.hit1.y - 0.065;
            inner_rim_energy += contribution * exp(-(rim_offset * rim_offset) / 0.0030);
        }

        total_energy += energy;
        let intensity = 1.0 - exp(-1.32 * energy);
        intensities[sample_index] = intensity;
        total_tone += intensity;
        max_tone = max(max_tone, intensity);
        any_hit = any_hit || ray.flags.x > 0u;
        any_escape = any_escape || ray.flags.y > 0u;
    }

    let average_tone = total_tone / max(f32(sample_count), 1.0);
    let star_hash = hash_u32(cell_index * 73u + 0x51F15E5Du);
    let star_roll = random01(star_hash);

    if !any_hit && any_escape {
        let star_roll = random01(star_hash);
        if star_roll < 0.13 {
            let star_glyph = select(14u, 10u, star_roll < 0.0015);
            let twinkle = 0.82 + 0.18 * sin(params.motion.x * 0.8 + random01(star_hash + 7u) * TAU);
            let warm = random01(star_hash + 11u);
            let star_color = vec3<f32>(
                0.52 + warm * 0.43,
                0.66 + (1.0 - warm) * 0.18,
                0.88 + warm * 0.08,
            );
            output_buffer.cells[cell_index] = pack_cell(star_glyph, star_color * twinkle);
        } else {
            // A diffuse, warped blue-violet nebula supplies depth to the
            // escaped background rays. The event horizon remains properly dark.
            let uv = (vec2<f32>(id.xy) + vec2<f32>(0.5))
                / vec2<f32>(f32(width), f32(height));
            let band_center = 0.46
                + 0.12 * sin(uv.x * 7.3 + params.motion.x * 0.022)
                + 0.035 * sin(uv.x * 17.0 - params.motion.x * 0.014);
            let distance = (uv.y - band_center) / 0.22;
            let cloud = clamp(
                0.62
                    + 0.20 * sin(uv.x * 22.0 + uv.y * 9.0 + params.motion.x * 0.018)
                    + 0.12 * sin(uv.x * 43.0 - uv.y * 27.0),
                0.0,
                1.0,
            );
            let density = exp(-distance * distance) * cloud;
            if density > 0.14 && star_roll < 0.80 {
                let haze = clamp(density * 1.2, 0.0, 1.0);
                let warm_side = uv.x;
                let haze_color = vec3<f32>(
                    0.047 + haze * (0.098 + warm_side * 0.071),
                    0.071 + haze * 0.137,
                    0.165 + haze * (0.251 - warm_side * 0.035),
                );
                let haze_glyph = select(14u, 26u, density > 0.44);
                output_buffer.cells[cell_index] = pack_cell(haze_glyph, haze_color);
            } else {
                output_buffer.cells[cell_index] = 0u;
            }
        }
        return;
    }

    if average_tone < 0.018 || max_tone < 0.035 {
        output_buffer.cells[cell_index] = 0u;
        return;
    }

    var target_patterns: array<vec4<f32>, 6>;

    // Each group contains four consecutive rays from one row of the 4x6 cell.
    for (var group = 0u; group < 6u; group += 1u) {
        let base = group * 4u;
        let values = vec4<f32>(
            shape_luminance(intensities[base]),
            shape_luminance(intensities[base + 1u]),
            shape_luminance(intensities[base + 2u]),
            shape_luminance(intensities[base + 3u]),
        );
        let dither = vec4<f32>(
            (random01(star_hash + group * 181u + 13u) - 0.5) * 0.018,
            (random01(star_hash + group * 181u + 37u) - 0.5) * 0.018,
            (random01(star_hash + group * 181u + 61u) - 0.5) * 0.018,
            (random01(star_hash + group * 181u + 89u) - 0.5) * 0.018,
        );
        target_patterns[group] = max(values + dither, vec4<f32>(0.0));
    }

    var best_error = 1.0e9;
    var best_glyph = 0u;
    for (var glyph = 0u; glyph < GLYPH_COUNT; glyph += 1u) {
        let base = glyph * 6u;
        var error = 0.0;
        for (var group = 0u; group < 6u; group += 1u) {
            let pattern = glyph_patterns.values[base + group];
            let delta = pattern - target_patterns[group];
            error += dot(delta, delta);
        }
        if error < best_error {
            best_error = error;
            best_glyph = glyph;
        }
    }

    // Keep a previous glyph when its 24-point ink shape still fits almost as
    // well. This prevents plasma fluctuations from making the glyph grid jitter.
    if previous_glyph > 0u && previous_glyph < GLYPH_COUNT {
        let previous_base = previous_glyph * 6u;
        var previous_error = 0.0;
        for (var group = 0u; group < 6u; group += 1u) {
            let previous_pattern = glyph_patterns.values[previous_base + group];
            let delta = previous_pattern - target_patterns[group];
            previous_error += dot(delta, delta);
        }
        if previous_error < best_error * 1.12 + 0.05 {
            best_glyph = previous_glyph;
        }
    }

    let base_color = thermal_color(average_tone);
    let inner_rim = clamp(inner_rim_energy / max(total_energy, 0.0001), 0.0, 1.0);
    let color = mix(base_color, vec3<f32>(1.0, 0.94, 0.84), inner_rim * 0.52);
    output_buffer.cells[cell_index] = pack_cell(best_glyph, color);
}
