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

fn level_zero_color(
    uv: vec2<f32>,
    screen_x: f32,
    screen_y: f32,
    aspect: f32,
    time: f32,
    hash: u32,
    corruption_active: bool,
) -> vec4<f32> {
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
        if corruption_active {
            // Derive the horizontal coordinate from the hit wall's map cell.
            // Noise is evaluated in material space, so stains move with the walls.
            let wall_axis = select(f32(hit.map_y), f32(hit.map_x), hit.side == 1u);
            let wall_material_uv = vec2<f32>(
                (wall_axis + hit.wall_u) * 3.6,
                wall_v * 4.2,
            );
            let stained = level_zero_corruption(
                vec4<f32>(color, f32(glyph)),
                wall_material_uv,
            );
            color = stained.rgb;
            glyph = u32(round(stained.a));
        }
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

fn level_zero_corruption(
    base: vec4<f32>,
    wall_uv: vec2<f32>,
) -> vec4<f32> {
    // All samples use the wall's own texture coordinates, not screen UVs.
    let broad = fbm2(vec2<f32>(
        wall_uv.x * 1.1 + wall_uv.y * 0.2,
        wall_uv.y * 2.3 + 3.7,
    ));
    let fine = fbm2(vec2<f32>(
        wall_uv.x * 3.1 - 9.2,
        wall_uv.y * 5.7 + 12.4,
    ));
    let pooled = soft_edge(0.52, 0.68, broad + (fine - 0.5) * 0.25);
    let tendril_wave = abs(sin(
        wall_uv.x * 8.5
            + sin(wall_uv.y * 6.0 + broad * 4.0) * 2.1,
    ));
    let tendrils = (1.0 - soft_edge(0.04, 0.18, tendril_wave))
        * soft_edge(0.42, 0.62, broad);
    let blotch_cell = vec2<u32>(floor(wall_uv * vec2<f32>(1.7, 2.5)));
    let blotch_hash = hash2(blotch_cell.x, blotch_cell.y);
    let small_blotch = select(0.0, 0.14, blotch_hash % 23u == 0u && broad > 0.42);
    let corruption = clamp(pooled * 1.20 + tendrils * 0.72 + small_blotch, 0.0, 0.98);
    let ragged_edge = soft_edge(0.22, 0.38, corruption)
        * (1.0 - soft_edge(0.62, 0.78, corruption));

    let ink = vec3<f32>(0.002, 0.003, 0.004);
    let color = mix(base.rgb, ink, corruption * 0.99);
    var glyph = base.a;
    if corruption > 0.72 {
        glyph = 19.0;
    } else if corruption > 0.48 {
        glyph = 18.0;
    } else if ragged_edge > 0.16 {
        glyph = 17.0;
    }
    return vec4<f32>(color, glyph);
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



fn cross2(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.y - a.y * b.x;
}

fn point_in_triangle(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> bool {
    let d1 = cross2(b - a, p - a);
    let d2 = cross2(c - b, p - b);
    let d3 = cross2(a - c, p - c);
    let has_negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    return !(has_negative && has_positive);
}

fn segment_distance(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 0.00001), 0.0, 1.0);
    return length(p - (a + ab * t));
}

fn fairy_fountain_color(
    uv: vec2<f32>,
    screen_x: f32,
    screen_y: f32,
    aspect: f32,
    time: f32,
    pixel_hash: u32,
) -> vec4<f32> {
    let u = uv.x;
    let v = uv.y;
    let physical_x = screen_x * aspect;
    var color = vec3<f32>(0.20, 0.49, 0.77);
    var glyph = 0u;

    // A broad, clear sky with a few soft clouds and a warm sun.
    if v < 0.55 {
        let sky_t = soft_edge(0.0, 0.58, v);
        color = mix(
            vec3<f32>(0.18, 0.45, 0.76),
            vec3<f32>(0.58, 0.79, 0.91),
            sky_t,
        );
        let cloud_noise = fbm2(vec2<f32>(
            u * 5.4 + time * 0.055 + sin(v * 15.0 + time * 0.22) * 0.015,
            v * 9.0 + 3.7,
        ));
        let cloud_shape = soft_edge(0.60, 0.79, cloud_noise)
            * (1.0 - soft_edge(0.22, 0.53, v)) * 0.72;
        color = mix(color, vec3<f32>(0.96, 0.98, 1.0), cloud_shape);

        let sun_distance = length(vec2<f32>((u - 0.235) * aspect, v - 0.155));
        let sun_halo = exp(-sun_distance * 6.0) * 0.16;
        color += vec3<f32>(0.28, 0.22, 0.10) * sun_halo;
        if sun_distance < 0.053 {
            let edge = soft_edge(0.039, 0.053, sun_distance);
            color = vec3<f32>(1.0, 0.86 + edge * 0.11, 0.53 + edge * 0.26);
            glyph = select(19u, 18u, sun_distance >= 0.025);
        } else if cloud_shape > 0.52 && cloud_noise > 0.75 {
            glyph = select(3u, 18u, cloud_noise > 0.82);
        }
    }

    // Three overlapping mountain ridges create an open, distant horizon.
    let peak_left = 0.075 * exp(-pow((u - 0.17) / 0.11, 2.0));
    let peak_center = 0.125 * exp(-pow((u - 0.445) / 0.10, 2.0));
    let peak_right = 0.085 * exp(-pow((u - 0.82) / 0.13, 2.0));
    let ridge = 0.475 - max(max(peak_left, peak_center), peak_right)
        + sin(u * 30.0) * 0.007;
    if v >= ridge && v < 0.565 {
        let depth = clamp((v - ridge) / max(0.565 - ridge, 0.001), 0.0, 1.0);
        let rock_noise = fbm2(vec2<f32>(u * 18.0, v * 25.0));
        color = vec3<f32>(0.33, 0.49, 0.62)
            + vec3<f32>(0.08, 0.02, 0.01) * depth
            + vec3<f32>(rock_noise - 0.5) * 0.06;
        if v < ridge + 0.012 && rock_noise > 0.47 {
            color = vec3<f32>(0.76, 0.84, 0.86);
            glyph = select(10u, 12u, rock_noise > 0.67);
        } else {
            glyph = select(0u, 3u, rock_noise > 0.73);
        }
    }

    // Sunlit grassland, gently rolling toward the mountain line.
    if v >= 0.535 {
        let ground_noise = fbm2(vec2<f32>(u * 10.0, v * 15.0 + time * 0.012));
        let distance = clamp((v - 0.535) / 0.465, 0.0, 1.0);
        let meadow_breeze = sin(time * 1.15 + u * 13.0 + v * 3.8);
        let grass_light = (ground_noise - 0.5) * 0.13 + meadow_breeze * 0.012;
        color = vec3<f32>(0.19, 0.50, 0.20)
            + vec3<f32>(0.09, 0.16, 0.05) * distance
            + vec3<f32>(grass_light, grass_light, grass_light * 0.42);
        let hill_line = 0.545 + sin(u * 9.0) * 0.012 + cos(u * 19.0 + 1.0) * 0.005;
        if v < hill_line + 0.045 {
            color += vec3<f32>(0.025, 0.055, 0.020);
        }

        // Visible grass blades at several angles, with brighter tips catching the sun.
        if v > 0.59 && pixel_hash % 3u == 0u {
            let blade = pixel_hash % 4u;
            if blade == 0u {
                color = vec3<f32>(0.37, 0.70, 0.31);
                glyph = 6u;
            } else if blade == 1u {
                color = vec3<f32>(0.43, 0.73, 0.34);
                glyph = 7u;
            } else if blade == 2u {
                color = vec3<f32>(0.29, 0.61, 0.27);
                glyph = 8u;
            } else {
                color = vec3<f32>(0.48, 0.75, 0.36);
                glyph = 5u;
            }
            let blade_wind = sin(time * 1.35 + u * 13.0 + v * 4.5);
            color = clamp(color + vec3<f32>(0.004, blade_wind * 0.025, 0.002), vec3<f32>(0.0), vec3<f32>(1.0));
            if blade == 0u {
                glyph = select(8u, select(6u, 7u, blade_wind > 0.18), blade_wind < -0.18);
            } else if blade == 1u {
                glyph = select(6u, 7u, blade_wind > 0.0);
            } else if blade == 2u {
                glyph = select(6u, 8u, blade_wind < 0.0);
            } else {
                glyph = select(5u, select(8u, 7u, blade_wind > 0.0), abs(blade_wind) > 0.55);
            }
        }

        if pixel_hash % 47u == 0u && v > 0.62 {
            color = vec3<f32>(0.44, 0.64, 0.34);
            glyph = select(1u, 6u, pixel_hash % 3u == 0u);
        }
    }

    // A winding pale-stone trail points directly toward the shrine.
    if v > 0.685 {
        let depth = clamp((v - 0.685) / 0.315, 0.0, 1.0);
        let path_center = 0.525 + sin(depth * 4.0 + 0.55) * 0.035 - depth * 0.022;
        let path_half = 0.018 + depth * 0.145;
        if abs(u - path_center) < path_half {
            let tile_id = hash2(u32(u * 60.0), u32(depth * 22.0));
            let seam = fract(u * 42.0 + depth * 18.0);
            color = select(
                vec3<f32>(0.67, 0.62, 0.48),
                vec3<f32>(0.39, 0.40, 0.34),
                seam < 0.035 || tile_id % 11u == 0u,
            );
            glyph = select(10u, 2u, seam >= 0.035);
            if tile_id % 4u == 0u { glyph = 2u; }
        }
    }

    let fountain_x = (u - 0.525) * aspect;
    let fountain_y = v - 0.59;

    // Wide stone dais, partly hidden by the bloom and the water.
    let dais = length(vec2<f32>(fountain_x / 0.225, (fountain_y - 0.082) / 0.062));
    if dais < 1.0 {
        let ring = abs(dais - 0.83);
        color = select(vec3<f32>(0.48, 0.46, 0.36), vec3<f32>(0.72, 0.65, 0.48), ring < 0.045);
        let stone_hash = hash2(u32(uv.x * 240.0) / 4u + 31u, u32(uv.y * 180.0) / 3u + 17u);
        glyph = select(10u, 2u, stone_hash % 4u == 0u);
        if ring < 0.045 { glyph = 10u; }
    }

    // Gilded arch, paired columns and circular ornament medallions.
    let arch_radius = length(vec2<f32>(fountain_x / 0.118, (fountain_y + 0.018) / 0.155));
    if fountain_y < 0.018 && abs(arch_radius - 1.0) < 0.052 {
        color = vec3<f32>(0.86, 0.62, 0.24);
        glyph = select(10u, 12u, arch_radius > 0.98);
    }
    if fountain_y > -0.015 && fountain_y < 0.085
        && abs(abs(fountain_x) - 0.112) < 0.010
    {
        color = vec3<f32>(0.82, 0.59, 0.25);
        glyph = select(6u, 12u, (u32(uv.x * 100.0) + u32(uv.y * 100.0)) % 4u == 0u);
    }
    for (var side = 0u; side < 2u; side += 1u) {
        let sign = select(-1.0, 1.0, side == 1u);
        let medallion = pow((fountain_x - sign * 0.092) / 0.027, 2.0)
            + pow((fountain_y + 0.061) / 0.027, 2.0);
        if abs(medallion - 1.0) < 0.16 {
            color = vec3<f32>(0.92, 0.72, 0.36);
            glyph = 15u;
        } else if medallion < 0.42 {
            color = vec3<f32>(0.62, 0.43, 0.22);
            glyph = 12u;
        }
    }

    // Five broad blossom lobes sway almost imperceptibly with the breeze.
    let petal_wind_x = fountain_x - sin(time * 0.82 + fountain_y * 7.0) * 0.004;
    let petal_0 = length(vec2<f32>(petal_wind_x / 0.060, (fountain_y + 0.075) / 0.108));
    let petal_1 = length(vec2<f32>((petal_wind_x + 0.083) / 0.080, (fountain_y + 0.043) / 0.080));
    let petal_2 = length(vec2<f32>((petal_wind_x - 0.083) / 0.080, (fountain_y + 0.043) / 0.080));
    let petal_3 = length(vec2<f32>((petal_wind_x + 0.151) / 0.074, (fountain_y - 0.012) / 0.068));
    let petal_4 = length(vec2<f32>((petal_wind_x - 0.151) / 0.074, (fountain_y - 0.012) / 0.068));
    let petal_distance = min(min(petal_0, petal_1), min(min(petal_2, petal_3), petal_4));
    if petal_distance < 1.0 {
        let petal_noise = fbm2(vec2<f32>(petal_wind_x * 22.0, fountain_y * 28.0));
        let edge = soft_edge(0.72, 1.0, petal_distance);
        let highlight = clamp(petal_noise * 0.55 + (1.0 - edge) * 0.24, 0.0, 1.0);
        color = vec3<f32>(0.52, 0.18, 0.34)
            + vec3<f32>(0.37, 0.40, 0.42) * highlight;
        glyph = select(14u, 18u, petal_distance > 0.88);
        if petal_noise > 0.57 && petal_distance <= 0.88 { glyph = 17u; }
    }

    // Turquoise reflecting pool and a few slow, concentric ripples.
    let pool_distance = length(vec2<f32>(fountain_x / 0.118, (fountain_y - 0.082) / 0.032));
    if pool_distance < 1.0 {
        let ripple = sin(fountain_x * 45.0 + fountain_y * 31.0 - time * 0.55);
        if pool_distance > 0.86 {
            color = vec3<f32>(0.78, 0.70, 0.50);
            glyph = 10u;
        } else {
            let wave = ripple * 0.5 + 0.5;
            color = vec3<f32>(
                0.08 + wave * 0.08,
                0.44 + wave * 0.26,
                0.55 + wave * 0.22,
            );
            glyph = select(9u, 11u, ripple > 0.0);
        }
    }

    // Small pastel mushrooms and twin warm lanterns at the fountain's base.
    for (var side = 0u; side < 2u; side += 1u) {
        let sign = select(-1.0, 1.0, side == 1u);
        let mushroom_x = 0.525 + sign * 0.155 / aspect;
        let mushroom_y = 0.665;
        let stem = abs((u - mushroom_x) * aspect) < 0.004
            && v > mushroom_y - 0.018 && v < mushroom_y + 0.006;
        let cap = pow(((u - mushroom_x) * aspect) / 0.018, 2.0)
            + pow((v - (mushroom_y - 0.020)) / 0.010, 2.0);
        if stem {
            color = vec3<f32>(0.82, 0.79, 0.64);
            glyph = 6u;
        } else if cap < 1.0 {
            color = select(vec3<f32>(0.83, 0.80, 0.67), vec3<f32>(0.93, 0.64, 0.70), side == 0u);
            glyph = select(12u, 15u, cap < 0.4);
        }
        let torch_x = 0.525 + sign * 0.215 / aspect;
        if abs(u - torch_x) * aspect < 0.007 && v > 0.55 && v < 0.64 {
            color = vec3<f32>(0.57, 0.44, 0.25);
            glyph = 6u;
        }
        let torch_light = length(vec2<f32>((u - torch_x) * aspect, v - 0.555));
        if torch_light < 0.014 {
            color = vec3<f32>(1.0, 0.83, 0.42);
            glyph = 13u;
        }
    }

    // Slow golden fairy-lights orbit the basin rather than flashing randomly.
    for (var fairy = 0u; fairy < 6u; fairy += 1u) {
        let angle = time * 0.22 + f32(fairy) * 1.04719755;
        let fairy_x = 0.525 + cos(angle) * 0.115 / aspect;
        let fairy_y = 0.535 + sin(angle) * 0.075;
        let distance = length(vec2<f32>((u - fairy_x) * aspect, v - fairy_y));
        let glow = exp(-distance * 125.0);
        if glow > 0.08 {
            color = min(color + vec3<f32>(0.58, 0.49, 0.28) * glow, vec3<f32>(1.0));
            glyph = select(1u, select(12u, 13u, distance < 0.006), distance < 0.012);
        }
    }

    // Tiny wildflowers drift sideways with the breeze, with a little individual sway.
    let flower_wind = sin(time * 0.92 + u * 11.0 + v * 3.0);
    let flower_u = fract(u - time * 0.003 - flower_wind * 0.0015);
    let field_hash = hash2(u32(flower_u * f32(params.size.x) * 0.9 + 7.0), u32(v * f32(params.size.y) * 0.9 + 53.0));
    if v > 0.60 && glyph == 0u && field_hash % 83u == 0u {
        let flower = field_hash % 5u;
        color = select(
            vec3<f32>(0.98, 0.88, 0.66),
            select(
                vec3<f32>(0.88, 0.68, 0.82),
                select(
                    vec3<f32>(0.70, 0.82, 0.91),
                    select(vec3<f32>(0.96, 0.93, 0.82), vec3<f32>(0.89, 0.72, 0.53), flower == 4u),
                    flower == 3u,
                ),
                flower == 2u,
            ),
            flower == 0u,
        );
        glyph = select(12u, 13u, field_hash % 2u == 0u);
    }

    // A restrained golden three-triangle sigil rests in the upper-right corner.
    let emblem_center = vec2<f32>(aspect * 0.80, -0.79);
    let size = 0.043;
    let p = vec2<f32>(physical_x, screen_y);
    let top_a = vec2<f32>(emblem_center.x, emblem_center.y - size);
    let top_b = vec2<f32>(emblem_center.x - size, emblem_center.y + size);
    let top_c = vec2<f32>(emblem_center.x + size, emblem_center.y + size);
    let left_a = top_b;
    let left_b = vec2<f32>(emblem_center.x - size * 2.0, emblem_center.y + size * 3.0);
    let left_c = vec2<f32>(emblem_center.x, emblem_center.y + size * 3.0);
    let right_a = top_c;
    let right_b = vec2<f32>(emblem_center.x, emblem_center.y + size * 3.0);
    let right_c = vec2<f32>(emblem_center.x + size * 2.0, emblem_center.y + size * 3.0);
    let top_inside = point_in_triangle(p, top_a, top_b, top_c);
    let left_inside = point_in_triangle(p, left_a, left_b, left_c);
    let right_inside = point_in_triangle(p, right_a, right_b, right_c);
    let emblem_edge = min(
        min(
            min(segment_distance(p, top_a, top_b), segment_distance(p, top_b, top_c)),
            segment_distance(p, top_c, top_a),
        ),
        min(
            min(segment_distance(p, left_a, left_b), segment_distance(p, left_b, left_c)),
            min(
                segment_distance(p, left_c, left_a),
                min(
                    segment_distance(p, right_a, right_b),
                    min(segment_distance(p, right_b, right_c), segment_distance(p, right_c, right_a)),
                ),
            ),
        ),
    );
    let sigil_pulse = pow(max(sin(time * 0.58 - 1.05), 0.0), 10.0);
    let sigil_halo = exp(-emblem_edge * 42.0) * sigil_pulse;
    if top_inside || left_inside || right_inside {
        color = mix(
            vec3<f32>(0.90, 0.68, 0.30),
            vec3<f32>(1.0, 0.89, 0.55),
            sigil_pulse * 0.72,
        );
        glyph = select(18u, 19u, emblem_edge < 0.008);
    } else if emblem_edge < 0.0045 {
        color = vec3<f32>(0.97, 0.79, 0.43);
        glyph = 12u;
    } else if sigil_halo > 0.025 {
        color = min(color + vec3<f32>(0.24, 0.15, 0.045) * sigil_halo, vec3<f32>(1.0));
        if sigil_halo > 0.22 {
            glyph = 13u;
        } else if sigil_halo > 0.08 {
            glyph = 3u;
        } else {
            glyph = 1u;
        }
    }

    // Use real ASCII marks for the open scenery. Empty cells retain a subtle
    // color underlay in the draw pass, so the sky and meadow never collapse to black.
    if glyph == 0u {
        let texture_roll = pixel_hash % 100u;
        if pool_distance < 1.0 {
            glyph = select(9u, 11u, (pixel_hash & 1u) != 0u);
        } else if v < ridge && v < 0.55 {
            if texture_roll < 72u {
                glyph = select(1u, select(2u, 3u, pixel_hash % 3u == 2u), pixel_hash % 3u == 1u);
            }
        } else if v < 0.565 {
            if texture_roll < 76u {
                glyph = select(3u, 7u, (pixel_hash & 1u) != 0u);
            }
        } else if v < 0.685 {
            if texture_roll < 82u {
                glyph = select(6u, select(7u, 8u, pixel_hash % 3u == 2u), pixel_hash % 3u == 1u);
            }
        } else if texture_roll < 62u {
            glyph = select(2u, 10u, (pixel_hash & 1u) != 0u);
        }
    }

    let vignette = clamp(1.0 - dot(vec2<f32>(screen_x, screen_y), vec2<f32>(screen_x, screen_y)) * 0.025, 0.88, 1.0);
    return vec4<f32>(color * vignette, f32(glyph));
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

        // Right-click transitions cut every source of light for half a second.
        if params.motion.z > 0.5 && params.motion.z < 1.5 {
            result = vec4<f32>(0.0, 0.0, 0.0, 0.0);
        } else {
            result = level_zero_color(
                uv,
                screen_x,
                level_y,
                aspect,
                params.motion.x,
                hash,
                params.motion.z > 1.5,
            );

            // The held flashlight can reveal the corruption when the overhead
            // lights return. It is also completely suppressed during blackouts.
            if params.flags.z != 0u && params.flags.x != 0u {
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

            let base_vignette = clamp(
                1.0 - dot(vec2<f32>(screen_x, level_y), vec2<f32>(screen_x, level_y)) * 0.075,
                0.72,
                1.0,
            );
            let corruption_radius = length(vec2<f32>(screen_x * aspect, level_y));
            let corruption_vignette =
                1.0 - soft_edge(0.42, 1.58, corruption_radius) * 0.48;
            let vignette = base_vignette
                * select(1.0, corruption_vignette, params.motion.z > 1.5);
            result = vec4<f32>(result.rgb * vignette, result.a);
        }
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
        result = fairy_fountain_color(
            uv,
            screen_x,
            screen_y,
            max(params.motion.y, 0.35),
            params.motion.x,
            hash,
        );
    }

    output_buffer.cells[id.y * width + id.x] = pack_cell(u32(result.a), result.rgb);
}
