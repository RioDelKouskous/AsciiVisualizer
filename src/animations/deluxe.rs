use crate::engine::{Animation, Cell, Frame, Interaction};

#[cfg(not(target_os = "android"))]
#[path = "deluxe_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::DeluxeGpu;

const LEVEL_ZERO_MAP: [u32; 24] = [
    16_777_215, 8_388_609, 8_388_609, 8_455_201,
    9_503_777, 9_503_777, 12_450_797, 9_438_241,
    8_455_169, 9_503_777, 9_503_777, 12_316_605,
    9_502_753, 9_438_241, 8_455_169, 12_549_613,
    9_503_777, 9_502_753, 9_306_561, 8_511_609,
    8_388_609, 8_388_609, 8_388_609, 16_777_215,
];

const CAMERA_X: f32 = 12.5;
const CAMERA_Y: f32 = 21.5;
const LEVEL_ZERO_HORIZON: f32 = 0.475;
const LEVEL_ZERO_FOV: f32 = 0.76;
const LEVEL_ZERO_YAW: f32 = 0.13;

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
    /// Scene 0 is Level 0; scene 1 is the Milky Way.
    pub fn new(scene: u32) -> Self {
        Self {
            width: 80,
            height: 40,
            cell_aspect: 0.66,
            time: 0.0,
            scene: scene.min(1),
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
        if self.scene == 0 {
            self.fallback_level_zero(&mut frame);
        } else {
            self.fallback_galaxy(&mut frame);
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
                let hash = Self::hash(x, y);
                let grain = (hash & 1023) as f32 / 1023.0;
                let mut color: [f32; 3];
                let mut character;

                if screen_y >= wall_top && screen_y <= wall_bottom {
                    let wall_v = ((screen_y - wall_top) / (wall_bottom - wall_top).max(0.0001))
                        .clamp(0.0, 1.0);
                    let diamond_a = (wall_u * 8.0 + wall_v * 1.65).rem_euclid(1.0);
                    let diamond_b = (wall_u * 8.0 - wall_v * 1.65).rem_euclid(1.0);
                    let motif = if (diamond_a - 0.5).abs() < 0.075
                        || (diamond_b - 0.5).abs() < 0.075
                    {
                        1.0
                    } else {
                        0.0
                    };
                    let fine_pattern = (wall_u * 38.0 + wall_v * 23.0).sin()
                        * (wall_v * 31.0 - wall_u * 7.0).cos();
                    let grime = (grain - 0.5) * 0.028;
                    let wallpaper = 0.60 + motif * 0.075 + fine_pattern * 0.012 + grime;
                    color = [
                        wallpaper * 1.02,
                        wallpaper * 0.91,
                        wallpaper * 0.66,
                    ];
                    character = if motif > 0.5 {
                        ':'
                    } else if fine_pattern > 0.62 {
                        '.'
                    } else {
                        ' '
                    };

                    if wall_v > 0.925 {
                        color = [0.34, 0.27, 0.16];
                        character = '-';
                    } else if wall_v < 0.055 {
                        color = [0.48, 0.39, 0.23];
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
                        color = [0.77, 0.72, 0.57];
                        character = '+';
                    }

                    let fog = Self::smooth(9.0, 19.0, perpendicular) * 0.40;
                    color[0] = color[0] * (1.0 - fog) + 0.41 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.36 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.23 * fog;
                } else {
                    let plane_distance = (0.94 / screen_y.abs().max(0.015)).min(28.0);
                    let world_x = CAMERA_X + ray_x * plane_distance;
                    let world_y = CAMERA_Y + ray_y * plane_distance;
                    let tile_x = (world_x / 2.4).rem_euclid(1.0);
                    let tile_y = (world_y / 1.8).rem_euclid(1.0);
                    let seam = tile_x.min(1.0 - tile_x) < 0.025
                        || tile_y.min(1.0 - tile_y) < 0.025;

                    if screen_y > 0.0 {
                        let broad = Self::fbm(world_x * 1.9, world_y * 1.9);
                        let fine = Self::value_noise(world_x * 13.0, world_y * 13.0);
                        let fibers = (world_x * 18.0 + (world_y * 4.7).sin() * 1.9).sin() * 0.5 + 0.5;
                        let damp_stain = (broad - 0.48).max(0.0).powi(3) * 0.18;
                        let nap = (fine - 0.5) * 0.055 + (fibers - 0.5) * 0.025;
                        color = [
                            0.37 + nap - damp_stain,
                            0.285 + nap * 0.78 - damp_stain * 0.78,
                            0.16 + nap * 0.40 - damp_stain * 0.45,
                        ];
                        character = if damp_stain > 0.045 {
                            ':'
                        } else if fine > 0.72 || fibers > 0.76 {
                            '.'
                        } else {
                            ' '
                        };
                    } else {
                        let tile_id = Self::hash(
                            (world_x / 2.4).floor().abs() as usize,
                            (world_y / 1.8).floor().abs() as usize,
                        );
                        let fixture_x = (tile_x - 0.5).abs();
                        let fixture_y = (tile_y - 0.5).abs();
                        let has_fixture = tile_id % 5 != 0;
                        let fixture = if has_fixture {
                            (1.0 - Self::smooth(0.15, 0.23, fixture_x))
                                * (1.0 - Self::smooth(0.25, 0.34, fixture_y))
                        } else {
                            0.0
                        };
                        let flicker = 0.93
                            + 0.035 * (self.time * 17.0 + (tile_id & 1023) as f32 * 0.09).sin();
                        color = [0.38, 0.35, 0.25];
                        character = if seam { '-' } else { '.' };
                        if fixture > 0.1 {
                            color[0] += fixture * flicker * 0.42;
                            color[1] += fixture * flicker * 0.39;
                            color[2] += fixture * flicker * 0.28;
                            character = if fixture > 0.68 { '#' } else { '+' };
                        }
                    }

                    let fog = Self::smooth(10.0, 26.0, plane_distance) * 0.34;
                    color[0] = color[0] * (1.0 - fog) + 0.40 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.35 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.22 * fog;
                }

                // The torch is a proper screen-space aim ray. It only exists
                // while the mouse button is held; moving the mouse re-aims it.
                if self.flashlight_on {
                    let dx = screen_x - self.flashlight_aim[0];
                    let dy = screen_y - self.flashlight_aim[1];
                    let d2 = dx * dx + dy * dy;
                    let halo = (-d2 * 18.0).exp();
                    let hot_spot = (-d2 * 86.0).exp();
                    let beam = (halo * 0.34 + hot_spot * 0.82).clamp(0.0, 1.0);
                    color[0] = (color[0] + beam * 0.53).min(1.0);
                    color[1] = (color[1] + beam * 0.43).min(1.0);
                    color[2] = (color[2] + beam * 0.25).min(1.0);
                    if beam > 0.54 {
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
        let rotation = self.time * 0.004;
        let (sn, cs) = rotation.sin_cos();
        const TAU: f32 = std::f32::consts::TAU;

        for y in 0..height {
            let screen_y = ((y as f32 + 0.5) / height.max(1) as f32 - 0.5) * 2.0;
            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let plane_x = screen_x * aspect / 1.48;
                let plane_y = screen_y / 0.88;
                let px = plane_x * cs - plane_y * sn;
                let py = plane_x * sn + plane_y * cs;
                let radius = (px * px + py * py).sqrt();
                let angle = py.atan2(px);
                let safe_radius = radius.max(0.018);
                let spiral_phase = 4.0 * angle - (safe_radius / 0.20).ln() * 4.0;
                let wrapped_phase = spiral_phase.sin().atan2(spiral_phase.cos());
                let arm_wave = (0.5 + 0.5 * spiral_phase.cos()).max(0.0);
                let arm_broad = arm_wave.powf(1.55);
                let arm_spine = arm_wave.powf(6.0);
                let arm_distance = wrapped_phase.abs() * radius * 0.25;
                let arm_width = 0.034 + radius * 0.060;
                let arm_ridge = (-(arm_distance / arm_width).powi(2)).exp();
                let disk_edge = 1.0 - Self::smooth(0.97, 1.30, radius);
                let disk = (-(radius * 1.28)).exp() * disk_edge;
                let inner_arm = Self::smooth(0.04, 0.16, radius);
                let arms = arm_broad * disk * inner_arm;
                let dense_arm = arm_spine.max(arm_ridge * 0.62) * disk * inner_arm;

                let bar_x = px * 0.94 + py * 0.34;
                let bar_y = -px * 0.34 + py * 0.94;
                let bar = (-(bar_y / 0.060).powi(2)).exp()
                    * (-(bar_x.abs() / 0.42).powi(4)).exp()
                    * Self::smooth(0.025, 0.10, radius);
                let bulge = (-(radius / 0.29).powi(2)).exp();
                let nucleus = (-radius * 24.0).exp();
                let halo = (-radius * 1.6).exp() * (1.0 - Self::smooth(0.94, 1.50, radius));

                let turbulent = Self::fbm(px * 18.0 + 2.1, py * 18.0 - 7.4);
                let fine_turbulence = Self::fbm(px * 42.0 - 8.8, py * 42.0 + 13.2);
                let gas_ridge = (fine_turbulence - 0.40).max(0.0).powi(2) * dense_arm;
                let star_forming = Self::smooth(0.52, 0.77, turbulent) * arms;
                let secondary_spurs = Self::smooth(0.54, 0.80, fine_turbulence) * arms * 0.30;
                let dust_phase = (spiral_phase + 0.78).sin().atan2((spiral_phase + 0.78).cos());
                let dust_distance = dust_phase.abs() * radius * 0.25;
                let dust = (-(dust_distance / (arm_width * 0.36)).powi(2)).exp()
                    * disk
                    * Self::smooth(0.10, 0.25, radius);

                let mut color = [
                    0.001 + halo * 0.030 + arms * 0.14 + dense_arm * 0.10 + gas_ridge * 0.20
                        + bar * 0.38 + bulge * 0.55 + nucleus * 0.90,
                    0.003 + halo * 0.040 + arms * 0.11 + dense_arm * 0.13 + gas_ridge * 0.16
                        + bar * 0.19 + bulge * 0.34 + nucleus * 0.74,
                    0.014 + halo * 0.120 + arms * 0.34 + dense_arm * 0.26 + gas_ridge * 0.36
                        + secondary_spurs * 0.20 + bar * 0.12 + bulge * 0.20 + nucleus * 0.52,
                ];
                color[0] += star_forming * 0.20 + secondary_spurs * 0.10;
                color[1] += star_forming * 0.08 + secondary_spurs * 0.13;
                color[2] += star_forming * 0.27 + secondary_spurs * 0.20;
                color[0] -= dust * 0.22;
                color[1] -= dust * 0.17;
                color[2] -= dust * 0.10;

                // Small star-forming knots sit along each arm. Their uneven
                // placement breaks the arms into real-looking regions rather
                // than four perfectly smooth neon ribbons.
                for knot_index in 0..16_usize {
                    let arm_index = knot_index % 4;
                    let ring_index = knot_index / 4;
                    let seed = Self::hash(knot_index * 53 + 11, knot_index * 19 + 71);
                    let jitter = ((seed & 65_535) as f32 / 65_535.0 - 0.5) * 0.26;
                    let knot_radius = 0.25 + ring_index as f32 * 0.16;
                    let theta = (knot_radius / 0.20).ln()
                        + arm_index as f32 * (TAU * 0.25) + jitter;
                    let radial = [theta.cos(), theta.sin()];
                    let tangent = [-radial[1], radial[0]];
                    let center = [radial[0] * knot_radius, radial[1] * knot_radius];
                    let dx = px - center[0];
                    let dy = py - center[1];
                    let along = dx * tangent[0] + dy * tangent[1];
                    let across = dx * radial[0] + dy * radial[1];
                    let width = 0.012 + ring_index as f32 * 0.002;
                    let knot = (-(along / (0.045 + knot_radius * 0.01)).powi(2)
                        - (across / width).powi(2)).exp();
                    let texture = 0.72 + 0.28 * Self::fbm(px * 48.0 + knot_index as f32,
                        py * 48.0 - knot_index as f32 * 0.7);
                    color[0] += knot * texture * 0.18;
                    color[1] += knot * texture * 0.055;
                    color[2] += knot * texture * 0.24;
                }

                // A faint halo of compact globular clusters, kept separate
                // from the four bright spiral arms.
                for cluster_index in 0..10_usize {
                    let seed = Self::hash(cluster_index * 31 + 7, cluster_index * 97 + 13);
                    let phase = ((seed >> 8) & 65_535) as f32 / 65_535.0 * TAU;
                    let radius_seed = ((seed >> 20) & 1023) as f32 / 1023.0;
                    let cluster_radius = 0.80 + radius_seed * 0.38;
                    let cx = phase.cos() * cluster_radius;
                    let cy = phase.sin() * cluster_radius * 0.72;
                    let distance2 = (px - cx).powi(2) + (py - cy).powi(2);
                    let cluster_glow = (-distance2 * 180.0).exp() * (0.018 + radius_seed * 0.018);
                    color[0] += cluster_glow * 1.05;
                    color[1] += cluster_glow * 0.84;
                    color[2] += cluster_glow * 0.58;
                }

                let hash = Self::hash(x * 13 + 19, y * 17 + 41);
                let phase = ((hash >> 9) & 1023) as f32 / 1023.0;
                let star_chance = 8.0 + arms * 90.0 + dense_arm * 120.0 + bulge * 220.0 + halo * 2.0;
                let mut character = ' ';
                if ((hash % 2048) as f32) < star_chance {
                    let twinkle = 0.965 + 0.035 * (self.time * (0.8 + phase * 1.8) + phase * 21.0).sin();
                    let temperature = ((hash >> 21) & 255) as f32 / 255.0;
                    let star_brightness = (0.22 + phase * 0.76) * twinkle;
                    color[0] += (0.60 + temperature * 0.40) * star_brightness;
                    color[1] += (0.69 + (1.0 - temperature) * 0.20) * star_brightness;
                    color[2] += (0.86 + temperature * 0.14) * star_brightness;
                    character = if star_brightness > 0.82 {
                        '*'
                    } else if star_brightness > 0.56 {
                        '+'
                    } else {
                        '.'
                    };
                }

                let brightness = color[0].max(color[1]).max(color[2]);
                if character == ' ' {
                    character = if brightness > 0.86 {
                        '@'
                    } else if brightness > 0.60 {
                        '#'
                    } else if brightness > 0.33 {
                        '+'
                    } else if brightness > 0.14 {
                        ':'
                    } else if arms > 0.12 {
                        '.'
                    } else if halo > 0.12 && hash % 13 == 0 {
                        '.'
                    } else {
                        ' '
                    };
                }

                let vignette = (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.055)
                    .clamp(0.80, 1.0);
                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (color[0].clamp(0.0, 1.0) * vignette * 255.0) as u8,
                        (color[1].clamp(0.0, 1.0) * vignette * 255.0) as u8,
                        (color[2].clamp(0.0, 1.0) * vignette * 255.0) as u8,
                    ],
                });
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
        } else if input.primary_pressed {
            // The galaxy has exactly one interaction: pause or resume its slow
            // in-plane rotation. No pointer steering or secondary effects.
            self.galaxy_paused = !self.galaxy_paused;
        }
    }
}
