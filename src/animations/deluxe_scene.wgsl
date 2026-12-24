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
};

const LEVEL_ZERO_MAP: array<u32, 16> = array<u32, 16>(
    65535u, 32769u, 42777u, 33033u,
    36905u, 38497u, 37927u, 33057u,
    40065u, 33817u, 33177u, 35969u,
    32785u, 33681u, 32769u, 65535u,
);
const CAMERA_POSITION: vec2<f32> = vec2<f32>(6.5, 14.5);
const LEVEL_ZERO_HORIZON: f32 = 0.475;
const LEVEL_ZERO_FOV: f32 = 0.56;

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
    if x < 0 || x >= 16 || y < 0 || y >= 16 {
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
    for (var iteration = 0u; iteration < 32u; iteration += 1u) {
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

    let ray_distance = select(side_x - delta_x, side_y - delta_y, side == 1u);
    let hit = CAMERA_POSITION + ray * ray_distance;
    var wall_u = select(fract(hit.y), fract(hit.x), side == 1u);
    if (side == 0u && ray.x > 0.0) || (side == 1u && ray.y < 0.0) {
        wall_u = 1.0 - wall_u;
    }
    return RayHit(max(ray_distance, 0.05), wall_u, side);
}

fn pack_cell(glyph: u32, color: vec3<f32>) -> u32 {
    let rgb = vec3<u32>(round(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0));
    return (glyph & 31u)
        | ((rgb.r & 255u) << 5u)
        | ((rgb.g & 255u) << 13u)
        | ((rgb.b & 255u) << 21u);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let width = params.size.x;
    let height = params.size.y;
    if id.x >= width || id.y >= height {
        return;
    }

    let x = id.x;
    let y = id.y;
    let time = params.motion.x;
    let uv = (vec2<f32>(f32(x), f32(y)) + vec2<f32>(0.5))
        / vec2<f32>(f32(width), f32(height));
    let screen_x = (uv.x - 0.5) * 2.0;
    let screen_y = (uv.y - LEVEL_ZERO_HORIZON) * 2.0;
    let hash = hash2(x, y);
    let grain = f32(hash & 1023u) / 1023.0;
    var glyph = 0u;
    var color = vec3<f32>(0.0);

    if params.size.z == 0u {
        // LEVEL 0: a fixed camera looking into a connected maze of office
        // partitions. The recognisable details are in the wallpaper, carpet,
        // drop ceiling and harsh rectangular fluorescent fixtures.
        let ray_angle = screen_x * LEVEL_ZERO_FOV;
        let ray = vec2<f32>(sin(ray_angle), -cos(ray_angle));
        let hit = trace_level_zero(ray);
        let perpendicular_distance = max(hit.distance * cos(ray_angle), 0.05);
        let wall_half_height = 0.52 / perpendicular_distance;
        let wall_top = -wall_half_height;
        let wall_bottom = wall_half_height;

        if screen_y >= wall_top && screen_y <= wall_bottom {
            let wall_v = clamp(
                (screen_y - wall_top) / max(wall_bottom - wall_top, 0.0001),
                0.0,
                1.0,
            );
            let diagonal_a = abs(fract(hit.wall_u * 7.0 + wall_v * 1.8) - 0.5);
            let diagonal_b = abs(fract(hit.wall_u * 7.0 - wall_v * 1.8) - 0.5);
            let motif = 1.0 - soft_edge(0.055, 0.12, min(diagonal_a, diagonal_b));
            let fine_print = sin(hit.wall_u * 61.0 + wall_v * 19.0)
                * cos(wall_v * 37.0);
            let grime = (grain - 0.5) * 0.025;
            color = vec3<f32>(0.485, 0.425, 0.275)
                + vec3<f32>(0.085, 0.075, 0.052) * motif
                + vec3<f32>(0.018, 0.015, 0.009) * fine_print
                + vec3<f32>(grime, grime * 0.72, grime * 0.38);
            glyph = select(1u, 3u, motif > 0.23 || grain > 0.78);

            if wall_v > 0.92 {
                color = vec3<f32>(0.30, 0.245, 0.14);
                glyph = 10u;
            }
            if hit.side == 1u {
                color *= vec3<f32>(0.92, 0.92, 0.89);
            }
            let fog = soft_edge(7.5, 15.0, perpendicular_distance) * 0.44;
            color = mix(color, vec3<f32>(0.39, 0.34, 0.20), fog);
        } else {
            let plane_distance = min(
                0.48 / max(abs(screen_y), 0.015),
                24.0,
            );
            let world = CAMERA_POSITION + ray * plane_distance;
            let tile = fract(world);
            let fog = soft_edge(8.0, 22.0, plane_distance);

            if uv.y > LEVEL_ZERO_HORIZON {
                // Damp beige carpet: low-contrast fibres, mottled patches and
                // occasional darker stains rather than a clean perspective grid.
                let fibres = sin(world.x * 13.0 + sin(world.y * 7.0) * 1.7) * 0.5 + 0.5;
                let mottling = sin(world.x * 1.3) * cos(world.y * 1.7);
                let stain = pow(max(mottling, 0.0), 5.0) * 0.11;
                let carpet_grain = (grain - 0.5) * 0.045;
                color = vec3<f32>(0.34, 0.275, 0.16)
                    + vec3<f32>(0.045, 0.035, 0.020) * fibres
                    + vec3<f32>(carpet_grain, carpet_grain * 0.72, carpet_grain * 0.35)
                    - vec3<f32>(stain, stain * 0.82, stain * 0.48);
                glyph = select(1u, 3u, fibres > 0.72 || grain > 0.82);
                if stain > 0.045 {
                    glyph = 9u;
                }
                color = mix(color, vec3<f32>(0.39, 0.34, 0.21), fog * 0.43);

                // One flashlight, aimed straight ahead. Mouse movement never
                // steers either the viewpoint or the light.
                let cone_width = 0.045 + (uv.y - LEVEL_ZERO_HORIZON) * 0.48;
                let cone_edge = 1.0 - soft_edge(
                    cone_width * 0.68,
                    cone_width * 1.10,
                    abs(screen_x),
                );
                let beam = cone_edge * select(0.0, 1.0, params.flags.z != 0u);
                color += vec3<f32>(0.31, 0.27, 0.17) * beam;
                if beam > 0.54 {
                    glyph = select(12u, 13u, beam > 0.83);
                }
            } else {
                // Suspended ceiling tiles, with rectangular fluorescent tubes
                // set into the grid. Their flicker is subtle and independent.
                let seam = max(
                    1.0 - soft_edge(0.012, 0.052, min(tile.x, 1.0 - tile.x)),
                    1.0 - soft_edge(0.012, 0.052, min(tile.y, 1.0 - tile.y)),
                );
                let fixture = (1.0 - soft_edge(0.16, 0.22, abs(tile.x - 0.5)))
                    * (1.0 - soft_edge(0.27, 0.34, abs(tile.y - 0.5)));
                let tile_id = hash2(
                    u32(abs(floor(world.x))),
                    u32(abs(floor(world.y))),
                );
                let flicker = 0.94
                    + 0.035 * sin(time * 12.0 + f32(tile_id & 1023u) * 0.071);
                let lamp = fixture * clamp(flicker, 0.82, 1.0);
                color = vec3<f32>(0.37, 0.345, 0.255)
                    + vec3<f32>(0.085, 0.075, 0.052) * seam;
                glyph = select(1u, 10u, seam > 0.27);
                if lamp > 0.10 {
                    color += vec3<f32>(0.40, 0.38, 0.29) * lamp;
                    glyph = select(12u, 13u, lamp > 0.70);
                }
                color = mix(color, vec3<f32>(0.39, 0.34, 0.21), fog * 0.40);
            }
        }

        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, screen_y), vec2<f32>(screen_x, screen_y)) * 0.085,
            0.75,
            1.0,
        );
        color *= vignette;
        if grain > 0.996 && glyph == 0u {
            color += vec3<f32>(0.11, 0.095, 0.06);
            glyph = 1u;
        }
    } else {
        // THE MILKY WAY: a broad, four-armed inclined spiral with a dense
        // star field, warm central bar, dusty lanes and blue-violet gas.
        // This is a fixed projection; the disk rotates slowly around its own
        // normal and does not react to mouse coordinates.
        let plane_x = screen_x;
        let plane_y = screen_y * 2.72;
        let rotation = time * 0.018;
        let cs = cos(rotation);
        let sn = sin(rotation);
        let px = plane_x * cs - plane_y * sn;
        let py = plane_x * sn + plane_y * cs;
        let radius = length(vec2<f32>(px, py));
        let angle = atan2(py, px);
        let safe_radius = max(radius, 0.018);

        let spiral_phase = angle * 4.0 - log(safe_radius) * 3.35;
        let arm_broad = pow(max(0.5 + 0.5 * cos(spiral_phase), 0.0), 2.5);
        let arm_fine = pow(
            max(0.5 + 0.5 * cos(spiral_phase * 1.75 + 0.85), 0.0),
            8.0,
        );
        let disk_edge = 1.0 - soft_edge(0.76, 1.02, radius);
        let disk = exp(-pow(radius / 0.66, 2.0)) * disk_edge;
        let inner = soft_edge(0.035, 0.16, radius);
        let arm = arm_broad * disk * inner;
        let filaments = arm_fine * disk * inner;
        let dust_lane = pow(
            max(0.5 + 0.5 * cos(spiral_phase + 1.08), 0.0),
            10.0,
        ) * disk;

        let gas_noise = sin(px * 19.0 + sin(py * 15.0) * 1.9)
            * cos(py * 23.0 - px * 4.5);
        let gas_clouds = (0.5 + 0.5 * gas_noise) * arm_broad * disk;
        let halo = exp(-radius * 2.35) * (1.0 - soft_edge(0.86, 1.35, radius));
        let bulge = exp(-pow(radius / 0.19, 2.0));
        let bar = exp(-pow(abs(py) * 18.0, 2.0))
            * exp(-pow(px / 0.37, 6.0));
        let core = exp(-radius * 25.0);

        color = vec3<f32>(0.002, 0.003, 0.012);
        color += vec3<f32>(0.025, 0.035, 0.14) * halo;
        color += vec3<f32>(0.15, 0.075, 0.36) * arm * 1.45;
        color += vec3<f32>(0.13, 0.055, 0.40) * filaments * 1.55;
        color += vec3<f32>(0.035, 0.12, 0.34) * gas_clouds * 0.95;
        color += vec3<f32>(0.48, 0.19, 0.07) * bulge;
        color += vec3<f32>(0.40, 0.17, 0.08) * bar;
        color += vec3<f32>(1.0, 0.82, 0.62) * core * 0.94;
        color -= vec3<f32>(0.11, 0.075, 0.045) * dust_lane;
        color = max(color, vec3<f32>(0.0));

        // Deterministic stars: sparse in the halo and substantially denser
        // in the spiral arms. Their colours vary gently with temperature.
        let star_hash = hash2(x, y);
        let star_roll = star_hash % 1000u;
        let star_chance = 7u + u32(clamp(arm * 76.0 + halo * 5.0, 0.0, 190.0));
        let phase = f32((star_hash >> 9u) & 1023u) / 1023.0;
        let twinkle = 0.94 + 0.06 * sin(time * (1.0 + phase * 1.8) + phase * 27.0);
        if star_roll < star_chance {
            let temperature = f32((star_hash >> 21u) & 255u) / 255.0;
            let brightness = (0.25 + phase * 0.75) * twinkle;
            color += mix(
                vec3<f32>(0.58, 0.69, 0.92),
                vec3<f32>(1.0, 0.90, 0.76),
                temperature,
            ) * brightness;
            glyph = select(1u, select(13u, 18u, brightness > 0.83), brightness > 0.56);
        }

        let brightness = max(max(color.r, color.g), color.b);
        if glyph == 0u && brightness > 0.63 {
            glyph = 19u;
        } else if glyph == 0u && brightness > 0.38 {
            glyph = 18u;
        } else if glyph == 0u && brightness > 0.18 {
            glyph = 13u;
        } else if glyph == 0u && brightness > 0.065 {
            glyph = 3u;
        } else if glyph == 0u && arm > 0.09 {
            glyph = 9u;
        } else if glyph == 0u && halo > 0.11 && star_hash % 11u == 0u {
            glyph = 1u;
        }

        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, screen_y), vec2<f32>(screen_x, screen_y)) * 0.07,
            0.78,
            1.0,
        );
        color *= vignette;
    }

    output_buffer.cells[y * width + x] = pack_cell(glyph, color);
}
