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
    let aspect = max(params.motion.y, 0.35);
    let uv = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5)
        / vec2<f32>(f32(width), f32(height));
    let p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    let screen_x = (uv.x - 0.5) * 2.0;
    let screen_y = (uv.y - 0.5) * 2.0;
    let hash = hash2(x, y);
    let grain = f32(hash & 65535u) / 65535.0;
    var glyph = 0u;
    var color = vec3<f32>(0.0);

    if params.size.z == 0u {
        // LIMINAL ARCHIVE — a bright, perspective-correct corridor with
        // repeating doors, stained carpet, ceiling tiles and fluorescent panels.
        let pointer_x = select(0.0, params.pointer.x, params.flags.x != 0u);
        let pointer_y = select(0.0, params.pointer.y, params.flags.x != 0u);
        let camera_x = -pointer_x * 0.035 + sin(time * 0.19) * 0.009
            + sin(time * 0.071) * 0.005;
        let camera_y = pointer_y * 0.016 + cos(time * 0.13) * 0.003;
        let horizon = 0.455 + camera_y;
        let wall_depth = select(
            (horizon - uv.y) / max(horizon, 0.02),
            (uv.y - horizon) / max(1.0 - horizon, 0.02),
            uv.y > horizon,
        );
        let corridor_half = 0.105 + wall_depth * 0.66;
        let shifted_x = screen_x + camera_x;
        let inside_corridor = abs(shifted_x) < corridor_half;

        if inside_corridor && uv.y > horizon {
            // Carpet floor: the grid converges at the far end, with visible
            // fibres and warm bounce light toward the foreground.
            let depth = max((uv.y - horizon) / max(1.0 - horizon, 0.02), 0.025);
            let projected_x = (shifted_x / max(corridor_half, 0.08)) / (depth + 0.12);
            let projected_z = 1.0 / (depth + 0.09);
            let gx = abs(fract(projected_x * 0.48) - 0.5);
            let gz = abs(fract(projected_z * 0.12 + time * 0.006) - 0.5);
            let grid_x = 1.0 - soft_edge(0.008, 0.045, gx);
            let grid_z = 1.0 - soft_edge(0.008, 0.040, gz);
            let grid = max(grid_x, grid_z);
            let fibres = sin(projected_x * 8.0 + time * 0.10) * 0.5 + 0.5;
            let mottling = (grain - 0.5) * 0.045;
            color = vec3<f32>(0.25, 0.176, 0.086)
                + vec3<f32>(0.075, 0.052, 0.024) * fibres
                + vec3<f32>(mottling, mottling * 0.72, mottling * 0.35);
            color *= 0.86 + depth * 0.22;
            color += vec3<f32>(0.20, 0.145, 0.072) * grid * (0.34 + depth * 0.36);
            glyph = select(1u, 3u, grain > 0.67);
            if grid > 0.28 {
                glyph = select(10u, 11u, grid_z > grid_x);
            }
        } else if inside_corridor && uv.y < horizon {
            // Ceiling tiles and broad fluorescent light strips. Individual
            // fixtures flicker independently instead of dimming the entire scene.
            let depth = max((horizon - uv.y) / max(horizon, 0.02), 0.025);
            let projected_x = (shifted_x / max(corridor_half, 0.08)) / (depth + 0.12);
            let projected_z = 1.0 / (depth + 0.08);
            let tx = abs(fract(projected_x * 0.34) - 0.5);
            let tz = abs(fract(projected_z * 0.095) - 0.5);
            let seam = max(
                1.0 - soft_edge(0.012, 0.052, tx),
                1.0 - soft_edge(0.012, 0.048, tz),
            );
            let tile_shade = 0.5 + 0.5 * sin(projected_x * 2.4 + projected_z * 0.7);
            color = vec3<f32>(0.34, 0.305, 0.205)
                + vec3<f32>(0.075, 0.066, 0.039) * tile_shade;
            color += vec3<f32>(0.10, 0.083, 0.049) * seam;

            let light_lane = abs(fract(projected_x * 0.19 + 0.5) - 0.5);
            let fixture = 1.0 - soft_edge(0.075, 0.15, light_lane);
            let fixture_depth = 1.0 - soft_edge(0.78, 0.98, depth);
            let fixture_id = floor(projected_x * 0.19);
            let flicker = 0.88 + 0.10 * sin(time * 16.0 + fixture_id * 8.1)
                + 0.035 * sin(time * 37.0 + fixture_id * 2.7);
            let lamp = fixture * fixture_depth * clamp(flicker, 0.68, 1.0);
            color += vec3<f32>(0.58, 0.54, 0.37) * lamp * 0.82;
            glyph = select(1u, 10u, seam > 0.27);
            if lamp > 0.12 {
                glyph = select(12u, 13u, lamp > 0.72);
            }
        } else {
            // Side walls are textured mustard wallpaper. Door frames repeat
            // into the distance, with inset panels, handles and wall trim.
            let depth = wall_depth;
            let wall_u = clamp(
                (abs(shifted_x) - corridor_half) / max(1.0 - corridor_half, 0.08),
                0.0,
                1.0,
            );
            let side = select(-1.0, 1.0, shifted_x >= 0.0);
            let door_segment = fract((1.0 - depth) * 4.1 + select(0.0, 0.19, side > 0.0));
            let door_y = clamp((door_segment - 0.16) / 0.72, 0.0, 1.0);
            let door = door_segment > 0.16 && door_segment < 0.88 && wall_u < 0.77;
            let frame_edge = wall_u < 0.075 || wall_u > 0.71
                || door_y < 0.052 || door_y > 0.948;
            let panel_recess = door && !frame_edge;
            let wallpaper = sin(wall_u * 47.0 + depth * 8.0)
                * cos(depth * 52.0 - wall_u * 3.0);
            let vertical_pattern = sin(wall_u * 24.0 + depth * 1.5);
            color = vec3<f32>(0.39, 0.315, 0.18)
                + vec3<f32>(0.034, 0.027, 0.014) * wallpaper
                + vec3<f32>(0.018, 0.014, 0.008) * vertical_pattern;
            glyph = select(1u, 3u, wallpaper > 0.42);

            if wall_u > 0.84 && wall_u < 0.87 {
                color += vec3<f32>(0.14, 0.10, 0.05);
                glyph = 10u;
            }
            if panel_recess {
                color = vec3<f32>(0.29, 0.215, 0.112)
                    + vec3<f32>(0.025, 0.018, 0.009) * wallpaper;
                glyph = select(1u, 6u, grain > 0.52);
            }
            if door && frame_edge {
                color = vec3<f32>(0.66, 0.51, 0.28);
                glyph = select(10u, 18u, wall_u < 0.085 || wall_u > 0.70);
            }
            let door_handle = door && abs(wall_u - 0.57) < 0.025
                && abs(door_y - 0.50) < 0.045;
            if door_handle {
                color = vec3<f32>(0.95, 0.76, 0.42);
                glyph = 12u;
            }
        }

        // A red emergency marker at the far end gives the corridor a clear
        // vanishing point and keeps the central wall from disappearing.
        let exit_sign = abs(shifted_x) < 0.12 && abs(uv.y - horizon) < 0.022;
        if exit_sign {
            color = vec3<f32>(0.72, 0.12, 0.075);
            glyph = 18u;
        }

        // Mouse aim controls the camera. Right-click toggles the flashlight;
        // left-click gives the fluorescent fixtures a brief electrical pulse.
        let aim_delta = vec2<f32>(
            screen_x - params.pointer.x,
            screen_y - params.pointer.y,
        );
        let beam = exp(-dot(aim_delta, aim_delta) * 3.6);
        let flashlight = max(
            select(0.0, 0.86, params.flags.z != 0u),
            params.effects.y * 0.88,
        );
        color += vec3<f32>(0.78, 0.64, 0.39) * beam * flashlight;
        let pulse = params.effects.y * 0.22;
        color += vec3<f32>(0.12, 0.105, 0.072) * pulse;
        if beam * flashlight > 0.28 {
            glyph = select(12u, 13u, beam * flashlight > 0.72);
        }

        let vignette = clamp(
            1.0 - dot(vec2<f32>(screen_x, screen_y), vec2<f32>(screen_x, screen_y)) * 0.13,
            0.70,
            1.0,
        );
        color *= vignette;
        if grain > 0.994 && glyph == 0u {
            color += vec3<f32>(0.12, 0.095, 0.052);
            glyph = 1u;
        }
    } else {
        // THE MILKY WAY — a three-armed tilted spiral with a warm bulge,
        // blue-violet halo, dust lanes, pink gas filaments and star clusters.
        let pointer_x = select(0.0, params.pointer.x, params.flags.x != 0u);
        let pointer_y = select(0.0, params.pointer.y, params.flags.x != 0u);
        let spin_boost = select(0.0, 0.16, params.flags.y != 0u);
        let rotation = time * (0.062 + params.effects.z * 0.24 + spin_boost);
        let cs = cos(rotation);
        let sn = sin(rotation);
        let tilt_x = pointer_x * 0.105;
        let tilt_y = pointer_y * 0.065;
        let centered = p - vec2<f32>(tilt_x * aspect * 0.45, tilt_y * 0.34);
        let rx = centered.x * cs - centered.y * sn;
        let ry0 = centered.x * sn + centered.y * cs;
        let ry = ry0 * 1.58 + rx * 0.24 + pointer_x * 0.012;
        let r = length(vec2<f32>(rx, ry));
        let angle = atan2(ry, rx);
        let safe_r = max(r, 0.018);

        let spiral_phase = angle * 3.0 - log(safe_r) * 3.45 + time * 0.065;
        let arm = pow(max(0.5 + 0.5 * cos(spiral_phase), 0.0), 5.5);
        let arm_fine = pow(max(0.5 + 0.5 * cos(spiral_phase * 2.0 + 1.25), 0.0), 10.0);
        let arm_outer = pow(max(0.5 + 0.5 * cos(spiral_phase - 0.8), 0.0), 3.0);
        let disk = exp(-pow((r - 0.41) / 0.34, 2.0));
        let thin_disk = exp(-abs(ry) * 6.8);
        let halo = exp(-r * 3.15);
        let core = exp(-r * 13.5);
        let bulge = exp(-pow(r / 0.19, 2.0));

        let dust_wave = cos(spiral_phase + 1.25);
        let dust_lane = pow(max(dust_wave, 0.0), 8.0) * disk * thin_disk;
        let gas_noise = sin(rx * 17.0 + sin(ry * 15.0 + time * 0.11) * 2.1)
            * cos(ry * 22.0 - rx * 5.2 - time * 0.075);
        let gas = (0.52 + 0.48 * gas_noise) * disk * thin_disk;
        let bright_filament = max(gas_noise * 0.5 + 0.5, 0.0) * arm_outer * disk * thin_disk;

        color = vec3<f32>(0.004, 0.004, 0.019);
        color += vec3<f32>(0.035, 0.025, 0.14) * halo * 0.78;
        color += vec3<f32>(0.19, 0.055, 0.43) * disk * arm * thin_disk * 1.30;
        color += vec3<f32>(0.39, 0.075, 0.33) * disk * arm_fine * thin_disk * 0.72;
        color += vec3<f32>(0.055, 0.22, 0.54) * gas * 0.70;
        color += vec3<f32>(0.33, 0.14, 0.48) * bright_filament * 0.66;
        color += vec3<f32>(0.95, 0.43, 0.20) * bulge * 0.68;
        color += vec3<f32>(1.0, 0.84, 0.62) * core * 0.82;
        color -= vec3<f32>(0.12, 0.095, 0.075) * dust_lane;
        color = max(color, vec3<f32>(0.0));

        // Deterministic background stars plus denser knots embedded in the arms.
        let star_hash = hash2(x, y);
        let star_roll = star_hash % 1800u;
        let star_phase = f32((star_hash >> 8u) & 1023u) / 1023.0;
        let twinkle = 0.72 + 0.28 * sin(time * (1.1 + star_phase * 2.2) + star_phase * 31.0);
        let star_chance = 13u + u32(clamp(arm * disk * 260.0, 0.0, 330.0));
        if star_roll < star_chance {
            let brightness = (0.28 + star_phase * 0.72) * twinkle;
            let temperature = f32((star_hash >> 21u) & 255u) / 255.0;
            color += mix(
                vec3<f32>(1.0, 0.69, 0.48),
                vec3<f32>(0.56, 0.72, 1.0),
                temperature,
            ) * brightness;
            glyph = select(1u, select(13u, 18u, brightness > 0.86), brightness > 0.60);
        }

        // Pointer movement gently bends the galaxy toward the cursor.
        if params.flags.x != 0u {
            let cursor_delta = p - vec2<f32>(pointer_x * aspect * 0.5, pointer_y * 0.5);
            let lens = exp(-dot(cursor_delta, cursor_delta) * 6.0) * 0.16;
            color += vec3<f32>(0.16, 0.12, 0.34) * lens;
        }

        // Left click detonates a supernova at the selected point: an expanding
        // luminous shock ring, a hot central flash and short radial spokes.
        if params.effects.x > 0.0 {
            let burst_point = vec2<f32>(
                params.pointer.z * aspect * 0.5,
                params.pointer.w * 0.5,
            );
            let burst_delta = p - burst_point;
            let burst_distance = length(burst_delta);
            let progress = clamp(1.0 - params.effects.x / 2.4, 0.0, 1.0);
            let ring_radius = progress * 0.98;
            let ring = exp(-pow((burst_distance - ring_radius) / 0.028, 2.0))
                * (1.0 - progress * 0.48);
            let flash = exp(-burst_distance * 7.0) * (1.0 - progress * 0.74);
            let rays = pow(abs(cos(atan2(burst_delta.y, burst_delta.x) * 13.0)), 18.0)
                * exp(-burst_distance * 1.4) * flash;
            color += vec3<f32>(0.46, 0.29, 0.98) * ring;
            color += vec3<f32>(0.95, 0.76, 1.0) * flash * 0.92;
            color += vec3<f32>(0.70, 0.42, 1.0) * rays * 0.52;
            if ring > 0.36 || flash > 0.48 {
                glyph = 13u;
            }
        }

        // Right click triggers a gravitational lensing ripple through the disc.
        if params.effects.z > 0.0 {
            let ripple = abs(sin(r * 27.0 - time * 7.0))
                * exp(-r * 2.4) * (params.effects.z / 1.4);
            color += vec3<f32>(0.16, 0.09, 0.50) * ripple * 0.62;
            if ripple > 0.78 {
                glyph = 12u;
            }
        }

        let brightness = max(max(color.r, color.g), color.b);
        if glyph == 0u && brightness > 0.72 {
            glyph = 19u;
        } else if glyph == 0u && brightness > 0.48 {
            glyph = 18u;
        } else if glyph == 0u && brightness > 0.27 {
            glyph = 17u;
        } else if glyph == 0u && brightness > 0.12 {
            glyph = 12u;
        } else if glyph == 0u && brightness > 0.055 {
            glyph = 3u;
        } else if glyph == 0u && disk * arm > 0.075 {
            glyph = select(2u, 9u, arm > 0.58);
        }

        color *= 0.95 + 0.05 * sin(time * 0.22 + r * 8.0);
    }

    output_buffer.cells[y * width + x] = pack_cell(glyph, color);
}
