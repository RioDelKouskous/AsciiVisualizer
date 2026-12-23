struct Params {
    size: vec4<u32>,
    motion: vec4<f32>,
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
    let uv = (vec2<f32>(f32(x) + 0.5, f32(y) + 0.5)
        / vec2<f32>(f32(width), f32(height)));
    let p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    var glyph = 0u;
    var color = vec3<f32>(0.0);

    if params.size.z == 0u {
        // LEVEL 0 — an original liminal office corridor, built from perspective planes.
        let camera_x = sin(time * 0.19) * 0.012 + sin(time * 0.071) * 0.008;
        let camera_y = cos(time * 0.13) * 0.008;
        let horizon = 0.455 + camera_y;
        let px = p.x + camera_x;
        let hash = hash2(x, y);
        let dust = f32(hash & 255u) / 255.0;

        if uv.y > horizon {
            let depth = max((uv.y - horizon) / (1.0 - horizon), 0.018);
            let projected_x = px / depth;
            let grid_x = abs(fract(projected_x * 2.05) - 0.5);
            let grid_z = abs(fract((1.0 / depth) * 0.075 + time * 0.018) - 0.5);
            let cross = 1.0 - soft_edge(0.0, 0.028, min(grid_x, grid_z));
            let carpet_wave = sin(projected_x * 10.0 + time * 0.11) * 0.5 + 0.5;
            let base = mix(vec3<f32>(0.12, 0.105, 0.062), vec3<f32>(0.22, 0.18, 0.105), depth * 0.72);
            color = base + vec3<f32>(0.045, 0.035, 0.018) * carpet_wave;
            color *= 0.55 + depth * 0.45;
            if cross > 0.16 {
                color += vec3<f32>(0.28, 0.22, 0.12) * cross * (0.28 + depth * 0.38);
                glyph = select(10u, 11u, grid_z < grid_x);
            } else if dust > 0.993 {
                color += vec3<f32>(0.12, 0.095, 0.05);
                glyph = 1u;
            }
        } else if uv.y < horizon - 0.045 {
            // Suspended ceiling tiles, with buzzing fluorescent panels.
            let ceiling_depth = max((horizon - uv.y) / horizon, 0.025);
            let projected_x = px / ceiling_depth;
            let tile_x = abs(fract(projected_x * 1.75) - 0.5);
            let tile_y = abs(fract((1.0 / ceiling_depth) * 0.058) - 0.5);
            let seam = 1.0 - soft_edge(0.0, 0.024, min(tile_x, tile_y));
            let panel = sin(projected_x * 3.2 + time * 0.02) * 0.5 + 0.5;
            let flicker = 0.92 + 0.08 * sin(time * 17.0 + floor(projected_x * 0.8));
            color = vec3<f32>(0.16, 0.145, 0.095) + vec3<f32>(0.055, 0.05, 0.032) * panel;
            color *= 0.72 + ceiling_depth * 0.28;
            if seam > 0.18 {
                color += vec3<f32>(0.08, 0.07, 0.043) * seam;
                glyph = 10u;
            }
            let light_lane = abs(fract(projected_x * 0.62 + 0.5) - 0.5);
            if light_lane < 0.115 && ceiling_depth < 0.44 {
                let glow = (1.0 - light_lane / 0.115) * flicker;
                color += vec3<f32>(0.78, 0.73, 0.50) * glow * 0.48;
                glyph = select(3u, 12u, glow > 0.48);
            }
        } else {
            // The wallpapered far wall and its repeating, subtly warped doorways.
            let wall_x = abs(fract(px * 7.0 + sin(uv.y * 12.0) * 0.018) - 0.5);
            let wallpaper = sin(px * 72.0) * sin(uv.y * 88.0);
            color = vec3<f32>(0.19, 0.17, 0.115) + vec3<f32>(0.025, 0.022, 0.013) * wallpaper;
            if wall_x < 0.012 {
                color += vec3<f32>(0.12, 0.10, 0.058);
                glyph = 10u;
            }
            let door_cell = abs(fract(px * 3.2 + 0.5) - 0.5);
            let door = door_cell < 0.115 && uv.y > 0.30 && uv.y < 0.455;
            if door {
                let frame_edge = door_cell > 0.097 || uv.y < 0.315 || uv.y > 0.442;
                color = select(vec3<f32>(0.085, 0.073, 0.045), vec3<f32>(0.36, 0.29, 0.16), frame_edge);
                glyph = select(0u, 10u, frame_edge);
                if door_cell < 0.018 {
                    color += vec3<f32>(0.17, 0.14, 0.075);
                    glyph = 1u;
                }
            }
        }

        // A vignette and dirty film grain keep the space uncanny, not flat.
        let vignette = clamp(1.0 - dot(p / vec2<f32>(aspect * 0.8, 0.78), p / vec2<f32>(aspect * 0.8, 0.78)) * 0.24, 0.42, 1.0);
        color *= vignette;
        if dust > 0.997 && glyph == 0u {
            color += vec3<f32>(0.035, 0.028, 0.016);
            glyph = 1u;
        }
    } else {
        // MILKY WAY — a tilted, rotating spiral disk with a volumetric core.
        let rotation = time * 0.045;
        let cs = cos(rotation);
        let sn = sin(rotation);
        let rx = p.x * cs - p.y * sn;
        let ry0 = p.x * sn + p.y * cs;
        let ry = ry0 * 1.78 + rx * 0.25;
        let r = length(vec2<f32>(rx, ry));
        let angle = atan2(ry, rx);
        let safe_r = max(r, 0.025);
        let spiral = cos(angle * 4.0 - log(safe_r) * 4.7 + time * 0.035);
        let arm = pow(max(spiral * 0.5 + 0.5, 0.0), 5.0);
        let disk = exp(-pow((r - 0.43) / 0.32, 2.0));
        let thin_disk = exp(-abs(ry) * 13.0) * (1.0 - soft_edge(0.08, 0.96, r));
        let core = exp(-r * 10.5);
        let bulge = exp(-pow(r / 0.17, 2.0));
        let dust_lane = pow(max(cos(angle * 4.0 - log(safe_r) * 4.7 + 1.1), 0.0), 10.0)
            * disk * thin_disk;

        let nebula_cloud = sin(rx * 17.0 + sin(ry * 15.0 + time * 0.08) * 2.0)
            * cos(ry * 23.0 - rx * 5.0 - time * 0.05);
        let gas = (0.5 + 0.5 * nebula_cloud) * disk * thin_disk;
        color = vec3<f32>(0.003, 0.005, 0.018);
        color += vec3<f32>(0.035, 0.045, 0.16) * gas;
        color += vec3<f32>(0.12, 0.055, 0.25) * disk * arm * 0.95;
        color += vec3<f32>(0.025, 0.42, 0.57) * disk * arm * (1.0 - soft_edge(0.5, 0.95, r)) * 0.36;
        color += vec3<f32>(0.90, 0.36, 0.12) * bulge * 0.74;
        color += vec3<f32>(1.0, 0.83, 0.52) * core * 0.78;
        color -= vec3<f32>(0.09, 0.075, 0.045) * dust_lane;
        color = max(color, vec3<f32>(0.0));

        // Hundreds of deterministic pinprick stars; brighter clusters sit along the arms.
        let star_hash = hash2(x, y);
        let star_roll = star_hash % 1200u;
        let star_phase = f32((star_hash >> 8u) & 1023u) / 1023.0;
        let twinkle = 0.68 + 0.32 * sin(time * (1.0 + star_phase * 2.0) + star_phase * 31.0);
        let star_chance = 10u + u32(clamp(arm * disk * 120.0, 0.0, 180.0));
        if star_roll < star_chance {
            let brightness = (0.24 + star_phase * 0.76) * twinkle;
            color += vec3<f32>(0.55, 0.70, 1.0) * brightness;
            glyph = select(1u, select(13u, 18u, brightness > 0.86), brightness > 0.62);
        }

        let brightness = max(max(color.r, color.g), color.b);
        if glyph == 0u && brightness > 0.055 {
            glyph = select(3u, select(12u, 17u, brightness > 0.42), brightness > 0.18);
        }
        if glyph == 0u && disk * arm > 0.10 {
            glyph = select(2u, 9u, arm > 0.62);
        }
        color *= 0.94 + 0.06 * sin(time * 0.24 + r * 9.0);
    }

    output_buffer.cells[y * width + x] = pack_cell(glyph, color);
}
