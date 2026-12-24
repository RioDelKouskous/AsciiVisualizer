struct Params {
    size: vec4<u32>,
    motion: vec4<f32>,
    pointer: vec4<f32>,
    effects: vec4<f32>,
    flags: vec4<u32>,
};

struct OutputBuffer {
    cells: array<u32>,
};

struct RayHit {
    distance: f32,
    wall_u: f32,
    side: u32,
    map_x: i32,
    map_y: i32,
};

const LEVEL_ZERO_MAP: array<u32, 24> = array<u32, 24>(
    16777215u, 8388609u, 8388609u, 8455201u,
    9503777u, 9503777u, 12450797u, 9438241u,
    8455169u, 9503777u, 9503777u, 12316605u,
    9502753u, 9438241u, 8455169u, 12549613u,
    9503777u, 9502753u, 9306561u, 8511609u,
    8388609u, 8388609u, 8388609u, 16777215u,
);
const CAMERA_POSITION: vec2<f32> = vec2<f32>(12.5, 21.5);
const LEVEL_ZERO_HORIZON: f32 = 0.475;
const LEVEL_ZERO_FOV: f32 = 0.76;
const LEVEL_ZERO_YAW: f32 = 0.0;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read_write> output_buffer: OutputBuffer;

fn hash2(x: u32, y: u32) -> u32 {
    var h = x * 0x9E3779B9u + y * 0x85EBCA6Bu + 0xC2B2AE35u;
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    h *= 0x846CA68Bu;
    return h ^ (h >> 16u);
}

fn soft_edge(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / max(b - a, 0.00001), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn map_wall(x: i32, y: i32) -> bool {
    if x < 0 || x >= 24 || y < 0 || y >= 24 {
        return true;
    }
    return (LEVEL_ZERO_MAP[u32(y)] & (1u << u32(x))) != 0u;
}

fn trace_level_zero(ray: vec2<f32>) -> RayHit {
    var map_x = i32(floor(CAMERA_POSITION.x));
    var map_y = i32(floor(CAMERA_POSITION.y));
    let delta_x = 1.0 / max(abs(ray.x), 0.0001);
    let delta_y = 1.0 / max(abs(ray.y), 0.0001);
    let step_x = select(-1, 1, ray.x >= 0.0);
    let step_y = select(-1, 1, ray.y >= 0.0);
    var side_x = select(
        (CAMERA_POSITION.x - f32(map_x)) * delta_x,
        (f32(map_x + 1) - CAMERA_POSITION.x) * delta_x,
        ray.x >= 0.0,
    );
    var side_y = select(
        (CAMERA_POSITION.y - f32(map_y)) * delta_y,
        (f32(map_y + 1) - CAMERA_POSITION.y) * delta_y,
        ray.y >= 0.0,
    );
    var side = 0u;

    for (var iteration = 0u; iteration < 48u; iteration += 1u) {
        if side_x < side_y {
            side_x += delta_x;
            map_x += step_x;
            side = 0u;
        } else {
            side_y += delta_y;
            map_y += step_y;
            side = 1u;
        }
        if map_wall(map_x, map_y) {
            break;
        }
    }

    let distance = select(side_x - delta_x, side_y - delta_y, side == 1u);
    let hit = CAMERA_POSITION + ray * distance;
    var wall_u = select(fract(hit.y), fract(hit.x), side == 1u);
    if (side == 0u && ray.x > 0.0) || (side == 1u && ray.y < 0.0) {
        wall_u = 1.0 - wall_u;
    }
    return RayHit(max(distance, 0.05), wall_u, side, map_x, map_y);
}

fn lattice_noise(p: vec2<f32>) -> f32 {
    let cell = vec2<i32>(floor(p));
    let a = f32(hash2(bitcast<u32>(cell.x), bitcast<u32>(cell.y)) & 0x00FFFFFFu) / 16777215.0;
    let b = f32(hash2(bitcast<u32>(cell.x + 1), bitcast<u32>(cell.y)) & 0x00FFFFFFu) / 16777215.0;
    let c = f32(hash2(bitcast<u32>(cell.x), bitcast<u32>(cell.y + 1)) & 0x00FFFFFFu) / 16777215.0;
    let d = f32(hash2(bitcast<u32>(cell.x + 1), bitcast<u32>(cell.y + 1)) & 0x00FFFFFFu) / 16777215.0;
    let f = fract(p);
    let s = f * f * (vec2<f32>(3.0) - 2.0 * f);
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn fbm2(p: vec2<f32>) -> f32 {
    var q = p;
    var total = 0.0;
    var weight = 0.5;
    for (var octave = 0u; octave < 4u; octave += 1u) {
        total += lattice_noise(q) * weight;
        q = q * 2.03 + vec2<f32>(17.2, -11.8);
        weight *= 0.5;
    }
    return total / 0.9375;
}

fn wrap_angle(value: f32) -> f32 {
    return atan2(sin(value), cos(value));
}

fn pack_cell(glyph: u32, color: vec3<f32>) -> u32 {
    let rgb = vec3<u32>(round(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0));
    return (glyph & 31u)
        | ((rgb.r & 255u) << 5u)
        | ((rgb.g & 255u) << 13u)
        | ((rgb.b & 255u) << 21u);
}

fn level_zero_color(uv: vec2<f32>, screen_x: f32, screen_y: f32, time: f32, hash: u32) -> vec4<f32> {
    let ray_angle = screen_x * LEVEL_ZERO_FOV + LEVEL_ZERO_YAW;
    let ray = vec2<f32>(sin(ray_angle), -cos(ray_angle));
    let hit = trace_level_zero(ray);
    let perpendicular = max(hit.distance * cos(ray_angle), 0.05);
    let wall_half = 0.94 / perpendicular;
    let wall_top = -wall_half;
    let wall_bottom = wall_half;
    let grain = f32(hash & 1023u) / 1023.0;
    var color = vec3<f32>(0.0);
    var glyph = 0u;

    if screen_y >= wall_top && screen_y <= wall_bottom {
        let wall_v = clamp((screen_y - wall_top) / max(wall_bottom - wall_top, 0.0001), 0.0, 1.0);
        let pattern_a = abs(fract(hit.wall_u * 14.0 + wall_v * 3.1) - 0.5);
        let pattern_b = abs(fract(hit.wall_u * 14.0 - wall_v * 3.1) - 0.5);
        let motif = 1.0 - soft_edge(0.045, 0.105, min(pattern_a, pattern_b));
        let pinstripe = sin(hit.wall_u * 56.0 + wall_v * 37.0)
            * cos(wall_v * 49.0 - hit.wall_u * 9.0);
        let grime = (grain - 0.5) * 0.028;
        let wallpaper = 0.60 + motif * 0.075 + pinstripe * 0.012 + grime;
        color = vec3<f32>(wallpaper * 1.02, wallpaper * 0.91, wallpaper * 0.66);
        glyph = select(1u, 3u, motif > 0.23 || pinstripe > 0.62);

        if wall_v > 0.925 {
            color = vec3<f32>(0.34, 0.27, 0.16);
            glyph = 10u;
        } else if wall_v < 0.055 {
            color = vec3<f32>(0.48, 0.39, 0.23);
            glyph = 10u;
        }
        if hit.side == 1u {
            color *= vec3<f32>(0.92, 0.92, 0.88);
        }

        let outlet_slot = fract(hit.wall_u * 3.0);
        let outlet_hash = hash2(u32(max(hit.map_x, 0)), u32(max(hit.map_y, 0)));
        let outlet = outlet_hash % 5u == 0u
            && abs(outlet_slot - 0.5) < 0.055
            && abs(wall_v - 0.80) < 0.045;
        if outlet {
            color = vec3<f32>(0.77, 0.72, 0.57);
            glyph = 12u;
        }

        let fog = soft_edge(9.0, 19.0, perpendicular) * 0.40;
        color = mix(color, vec3<f32>(0.41, 0.36, 0.23), fog);
    } else {
        let plane_distance = min(0.94 / max(abs(screen_y), 0.015), 28.0);
        let world = CAMERA_POSITION + ray * plane_distance;
        let tile = fract(world / vec2<f32>(2.4, 1.8));
        let fog = soft_edge(10.0, 26.0, plane_distance);

        if uv.y > LEVEL_ZERO_HORIZON {
            let broad = fbm2(world * 1.9);
            let fine = lattice_noise(world * 13.0);
            let fibers = sin(world.x * 18.0 + sin(world.y * 4.7) * 1.9) * 0.5 + 0.5;
            let stain = pow(max(broad - 0.48, 0.0), 3.0) * 0.18;
            let nap = (fine - 0.5) * 0.055 + (fibers - 0.5) * 0.025;
            color = vec3<f32>(0.37, 0.285, 0.16)
                + vec3<f32>(nap, nap * 0.78, nap * 0.40)
                - vec3<f32>(stain, stain * 0.78, stain * 0.45);
            glyph = select(1u, 3u, fine > 0.72 || fibers > 0.76);
            if stain > 0.045 {
                glyph = 9u;
            }
            color = mix(color, vec3<f32>(0.40, 0.35, 0.22), fog * 0.34);
        } else {
            let tile_id = hash2(
                u32(abs(floor(world.x / 2.4))),
                u32(abs(floor(world.y / 1.8))),
            );
            let seam = max(
                1.0 - soft_edge(0.012, 0.052, min(tile.x, 1.0 - tile.x)),
                1.0 - soft_edge(0.012, 0.052, min(tile.y, 1.0 - tile.y)),
            );
            let fixture_x = abs(tile.x - 0.5);
            let fixture_y = abs(tile.y - 0.5);
            let has_fixture = tile_id % 5u != 0u;
            let fixture = select(
                0.0,
                (1.0 - soft_edge(0.15, 0.23, fixture_x))
                    * (1.0 - soft_edge(0.25, 0.34, fixture_y)),
                has_fixture,
            );
            let flicker = 0.93
                + 0.035 * sin(time * 17.0 + f32(tile_id & 1023u) * 0.09);
            color = vec3<f32>(0.38, 0.35, 0.25)
                + vec3<f32>(0.08, 0.07, 0.05) * seam;
            glyph = select(1u, 10u, seam > 0.24);
            if fixture > 0.1 {
                color += vec3<f32>(0.42, 0.39, 0.28) * fixture * flicker;
                glyph = select(12u, 13u, fixture > 0.68);
            }
            color = mix(color, vec3<f32>(0.40, 0.35, 0.22), fog * 0.34);
        }
    }
    return vec4<f32>(color, f32(glyph));
}

fn galaxy_color(screen_x: f32, screen_y: f32, aspect: f32, time: f32, x: u32, y: u32) -> vec4<f32> {
    // A broad, inclined barred spiral. The viewport aspect is included in the
    // coordinate system so the galaxy keeps its proper proportions on 16:10,
    // 16:9 and ultrawide displays.
    let plane = vec2<f32>(screen_x * aspect / 1.48, screen_y / 0.88);
    let rotation = time * 0.004;
    let cs = cos(rotation);
    let sn = sin(rotation);
    let q = vec2<f32>(plane.x * cs - plane.y * sn, plane.x * sn + plane.y * cs);
    let radius = length(q);
    let safe_radius = max(radius, 0.018);
    let angle = atan2(q.y, q.x);

    // Four logarithmic arms with variable width and small secondary branches.
    let phase = 4.0 * angle - log(safe_radius / 0.20) * 4.0;
    let wrapped = wrap_angle(phase);
    let arm_wave = max(0.5 + 0.5 * cos(phase), 0.0);
    let arm_broad = pow(arm_wave, 1.55);
    let arm_spine = pow(arm_wave, 6.0);
    let arm_distance = abs(wrapped) * radius * 0.25;
    let arm_width = 0.034 + radius * 0.060;
    let arm_ridge = exp(-pow(arm_distance / arm_width, 2.0));
    let disk_edge = 1.0 - soft_edge(0.97, 1.30, radius);
    let disk_profile = exp(-radius * 1.28) * disk_edge;
    let inner_arm = soft_edge(0.04, 0.16, radius);
    let arms = arm_broad * disk_profile * inner_arm;
    let dense_arms = max(arm_spine, arm_ridge * 0.62) * disk_profile * inner_arm;

    // A short, angled galactic bar sits inside the old-star bulge.
    let bar_x = q.x * 0.94 + q.y * 0.34;
    let bar_y = -q.x * 0.34 + q.y * 0.94;
    let bar = exp(-pow(bar_y / 0.060, 2.0))
        * exp(-pow(abs(bar_x) / 0.42, 4.0))
        * soft_edge(0.025, 0.10, radius);
    let bulge = exp(-pow(radius / 0.29, 2.0));
    let nucleus = exp(-radius * 17.0);
    let halo = exp(-radius * 1.6) * (1.0 - soft_edge(0.94, 1.50, radius));

    // Multi-scale gas texture and bright, irregular star-forming knots.
    let turbulent = fbm2(q * 18.0 + vec2<f32>(2.1, -7.4));
    let fine_turbulence = fbm2(q * 42.0 + vec2<f32>(-8.8, 13.2));
    let gas_ridge = pow(max(fine_turbulence - 0.40, 0.0), 2.0) * dense_arms;
    let star_forming = soft_edge(0.52, 0.77, turbulent) * arms;
    let spur_noise = soft_edge(0.54, 0.80, fine_turbulence) * arms * 0.30;

    // A narrow dust lane runs along the inner edge of each arm.
    let dust_phase = wrap_angle(phase + 0.78);
    let dust_distance = abs(dust_phase) * radius * 0.25;
    let dust = exp(-pow(dust_distance / (arm_width * 0.36), 2.0))
        * disk_profile
        * soft_edge(0.12, 0.28, radius);

    var color = vec3<f32>(0.002, 0.003, 0.014);
    color += vec3<f32>(0.025, 0.032, 0.11) * halo;
    color += vec3<f32>(0.12, 0.075, 0.25) * arms;
    color += vec3<f32>(0.12, 0.10, 0.31) * dense_arms;
    color += vec3<f32>(0.14, 0.18, 0.45) * gas_ridge;
    color += vec3<f32>(0.14, 0.22, 0.54) * spur_noise;
    color += vec3<f32>(0.32, 0.06, 0.20) * star_forming;
    color += vec3<f32>(0.38, 0.19, 0.07) * bar;
    color += vec3<f32>(0.68, 0.41, 0.18) * bulge;
    color += vec3<f32>(1.0, 0.84, 0.60) * nucleus;
    color -= vec3<f32>(0.12, 0.095, 0.060) * dust;

    // Uneven HII/star-forming knots follow all four spiral arms.
    // These are analytic shapes, independent of the protected Atlas source.
    for (var knot_index = 0u; knot_index < 16u; knot_index += 1u) {
        let arm_index = knot_index % 4u;
        let ring_index = knot_index / 4u;
        let seed = hash2(knot_index * 53u + 11u, knot_index * 19u + 71u);
        let jitter = (f32(seed & 65535u) / 65535.0 - 0.5) * 0.26;
        let knot_radius = 0.25 + f32(ring_index) * 0.16;
        let theta = log(knot_radius / 0.20)
            + f32(arm_index) * 1.5707963 + jitter;
        let radial = vec2<f32>(cos(theta), sin(theta));
        let tangent = vec2<f32>(-radial.y, radial.x);
        let center = radial * knot_radius;
        let delta = q - center;
        let along = dot(delta, tangent);
        let across = dot(delta, radial);
        let width = 0.012 + f32(ring_index) * 0.002;
        let knot = exp(
            -pow(along / (0.045 + knot_radius * 0.01), 2.0)
            -pow(across / width, 2.0)
        );
        let knot_noise = 0.72 + 0.28 * fine_turbulence;
        color += vec3<f32>(0.18, 0.055, 0.24) * knot * knot_noise;
    }

    // Compact globular clusters sit in the outer halo, away from the arms.
    for (var cluster_index = 0u; cluster_index < 10u; cluster_index += 1u) {
        let seed = hash2(cluster_index * 31u + 7u, cluster_index * 97u + 13u);
        let phase_seed = f32((seed >> 8u) & 65535u) / 65535.0;
        let radius_seed = f32((seed >> 20u) & 1023u) / 1023.0;
        let cluster_angle = phase_seed * 6.2831853;
        let cluster_radius = 0.80 + radius_seed * 0.38;
        let center = vec2<f32>(cos(cluster_angle), sin(cluster_angle) * 0.72) * cluster_radius;
        let d2 = dot(q - center, q - center);
        let cluster = exp(-d2 * 180.0) * (0.018 + radius_seed * 0.018);
        color += vec3<f32>(1.0, 0.82, 0.58) * cluster;
    }

    // Stochastic star points: sparse in the halo, denser in the arms and bulge.
    let star_hash = hash2(x * 13u + 19u, y * 17u + 41u);
    let star_phase = f32((star_hash >> 9u) & 1023u) / 1023.0;
    let star_chance = 8.0 + arms * 90.0 + dense_arms * 120.0 + bulge * 220.0 + halo * 2.0;
    var glyph = 0u;
    if f32(star_hash % 2048u) < star_chance {
        let twinkle = 0.965 + 0.035 * sin(time * (0.8 + star_phase * 1.8) + star_phase * 21.0);
        let temperature = f32((star_hash >> 21u) & 255u) / 255.0;
        let brightness = (0.22 + star_phase * 0.76) * twinkle;
        color += mix(
            vec3<f32>(0.60, 0.69, 0.86),
            vec3<f32>(1.0, 0.89, 0.72),
            temperature,
        ) * brightness;
        glyph = select(1u, select(13u, 18u, brightness > 0.82), brightness > 0.56);
    }

    color = max(color, vec3<f32>(0.0));
    // A gentle lift keeps the faint arms visible without washing out the core.
    color = pow(color, vec3<f32>(0.86));
    let brightness = max(max(color.r, color.g), color.b);
    if glyph == 0u && brightness > 0.86 {
        glyph = 19u;
    } else if glyph == 0u && brightness > 0.60 {
        glyph = 18u;
    } else if glyph == 0u && brightness > 0.33 {
        glyph = 13u;
    } else if glyph == 0u && brightness > 0.14 {
        glyph = 3u;
    } else if glyph == 0u && arms > 0.12 {
        glyph = 1u;
    } else if glyph == 0u && halo > 0.12 && star_hash % 13u == 0u {
        glyph = 1u;
    }
    return vec4<f32>(color, f32(glyph));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let width = params.size.x;
    let height = params.size.y;
    if id.x >= width || id.y >= height {
        return;
    }

    let uv = (vec2<f32>(f32(id.x), f32(id.y)) + vec2<f32>(0.5))
        / vec2<f32>(f32(width), f32(height));
    let screen_x = (uv.x - 0.5) * 2.0;
    let screen_y = (uv.y - 0.5) * 2.0;
    let hash = hash2(id.x, id.y);
    var result: vec4<f32>;

    if params.size.z == 0u {
        let level_y = (uv.y - LEVEL_ZERO_HORIZON) * 2.0;
        result = level_zero_color(uv, screen_x, level_y, params.motion.x, hash);

        // A held click creates a warm central hotspot and a softer halo around
        // the cursor aim. Releasing the button removes the torch immediately.
        if params.flags.z != 0u && params.flags.x != 0u {
            let aim_delta = vec2<f32>(screen_x - params.pointer.x, level_y - params.pointer.y);
            let aim_distance = dot(aim_delta, aim_delta);
            let broad = exp(-aim_distance * 18.0) * 0.34;
            let hot = exp(-aim_distance * 86.0) * 0.82;
            let beam = clamp(broad + hot, 0.0, 1.0);
            let lit_rgb = min(result.rgb + vec3<f32>(0.53, 0.43, 0.25) * beam, vec3<f32>(1.0));
            result = vec4<f32>(lit_rgb, result.a);
            if beam > 0.54 {
                result = vec4<f32>(result.rgb, select(12.0, 19.0, beam > 0.88));
            }
        }

        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, level_y), vec2<f32>(screen_x, level_y)) * 0.075,
            0.72,
            1.0,
        );
        result = vec4<f32>(result.rgb * vignette, result.a);
    } else {
        result = galaxy_color(
            screen_x,
            screen_y,
            max(params.motion.y, 0.35),
            params.motion.x,
            id.x,
            id.y,
        );
        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, screen_y), vec2<f32>(screen_x, screen_y)) * 0.055,
            0.80,
            1.0,
        );
        result = vec4<f32>(result.rgb * vignette, result.a);
    }

    output_buffer.cells[id.y * width + id.x] = pack_cell(u32(result.a), result.rgb);
}
