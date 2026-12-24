use crate::engine::{Animation, Cell, Frame, Interaction};

#[cfg(not(target_os = "android"))]
#[path = "deluxe_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::DeluxeGpu;

const LEVEL_ZERO_MAP: [u32; 16] = [
    65_535, 32_769, 42_777, 33_033,
    36_905, 38_497, 37_927, 33_057,
    40_065, 33_817, 33_177, 35_969,
    32_785, 33_681, 32_769, 65_535,
];

const CAMERA_X: f32 = 6.5;
const CAMERA_Y: f32 = 14.5;
const LEVEL_ZERO_HORIZON: f32 = 0.475;
const LEVEL_ZERO_FOV: f32 = 0.56;

pub struct DeluxeScene {
    width: usize,
    height: usize,
    time: f32,
    scene: u32,
    flashlight_on: bool,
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
            time: 0.0,
            scene: scene.min(1),
            flashlight_on: false,
            galaxy_paused: false,
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
    }

    fn advance(&mut self, delta: f32) {
        // The galaxy is deliberately slow. A click freezes its entire motion
        // without changing the camera, projection, or geometry.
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
    fn map_wall(x: i32, y: i32) -> bool {
        if !(0..16).contains(&x) || !(0..16).contains(&y) {
            return true;
        }
        LEVEL_ZERO_MAP[y as usize] & (1_u32 << x as u32) != 0
    }

    /// A small grid ray-caster makes the room partitions read as actual
    /// connected office spaces instead of a single endless hallway.
    fn trace_level_zero(ray_x: f32, ray_y: f32) -> (f32, f32, bool) {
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

        for _ in 0..32 {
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
        (distance.max(0.05), u, side)
    }

    fn fallback_level_zero(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let horizon = LEVEL_ZERO_HORIZON;

        for y in 0..height {
            let v = (y as f32 + 0.5) / height.max(1) as f32;
            let screen_y = (v - horizon) * 2.0;

            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let ray_angle = screen_x * LEVEL_ZERO_FOV;
                let ray_x = ray_angle.sin();
                let ray_y = -ray_angle.cos();
                let (distance, wall_u, side) = Self::trace_level_zero(ray_x, ray_y);
                let perpendicular = (distance * ray_angle.cos()).max(0.05);
                let wall_half = 0.52 / perpendicular;
                let wall_top = -wall_half;
                let wall_bottom = wall_half;

                let hash = Self::hash(x, y);
                let noise = (hash & 1023) as f32 / 1023.0;
                let mut color: [f32; 3];
                let mut character;

                if screen_y >= wall_top && screen_y <= wall_bottom {
                    let wall_v = ((screen_y - wall_top) / (wall_bottom - wall_top).max(0.0001))
                        .clamp(0.0, 1.0);

                    let diagonal_a = (wall_u * 7.0 + wall_v * 1.8).rem_euclid(1.0);
                    let diagonal_b = (wall_u * 7.0 - wall_v * 1.8).rem_euclid(1.0);
                    let motif = if (diagonal_a - 0.5).abs() < 0.075
                        || (diagonal_b - 0.5).abs() < 0.075
                    {
                        1.0
                    } else {
                        0.0
                    };
                    let tiny_print = ((wall_u * 61.0 + wall_v * 19.0).sin()
                        * (wall_v * 37.0).cos())
                        * 0.018;
                    let grime = (noise - 0.5) * 0.025;
                    let wallpaper = 0.48 + motif * 0.10 + tiny_print + grime;
                    color = [
                        wallpaper * 1.02,
                        wallpaper * 0.88,
                        wallpaper * 0.57,
                    ];
                    character = if motif > 0.5 {
                        ':'
                    } else if noise > 0.76 {
                        '.'
                    } else {
                        ' '
                    };

                    if wall_v > 0.92 {
                        color = [0.30, 0.24, 0.13];
                        character = '-';
                    }
                    if side {
                        color[0] *= 0.91;
                        color[1] *= 0.91;
                        color[2] *= 0.88;
                    }

                    let fog = Self::smooth(7.5, 15.0, perpendicular) * 0.44;
                    color[0] = color[0] * (1.0 - fog) + 0.39 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.34 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.20 * fog;
                } else if v > horizon {
                    let plane_distance = (0.48 / screen_y.abs().max(0.015)).min(24.0);
                    let world_x = CAMERA_X + ray_x * plane_distance;
                    let world_y = CAMERA_Y + ray_y * plane_distance;
                    let fibers = (world_x * 13.0 + (world_y * 7.0).sin() * 1.7).sin() * 0.5 + 0.5;
                    let mottling = (world_x * 1.3).sin() * (world_y * 1.7).cos();
                    let stain = mottling.max(0.0).powi(5) * 0.11;
                    let grain = (noise - 0.5) * 0.045;
                    color = [
                        0.34 + fibers * 0.045 + grain - stain,
                        0.275 + fibers * 0.035 + grain * 0.72 - stain * 0.82,
                        0.16 + fibers * 0.020 + grain * 0.35 - stain * 0.48,
                    ];
                    character = if stain > 0.045 {
                        ':'
                    } else if fibers > 0.72 || noise > 0.82 {
                        '.'
                    } else {
                        ' '
                    };
                    let fog = Self::smooth(8.0, 22.0, plane_distance) * 0.43;
                    color[0] = color[0] * (1.0 - fog) + 0.39 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.34 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.21 * fog;
                } else {
                    let plane_distance = (0.48 / screen_y.abs().max(0.015)).min(24.0);
                    let world_x = CAMERA_X + ray_x * plane_distance;
                    let world_y = CAMERA_Y + ray_y * plane_distance;
                    let tile_x = world_x.rem_euclid(1.0);
                    let tile_y = world_y.rem_euclid(1.0);
                    let seam = (tile_x.min(1.0 - tile_x) < 0.025)
                        || (tile_y.min(1.0 - tile_y) < 0.025);
                    let fixture = (tile_x - 0.5).abs() < 0.18
                        && (tile_y - 0.5).abs() < 0.30;
                    let lamp_id = (world_x.floor() as i32 + world_y.floor() as i32).abs();
                    let flicker = 0.94 + 0.035 * (self.time * 12.0 + lamp_id as f32 * 0.71).sin();
                    color = [0.39, 0.36, 0.25];
                    character = if seam { '-' } else { '.' };
                    if fixture {
                        let lamp = flicker.clamp(0.82, 1.0);
                        color = [0.78 * lamp, 0.75 * lamp, 0.59 * lamp];
                        character = if lamp > 0.94 { '#' } else { '+' };
                    }
                    let fog = Self::smooth(8.0, 22.0, plane_distance) * 0.40;
                    color[0] = color[0] * (1.0 - fog) + 0.39 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.34 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.21 * fog;
                }

                // Fixed forward-facing cone: moving the mouse never steers the
                // camera or the light. The left mouse button only toggles it.
                if self.flashlight_on && v > horizon {
                    let cone_width = 0.045 + (v - horizon) * 0.48;
                    let edge = ((screen_x.abs() - cone_width * 0.68) / (cone_width * 0.42))
                        .clamp(0.0, 1.0);
                    let beam = 1.0 - edge * edge * (3.0 - 2.0 * edge);
                    color[0] = (color[0] + beam * 0.31).min(1.0);
                    color[1] = (color[1] + beam * 0.27).min(1.0);
                    color[2] = (color[2] + beam * 0.17).min(1.0);
                    if beam > 0.54 {
                        character = if beam > 0.83 { '@' } else { '+' };
                    }
                }

                let vignette = (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.085)
                    .clamp(0.75, 1.0);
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
        let rotation = self.time * 0.018;
        let (sin_rotation, cos_rotation) = rotation.sin_cos();

        for y in 0..height {
            let screen_y = ((y as f32 + 0.5) / height.max(1) as f32 - 0.5) * 2.0;
            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;

                // Inverse projection of a fixed, inclined disk. Only the disk
                // rotates around its own normal; there is no cursor camera.
                let base_x = screen_x;
                let base_y = screen_y * 2.72;
                let px = base_x * cos_rotation - base_y * sin_rotation;
                let py = base_x * sin_rotation + base_y * cos_rotation;
                let radius = (px * px + py * py).sqrt();
                let angle = py.atan2(px);
                let safe_radius = radius.max(0.018);
                let spiral_phase = angle * 4.0 - safe_radius.ln() * 3.35;

                let arm_broad = (spiral_phase.cos() * 0.5 + 0.5).max(0.0).powf(2.5);
                let arm_fine = ((spiral_phase * 1.75 + 0.85).cos() * 0.5 + 0.5)
                    .max(0.0)
                    .powf(8.0);
                let disk_edge = 1.0 - Self::smooth(0.76, 1.02, radius);
                let disk = (-(radius / 0.66).powi(2)).exp() * disk_edge;
                let inner = Self::smooth(0.035, 0.16, radius);
                let arm = arm_broad * disk * inner;
                let filaments = arm_fine * disk * inner;
                let dust_lane = (0.5 + 0.5 * (spiral_phase + 1.08).cos())
                    .max(0.0)
                    .powf(10.0)
                    * disk;

                let gas_noise = (px * 19.0 + (py * 15.0).sin() * 1.9).sin()
                    * (py * 23.0 - px * 4.5).cos();
                let gas_clouds = (0.5 + 0.5 * gas_noise) * arm_broad * disk;
                let halo = (-radius * 2.35).exp() * (1.0 - Self::smooth(0.86, 1.35, radius));
                let bulge = (-(radius / 0.19).powi(2)).exp();
                let bar = (-(py.abs() * 18.0).powi(2)).exp()
                    * (-(px / 0.37).powi(6)).exp();
                let core = (-radius * 25.0).exp();

                let mut color = [
                    0.002 + halo * 0.025 + arm * 0.15 + filaments * 0.13
                        + gas_clouds * 0.035 + bulge * 0.47 + bar * 0.16 + core * 0.94,
                    0.003 + halo * 0.035 + arm * 0.075 + filaments * 0.045
                        + gas_clouds * 0.11 + bulge * 0.19 + bar * 0.075 + core * 0.77,
                    0.012 + halo * 0.14 + arm * 0.36 + filaments * 0.33
                        + gas_clouds * 0.34 + bulge * 0.16 + bar * 0.11 + core * 0.55,
                ];
                color[0] = (color[0] - dust_lane * 0.11).max(0.0);
                color[1] = (color[1] - dust_lane * 0.075).max(0.0);
                color[2] = (color[2] - dust_lane * 0.045).max(0.0);

                let hash = Self::hash(x, y);
                let star_roll = hash % 1000;
                let star_chance = 7.0 + arm * 76.0 + halo * 5.0;
                let mut character = ' ';
                if (star_roll as f32) < star_chance {
                    let phase = ((hash >> 9) & 1023) as f32 / 1023.0;
                    let twinkle = 0.94 + 0.06 * (self.time * (1.0 + phase * 1.8) + phase * 27.0).sin();
                    let temperature = ((hash >> 21) & 255) as f32 / 255.0;
                    let brightness = (0.25 + phase * 0.75) * twinkle;
                    color[0] += (0.58 + temperature * 0.42) * brightness;
                    color[1] += (0.69 + (1.0 - temperature) * 0.21) * brightness;
                    color[2] += (0.88 + temperature * 0.12) * brightness;
                    character = if brightness > 0.83 {
                        '*'
                    } else if brightness > 0.56 {
                        '+'
                    } else {
                        '.'
                    };
                }

                let brightness = color[0].max(color[1]).max(color[2]);
                if character == ' ' {
                    character = if brightness > 0.63 {
                        '@'
                    } else if brightness > 0.38 {
                        '#'
                    } else if brightness > 0.18 {
                        '+'
                    } else if brightness > 0.065 {
                        '.'
                    } else if arm > 0.09 {
                        '~'
                    } else if halo > 0.11 && hash % 11 == 0 {
                        '.'
                    } else {
                        ' '
                    };
                }

                let vignette = (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.07)
                    .clamp(0.78, 1.0);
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
        let frame_size_changed = frame.len() != self.height
            || frame.first().map_or(0, |row| row.len()) != self.width;
        let gpu_is_new = self.gpu.is_none();
        if frame_size_changed || gpu_is_new {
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
                [0.0, 0.0],
                false,
                self.galaxy_paused,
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
        // Deliberately ignore cursor position and secondary clicks. Level 0
        // has one flashlight toggle; the Milky Way has one pause toggle.
        if !input.primary_pressed {
            return;
        }

        if self.scene == 0 {
            self.flashlight_on = !self.flashlight_on;
        } else {
            self.galaxy_paused = !self.galaxy_paused;
        }
    }
}
