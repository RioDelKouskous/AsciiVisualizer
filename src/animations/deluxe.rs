use crate::engine::{Animation, Cell, Frame, Interaction};

#[cfg(not(target_os = "android"))]
#[path = "deluxe_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::DeluxeGpu;

const LEVEL_ZERO_MAP: [u32; 24] = [
    16_777_215, 8_388_609, 8_388_609, 8_388_609,
    8_388_609, 8_388_609, 9_961_921, 8_782_273,
    8_782_273, 8_445_953, 8_445_953, 8_446_193,
    8_446_193, 8_391_921, 8_391_921, 8_617_985,
    8_618_041, 8_618_041, 8_392_193, 8_392_193,
    8_392_289, 8_388_609, 8_388_609, 16_777_215,
];

const CAMERA_X: f32 = 12.5;
const CAMERA_Y: f32 = 18.5;
const LEVEL_ZERO_HORIZON: f32 = 0.475;
const LEVEL_ZERO_FOV: f32 = 0.76;
const LEVEL_ZERO_YAW: f32 = 0.0;
const ASCII_SURFACE_RAMP: [char; 20] = [
    ' ', '.', ',', ':', ';', '!', '|', '/', '\\', '~',
    '-', '=', '+', '*', 'x', 'o', 'X', '%', '#', '@',
];

pub struct DeluxeScene {
    width: usize,
    height: usize,
    cell_aspect: f32,
    time: f32,
    scene: u32,
    flashlight_on: bool,
    flashlight_aim: [f32; 2],
    galaxy_paused: bool,
    #[cfg(not(target_os = "android"))]
    gpu: Option<DeluxeGpu>,
}

impl DeluxeScene {
    /// Scene 0 is Level 0; scene 1 is the Milky Way; scene 2 is TON 618.
    pub fn new(scene: u32) -> Self {
        Self {
            width: 80,
            height: 40,
            cell_aspect: 0.66,
            time: 0.0,
            scene: scene.min(2),
            flashlight_on: false,
            flashlight_aim: [0.0, 0.0],
            galaxy_paused: false,
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
    }

    fn advance(&mut self, delta: f32) {
        // Keep the galaxy calm: its structure drifts slowly, and the pause
        // control freezes that motion without changing the camera.
        if self.scene != 1 || !self.galaxy_paused {
            self.time += delta.clamp(0.0, 0.05);
        }
    }

    fn fallback_frame(&self) -> Frame {
        let mut frame = vec![vec![None; self.width.max(1)]; self.height.max(1)];
        match self.scene {
            0 => self.fallback_level_zero(&mut frame),
            1 => self.fallback_galaxy(&mut frame),
            _ => self.fallback_ton618(&mut frame),
        }
        frame
    }

    #[inline]
    fn hash(x: usize, y: usize) -> u32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B9)
            ^ (y as u32).wrapping_mul(0x85EB_CA6B)
            ^ 0xC2B2_AE35;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^ (h >> 15)
    }

    #[inline]
    fn smooth(a: f32, b: f32, value: f32) -> f32 {
        let t = ((value - a) / (b - a).max(0.00001)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    #[inline]
    fn value_noise(x: f32, y: f32) -> f32 {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;
        let fx = x - x.floor();
        let fy = y - y.floor();
        let sx = fx * fx * (3.0 - 2.0 * fx);
        let sy = fy * fy * (3.0 - 2.0 * fy);
        let sample = |px: i32, py: i32| {
            Self::hash(px as u32 as usize, py as u32 as usize) as f32 / u32::MAX as f32
        };
        let a = sample(ix, iy);
        let b = sample(ix + 1, iy);
        let c = sample(ix, iy + 1);
        let d = sample(ix + 1, iy + 1);
        let top = a + (b - a) * sx;
        let bottom = c + (d - c) * sx;
        top + (bottom - top) * sy
    }

    #[inline]
    fn fbm(x: f32, y: f32) -> f32 {
        let a = Self::value_noise(x, y);
        let b = Self::value_noise(x * 2.03 + 17.2, y * 2.03 - 11.8);
        let c = Self::value_noise(x * 4.07 - 8.3, y * 4.07 + 21.4);
        let d = Self::value_noise(x * 8.13 + 4.7, y * 8.13 + 3.1);
        a * 0.46 + b * 0.27 + c * 0.17 + d * 0.10
    }

    #[inline]
    fn map_wall(x: i32, y: i32) -> bool {
        if !(0..24).contains(&x) || !(0..24).contains(&y) {
            return true;
        }
        LEVEL_ZERO_MAP[y as usize] & (1_u32 << x as u32) != 0
    }

    fn trace_level_zero(ray_x: f32, ray_y: f32) -> (f32, f32, bool, i32, i32) {
        let mut map_x = CAMERA_X.floor() as i32;
        let mut map_y = CAMERA_Y.floor() as i32;
        let delta_x = 1.0 / ray_x.abs().max(0.0001);
        let delta_y = 1.0 / ray_y.abs().max(0.0001);
        let step_x = if ray_x < 0.0 { -1 } else { 1 };
        let step_y = if ray_y < 0.0 { -1 } else { 1 };
        let mut side_x = if ray_x < 0.0 {
            (CAMERA_X - map_x as f32) * delta_x
        } else {
            (map_x as f32 + 1.0 - CAMERA_X) * delta_x
        };
        let mut side_y = if ray_y < 0.0 {
            (CAMERA_Y - map_y as f32) * delta_y
        } else {
            (map_y as f32 + 1.0 - CAMERA_Y) * delta_y
        };
        let mut side = false;

        for _ in 0..48 {
            if side_x < side_y {
                side_x += delta_x;
                map_x += step_x;
                side = false;
            } else {
                side_y += delta_y;
                map_y += step_y;
                side = true;
            }
            if Self::map_wall(map_x, map_y) {
                break;
            }
        }

        let distance = if side { side_y - delta_y } else { side_x - delta_x };
        let hit_x = CAMERA_X + ray_x * distance;
        let hit_y = CAMERA_Y + ray_y * distance;
        let mut u = if side {
            hit_x.rem_euclid(1.0)
        } else {
            hit_y.rem_euclid(1.0)
        };
        if (!side && ray_x > 0.0) || (side && ray_y < 0.0) {
            u = 1.0 - u;
        }
        (distance.max(0.05), u, side, map_x, map_y)
    }

    fn fallback_level_zero(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let screen_aspect = (width as f32 * self.cell_aspect) / height.max(1) as f32;
        for y in 0..height {
            let v = (y as f32 + 0.5) / height.max(1) as f32;
            let screen_y = (v - LEVEL_ZERO_HORIZON) * 2.0;

            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let ray_angle = screen_x * LEVEL_ZERO_FOV + LEVEL_ZERO_YAW;
                let ray_x = ray_angle.sin();
                let ray_y = -ray_angle.cos();
                let (distance, wall_u, side, map_x, map_y) =
                    Self::trace_level_zero(ray_x, ray_y);
                let perpendicular = (distance * ray_angle.cos()).max(0.05);
                let wall_half = 0.94 / perpendicular;
                let wall_top = -wall_half;
                let wall_bottom = wall_half;
                let mut color: [f32; 3];
                let mut character;

                if screen_y >= wall_top && screen_y <= wall_bottom {
                    let wall_v = ((screen_y - wall_top) / (wall_bottom - wall_top).max(0.0001))
                        .clamp(0.0, 1.0);
                    // Continuous warm damask wallpaper; no empty cells or scattered speckles.
                    let wallpaper_u = wall_u * 3.6;
                    let wallpaper_v = wall_v * 4.2;
                    let cell_u = wallpaper_u.rem_euclid(1.0) - 0.5;
                    let cell_v = wallpaper_v.rem_euclid(1.0) - 0.5;
                    let motif_radius = (cell_u * 0.92 * cell_u * 0.92 + cell_v * cell_v).sqrt();
                    let motif_angle = cell_v.atan2(cell_u);
                    let petal_radius = 0.225 + 0.045 * (motif_angle * 4.0).cos();
                    let rosette = 1.0 - Self::smooth(0.012, 0.052, (motif_radius - petal_radius).abs());
                    let rosette_center = 1.0 - Self::smooth(0.050, 0.095, motif_radius);
                    let diamond = 1.0 - Self::smooth(
                        0.018,
                        0.060,
                        (cell_u.abs() + cell_v.abs() - 0.405).abs(),
                    );
                    let curling_vine = 1.0 - Self::smooth(
                        0.012,
                        0.040,
                        (cell_u - 0.105 * ((cell_v + 0.5) * std::f32::consts::TAU).sin()).abs(),
                    );
                    let side_leaf = 1.0 - Self::smooth(
                        0.06,
                        0.22,
                        (
                            (((cell_u.abs() - 0.29) / 0.105).powi(2)
                                + (cell_v / 0.25).powi(2))
                                .sqrt()
                                - 0.82
                        )
                            .abs(),
                    );
                    let ornament = rosette.max(rosette_center)
                        .max(diamond * 0.72)
                        .max(curling_vine * 0.72)
                        .max(side_leaf * 0.62)
                        .clamp(0.0, 1.0);
                    let paper_variation = Self::fbm(
                        wall_u * 2.3 + map_x as f32 * 0.17,
                        wall_v * 2.0 + map_y as f32 * 0.13,
                    );
                    let base = [0.92_f32, 0.82, 0.59];
                    let ink = [0.66_f32, 0.46, 0.22];
                    color = [
                        base[0] + (ink[0] - base[0]) * ornament * 0.68
                            + (paper_variation - 0.5) * 0.018,
                        base[1] + (ink[1] - base[1]) * ornament * 0.68
                            + (paper_variation - 0.5) * 0.014,
                        base[2] + (ink[2] - base[2]) * ornament * 0.68
                            + (paper_variation - 0.5) * 0.009,
                    ];
                    let wall_glyph = (3.0 + ornament * 10.0).round().clamp(3.0, 13.0) as usize;
                    character = ASCII_SURFACE_RAMP[wall_glyph];

                    if wall_v > 0.925 {
                        color = [0.70, 0.55, 0.31];
                        character = '-';
                    } else if wall_v < 0.055 {
                        color = [0.76, 0.64, 0.39];
                        character = '-';
                    }
                    if side {
                        color[0] *= 0.92;
                        color[1] *= 0.92;
                        color[2] *= 0.88;
                    }

                    let outlet_slot = (wall_u * 3.0).fract();
                    let outlet = map_x.wrapping_mul(13).wrapping_add(map_y * 7).rem_euclid(5) == 0
                        && (outlet_slot - 0.5).abs() < 0.055
                        && (wall_v - 0.80).abs() < 0.045;
                    if outlet {
                        color = [0.97, 0.88, 0.66];
                        character = '+';
                    }

                    let fog = Self::smooth(11.0, 23.0, perpendicular) * 0.24;
                    color[0] = color[0] * (1.0 - fog) + 0.78 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.70 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.52 * fog;
                } else {
                    let plane_distance = (0.94 / screen_y.abs().max(0.015)).min(28.0);
                    let world_x = CAMERA_X + ray_x * plane_distance;
                    let world_y = CAMERA_Y + ray_y * plane_distance;
                    let tile_x = (world_x / 2.4).rem_euclid(1.0);
                    let tile_y = (world_y / 1.8).rem_euclid(1.0);

                    if screen_y > 0.0 {
                        // Carpet uses broad, quiet variation rather than pixel noise.
                        let broad = Self::fbm(world_x * 0.62, world_y * 0.62);
                        let weave = 0.5
                            + 0.5 * (world_x * 2.4 + (world_y * 1.25).sin() * 0.55).sin();
                        let variation = (broad - 0.5) * 0.028 + (weave - 0.5) * 0.022;
                        let stain = (broad - 0.70).max(0.0).powi(2) * 0.035;
                        color = [
                            0.62 + variation - stain,
                            0.46 + variation * 0.78 - stain * 0.76,
                            0.28 + variation * 0.48 - stain * 0.48,
                        ];
                        let carpet_glyph = (8.0 + weave * 3.0).round().clamp(8.0, 11.0) as usize;
                        character = ASCII_SURFACE_RAMP[carpet_glyph];
                    } else {
                        let tile_id = Self::hash(
                            (world_x / 2.4).floor().abs() as usize,
                            (world_y / 1.8).floor().abs() as usize,
                        );
                        let fixture_x = (tile_x - 0.5).abs();
                        let fixture_y = (tile_y - 0.5).abs();
                        let has_fixture = tile_id % 6 < 4;
                        let fixture = if has_fixture {
                            (1.0 - Self::smooth(0.15, 0.23, fixture_x))
                                * (1.0 - Self::smooth(0.25, 0.34, fixture_y))
                        } else {
                            0.0
                        };
                        // Every ceiling fixture retains its independent hard-cut flicker cycle.
                        let frequency_roll = (tile_id & 1023) as f32 / 1023.0;
                        let phase_roll = ((tile_id >> 10) & 65535) as f32 / 65535.0;
                        let flicker_frequency = 0.20 + frequency_roll * 0.55;
                        let flicker_position = self.time * flicker_frequency + phase_roll;
                        let flicker_cycle = flicker_position.floor().max(0.0) as usize;
                        let flicker_phase = flicker_position.fract();
                        let pulse_seed = Self::hash(tile_id as usize, flicker_cycle);
                        let pulse_roll = (pulse_seed & 65535) as f32 / 65535.0;
                        let blink_seconds = 0.055
                            + ((pulse_seed >> 16) & 255) as f32 / 255.0 * 0.075;
                        let hard_off = pulse_roll > 0.64
                            && flicker_phase < blink_seconds * flicker_frequency;
                        let flicker = if hard_off { 0.0 } else { 1.0 };

                        let panel_tone = 0.5 + 0.5 * (world_x * 0.65 + world_y * 0.35).sin();
                        let seam = tile_x.min(1.0 - tile_x).min(tile_y.min(1.0 - tile_y));
                        let seam = 1.0 - Self::smooth(0.012, 0.052, seam);
                        color = [
                            0.82 + (panel_tone - 0.5) * 0.018 - seam * 0.12,
                            0.78 + (panel_tone - 0.5) * 0.015 - seam * 0.11,
                            0.68 + (panel_tone - 0.5) * 0.012 - seam * 0.085,
                        ];
                        character = ASCII_SURFACE_RAMP[if seam > 0.78 {
                            12
                        } else if seam > 0.42 {
                            11
                        } else {
                            10
                        }];
                        if fixture > 0.1 {
                            if flicker > 0.5 {
                                color[0] = color[0] + (1.0 - color[0]) * fixture * 0.98;
                                color[1] = color[1] + (0.94 - color[1]) * fixture * 0.98;
                                color[2] = color[2] + (0.78 - color[2]) * fixture * 0.98;
                                character = if fixture > 0.68 { '*' } else { '+' };
                            } else {
                                character = ' ';
                            }
                        }
                    }

                    let fog = Self::smooth(10.0, 26.0, plane_distance) * 0.34;
                    color[0] = color[0] * (1.0 - fog * 0.28) + 0.69 * fog * 0.28;
                    color[1] = color[1] * (1.0 - fog * 0.28) + 0.64 * fog * 0.28;
                    color[2] = color[2] * (1.0 - fog * 0.28) + 0.53 * fog * 0.28;
                }

                // The torch is a proper screen-space aim ray. It only exists
                // while the mouse button is held; moving the mouse re-aims it.
                if self.flashlight_on {
                    // Match physical screen units on both axes so the light pool
                    // remains circular at any window aspect ratio.
                    let dx = (screen_x - self.flashlight_aim[0]) * screen_aspect.clamp(0.35, 3.0);
                    let dy = screen_y - self.flashlight_aim[1];
                    let radius = (dx * dx + dy * dy).sqrt();
                    let soft_pool = 1.0 - Self::smooth(0.14, 0.46, radius);
                    let bright_core = 1.0 - Self::smooth(0.015, 0.22, radius);
                    let beam = (soft_pool * 0.34 + bright_core * 0.72).clamp(0.0, 1.0);
                    color[0] = (color[0] + beam * 0.72).min(1.0);
                    color[1] = (color[1] + beam * 0.59).min(1.0);
                    color[2] = (color[2] + beam * 0.38).min(1.0);
                    if beam > 0.62 {
                        character = if beam > 0.88 { '@' } else { '+' };
                    }
                }

                let vignette = (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.075)
                    .clamp(0.72, 1.0);
                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (color[0] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[1] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[2] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                    ],
                });
            }
        }
    }

    fn fallback_galaxy(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let aspect = (width as f32 * self.cell_aspect) / height.max(1) as f32;
        let rotation = self.time * 0.020;
        let (sn, cs) = rotation.sin_cos();

        for y in 0..height {
            let screen_y = ((y as f32 + 0.5) / height.max(1) as f32 - 0.5) * 2.0;
            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let plane_x = screen_x * aspect / 1.58;
                let plane_y = screen_y / 1.08;
                let rx = plane_x * cs - plane_y * sn;
                let ry = plane_x * sn + plane_y * cs;
                let core_radius = (rx * rx + ry * ry).sqrt();
                let bar_x = rx * 0.94 + ry * 0.34;
                let bar_y = -rx * 0.34 + ry * 0.94;
                let bar = (-(bar_y / 0.040).powi(2)).exp()
                    * (-(bar_x.abs() / 0.24).powi(4)).exp()
                    * Self::smooth(0.02, 0.10, core_radius);
                let bulge = (-(core_radius / 0.19).powi(2)).exp();
                let nucleus = (-core_radius * 25.0).exp();
                let halo = (-core_radius * 1.42).exp()
                    * (1.0 - Self::smooth(0.96, 1.40, core_radius));

                let mut volume_light = [0.0_f32; 3];
                let mut transmittance = 1.0_f32;
                let mut total_dust = 0.0_f32;

                // CPU fallback uses six depth slices; the desktop GPU shader
                // uses eight. Both use the same noise-shaped volume and dust.
                for slice in 0..6 {
                    let depth = (slice as f32 + 0.5) / 6.0 * 1.32 - 0.66;
                    let px = rx + depth * 0.045;
                    let py = ry * 0.94 - depth * 0.075;
                    let radius = (px * px + py * py).sqrt();
                    let safe_radius = radius.max(0.016);
                    let angle = py.atan2(px);
                    let spiral_phase = 4.0 * angle - (safe_radius / 0.18).ln() * 13.2;
                    let wrapped_phase = spiral_phase.sin().atan2(spiral_phase.cos());
                    let arm_distance = wrapped_phase.abs() * radius * 0.25;
                    let arm_width = 0.022 + radius * 0.030;
                    let arm_core = (-(arm_distance / (arm_width * 0.68)).powi(2)).exp();
                    let arm_cloud = (-(arm_distance / (arm_width * 4.2)).powi(2)).exp();
                    let disk_edge = 1.0 - Self::smooth(1.02, 1.36, radius);
                    let disk_density = (-radius * 1.08).exp() * disk_edge;
                    let vertical_density = (-(depth / 0.52).powi(2)).exp();

                    let broad_noise = Self::value_noise(
                        px * 6.8 + 4.2,
                        py * 6.8 - 1.8,
                    );
                    let fine_noise = Self::value_noise(
                        px * 18.5 - 7.3,
                        py * 18.5 + 9.1,
                    );
                    let cloud_noise = broad_noise * 0.56 + fine_noise * 0.44;
                    let broad_cloud = Self::smooth(0.34, 0.77, cloud_noise);
                    let fine_wisps = (fine_noise - 0.58).max(0.0).powf(1.7);
                    let inter_arm_gas = Self::smooth(0.53, 0.86, broad_noise) * 0.20;
                    let irregularity = 0.88 + broad_noise * 0.20 + fine_noise * 0.10;

                    let dust_phase = spiral_phase + 0.34 + (broad_noise - 0.5) * 0.20;
                    let dust_wrapped = dust_phase.sin().atan2(dust_phase.cos());
                    let dust_distance = dust_wrapped.abs() * radius * 0.25;
                    let dust_lane = (-(dust_distance / (arm_width * 0.40)).powi(2)).exp()
                        * disk_density
                        * Self::smooth(0.11, 0.27, radius)
                        * (0.55 + fine_noise * 0.55);
                    let dust_pockets = Self::smooth(0.66, 0.91, fine_noise)
                        * arm_cloud * disk_density * 0.18;
                    let dust = (dust_lane * 0.62 + dust_pockets) * vertical_density;
                    total_dust += dust / 6.0;

                    let density_shape = (
                        arm_cloud * (0.88 + broad_cloud * 0.20)
                        + arm_core * (0.38 + fine_wisps * 0.24)
                        + broad_cloud * inter_arm_gas * 0.62
                        + fine_wisps * arm_cloud * 0.22
                    ) * disk_density * vertical_density * irregularity;
                    let opacity = 1.0 - (-density_shape * 0.31).exp();

                    // Blender's arms read as cold, granular starlight with a
                    // warmer inner disk, rather than saturated purple nebulae.
                    let cloud_mix = (broad_cloud * 0.68 + fine_wisps * 0.46).clamp(0.0, 1.0);
                    let outer_blue = [0.16, 0.25, 0.43];
                    let pale_starlight = [0.72, 0.78, 0.88];
                    let warm_inner = (1.0 - Self::smooth(0.10, 0.72, radius))
                        * broad_cloud * arm_cloud;
                    let hot_region = (fine_noise - 0.72).max(0.0).powf(2.1)
                        * arm_core * disk_density * vertical_density;
                    for channel in 0..3 {
                        let cloud = outer_blue[channel]
                            + (pale_starlight[channel] - outer_blue[channel]) * cloud_mix;
                        let warm = [0.96, 0.68, 0.39][channel];
                        let cloud = cloud + (warm - cloud) * warm_inner * 0.62;
                        let emission = cloud * (0.66 + broad_cloud * 0.56)
                            + [1.0, 0.66, 0.38][channel] * hot_region * 1.8;
                        volume_light[channel] += emission * opacity * transmittance * 2.45;
                    }
                    transmittance *= (-(density_shape * 0.105 + dust * 0.82)).exp();
                }

                let mut color = [
                    0.0008 + halo * 0.022 + volume_light[0] + bar * 0.34
                        + bulge * 0.78 + nucleus * 1.58,
                    0.0012 + halo * 0.038 + volume_light[1] + bar * 0.21
                        + bulge * 0.66 + nucleus * 1.38,
                    0.0040 + halo * 0.075 + volume_light[2] + bar * 0.13
                        + bulge * 0.52 + nucleus * 1.08,
                ];
                let dust_attenuation = 1.0 - (total_dust * 0.52).clamp(0.0, 0.55);
                for component in &mut color {
                    *component *= dust_attenuation;
                }

                let hash = Self::hash(x * 13 + 19, y * 17 + 41);
                let star_roll = (hash & 65_535) as f32 / 65_535.0;
                let star_phase = ((hash >> 9) & 1023) as f32 / 1023.0;
                let star_density = 0.0025
                    + bulge * 0.020
                    + halo * 0.0015
                    + (volume_light[0] + volume_light[1] + volume_light[2]).clamp(0.0, 2.0) * 0.0022;
                let mut character = ' ';
                if star_roll < star_density {
                    let twinkle = 0.94
                        + 0.06 * (self.time * (0.7 + star_phase * 1.7) + star_phase * 23.0).sin();
                    let temperature = ((hash >> 21) & 255) as f32 / 255.0;
                    let star_brightness = (0.34 + star_phase * 0.66) * twinkle;
                    color[0] += (0.68 + temperature * 0.32) * star_brightness * 0.92;
                    color[1] += (0.79 + (1.0 - temperature) * 0.05) * star_brightness * 0.92;
                    color[2] += (1.0 - temperature * 0.32) * star_brightness * 0.92;
                    character = if star_brightness > 0.94 {
                        '*'
                    } else if star_brightness > 0.72 {
                        '+'
                    } else {
                        '.'
                    };
                }

                for component in &mut color {
                    let lifted = component.max(0.0).powf(0.82);
                    *component = lifted / (1.0 + lifted * 0.28);
                }
                let brightness = color[0].max(color[1]).max(color[2]);
                if character == ' ' {
                    character = if brightness > 0.91 {
                        '@'
                    } else if brightness > 0.72 {
                        '#'
                    } else if brightness > 0.52 {
                        '*'
                    } else if brightness > 0.34 {
                        '+'
                    } else if brightness > 0.18 {
                        ':'
                    } else if volume_light[0] + volume_light[1] + volume_light[2] > 0.08 {
                        '.'
                    } else {
                        ' '
                    };
                }

                let vignette = (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.035)
                    .clamp(0.88, 1.0);
                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (color[0] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[1] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[2] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                    ],
                });
            }
        }
    }
    fn fallback_ton618(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let aspect = (width as f32 * self.cell_aspect) / height.max(1) as f32;

        let inclination_cos = 0.258_819_f32;
        let inclination_sin = 0.965_926_f32;
        let b_critical = 2.598_076_f32;

        for y in 0..height {
            let screen_y = ((y as f32 + 0.5) / height.max(1) as f32 - 0.5) * 2.0;
            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let world_x = screen_x * aspect.clamp(0.70, 2.20) * 0.66 * 10.0;
                let world_y = screen_y * 0.82 * 10.0;
                let impact = (world_x * world_x + world_y * world_y).sqrt();
                let impact_safe = impact.max(0.0001);
                let is_shadow = impact <= b_critical;

                // Compact strong-field deflection fit, followed by analytical
                // near-disk and far-disk intersections. This mirrors the GPU path.
                let epsilon = (impact / b_critical - 1.0).max(0.0008);
                let weak_deflection = 2.0 / impact_safe;
                let strong_deflection = -0.62 * epsilon.ln() - 0.22;
                let deflection = if is_shadow {
                    0.0
                } else {
                    weak_deflection.max(strong_deflection).clamp(0.0, 6.283_185)
                };
                let sin_deflection = deflection.sin();
                let cos_deflection = deflection.cos();

                // Direct near-side disk hit.
                let front_radius = (
                    world_x * world_x
                        + (world_y / inclination_cos).powi(2)
                ).sqrt();
                let front_valid = !is_shadow
                    && world_y < 0.0
                    && (3.0..=10.0).contains(&front_radius);
                let front_phi = (world_y / inclination_cos).atan2(world_x);
                let front_doppler_cos =
                    -inclination_sin * world_x / front_radius.max(0.001);

                // Rear disk ray after gravitational deflection. The resulting
                // upper/lower arches are the defining silhouette of the scene.
                let d_z = -cos_deflection * inclination_cos
                    - sin_deflection * (world_y / impact_safe) * inclination_sin;
                let d_z_safe = if d_z.abs() < 0.0001 {
                    if d_z < 0.0 { -0.0001 } else { 0.0001 }
                } else {
                    d_z
                };
                let s2 = -(world_y * inclination_sin) / d_z_safe;
                let lens_factor = 1.0 - s2 * sin_deflection / impact_safe;
                let rear_x = world_x * lens_factor;
                let rear_y = world_y * lens_factor;
                let rear_z = s2 * cos_deflection;
                let rear_radius =
                    (rear_x * rear_x + rear_y * rear_y + rear_z * rear_z).sqrt();
                let rear_valid = !is_shadow
                    && s2 > 0.0
                    && (3.0..=10.0).contains(&rear_radius);
                let rear_disk_y =
                    rear_y * inclination_cos + rear_z * inclination_sin;
                let rear_phi = rear_disk_y.atan2(rear_x);

                let rear_dir_x = -sin_deflection * world_x / impact_safe;
                let rear_dir_y = -sin_deflection * world_y * inclination_cos / impact_safe
                    + cos_deflection * inclination_sin;
                let rear_doppler_cos = (
                    rear_disk_y * rear_dir_x - rear_x * rear_dir_y
                ) / rear_radius.max(0.001);
                let rear_doppler_cos = rear_doppler_cos.clamp(-0.999, 0.999);

                let disk_visible = front_valid || rear_valid;
                let disk_radius = if front_valid {
                    front_radius.max(3.0)
                } else {
                    rear_radius.max(3.0)
                };
                let disk_phi = if front_valid { front_phi } else { rear_phi };
                let doppler_cos = if front_valid {
                    front_doppler_cos
                } else {
                    rear_doppler_cos
                };

                // Turbulence is sampled at two scales so it breaks the disk into
                // filaments instead of producing a flat, uniformly bright band.
                let broad_noise = Self::fbm(
                    world_x * 0.13 + self.time * 0.16,
                    world_y * 0.13 - self.time * 0.08,
                );
                let fine_noise = Self::value_noise(
                    world_x * 0.55 - self.time * 0.90,
                    world_y * 0.72 + self.time * 0.23,
                );

                let beta = (0.5 / disk_radius).sqrt();
                let gamma = 1.0 / (1.0 - beta * beta).max(0.001).sqrt();
                let doppler = 1.0 / (gamma * (1.0 - beta * doppler_cos)).max(0.05);
                let gravitational_redshift =
                    (1.0 - 1.0 / disk_radius).max(0.0).sqrt();
                let emissivity =
                    (1.0 - (3.0 / disk_radius).sqrt()).max(0.0).powf(0.25)
                        / disk_radius.powf(0.75);

                let omega = 1.8 * (3.0 / disk_radius).powf(1.5);
                let radial_offset = (disk_radius - 3.0) / 7.0;
                let phase1 =
                    2.0 * disk_phi - 2.0 * omega * self.time - 1.2 * radial_offset;
                let phase2 =
                    3.0 * disk_phi - 3.0 * omega * self.time + 1.2 - 1.8 * radial_offset;
                let phase3 = disk_phi - omega * self.time + 0.4;
                let phase4 =
                    5.0 * disk_phi - 5.0 * omega * self.time - 2.5 * radial_offset;
                let waves = 0.35 * phase1.sin()
                    + 0.22 * phase2.sin()
                    + 0.30 * phase3.sin()
                    + 0.13 * phase4.sin();
                let modulation = (1.0 + 0.55 * waves).max(0.05);
                let turbulent = 0.84 + broad_noise * 0.12 + fine_noise * 0.08;
                let flux = (gravitational_redshift * doppler).powi(4)
                    * emissivity
                    * modulation
                    * turbulent;
                let disk_intensity = if disk_visible { flux * 3.2 } else { 0.0 };

                // Thermal palette: outer rust, orange mid-disk, golden inner
                // plasma, then white-blue highlights at the hottest points.
                let radial_heat = ((10.0 - disk_radius) / 7.0).clamp(0.0, 1.0);
                let thermal =
                    (radial_heat * 0.65 + disk_intensity.clamp(0.0, 1.0) * 0.35)
                        .clamp(0.0, 1.0);
                let rust = [0.66_f32, 0.075, 0.012];
                let orange = [1.0_f32, 0.30, 0.035];
                let gold = [1.0_f32, 0.82, 0.27];
                let white_hot = [0.82_f32, 0.92, 1.0];
                let mut disk_color = [0.0_f32; 3];
                for channel in 0..3 {
                    disk_color[channel] = if thermal < 0.30 {
                        let amount = thermal / 0.30;
                        rust[channel] + (orange[channel] - rust[channel]) * amount
                    } else if thermal < 0.65 {
                        let amount = (thermal - 0.30) / 0.35;
                        orange[channel] + (gold[channel] - orange[channel]) * amount
                    } else {
                        let amount = ((thermal - 0.65) / 0.35).clamp(0.0, 1.0);
                        gold[channel] + (white_hot[channel] - gold[channel]) * amount
                    };
                }

                let star_hash = Self::hash(
                    x.wrapping_mul(19).wrapping_add(73),
                    y.wrapping_mul(31).wrapping_add(151),
                );
                let star_roll = (star_hash & 65_535) as f32 / 65_535.0;
                let star_tone = ((star_hash >> 20) & 255) as f32 / 255.0;
                let mut color = [0.0007_f32, 0.0010, 0.0024];
                if !is_shadow && star_roll < 0.0045 {
                    let cool = [0.30_f32, 0.43, 0.68];
                    let warm = [0.86_f32, 0.77, 0.64];
                    let star_brightness = 0.16 + star_tone * 0.38;
                    for channel in 0..3 {
                        let star_color =
                            cool[channel] + (warm[channel] - cool[channel]) * star_tone;
                        color[channel] += star_color * star_brightness;
                    }
                }
                if !is_shadow {
                    let dust = (broad_noise - 0.64).max(0.0) * 0.018;
                    color[0] += 0.018 * dust;
                    color[1] += 0.010 * dust;
                    color[2] += 0.028 * dust;
                }

                if disk_visible {
                    for channel in 0..3 {
                        color[channel] += disk_color[channel] * disk_intensity * 1.72;
                    }
                }

                let photon_ring = (-((impact - b_critical) / 0.060).powi(2)).exp();
                let secondary_ring =
                    (-((impact - (b_critical + 0.18)) / 0.15).powi(2)).exp();
                color[0] += photon_ring * 1.65 + secondary_ring * 0.54 * 0.16;
                color[1] += photon_ring * 0.82 + secondary_ring * 0.20 * 0.16;
                color[2] += photon_ring * 0.60 + secondary_ring * 0.055 * 0.16;

                if is_shadow {
                    color = [0.0, 0.0, 0.0];
                }

                for component in &mut color {
                    let lifted = component.max(0.0).powf(0.88);
                    *component = lifted / (1.0 + lifted * 0.24);
                }

                let brightness = color[0].max(color[1]).max(color[2]);
                let character = if is_shadow {
                    ' '
                } else if brightness > 0.93 {
                    '@'
                } else if brightness > 0.83 {
                    '#'
                } else if brightness > 0.71 {
                    '%'
                } else if brightness > 0.59 {
                    'X'
                } else if brightness > 0.47 {
                    'x'
                } else if brightness > 0.35 {
                    '*'
                } else if brightness > 0.25 {
                    '+'
                } else if brightness > 0.17 {
                    '='
                } else if brightness > 0.10 {
                    '-'
                } else if brightness > 0.055 {
                    ':'
                } else if brightness > 0.018 {
                    '.'
                } else if star_roll < 0.0045 {
                    ','
                } else {
                    ' '
                };

                if character != ' ' {
                    frame[y][x] = Some(Cell {
                        character,
                        color: [
                            (color[0] * 255.0).clamp(0.0, 255.0) as u8,
                            (color[1] * 255.0).clamp(0.0, 255.0) as u8,
                            (color[2] * 255.0).clamp(0.0, 255.0) as u8,
                        ],
                    });
                }
            }
        }
    }


}

impl Animation for DeluxeScene {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.cell_aspect = aspect.clamp(0.25, 2.5);
    }

    fn cell_size_scale(&self) -> f32 {
        if self.scene == 2 { 0.72 } else { 1.0 }
    }

    fn discard_catch_up_updates(&self) -> bool {
        true
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.advance(delta);
        self.fallback_frame()
    }

    #[cfg(not(target_os = "android"))]
    fn update_with_gpu(
        &mut self,
        delta: f32,
        frame: &mut Frame,
        _render_state: &eframe::egui_wgpu::RenderState,
    ) -> bool {
        let gpu_is_new = self.gpu.is_none();
        if frame.len() != self.height || gpu_is_new {
            frame.resize_with(self.height, Vec::new);
        }
        for row in frame.iter_mut() {
            row.resize_with(self.width, || None);
            row.fill(None);
        }

        self.advance(delta);
        if gpu_is_new {
            self.gpu = Some(DeluxeGpu::new());
        }
        self.gpu
            .as_mut()
            .expect("Deluxe GPU renderer was initialized")
            .update_frame(
                self.width,
                self.height,
                self.time,
                self.scene,
                self.flashlight_aim,
                self.flashlight_on,
                self.flashlight_on,
                self.flashlight_on,
                [0.0, 0.0],
                0.0,
                0.0,
                0.0,
            );
        true
    }

    #[cfg(not(target_os = "android"))]
    fn paint_with_gpu(
        &self,
        ui: &mut eframe::egui::Ui,
        render_state: &eframe::egui_wgpu::RenderState,
        cell_width_points: f32,
        cell_height_points: f32,
        color_scale: f32,
    ) -> bool {
        self.gpu.as_ref().is_some_and(|gpu| {
            gpu.paint(
                ui,
                render_state.target_format,
                cell_width_points,
                cell_height_points,
                color_scale,
            )
        })
    }

    fn handle_interaction(&mut self, input: Interaction) {
        if self.scene == 0 {
            // Light only while the primary button is held inside the scene.
            // Cursor motion aims the torch and never rotates the camera.
            self.flashlight_on = input.primary_down && input.cursor.is_some();
            if let Some(cursor) = input.cursor.filter(|_| self.flashlight_on) {
                let nx = (cursor[0] + 0.5) / self.width.max(1) as f32;
                let ny = (cursor[1] + 0.5) / self.height.max(1) as f32;
                self.flashlight_aim = [
                    (nx - 0.5) * 2.0,
                    (ny - LEVEL_ZERO_HORIZON) * 2.0,
                ];
            }
        } else if self.scene == 1 && input.primary_pressed {
            // The galaxy has exactly one interaction: pause or resume its slow
            // in-plane rotation. No pointer steering or secondary effects.
            self.galaxy_paused = !self.galaxy_paused;
        }
    }
}
