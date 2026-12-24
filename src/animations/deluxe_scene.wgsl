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
    16777215u, 8388609u, 8388609u, 8388609u,
    8388609u, 8388609u, 9961921u, 8782273u,
    8782273u, 8445953u, 8445953u, 8446193u,
    8446193u, 8391921u, 8391921u, 8617985u,
    8618041u, 8618041u, 8392193u, 8392193u,
    8392289u, 8388609u, 8388609u, 16777215u,
);
const CAMERA_POSITION: vec2<f32> = vec2<f32>(12.5, 14.5);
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

fn level_zero_color(uv: vec2<f32>, screen_x: f32, screen_y: f32, aspect: f32, time: f32, hash: u32) -> vec4<f32> {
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
        // Warm, repeating Level 0 damask wallpaper.
        // This is a material fill, not sparse line art: every wall cell is visible.
        let wallpaper_u = hit.wall_u * 3.6;
        let wallpaper_v = wall_v * 4.2;
        let cell_u = fract(wallpaper_u) - 0.5;
        let cell_v = fract(wallpaper_v) - 0.5;
        let motif_radius = length(vec2<f32>(cell_u * 0.92, cell_v));
        let motif_angle = atan2(cell_v, cell_u);
        let petal_radius = 0.225 + 0.045 * cos(motif_angle * 4.0);
        let rosette = 1.0 - soft_edge(0.012, 0.052, abs(motif_radius - petal_radius));
        let rosette_center = 1.0 - soft_edge(0.050, 0.095, motif_radius);
        let diamond = 1.0 - soft_edge(
            0.018,
            0.060,
            abs(abs(cell_u) + abs(cell_v) - 0.405),
        );
        let curling_vine = 1.0 - soft_edge(
            0.012,
            0.040,
            abs(cell_u - 0.105 * sin((cell_v + 0.5) * 6.2831853)),
        );
        let side_leaf = 1.0 - soft_edge(
            0.06,
            0.22,
            abs(
                sqrt(
                    pow((abs(cell_u) - 0.29) / 0.105, 2.0)
                    + pow(cell_v / 0.25, 2.0)
                ) - 0.82
            ),
        );
        let ornament = clamp(
            max(max(rosette, rosette_center), max(diamond * 0.72, max(curling_vine * 0.72, side_leaf * 0.62))),
            0.0,
            1.0,
        );
        let paper_variation = fbm2(vec2<f32>(
            hit.wall_u * 2.3 + f32(hit.map_x) * 0.17,
            wall_v * 2.0 + f32(hit.map_y) * 0.13,
        ));
        let paper_base = vec3<f32>(0.92, 0.82, 0.59);
        let paper_ink = vec3<f32>(0.66, 0.46, 0.22);
        color = mix(paper_base, paper_ink, ornament * 0.68)
            + vec3<f32>(paper_variation - 0.5) * 0.018;
        glyph = u32(round(clamp(3.0 + ornament * 10.0, 3.0, 13.0)));

        if wall_v > 0.925 {
            color = vec3<f32>(0.70, 0.55, 0.31);
            glyph = 10u;
        } else if wall_v < 0.055 {
            color = vec3<f32>(0.76, 0.64, 0.39);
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
            color = vec3<f32>(0.97, 0.88, 0.66);
            glyph = 12u;
        }

        let fog = soft_edge(11.0, 23.0, perpendicular) * 0.24;
        color = mix(color, vec3<f32>(0.78, 0.70, 0.52), fog);
    } else {
        let plane_distance = min(0.94 / max(abs(screen_y), 0.015), 28.0);
        let world = CAMERA_POSITION + ray * plane_distance;
        let tile = fract(world / vec2<f32>(2.4, 1.8));
        let fog = soft_edge(10.0, 26.0, plane_distance);

        if uv.y > LEVEL_ZERO_HORIZON {
            // Soft, low-frequency mottling gives the carpet depth without speckles.
            let broad = fbm2(world * 0.62);
            let weave = 0.5 + 0.5 * sin(world.x * 2.4 + sin(world.y * 1.25) * 0.55);
            let carpet_variation = (broad - 0.5) * 0.028 + (weave - 0.5) * 0.022;
            let carpet_stain = pow(max(broad - 0.70, 0.0), 2.0) * 0.035;
            color = vec3<f32>(0.62, 0.46, 0.28)
                + vec3<f32>(carpet_variation, carpet_variation * 0.78, carpet_variation * 0.48)
                - vec3<f32>(carpet_stain, carpet_stain * 0.76, carpet_stain * 0.48);
            glyph = u32(round(8.0 + weave * 3.0));
        } else {
            let tile_id = hash2(
                u32(abs(floor(world.x / 2.4))),
                u32(abs(floor(world.y / 1.8))),
            );
            let seam = max(
                1.0 - soft_edge(0.012, 0.052, min(tile.x, 1.0 - tile.x)),
                1.0 - soft_edge(0.012, 0.052, min(tile.y, 1.0 - tile.y)),
            );
            let panel_tone = 0.5 + 0.5 * sin(world.x * 0.65 + world.y * 0.35);
            color = vec3<f32>(0.82, 0.78, 0.68)
                + vec3<f32>(panel_tone - 0.5) * 0.018
                - vec3<f32>(0.12, 0.11, 0.085) * seam;
            glyph = select(10u, 11u, seam > 0.42);
            if seam > 0.78 {
                glyph = 12u;
            }
            let fixture_x = abs(tile.x - 0.5);
            let fixture_y = abs(tile.y - 0.5);
            let has_fixture = tile_id % 6u < 4u;
            let fixture = select(
                0.0,
                (1.0 - soft_edge(0.15, 0.23, fixture_x))
                    * (1.0 - soft_edge(0.25, 0.34, fixture_y)),
                has_fixture,
            );
            // Each ceiling fixture gets a stable frequency and phase from its own tile id.
            // A short, deterministic dropout cuts the light instantly; there is no fade.
            let frequency_roll = f32(tile_id & 1023u) / 1023.0;
            let phase_roll = f32((tile_id >> 10u) & 65535u) / 65535.0;
            let flicker_frequency = 0.20 + frequency_roll * 0.55;
            let flicker_position = time * flicker_frequency + phase_roll;
            let flicker_cycle = u32(max(floor(flicker_position), 0.0));
            let flicker_phase = fract(flicker_position);
            let pulse_seed = hash2(tile_id, flicker_cycle);
            let pulse_roll = f32(pulse_seed & 65535u) / 65535.0;
            let blink_seconds = 0.055 + f32((pulse_seed >> 16u) & 255u) / 255.0 * 0.075;
            let hard_off = pulse_roll > 0.64 && flicker_phase < blink_seconds * flicker_frequency;
            let flicker = select(1.0, 0.0, hard_off);
            // Keep the ceiling panel as ASCII linework beneath each light.
            if fixture > 0.1 {
                if flicker > 0.5 {
                    color = mix(color, vec3<f32>(1.0, 0.94, 0.78), fixture * 0.98);
                    glyph = select(12u, 13u, fixture > 0.68);
                } else {
                    glyph = 0u;
                }
            }
            color = mix(color, vec3<f32>(0.69, 0.64, 0.53), fog * 0.28);
        }
    }
    return vec4<f32>(color, f32(glyph));
}

fn galaxy_color(screen_x: f32, screen_y: f32, aspect: f32, time: f32, x: u32, y: u32) -> vec4<f32> {
    // A tilted barred spiral with a shallow 3D volume. The disk is sampled
    // along the viewing direction so the gas has depth instead of reading as
    // four flat, neon ribbons.
    let plane = vec2<f32>(screen_x * aspect / 1.58, screen_y / 1.08);
    let rotation = time * 0.020;
    let cs = cos(rotation);
    let sn = sin(rotation);
    let rotated = vec2<f32>(
        plane.x * cs - plane.y * sn,
        plane.x * sn + plane.y * cs,
    );

    let core_radius = length(rotated);
    let bar_x = rotated.x * 0.94 + rotated.y * 0.34;
    let bar_y = -rotated.x * 0.34 + rotated.y * 0.94;
    let bar = exp(-pow(bar_y / 0.040, 2.0))
        * exp(-pow(abs(bar_x) / 0.24, 4.0))
        * soft_edge(0.02, 0.10, core_radius);
    let bulge = exp(-pow(core_radius / 0.19, 2.0));
    let nucleus = exp(-core_radius * 25.0);
    let halo = exp(-core_radius * 1.42)
        * (1.0 - soft_edge(0.96, 1.40, core_radius));

    var volume_light = vec3<f32>(0.0);
    var transmittance = 1.0;
    var total_dust = 0.0;

    // Eight inexpensive depth slices approximate a cloud volume. The view is
    // slightly inclined, so foreground and background clouds overlap naturally.
    for (var slice = 0u; slice < 8u; slice += 1u) {
        let depth = (f32(slice) + 0.5) / 8.0 * 1.32 - 0.66;
        let p = vec2<f32>(
            rotated.x + depth * 0.045,
            rotated.y * 0.94 - depth * 0.075,
        );
        let radius = length(p);
        let safe_radius = max(radius, 0.016);
        let angle = atan2(p.y, p.x);

        // A four-arm logarithmic density field, softened by turbulent gas.
        let spiral_phase = 4.0 * angle - log(safe_radius / 0.18) * 13.2;
        let wrapped_phase = wrap_angle(spiral_phase);
        let arm_distance = abs(wrapped_phase) * radius * 0.25;
        let arm_width = 0.022 + radius * 0.030;
        let arm_core = exp(-pow(arm_distance / (arm_width * 0.68), 2.0));
        let arm_cloud = exp(-pow(arm_distance / (arm_width * 4.2), 2.0));
        let disk_edge = 1.0 - soft_edge(1.02, 1.36, radius);
        let disk_density = exp(-radius * 1.08) * disk_edge;
        let vertical_density = exp(-pow(depth / 0.52, 2.0));

        // Two scales of noise create broad cloudy masses and smaller wisps.
        // Their coordinates drift through depth, preventing a flat 2D texture.
        let broad_noise = lattice_noise(p * 6.8 + vec2<f32>(4.2, -1.8));
        let fine_noise = lattice_noise(p * 18.5 + vec2<f32>(-7.3, 9.1));
        let cloud_noise = broad_noise * 0.56 + fine_noise * 0.44;
        let broad_cloud = soft_edge(0.34, 0.77, cloud_noise);
        let fine_wisps = pow(max(fine_noise - 0.58, 0.0), 1.7);
        let inter_arm_gas = soft_edge(0.53, 0.86, broad_noise) * 0.20;
        let irregularity = 0.88 + broad_noise * 0.20 + fine_noise * 0.10;

        // A dense inner edge gives each arm a dark, sculpted dust lane.
        let dust_phase = wrap_angle(spiral_phase + 0.34 + (broad_noise - 0.5) * 0.20);
        let dust_distance = abs(dust_phase) * radius * 0.25;
        let dust_lane = exp(-pow(dust_distance / (arm_width * 0.40), 2.0))
            * disk_density
            * soft_edge(0.11, 0.27, radius)
            * (0.55 + fine_noise * 0.55);
        let dust_pockets = soft_edge(0.66, 0.91, fine_noise)
            * arm_cloud * disk_density * 0.18;
        let dust = (dust_lane * 0.62 + dust_pockets) * vertical_density;
        total_dust += dust / 8.0;

        // Volume exists between the main arms too, but is dimmer and softer.
        let density_shape = (
            arm_cloud * (0.88 + broad_cloud * 0.20)
            + arm_core * (0.38 + fine_wisps * 0.24)
            + broad_cloud * inter_arm_gas * 0.62
            + fine_wisps * arm_cloud * 0.22
        ) * disk_density * vertical_density * irregularity;

        let opacity = 1.0 - exp(-density_shape * 0.31);
        // Match the Blender render: pale blue-white arms, a warm inner
        // disk, and small amber star-forming knots.
        let cloud_mix = clamp(broad_cloud * 0.68 + fine_wisps * 0.46, 0.0, 1.0);
        let outer_blue = vec3<f32>(0.16, 0.25, 0.43);
        let pale_starlight = vec3<f32>(0.72, 0.78, 0.88);
        let warm_inner = (1.0 - soft_edge(0.10, 0.72, radius))
            * broad_cloud * arm_cloud;
        let hot_region = pow(max(fine_noise - 0.72, 0.0), 2.1)
            * arm_core * disk_density * vertical_density;
        let cloud = mix(outer_blue, pale_starlight, cloud_mix);
        let cloud_tint = mix(cloud, vec3<f32>(0.96, 0.68, 0.39), warm_inner * 0.62);
        let emission = cloud_tint * (0.66 + broad_cloud * 0.56)
            + vec3<f32>(1.0, 0.66, 0.38) * hot_region * 1.8;

        volume_light += emission * opacity * transmittance * 2.45;
        transmittance *= exp(-(density_shape * 0.105 + dust * 0.82));
    }

    // Diffuse outer gas and the warm stellar bar sit behind the volume.
    var color = vec3<f32>(0.0008, 0.0012, 0.0040);
    color += vec3<f32>(0.022, 0.038, 0.075) * halo;
    color += volume_light;
    color += vec3<f32>(0.34, 0.21, 0.13) * bar;
    color += vec3<f32>(0.78, 0.66, 0.52) * bulge;
    color += vec3<f32>(1.58, 1.38, 1.08) * nucleus;
    color *= 1.0 - clamp(total_dust * 0.52, 0.0, 0.55);

    // Globular clusters and foreground/background stars provide scale.
    let star_hash = hash2(x * 13u + 19u, y * 17u + 41u);
    let star_roll = f32(star_hash & 65535u) / 65535.0;
    let star_phase = f32((star_hash >> 9u) & 1023u) / 1023.0;
    let star_density = 0.0025 + bulge * 0.020 + halo * 0.0015
        + clamp(volume_light.r + volume_light.g + volume_light.b, 0.0, 2.0) * 0.0022;
    var glyph = 0u;
    if star_roll < star_density {
        let twinkle = 0.94 + 0.06 * sin(time * (0.7 + star_phase * 1.7) + star_phase * 23.0);
        let temperature = f32((star_hash >> 21u) & 255u) / 255.0;
        let star_brightness = (0.34 + star_phase * 0.66) * twinkle;
        let stellar_tint = mix(
            vec3<f32>(0.68, 0.79, 1.0),
            vec3<f32>(1.0, 0.84, 0.68),
            temperature,
        );
        color += stellar_tint * star_brightness * 0.92;
        glyph = select(13u, select(18u, 19u, star_brightness > 0.94), star_brightness > 0.72);
    }

    // Controlled filmic compression preserves luminous detail without
    // clipping the nucleus into a featureless white patch.
    color = max(color, vec3<f32>(0.0));
    color = pow(color, vec3<f32>(0.82));
    color = color / (vec3<f32>(1.0) + color * 0.28);
    let brightness = max(max(color.r, color.g), color.b);
    if glyph == 0u {
        if brightness > 0.91 {
            glyph = 19u;
        } else if brightness > 0.72 {
            glyph = 18u;
        } else if brightness > 0.52 {
            glyph = 17u;
        } else if brightness > 0.34 {
            glyph = 14u;
        } else if brightness > 0.18 {
            glyph = 3u;
        } else if brightness > 0.085 && (volume_light.r + volume_light.g + volume_light.b) > 0.08 {
            glyph = 1u;
        }
    }
    return vec4<f32>(color, f32(glyph));
}
fn ton618_color(
    screen_x: f32,
    screen_y: f32,
    aspect: f32,
    time: f32,
    x: u32,
    y: u32,
) -> vec4<f32> {
    // A stylized, edge-on relativistic-quasar composition: a dark shadow, a thin
    // equatorial disk, and the far side of the disk bent into two bright arcs.
    let p = vec2<f32>(
        screen_x * clamp(aspect, 0.70, 2.20) * 0.66,
        screen_y * 0.82,
    );
    let radius = length(p);
    let angle = atan2(p.y, p.x);
    let flow_time = time * 0.055;

    let broad_noise = fbm2(vec2<f32>(
        p.x * 9.0 + flow_time * 0.7,
        p.y * 17.0 - flow_time * 0.22,
    ));
    let fine_noise = lattice_noise(vec2<f32>(
        p.x * 31.0 - flow_time * 1.8,
        p.y * 49.0 + flow_time * 0.5,
    ));

    var color = vec3<f32>(0.0007, 0.0010, 0.0024);

    // Distant stars stay very subdued, so the black shadow reads as a void.
    let star_hash = hash2(x * 19u + 73u, y * 31u + 151u);
    let star_roll = f32(star_hash & 65535u) / 65535.0;
    let star_tone = f32((star_hash >> 20u) & 255u) / 255.0;
    if star_roll < 0.0038 {
        let star_brightness = 0.20 + star_tone * 0.42;
        color += mix(
            vec3<f32>(0.34, 0.48, 0.72),
            vec3<f32>(0.82, 0.76, 0.66),
            star_tone,
        ) * star_brightness;
    }

    // Turbulent, extremely thin equatorial accretion flow.
    let disk_warp = 0.008 * sin(p.x * 5.2 + flow_time * 1.4)
        + 0.004 * sin(p.x * 13.0 - flow_time * 0.8);
    let disk_delta = p.y - disk_warp;
    let disk_width = 0.010 + 0.008 * soft_edge(0.25, 1.12, abs(p.x));
    let disk_edge = soft_edge(0.19, 0.29, abs(p.x))
        * (1.0 - soft_edge(1.02, 1.30, abs(p.x)));
    let disk_band = exp(-pow(disk_delta / disk_width, 2.0)) * disk_edge;

    let spiral_phase = angle * 8.0
        - log(max(radius, 0.22) / 0.28) * 3.6
        + flow_time * 2.0;
    let filament = 0.76
        + 0.24 * (0.5 + 0.5 * sin(spiral_phase + (broad_noise - 0.5) * 1.4))
        + (fine_noise - 0.5) * 0.18;
    let inner_heat = 1.0 - soft_edge(0.30, 1.04, abs(p.x));
    let approaching_side = soft_edge(-0.15, 0.92, p.x);
    let outer_disk = vec3<f32>(0.74, 0.19, 0.035);
    let hot_disk = vec3<f32>(1.0, 0.78, 0.48);
    var disk_color = mix(outer_disk, hot_disk, inner_heat * 0.78);
    disk_color = mix(
        disk_color,
        vec3<f32>(0.62, 0.80, 1.0),
        approaching_side * inner_heat * 0.30,
    );
    let disk_emission = disk_band * max(filament, 0.0);
    color += disk_color * disk_emission * 1.55;

    // Gravitationally lensed image of the far-side disk: upper and lower arcs.
    let lens_radius = 0.302 + 0.004 * sin(flow_time * 0.35 + angle * 2.0);
    let arc_y = sqrt(max(lens_radius * lens_radius - p.x * p.x, 0.0));
    let arc_valid = 1.0 - soft_edge(lens_radius * 0.92, lens_radius * 1.045, abs(p.x));
    let arc_distance = abs(abs(p.y) - arc_y);
    let lensed_arc = exp(-pow(arc_distance / 0.015, 2.0)) * arc_valid;
    let arc_texture = 0.84 + broad_noise * 0.20 + fine_noise * 0.08;
    let arc_hotspot = exp(-pow((p.x - 0.18) / 0.19, 2.0));
    let arc_color = mix(
        vec3<f32>(0.76, 0.31, 0.10),
        vec3<f32>(1.0, 0.88, 0.69),
        clamp(0.50 + arc_hotspot * 0.42 + approaching_side * 0.15, 0.0, 1.0),
    );
    color += arc_color * lensed_arc * arc_texture * 1.05;

    // A narrow photon ring and a softer outer lensing halo add depth.
    let photon_ring = exp(-pow((radius - 0.251) / 0.0048, 2.0));
    let inner_ring = exp(-pow((radius - 0.266) / 0.010, 2.0));
    let outer_halo = exp(-pow((radius - 0.333) / 0.080, 2.0));
    color += vec3<f32>(1.0, 0.87, 0.68) * photon_ring * 1.45;
    color += vec3<f32>(0.88, 0.49, 0.23) * inner_ring * 0.36;
    color += vec3<f32>(0.34, 0.22, 0.16) * outer_halo * 0.11;

    // The event-horizon shadow occludes the disk and the background.
    let shadow_edge = soft_edge(0.225, 0.247, radius);
    color *= shadow_edge;

    // Keep fine structure visible while compressing only the brightest plasma.
    color = max(color, vec3<f32>(0.0));
    color = pow(color, vec3<f32>(0.88));
    color = color / (vec3<f32>(1.0) + color * 0.24);
    let brightness = max(max(color.r, color.g), color.b);

    var glyph = 0u;
    if brightness > 0.91 {
        glyph = 19u;
    } else if brightness > 0.76 {
        glyph = 18u;
    } else if brightness > 0.59 {
        glyph = 17u;
    } else if brightness > 0.43 {
        glyph = 14u;
    } else if brightness > 0.28 {
        glyph = 13u;
    } else if brightness > 0.14 {
        glyph = 3u;
    } else if brightness > 0.070 && star_roll < 0.0038 {
        glyph = 1u;
    }

    if photon_ring > 0.40 {
        glyph = 13u;
    } else if disk_band > 0.24 {
        glyph = select(10u, 11u, disk_band > 0.62);
        if brightness > 0.83 {
            glyph = 19u;
        }
    } else if lensed_arc > 0.36 {
        glyph = select(13u, 18u, lensed_arc > 0.78);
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
        let aspect = max(params.motion.y, 0.35);
        result = level_zero_color(uv, screen_x, level_y, aspect, params.motion.x, hash);

        // A held click creates a warm central hotspot and a softer halo around
        // the cursor aim. Releasing the button removes the torch immediately.
        if params.flags.z != 0u && params.flags.x != 0u {
            // Convert horizontal normalized coordinates to the same physical
            // screen scale as vertical coordinates; this keeps the torch round.
            let aim_delta = vec2<f32>(
                (screen_x - params.pointer.x) * clamp(aspect, 0.35, 3.0),
                level_y - params.pointer.y,
            );
            let aim_radius = length(aim_delta);
            let soft_pool = 1.0 - soft_edge(0.14, 0.46, aim_radius);
            let bright_core = 1.0 - soft_edge(0.015, 0.22, aim_radius);
            let beam = clamp(soft_pool * 0.34 + bright_core * 0.72, 0.0, 1.0);
            let lit_rgb = min(result.rgb + vec3<f32>(0.72, 0.59, 0.38) * beam, vec3<f32>(1.0));
            result = vec4<f32>(lit_rgb, result.a);
            if beam > 0.62 {
                result = vec4<f32>(result.rgb, select(12.0, 19.0, beam > 0.88));
            }
        }

        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, level_y), vec2<f32>(screen_x, level_y)) * 0.075,
            0.72,
            1.0,
        );
        result = vec4<f32>(result.rgb * vignette, result.a);
    } else if params.size.z == 1u {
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
    } else {
        result = ton618_color(
            screen_x,
            screen_y,
            max(params.motion.y, 0.35),
            params.motion.x,
            id.x,
            id.y,
        );
        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, screen_y), vec2<f32>(screen_x, screen_y)) * 0.038,
            0.86,
            1.0,
        );
        result = vec4<f32>(result.rgb * vignette, result.a);
    }

    output_buffer.cells[id.y * width + id.x] = pack_cell(u32(result.a), result.rgb);
}
