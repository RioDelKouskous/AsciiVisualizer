use crate::engine::{Animation, Cell, Frame};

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
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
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

    fn fallback_liminal(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let horizon = height as f32 * (0.455 + self.time.sin() * 0.003);
        let camera = self.time.sin() * 0.18;

        for y in 0..height {
            let v = y as f32 / height.max(1) as f32;
            for x in 0..width {
                let u = (x as f32 / width.max(1) as f32 - 0.5) * (width as f32 / height.max(1) as f32);
                if (y as f32) > horizon {
                    let depth = ((y as f32 - horizon) / (height as f32 - horizon).max(1.0)).max(0.02);
                    let gx = ((u + camera) / depth * 2.0).fract().abs();
                    let gz = (1.0 / depth * 0.075).fract().abs();
                    let line = gx.min(gz);
                    let on_grid = line < 0.025;
                    frame[y][x] = Some(Cell {
                        character: if on_grid { if gx < gz { '/' } else { '=' } } else { ' ' },
                        color: if on_grid { [111, 92, 54] } else { [24, 21, 14] },
                    });
                } else if (y as f32) < horizon - 2.0 {
                    let depth = ((horizon - y as f32) / horizon.max(1.0)).max(0.02);
                    let gx = ((u + camera) / depth * 1.65).fract().abs();
                    let gz = (1.0 / depth * 0.055).fract().abs();
                    let line = gx.min(gz);
                    let panel = (u / depth * 0.58).fract().abs() < 0.12 && depth < 0.46;
                    frame[y][x] = Some(Cell {
                        character: if panel { '+' } else if line < 0.025 { '-' } else { ' ' },
                        color: if panel { [173, 157, 108] } else { [54, 46, 27] },
                    });
                } else {
                    let seam = (u * 7.0 + 0.5).fract().abs();
                    let door = seam < 0.11 && v > 0.30 && v < 0.455;
                    frame[y][x] = Some(Cell {
                        character: if door || seam < 0.012 { '|' } else { ' ' },
                        color: if door { [75, 63, 39] } else { [54, 47, 29] },
                    });
                }
            }
        }
        // A far-off exit sign is only a dim red pixel, far down the corridor.
        let cx = width / 2;
        let cy = (height as f32 * 0.455) as usize;
        if let Some(row) = frame.get_mut(cy) {
            if let Some(cell) = row.get_mut(cx) {
                *cell = Some(Cell { character: '.', color: [130, 59, 39] });
            }
        }
    }

    fn fallback_galaxy(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let aspect = width as f32 / height.max(1) as f32;
        for y in 0..height {
            for x in 0..width {
                let px = (x as f32 / width.max(1) as f32 - 0.5) * aspect;
                let py = (y as f32 / height.max(1) as f32 - 0.5) * 1.78;
                let rotation = self.time * 0.045;
                let rx = px * rotation.cos() - py * rotation.sin();
                let ry = (px * rotation.sin() + py * rotation.cos()) * 1.78 + rx * 0.25;
                let radius = (rx * rx + ry * ry).sqrt();
                let angle = ry.atan2(rx);
                let safe_radius = radius.max(0.025);
                let spiral = (angle * 4.0 - safe_radius.ln() * 4.7 + self.time * 0.035).cos();
                let arm = ((spiral * 0.5 + 0.5).max(0.0)).powf(5.0);
                let disk = (-((radius - 0.43) / 0.32).powi(2)).exp();
                let thin = (-ry.abs() * 13.0).exp();
                let bulge = (-(radius / 0.17).powi(2)).exp();
                let core = (-radius * 10.5).exp();
                let gas = (px * 17.0 + (py * 15.0 + self.time * 0.08).sin() * 2.0).sin()
                    * (py * 23.0 - px * 5.0 - self.time * 0.05).cos();
                let mut color = [
                    0.003 + disk * arm * thin * (0.12 + gas.max(0.0) * 0.10) + bulge * 0.58 + core * 0.74,
                    0.005 + disk * arm * thin * (0.055 + gas.max(0.0) * 0.13) + bulge * 0.20 + core * 0.61,
                    0.018 + disk * arm * thin * (0.23 + gas.max(0.0) * 0.34) + bulge * 0.14 + core * 0.34,
                ];
                let hash = ((x as u32).wrapping_mul(0x9E37_79B9)
                    ^ (y as u32).wrapping_mul(0x85EB_CA6B)
                    ^ 0xC2B2_AE35).wrapping_mul(0x7FEB_352D);
                let star = hash % 1200 < 10 + (arm * disk * 120.0) as u32;
                let mut character = ' ';
                let brightness = color[0].max(color[1]).max(color[2]);
                if star {
                    let sparkle = ((hash >> 11) & 255) as f32 / 255.0;
                    let level = 0.28 + sparkle * 0.70;
                    color[0] += 0.55 * level;
                    color[1] += 0.70 * level;
                    color[2] += level;
                    character = if level > 0.83 { '@' } else if level > 0.57 { '*' } else { '.' };
                } else if brightness > 0.28 {
                    character = if brightness > 0.72 { '@' } else if brightness > 0.44 { '#' } else { '+' };
                } else if disk * arm > 0.10 {
                    character = if arm > 0.62 { '~' } else { ':' };
                }

                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (color[0].clamp(0.0, 1.0) * 255.0) as u8,
                        (color[1].clamp(0.0, 1.0) * 255.0) as u8,
                        (color[2].clamp(0.0, 1.0) * 255.0) as u8,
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

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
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
            for row in frame.iter_mut() {
                row.resize_with(self.width, || None);
                row.fill(None);
            }
        }

        self.time += delta.clamp(0.0, 0.05);
        if gpu_is_new {
            self.gpu = Some(DeluxeGpu::new());
        }
        self.gpu.as_mut().expect("Deluxe GPU renderer was initialized")
            .update_frame(self.width, self.height, self.time, self.scene);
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
}
