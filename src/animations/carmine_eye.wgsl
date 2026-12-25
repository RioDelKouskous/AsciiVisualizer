struct Params {
    size: vec4<u32>,
    motion: vec4<f32>,
    shape: vec4<f32>,
    view: vec4<f32>,
    extra: vec4<f32>,
};

struct GeometryBuffer {
    cells: array<vec4<f32>>,
};
struct IrisBuffer {
    texels: array<vec4<f32>>,
};
struct OutputBuffer {
    cells: array<u32>,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> geometry_buffer: GeometryBuffer;
@group(0) @binding(2) var<storage, read> iris_buffer: IrisBuffer;
@group(0) @binding(3) var<storage, read_write> output_buffer: OutputBuffer;

fn smoothstep_custom(edge_a: f32, edge_b: f32, value: f32) -> f32 {
    let span = edge_b - edge_a;
    if abs(span) < 0.00001 {
        return select(0.0, 1.0, value >= edge_b);
    }
    let t = clamp((value - edge_a) / span, 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn hash_noise(x: f32, y: f32, seed: f32) -> f32 {
    let n = sin(x * 2.3 + y * 3.1 + seed) * 0.45
        + cos(x * 5.7 - y * 4.9 + seed * 1.6) * 0.30
        + sin(x * 13.1 + y * 11.7 - seed * 2.1) * 0.15
        + cos(x * 27.3 - y * 23.9 + seed * 0.7) * 0.10;
    return 0.5 + 0.5 * n;
}

fn mix_color(a: vec3<f32>, b: vec3<f32>, amount: f32) -> vec3<f32> {
    return mix(a, b, clamp(amount, 0.0, 1.0));
}

fn shade_cell(index: u32, x: u32, y: u32) -> u32 {
    let g0 = geometry_buffer.cells[index * 5u];
    let g1 = geometry_buffer.cells[index * 5u + 1u];
    let g2 = geometry_buffer.cells[index * 5u + 2u];
    let g3 = geometry_buffer.cells[index * 5u + 3u];
    let g4 = geometry_buffer.cells[index * 5u + 4u];

    let ax = g0.x;
    let ay = g0.y;
    let tx = g0.z;
    let ty = g0.w;
    let abs_x = g1.x;
    let aperture_arch = g1.y;
    let outer_arch = g1.z;
    let organic_edge = g1.w;
    let screen_radius = g2.x;
    let screen_angle = g2.y;
    let noise = g2.z;
    let nx = g2.w;
    let ny = g3.x;
    let nz = g3.y;
    let skin_noise0 = g3.z;
    let skin_noise1 = g3.w;
    let skin_noise2 = g4.x;
    let fine_fibres = g4.y;
    let capillaries = g4.z;
    let speed_glyph = u32(g4.w);

    let time = params.motion.x;
    let gaze_x = params.motion.y;
    let gaze_y = params.motion.z;
    let slit = params.motion.w;
    let dilation = params.shape.x;
    let rush_strength = params.shape.y;
    let lid_open = params.shape.z;
    let aspect = params.view.x;
    let eye_scale = params.view.y;
    let cy = params.view.z;
    let sy = params.view.w;
    let cp = params.extra.x;
    let sp = params.extra.y;
    let pupil_radius = params.extra.z;

    let lid_shift = gaze_y * 0.32;
    let upper_lid = -lid_open * 0.92 * aperture_arch + lid_shift * 0.62;
    let lower_lid = lid_open * 0.80 * aperture_arch + lid_shift * 0.34;
    let inside_eye = ty > upper_lid && ty < lower_lid && abs_x < 1.46;
    var speed_line = 0.0;
    var color = vec3<f32>(0.0, 0.0, 0.0);

    if inside_eye {
        let x1 = nx * cy + nz * sy;
        let z1 = -nx * sy + nz * cy;
        let y2 = ny * cp - z1 * sp;
        let z2 = ny * sp + z1 * cp;

        let projection = 0.54 / max(z2 + 0.50, 0.35);
        let u = 0.50 + x1 * projection;
        let v = 0.50 + y2 * projection;
        let du = u - 0.50;
        let dv = v - 0.50;
        let radius = sqrt(du * du + dv * dv);
        let angle = atan2(dv, du);

        let iris_outer = 0.18;
        let round_pupil = 1.0 - smoothstep_custom(pupil_radius - 0.012, pupil_radius + 0.012, radius);
        let slit_distance = sqrt(pow(du / 0.043, 2.0) + pow(dv / 0.235, 2.0));
        let slit_pupil = 1.0 - smoothstep_custom(0.82, 1.04, slit_distance);
        let pupil = clamp(round_pupil * (1.0 - slit) + slit_pupil * slit, 0.0, 1.0);

        var tex_radius = radius;
        if radius < iris_outer {
            let warp = smoothstep_custom(iris_outer, 0.06, radius);
            tex_radius = radius * (1.0 + warp * ((1.0 / (1.0 + dilation * 0.78)) - 1.0) * 0.52);
        }
        let tex_x = u32(clamp(0.50 + cos(angle) * tex_radius, 0.0, 1.0) * 255.0);
        let tex_y = u32(clamp(0.50 + sin(angle) * tex_radius, 0.0, 1.0) * 255.0);
        let tex = iris_buffer.texels[tex_y * 256u + tex_x].rgb;
        let tex_luma = 0.30 * tex.r + 0.59 * tex.g + 0.11 * tex.b;

        let in_pupil = pupil > 0.50;
        let in_sclera = radius >= iris_outer;
        let veins = pow(abs(sin(angle * 14.0 + sin(radius * 22.0) * 2.2)), 9.0)
            * smoothstep_custom(iris_outer, iris_outer + 0.20, radius);
        let speckle = hash_noise(u * 22.0, v * 22.0, 3.1);
        let scratch = abs(sin(v * 95.0 + cos(u * 12.0))) > 0.96 && speckle > 0.62;
        let surface_shade = clamp(0.97 - (radius - iris_outer) * 1.15 - 0.18 * (1.0 - nz), 0.22, 1.0);

        var eye_color = vec3<f32>(0.0, 0.0, 0.0);
        if in_sclera {
            let vein_strength = clamp(veins * 0.92, 0.0, 1.0);
            let mottling = clamp(0.62 * speckle + 0.38 * tex_luma, 0.0, 1.0);
            let sclera_light = (0.86 + mottling * 0.14) * surface_shade;
            let base = vec3<f32>(
                sclera_light * 0.98,
                sclera_light * (0.20 + mottling * 0.13),
                sclera_light * (0.075 + mottling * 0.07)
            );
            let vein_color = vec3<f32>(0.24, 0.008, 0.025);
            var sclera = mix_color(base, vein_color, vein_strength * 0.76);
            let left_sheen = exp(-((pow(du + 0.235, 2.0) / 0.008) + (dv * dv) / 0.030));
            let upper_sheen = exp(-((pow(du + 0.055, 2.0) / 0.010) + (pow(dv - 0.235, 2.0) / 0.006)));
            sclera = mix_color(
                sclera,
                vec3<f32>(1.0, 0.56, 0.27),
                clamp(left_sheen * 0.74 + upper_sheen * 0.35, 0.0, 0.88)
            );
            // Subtle warm mottling instead of nearly black marks that look
            // like holes in the surface of the eyeball.
            if speckle > 0.87 || scratch {
                sclera = mix_color(sclera, vec3<f32>(0.36, 0.035, 0.048), 0.10);
            }
            eye_color = sclera;
        } else if in_pupil {
            eye_color = vec3<f32>(0.006, 0.001, 0.004);
        } else {
            let rotated_angle = angle + 0.08;
            let radial = radius;
            let fibre_noise = hash_noise(u * 9.0, v * 9.0, 5.3);
            let rays = pow(abs(sin(rotated_angle * 61.0 + sin(rotated_angle * 7.0) * 2.1 + radial * 19.0)), 10.0);
            let hairline = pow(abs(sin(rotated_angle * 113.0 + radial * 58.0 + sin(rotated_angle * 13.0))), 18.0);
            let fine_threads = pow(abs(sin(rotated_angle * 87.0 + radial * 33.0 + sin(rotated_angle * 11.0) * 1.7)), 16.0);
            let branching_fibres = pow(abs(sin(rotated_angle * 43.0 + radial * 77.0 + sin(rotated_angle * 9.0) * 0.9)), 9.0);
            let rings = pow(abs(sin(radial * 102.0 + sin(rotated_angle * 8.0) * 2.0 + time * 0.08)), 5.0);
            let radial_fibres = 0.32 + 0.68 * abs(sin(rotated_angle * 29.0 + radial * 17.0));
            let inner_heat = 1.0 - smoothstep_custom(0.055, 0.31, radius);
            let iris_edge = smoothstep_custom(iris_outer, iris_outer - 0.035, radius);
            let texture_value = (0.12 + rays * 0.54 + hairline * 0.25 + fine_threads * 0.30
                + branching_fibres * 0.16 + rings * 0.13)
                * radial_fibres * (0.68 + fibre_noise * 0.48);
            let iris_value = clamp(texture_value + inner_heat * 0.18, 0.0, 1.0) * iris_edge;
            let iris_red = clamp(0.22 + iris_value * 0.76 + inner_heat * 0.08, 0.0, 1.0);
            let iris_green = clamp(0.006 + iris_value * 0.16 + rings * 0.025, 0.0, 0.22);
            let iris_blue = clamp(0.010 + iris_value * 0.075, 0.0, 0.10);
            let limbal = smoothstep_custom(iris_outer - 0.045, iris_outer, radius);
            let amber_band = smoothstep_custom(0.180, 0.145, radius)
                * (1.0 - smoothstep_custom(0.110, 0.077, radius));
            let collarette_ring = exp(-pow(radial - 0.108, 2.0) / 0.000050);
            let outer_glint_ring = exp(-pow(radial - 0.169, 2.0) / 0.000018);
            let crypt_band = exp(-pow(radial - 0.137, 2.0) / 0.00030)
                * pow(abs(sin(rotated_angle * 17.0 + sin(rotated_angle * 5.0) * 0.8)), 18.0);
            let warm_iris = mix_color(
                vec3<f32>(iris_red, iris_green, iris_blue),
                vec3<f32>(1.0, 0.30, 0.025),
                amber_band * 0.82
            );
            let collarette = mix_color(
                warm_iris,
                vec3<f32>(1.0, 0.24, 0.035),
                clamp(collarette_ring * 0.30, 0.0, 0.34)
            );
            let ring_lit = mix_color(
                collarette,
                vec3<f32>(1.0, 0.43, 0.12),
                clamp(outer_glint_ring * 0.34, 0.0, 0.38)
            );
            let crypts = mix_color(
                ring_lit,
                vec3<f32>(0.065, 0.001, 0.006),
                clamp(crypt_band * 0.55, 0.0, 0.58)
            );
            eye_color = mix_color(
                crypts,
                vec3<f32>(0.105, 0.002, 0.009),
                limbal * 0.88
            );
        }

        let h1 = (pow(ax + 0.18 - gaze_x * 0.45, 2.0) + pow(ay + 0.16 - gaze_y * 0.45, 2.0)) / 0.0055;
        let h2 = (pow(ax - 0.24 - gaze_x * 0.35, 2.0) + pow(ay - 0.12 - gaze_y * 0.35, 2.0)) / 0.0025;
        let glint = clamp(exp(-h1) + 0.85 * exp(-h2), 0.0, 1.0);
        eye_color = mix_color(eye_color, vec3<f32>(1.0, 0.77, 0.49), glint * 0.94);

        let lid_shadow = smoothstep_custom(0.0, 0.14, ty - upper_lid)
            * smoothstep_custom(0.0, 0.06, lower_lid - ty);
        eye_color.r *= 0.40 + 0.60 * lid_shadow;
        eye_color.g *= 0.24 + 0.76 * lid_shadow;
        eye_color.b *= 0.24 + 0.76 * lid_shadow;

        let upper_rim = abs(ty - upper_lid);
        let lower_rim = abs(ty - lower_lid);
        if upper_rim < 0.027 {
            eye_color = mix_color(eye_color, vec3<f32>(0.035, 0.001, 0.006), 0.94);
        } else if lower_rim < 0.020 {
            eye_color = mix_color(eye_color, vec3<f32>(0.23, 0.008, 0.018), 0.72);
        }
        color = eye_color;
    } else {
        let socket_top = -0.10 - 0.97 * outer_arch + organic_edge;
        let socket_bottom = 0.055 + 0.82 * outer_arch + organic_edge * 0.7;
        let inside_socket = abs_x < 1.75 && ty > socket_top && ty < socket_bottom;

        if !inside_socket {
            let angular_wave = abs(sin(screen_angle * 29.0
                + sin(screen_radius * 8.0 - time * 14.0) * 0.46
                + sin(screen_angle * 7.0 + time * 2.8) * 0.12));
            let ray_core = 1.0 - smoothstep_custom(0.018, 0.092, angular_wave);
            let radial_fade = smoothstep_custom(0.22, 0.48, screen_radius)
                * (1.0 - smoothstep_custom(0.98, 1.32, screen_radius));
            let broken_streak = 0.48 + 0.52 * (sin(screen_radius * 17.0 - time * 17.0 + screen_angle * 3.0) * 0.5 + 0.5);
            speed_line = clamp(ray_core * radial_fade * broken_streak * rush_strength, 0.0, 1.0);

            if speed_line > 0.075 {
                let line_light = smoothstep_custom(0.075, 0.80, speed_line);
                color = mix_color(
                    vec3<f32>(0.045, 0.001, 0.008),
                    vec3<f32>(1.0, 0.035, 0.13),
                    line_light
                );
                if noise > 0.82 && speed_line > 0.35 {
                    color = mix_color(color, vec3<f32>(1.0, 0.48, 0.58), (noise - 0.82) * 0.72);
                }
            } else if abs_x < 1.9 && abs(ty) < 1.25 && noise > 0.996 {
                color = vec3<f32>(0.38, 0.009, 0.016);
            } else {
                return 0u;
            }
        } else {
            let cloud = clamp(0.48 * skin_noise0 + 0.34 * skin_noise1 + 0.18 * skin_noise2, 0.0, 1.0);
            let brow_ridge = exp(-pow(ty - (upper_lid - 0.20), 2.0) / 0.055)
                * smoothstep_custom(1.65, 0.42, abs_x);
            let lower_ridge = exp(-pow(ty - (lower_lid + 0.17), 2.0) / 0.070)
                * smoothstep_custom(1.65, 0.50, abs_x);
            let left_hotspot = exp(-(pow(tx + 0.78, 2.0) / 0.15 + pow(ty + 0.07, 2.0) / 0.11));
            let right_hotspot = exp(-(pow(tx - 0.94, 2.0) / 0.09 + pow(ty - 0.08, 2.0) / 0.13));
            let fold = exp(-pow(ty - (upper_lid - 0.075), 2.0) / 0.0035)
                * smoothstep_custom(1.58, 0.40, abs_x);
            let lower_fold = exp(-pow(ty - (lower_lid + 0.052), 2.0) / 0.0048)
                * smoothstep_custom(1.58, 0.45, abs_x);

            let tissue_light = clamp(
                0.19 + cloud * 0.46 + brow_ridge * 0.20 + lower_ridge * 0.12
                    + left_hotspot * 0.43 + right_hotspot * 0.19 + fine_fibres * 0.12,
                0.0, 1.0
            );
            let dark_base = vec3<f32>(0.17, 0.003, 0.012);
            let warm_base = vec3<f32>(
                0.36 + tissue_light * 0.64,
                0.004 + tissue_light * 0.17,
                0.008 + tissue_light * 0.075
            );
            color = mix_color(dark_base, warm_base, 0.24 + cloud * 0.76);
            color = mix_color(color, vec3<f32>(1.0, 0.34, 0.10), clamp(left_hotspot * 0.72, 0.0, 0.82));
            color = mix_color(color, vec3<f32>(0.23, 0.003, 0.012), clamp(fold * 0.76, 0.0, 0.82));
            color = mix_color(color, vec3<f32>(0.11, 0.001, 0.008), clamp(lower_fold * 0.52, 0.0, 0.66));
            color = mix_color(color, vec3<f32>(0.10, 0.001, 0.008), clamp(capillaries * 0.48, 0.0, 0.70));

            let edge_distance = min(ty - socket_top, socket_bottom - ty);
            let edge_fade = smoothstep_custom(0.0, 0.13, edge_distance);
            color.r *= 0.30 + 0.70 * edge_fade;
            color.g *= 0.24 + 0.76 * edge_fade;
            color.b *= 0.24 + 0.76 * edge_fade;

            let lash_wave = abs(sin(tx * 91.0 + sin(tx * 18.0) * 2.2));
            let lash_zone = ty < upper_lid - 0.015 && ty > upper_lid - 0.16 && abs_x < 1.43;
            if lash_zone && lash_wave > 0.70 && noise > 0.30 {
                color = mix_color(color, vec3<f32>(0.055, 0.001, 0.006), 0.92);
            }
        }
    }

    if !inside_eye && abs_x < 1.60 {
        let upper_crease = abs(ty - upper_lid + 0.115);
        let lower_crease = abs(ty - lower_lid - 0.085);
        if upper_crease < 0.018 {
            color = mix_color(color, vec3<f32>(0.10, 0.001, 0.006), 0.65);
        } else if lower_crease < 0.016 {
            color = mix_color(color, vec3<f32>(0.45, 0.012, 0.018), 0.45);
        }
    }

    let scanline = select(1.0, 0.96, (y % 2u) == 0u);
    let grain = 0.96 + noise * 0.08;
    color = vec3<f32>(
        clamp(pow(color.r, 0.84) * scanline * grain, 0.0, 1.0),
        clamp(pow(color.g, 0.92) * scanline * grain, 0.0, 1.0),
        clamp(pow(color.b, 0.92) * scanline * grain, 0.0, 1.0)
    );

    let red_weighted_luma = clamp(0.70 * color.r + 0.22 * color.g + 0.08 * color.b, 0.0, 1.0);
    if red_weighted_luma < 0.040 {
        return 0u;
    }

    var glyph_index = u32(clamp(round(red_weighted_luma * 19.0), 0.0, 19.0));
    if speed_line > 0.34 {
        switch speed_glyph {
            case 45u: { glyph_index = 10u; }
            case 124u: { glyph_index = 6u; }
            case 92u: { glyph_index = 8u; }
            case 47u: { glyph_index = 7u; }
            default: {}
        }
    }
    if glyph_index == 0u {
        return 0u;
    }

    let red = u32(round(color.r * 255.0));
    let green = u32(round(color.g * 255.0));
    let blue = u32(round(color.b * 255.0));
    // Five glyph bits plus three 8-bit colour channels fit in one u32.
    // The packed output uses one quarter of the previous storage bandwidth.
    return glyph_index | (red << 5u) | (green << 13u) | (blue << 21u);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    if global_id.x >= params.size.x || global_id.y >= params.size.y {
        return;
    }
    let index = global_id.y * params.size.x + global_id.x;
    output_buffer.cells[index] = shade_cell(index, global_id.x, global_id.y);
}
