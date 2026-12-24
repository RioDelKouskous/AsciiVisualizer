use crate::engine::{Animation, Cell, Frame, Interaction};

#[cfg(not(target_os = "android"))]
#[path = "deluxe_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::DeluxeGpu;

pub struct DeluxeScene {
    width: usize,
    height: usize,
    time: f32,
    scene: u32,
    pointer: [f32; 2],
    pointer_active: bool,
    primary_down: bool,
    flashlight_on: bool,
    click_position: [f32; 2],
    supernova: f32,
    flashlight_pulse: f32,
    warp_pulse: f32,
    #[cfg(not(target_os = "android"))]
    gpu: Option<DeluxeGpu>,
}

impl DeluxeScene {
    /// Scene 0 is the Liminal Archive; scene 1 is the Milky Way.
    pub fn new(scene: u32) -> Self {
        Self {
            width: 80,
            height: 40,
            time: 0.0,
            scene: scene.min(1),
            pointer: [0.0, 0.0],
            pointer_active: false,
            primary_down: false,
            flashlight_on: false,
            click_position: [0.0, 0.0],
            supernova: 0.0,
            flashlight_pulse: 0.0,
            warp_pulse: 0.0,
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
    }

    fn advance(&mut self, delta: f32) {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.supernova = (self.supernova - dt).max(0.0);
        self.flashlight_pulse = (self.flashlight_pulse - dt).max(0.0);
        self.warp_pulse = (self.warp_pulse - dt).max(0.0);
    }

    fn fallback_frame(&self) -> Frame {
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];

        if self.scene == 0 {
            self.fallback_liminal(&mut frame);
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

    fn fallback_liminal(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let horizon = 0.455 + self.pointer[1] * 0.018 + (self.time * 0.13).sin() * 0.002;
        let camera_x = -self.pointer[0] * 0.035 + (self.time * 0.19).sin() * 0.012;
        let flashlight = if self.flashlight_on { 0.82 } else { 0.0 }
            + self.flashlight_pulse.clamp(0.0, 1.0) * 0.64;

        for y in 0..height {
            let ny = y as f32 / height.max(1) as f32;
            let depth = if ny < horizon {
                (horizon - ny) / horizon.max(0.01)
            } else {
                (ny - horizon) / (1.0 - horizon).max(0.01)
            };
            let half_width = 0.10 + depth * 0.68;
            for x in 0..width {
                let nx = (x as f32 / width.max(1) as f32 - 0.5) * 2.0;
                let screen_x = nx + camera_x;
                let inside = screen_x.abs() < half_width;
                let hash = Self::hash(x, y);
                let grain = (hash & 255) as f32 / 255.0;

                let mut color;
                let mut character;
                if !inside {
                    let wall_u = ((screen_x.abs() - half_width) / (1.0 - half_width).max(0.08)).clamp(0.0, 1.0);
                    let segment = (depth * 4.1 + if screen_x > 0.0 { 0.21 } else { 0.0 }).fract();
                    let door = segment > 0.16 && segment < 0.88 && wall_u < 0.76;
                    let door_v = ((segment - 0.16) / 0.72).clamp(0.0, 1.0);
                    let frame_edge = wall_u < 0.075 || wall_u > 0.70 || door_v < 0.055 || door_v > 0.945;
                    let handle = door && wall_u > 0.57 && wall_u < 0.62 && (door_v - 0.51).abs() < 0.045;
                    let wallpaper = (wall_u * 31.0 + depth * 6.0).sin()
                        * (depth * 39.0 + wall_u * 3.0).cos();
                    color = [
                        0.37 + wallpaper * 0.018 + grain * 0.018,
                        0.29 + wallpaper * 0.014 + grain * 0.013,
                        0.15 + wallpaper * 0.009,
                    ];
                    character = if wallpaper > 0.62 { ':' } else { '.' };
                    if door {
                        color = if frame_edge { [0.60, 0.45, 0.24] } else { [0.29, 0.21, 0.11] };
                        character = if frame_edge { '#' } else { '|' };
                    }
                    if handle {
                        color = [0.94, 0.73, 0.35];
                        character = '+';
                    }
                } else if ny > horizon {
                    let local_x = screen_x / half_width.max(0.08);
                    let world_x = local_x / (depth + 0.12);
                    let world_z = 1.0 / (depth + 0.08);
                    let gx = (world_x * 0.55).fract().abs();
                    let gz = (world_z * 0.13).fract().abs();
                    let grid = (gx.min(1.0 - gx) < 0.035) || (gz.min(1.0 - gz) < 0.035);
                    let carpet = (world_x * 3.0 + self.time * 0.12).sin() * 0.5 + 0.5;
                    color = [
                        0.22 + carpet * 0.055 + grain * 0.025,
                        0.15 + carpet * 0.038 + grain * 0.018,
                        0.07 + carpet * 0.018,
                    ];
                    character = if grain > 0.74 { ':' } else { '.' };
                    if grid {
                        color = [0.48, 0.36, 0.19];
                        character = if gx < gz { '/' } else { '=' };
                    }
                } else {
                    let local_x = screen_x / half_width.max(0.08);
                    let world_x = local_x / (depth + 0.10);
                    let tile_x = (world_x * 0.52).fract().abs();
                    let tile_z = ((1.0 / (depth + 0.08)) * 0.11).fract().abs();
                    let seam = tile_x.min(1.0 - tile_x) < 0.045 || tile_z.min(1.0 - tile_z) < 0.04;
                    let lane = ((world_x * 0.24 + 0.5).fract() - 0.5).abs();
                    let flicker = 0.88 + 0.12 * (self.time * 15.0 + (world_x * 0.7).floor()).sin();
                    color = [0.35, 0.32, 0.22];
                    character = if seam { '-' } else { '.' };
                    if lane < 0.12 && depth < 0.90 {
                        color = [0.78 * flicker, 0.72 * flicker, 0.51 * flicker];
                        character = if lane < 0.055 { '#' } else { '+' };
                    }
                }

                let pointer_distance = {
                    let dx = nx - self.pointer[0];
                    let dy = (ny - 0.5) * 2.0 - self.pointer[1];
                    (dx * dx + dy * dy).sqrt()
                };
                let beam = (-pointer_distance * pointer_distance * 3.8).exp() * flashlight;
                for component in 0..3 {
                    let light = [0.72, 0.57, 0.34][component] * beam;
                    color[component] = (color[component] + light).clamp(0.0, 1.0);
                }
                if beam > 0.25 {
                    character = if beam > 0.68 { '@' } else { '+' };
                }

                let vignette = (1.0 - (nx * nx + (ny - 0.5).powi(2)) * 0.22).clamp(0.68, 1.0);
                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (color[0] * vignette * 255.0) as u8,
                        (color[1] * vignette * 255.0) as u8,
                        (color[2] * vignette * 255.0) as u8,
                    ],
                });
            }
        }
        let sx = width / 2;
        let sy = (horizon * height as f32) as usize;
        if let Some(cell) = frame.get_mut(sy.min(height.saturating_sub(1)))
            .and_then(|row| row.get_mut(sx))
        {
            *cell = Some(Cell { character: '+', color: [255, 91, 48] });
        }
    }

    fn fallback_galaxy(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let aspect = width as f32 / height.max(1) as f32;
        let rotation = self.time * (0.055 + self.warp_pulse * 0.24);
        let cs = rotation.cos();
        let sn = rotation.sin();
        let supernova_progress = (1.0 - self.supernova / 2.4).clamp(0.0, 1.0);
        let burst_x = self.click_position[0] * 0.5;
        let burst_y = self.click_position[1] * 0.5;

        for y in 0..height {
            for x in 0..width {
                let px = (x as f32 / width.max(1) as f32 - 0.5) * aspect;
                let py = (y as f32 / height.max(1) as f32 - 0.5) * 1.72;
                let tilt_x = self.pointer[0] * 0.12;
                let tilt_y = self.pointer[1] * 0.09;
                let rx = (px - tilt_x) * cs - (py - tilt_y) * sn;
                let ry0 = (px - tilt_x) * sn + (py - tilt_y) * cs;
                let ry = ry0 * 1.58 + rx * 0.24;
                let radius = (rx * rx + ry * ry).sqrt();
                let angle = ry.atan2(rx);
                let safe_radius = radius.max(0.025);
                let spiral = angle * 3.0 - safe_radius.ln() * 3.45 + self.time * 0.065;
                let arm = ((spiral.cos() * 0.5 + 0.5).max(0.0)).powf(6.0);
                let arm_fine = ((spiral * 2.0 + 1.3).cos() * 0.5 + 0.5).powf(11.0);
                let disk = (-((radius - 0.40) / 0.34).powi(2)).exp();
                let thin = (-ry.abs() * 7.5).exp();
                let bulge = (-(radius / 0.19).powi(2)).exp();
                let core = (-radius * 10.0).exp();
                let gas = (rx * 16.0 + (ry * 13.0 + self.time * 0.08).sin() * 1.8).sin()
                    * (ry * 22.0 - rx * 4.0 - self.time * 0.05).cos();
                let mut rgb = [
                    0.008 + disk * arm * thin * (0.20 + gas.max(0.0) * 0.22)
                        + bulge * 0.44 + core * 0.66,
                    0.006 + disk * arm * thin * (0.08 + gas.max(0.0) * 0.10)
                        + bulge * 0.15 + core * 0.42,
                    0.035 + disk * arm * thin * (0.38 + gas.max(0.0) * 0.35)
                        + bulge * 0.50 + core * 0.90,
                ];
                let hash = Self::hash(x, y);
                let star_roll = hash % 1800;
                let star = star_roll < 12 + (arm * disk * 260.0) as u32;
                let mut character = ' ';
                let brightness = rgb[0].max(rgb[1]).max(rgb[2]);
                if star {
                    let glow = ((hash >> 11) & 255) as f32 / 255.0;
                    let level = 0.32 + glow * 0.68;
                    rgb[0] += 0.54 * level;
                    rgb[1] += 0.52 * level;
                    rgb[2] += 0.82 * level;
                    character = if level > 0.86 { '@' } else if level > 0.59 { '*' } else { '.' };
                } else if brightness > 0.30 {
                    character = if brightness > 0.76 { '@' } else if brightness > 0.48 { '#' } else { '+' };
                } else if disk * arm > 0.08 {
                    character = if arm_fine > 0.56 { '*' } else { '~' };
                }

                let bx = px - burst_x * aspect;
                let by = py - burst_y * 1.72;
                let burst_dist = (bx * bx + by * by).sqrt();
                if self.supernova > 0.0 {
                    let ring_radius = supernova_progress * 1.05;
                    let ring = (-((burst_dist - ring_radius) / 0.035).powi(2)).exp()
                        * (1.0 - supernova_progress * 0.52);
                    rgb[0] += ring * 0.9;
                    rgb[1] += ring * 0.7;
                    rgb[2] += ring;
                    if ring > 0.42 {
                        character = '*';
                    }
                }
                if self.warp_pulse > 0.0 {
                    let pulse = (burst_dist * 27.0 - self.time * 7.0).sin().abs()
                        * (-burst_dist * 2.2).exp()
                        * (self.warp_pulse / 1.4);
                    rgb[0] += pulse * 0.16;
                    rgb[1] += pulse * 0.10;
                    rgb[2] += pulse * 0.44;
                }

                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (rgb[0].clamp(0.0, 1.0) * 255.0) as u8,
                        (rgb[1].clamp(0.0, 1.0) * 255.0) as u8,
                        (rgb[2].clamp(0.0, 1.0) * 255.0) as u8,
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
        self.gpu.as_mut().expect("Deluxe GPU renderer was initialized").update_frame(
            self.width,
            self.height,
            self.time,
            self.scene,
            self.pointer,
            self.pointer_active,
            self.primary_down,
            self.flashlight_on,
            self.click_position,
            self.supernova,
            self.flashlight_pulse,
            self.warp_pulse,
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
        if let Some(cursor) = input.cursor {
            self.pointer = [
                ((cursor[0] / self.width.max(1) as f32) * 2.0 - 1.0).clamp(-1.0, 1.0),
                ((cursor[1] / self.height.max(1) as f32) * 2.0 - 1.0).clamp(-1.0, 1.0),
            ];
            self.pointer_active = true;
        } else {
            self.pointer_active = false;
        }
        self.primary_down = input.primary_down;

        if self.scene == 0 {
            if input.primary_pressed {
                self.flashlight_pulse = 0.95;
            }
            if input.secondary_pressed {
                self.flashlight_on = !self.flashlight_on;
            }
        } else {
            if input.primary_pressed {
                self.click_position = self.pointer;
                self.supernova = 2.4;
            }
            if input.secondary_pressed {
                self.click_position = self.pointer;
                self.warp_pulse = 1.4;
            }
        }
    }
}
