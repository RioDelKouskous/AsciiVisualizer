use crate::engine::{Animation, Cell, Frame};

#[cfg(not(target_os = "android"))]
#[path = "ton618_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::Ton618Gpu;

const CAMERA_DISTANCE: f32 = 24.0;
const CAMERA_TILT: f32 = 9.0_f32.to_radians();
const DISK_INNER: f32 = 2.6;
const DISK_OUTER: f32 = 9.0;
const MAX_TRACE_STEPS: usize = 600;
const GAS_CYCLE: f32 = 24.0;
const ASCII_RAMP: &[u8] = b" .,:;-~=+*coxOX#%8@";

#[derive(Clone, Copy, Default)]
struct DiskHit {
    glow: f32,
    row: f32,
    phi: f32,
    omega: f32,
}

#[derive(Clone, Copy, Default)]
struct RayPath {
    hit_count: u8,
    escaped: bool,
    hits: [DiskHit; 2],
}

pub struct Ton618 {
    width: usize,
    height: usize,
    cell_aspect: f32,
    time: f32,
    cpu_paths: Vec<RayPath>,
    #[cfg(not(target_os = "android"))]
    gpu: Option<Ton618Gpu>,
}

impl Ton618 {
    pub fn new() -> Self {
        Self {
            width: 80,
            height: 40,
            cell_aspect: 0.5,
            time: 0.0,
            cpu_paths: Vec::new(),
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
    }

    fn advance(&mut self, delta: f32) {
        self.time += delta.clamp(0.0, 0.05);
    }

    #[inline]
    fn hash(mut value: u32) -> u32 {
        value = value.wrapping_mul(0x9E37_79B9).wrapping_add(0x85EB_CA6B);
        value ^= value >> 16;
        value = value.wrapping_mul(0x7FEB_352D);
        value ^= value >> 15;
        value
    }

    #[inline]
    fn random01(value: u32) -> f32 {
        (Self::hash(value) & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    fn make_disk_hit(
        qx: f32,
        qz: f32,
        radius: f32,
        velocity: [f32; 3],
    ) -> DiskHit {
        let velocity_length = (velocity[0] * velocity[0]
            + velocity[1] * velocity[1]
            + velocity[2] * velocity[2])
            .sqrt()
            .max(0.000_001);
        let nx = velocity[0] / velocity_length;
        let nz = velocity[2] / velocity_length;

        let beta = (0.5 / (radius - 1.0).max(0.0001)).sqrt();
        let toward = -(qz * nx - qx * nz) / radius.max(0.0001) * beta;
        let redshift = (1.0 - 1.0 / radius).max(0.0).sqrt();
        let lorentz = (1.0 - beta * beta).max(0.0001).sqrt();
        let g = redshift * lorentz / (1.0 - toward).max(0.05);
        let edge = ((radius - DISK_INNER) / 0.35)
            .min(1.0)
            .max(0.0)
            * ((DISK_OUTER - radius) / 2.5).min(1.0).max(0.0);
        let inner_rim = (-((radius - (DISK_INNER + 0.18)).powi(2)) / 0.018).exp();
        let glow = 2.1
            * (DISK_INNER / radius).powf(1.15)
            * g.max(0.0).powf(2.2)
            * edge
            * (1.0 + inner_rim * 0.62);

        DiskHit {
            glow,
            row: ((radius - DISK_INNER) / (DISK_OUTER - DISK_INNER)).clamp(0.0, 1.0),
            phi: qz.atan2(qx),
            omega: 3.2 * radius.powf(-1.5),
        }
    }

    /// The reference renderer precomputes Schwarzschild ray paths once per
    /// viewport size. NEXUS keeps the same strategy for its CPU fallback.
    fn trace_ray(px: f32, py: f32) -> RayPath {
        let sin_tilt = CAMERA_TILT.sin();
        let cos_tilt = CAMERA_TILT.cos();

        let mut position = [0.0_f32, CAMERA_DISTANCE * sin_tilt, -CAMERA_DISTANCE * cos_tilt];
        let mut velocity = [
            px / CAMERA_DISTANCE,
            -sin_tilt + py / CAMERA_DISTANCE * cos_tilt,
            cos_tilt + py / CAMERA_DISTANCE * sin_tilt,
        ];
        let velocity_length = (velocity[0] * velocity[0]
            + velocity[1] * velocity[1]
            + velocity[2] * velocity[2])
            .sqrt()
            .max(0.000_001);
        for component in &mut velocity {
            *component /= velocity_length;
        }

        let angular_momentum = [
            position[1] * velocity[2] - position[2] * velocity[1],
            position[2] * velocity[0] - position[0] * velocity[2],
            position[0] * velocity[1] - position[1] * velocity[0],
        ];
        let curvature = -1.5
            * (angular_momentum[0] * angular_momentum[0]
                + angular_momentum[1] * angular_momentum[1]
                + angular_momentum[2] * angular_momentum[2]);

        let mut path = RayPath::default();
        for _ in 0..MAX_TRACE_STEPS {
            let radius_squared = position[0] * position[0]
                + position[1] * position[1]
                + position[2] * position[2];

            if radius_squared < 1.0 {
                return path;
            }
            if radius_squared > CAMERA_DISTANCE * CAMERA_DISTANCE * 1.1 {
                path.escaped = true;
                return path;
            }

            let radius = radius_squared.sqrt();
            let dt = (0.07 * radius).min(0.8);
            let acceleration = curvature / (radius_squared * radius_squared * radius) * dt;
            for axis in 0..3 {
                velocity[axis] += acceleration * position[axis];
            }

            let next_position = [
                position[0] + velocity[0] * dt,
                position[1] + velocity[1] * dt,
                position[2] + velocity[2] * dt,
            ];

            if (position[1] > 0.0) != (next_position[1] > 0.0) {
                let denominator = position[1] - next_position[1];
                if denominator.abs() > 0.000_001 {
                    let fraction = position[1] / denominator;
                    let qx = position[0] + (next_position[0] - position[0]) * fraction;
                    let qz = position[2] + (next_position[2] - position[2]) * fraction;
                    let disk_radius = qx.hypot(qz);

                    if disk_radius > DISK_INNER
                        && disk_radius < DISK_OUTER
                        && path.hit_count < 2
                    {
                        let hit = Self::make_disk_hit(qx, qz, disk_radius, velocity);
                        path.hits[path.hit_count as usize] = hit;
                        path.hit_count += 1;
                    }
                }
            }

            position = next_position;
        }

        // Reaching the step limit is rare and normally means a strongly lensed
        // photon orbit. Keep it dark instead of inventing a background star.
        path
    }

    fn ensure_cpu_paths(&mut self) {
        let expected = self.width.saturating_mul(self.height);
        if self.cpu_paths.len() == expected {
            return;
        }

        let cell_aspect = self.cell_aspect.clamp(0.25, 1.0);
        let unit = (21.5 / self.width.max(1) as f32)
            .max(12.5 * cell_aspect / self.height.max(1) as f32);
        let mut paths = Vec::with_capacity(expected);

        for y in 0..self.height {
            let py = (self.height as f32 * 0.5 - (y as f32 + 0.5)) * unit / cell_aspect;
            for x in 0..self.width {
                let px = (x as f32 + 0.5 - self.width as f32 * 0.5) * unit;
                paths.push(Self::trace_ray(px, py));
            }
        }

        self.cpu_paths = paths;
    }

    fn gas_line(row: f32, angle: f32) -> f32 {
        let radius = DISK_INNER + row.clamp(0.0, 1.0) * (DISK_OUTER - DISK_INNER);
        let ring = 0.85 + 0.15 * (radius * 9.0).sin();
        let mut waves = 0.0;
        let mut norm_squared = 0.0;

        for index in 0..24_u32 {
            let seed = index + 7;
            let arm_count = 1.0 + (Self::hash(seed) % 14) as f32;
            let radial_twist = Self::random01(seed + 101) * 5.0 - 2.5;
            let phase = Self::random01(seed + 211) * std::f32::consts::TAU;
            let amplitude = 0.4 + Self::random01(seed + 307) * 0.6;
            waves += amplitude * (arm_count * angle + radial_twist * radius + phase).sin();
            norm_squared += amplitude * amplitude;
        }

        let normalized_waves = waves / (norm_squared * 0.5).max(0.0001).sqrt();
        let fine_eddies = (angle * 37.0 + radius * 9.0
            + (angle * 11.0 + radius * 3.0).sin() * 1.7).sin();
        let hairline_filaments = (angle * 73.0 - radius * 24.0
            + (angle * 17.0).cos()).cos();
        ring * (1.0 + 0.34 * normalized_waves
            + 0.085 * fine_eddies + 0.035 * hairline_filaments).clamp(0.18, 1.8)
    }

    fn gas_texture(hit: DiskHit, time: f32) -> f32 {
        let first_time = time.rem_euclid(GAS_CYCLE);
        let second_time = (first_time + GAS_CYCLE * 0.5).rem_euclid(GAS_CYCLE);
        let blend = 1.0 - (2.0 * first_time / GAS_CYCLE - 1.0).abs();
        let first = Self::gas_line(hit.row, hit.phi + hit.omega * first_time);
        let second = Self::gas_line(hit.row, hit.phi + hit.omega * second_time);
        second + (first - second) * blend
    }

    fn palette(value: f32) -> [u8; 3] {
        let stops = [
            (0.00_f32, [50.0_f32, 8.0, 4.0]),
            (0.30, [170.0, 45.0, 8.0]),
            (0.55, [255.0, 125.0, 25.0]),
            (0.80, [255.0, 205.0, 110.0]),
            (1.00, [255.0, 250.0, 235.0]),
        ];
        let t = value.clamp(0.0, 1.0);

        for pair in stops.windows(2) {
            let (start, a) = pair[0];
            let (end, b) = pair[1];
            if t <= end {
                let amount = ((t - start) / (end - start)).clamp(0.0, 1.0);
                return [
                    (a[0] + (b[0] - a[0]) * amount).round() as u8,
                    (a[1] + (b[1] - a[1]) * amount).round() as u8,
                    (a[2] + (b[2] - a[2]) * amount).round() as u8,
                ];
            }
        }
        [255, 250, 235]
    }

    fn fallback_frame(&mut self) -> Frame {
        self.ensure_cpu_paths();
        let mut frame = vec![vec![None; self.width]; self.height];

        for y in 0..self.height {
            for x in 0..self.width {
                let path = self.cpu_paths[y * self.width + x];
                let mut energy = 0.0;
                let mut inner_rim_energy = 0.0;
                for hit in path.hits.iter().take(path.hit_count as usize) {
                    let contribution = hit.glow * Self::gas_texture(*hit, self.time);
                    energy += contribution;
                    let rim_profile = (-((hit.row - 0.065).powi(2)) / 0.0030).exp();
                    inner_rim_energy += contribution * rim_profile;
                }

                let mut value = 1.0 - (-1.32 * energy).exp();
                if path.hit_count == 0 && path.escaped {
                    let seed = (x as u32).wrapping_mul(73)
                        ^ (y as u32).wrapping_mul(0x9E37_79B9)
                        ^ 0x51F1_5E5D;
                    let star_roll = Self::random01(seed);
                    if star_roll < 0.13 {
                        let star = if star_roll < 0.0015 { '*' } else { '.' };
                        let twinkle = 0.82
                            + 0.18 * (self.time * 0.8 + Self::random01(seed + 7) * std::f32::consts::TAU).sin();
                        let warm = Self::random01(seed + 11);
                        let base = [
                            0.52 + warm * 0.43,
                            0.66 + (1.0 - warm) * 0.18,
                            0.88 + warm * 0.08,
                        ];
                        frame[y][x] = Some(Cell {
                            character: star,
                            color: [
                                (base[0] * twinkle * 255.0) as u8,
                                (base[1] * twinkle * 255.0) as u8,
                                (base[2] * twinkle * 255.0) as u8,
                            ],
                        });
                    } else {
                        // A broad, gently warped blue-violet nebula gives the
                        // escaped rays a real space backdrop instead of empty black.
                        let u = (x as f32 + 0.5) / self.width.max(1) as f32;
                        let v = (y as f32 + 0.5) / self.height.max(1) as f32;
                        let band_center = 0.46
                            + 0.12 * (u * 7.3 + self.time * 0.022).sin()
                            + 0.035 * (u * 17.0 - self.time * 0.014).sin();
                        let distance = (v - band_center) / 0.22;
                        let cloud = (0.62
                            + 0.20 * (u * 22.0 + v * 9.0 + self.time * 0.018).sin()
                            + 0.12 * (u * 43.0 - v * 27.0).sin())
                            .clamp(0.0, 1.0);
                        let density = (-distance * distance).exp() * cloud;
                        if density > 0.14 && star_roll < 0.80 {
                            let haze = (density * 1.2).clamp(0.0, 1.0);
                            let warm_side = u;
                            let color = [
                                (12.0 + haze * (25.0 + warm_side * 18.0)) as u8,
                                (18.0 + haze * 35.0) as u8,
                                (42.0 + haze * (64.0 - warm_side * 9.0)) as u8,
                            ];
                            frame[y][x] = Some(Cell {
                                character: if density > 0.44 { ':' } else { '.' },
                                color,
                            });
                        }
                    }
                    continue;
                }

                if value < 0.018 {
                    continue;
                }
                value = value.clamp(0.0, 1.0);
                let glyph_index = ((value * (ASCII_RAMP.len() - 1) as f32 + 0.5).floor() as usize)
                    .min(ASCII_RAMP.len() - 1);
                let character = ASCII_RAMP[glyph_index] as char;
                if character == ' ' {
                    continue;
                }

                let base_color = Self::palette(value);
                let rim_mix = (inner_rim_energy / energy.max(0.0001) * 0.56).clamp(0.0, 0.56);
                let rim_color = [255.0_f32, 235.0, 205.0];
                let color = [
                    (base_color[0] as f32 + (rim_color[0] - base_color[0] as f32) * rim_mix).round() as u8,
                    (base_color[1] as f32 + (rim_color[1] - base_color[1] as f32) * rim_mix).round() as u8,
                    (base_color[2] as f32 + (rim_color[2] - base_color[2] as f32) * rim_mix).round() as u8,
                ];
                frame[y][x] = Some(Cell { character, color });
            }
        }

        frame
    }
}

impl Default for Ton618 {
    fn default() -> Self {
        Self::new()
    }
}

impl Animation for Ton618 {
    fn resize(&mut self, width: usize, height: usize) {
        let width = width.max(1);
        let height = height.max(1);
        if self.width != width || self.height != height {
            self.width = width;
            self.height = height;
            self.cpu_paths.clear();
        }
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        let aspect = aspect.clamp(0.25, 1.0);
        if (self.cell_aspect - aspect).abs() > 0.0001 {
            self.cell_aspect = aspect;
            self.cpu_paths.clear();
        }
    }

    fn cell_size_scale(&self) -> f32 {
        // Dense character grid: TON 618 is deliberately finer than other worlds.
        0.72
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
        self.advance(delta);
        if frame.len() != self.height || self.gpu.is_none() {
            frame.resize_with(self.height, Vec::new);
        }
        for row in frame.iter_mut() {
            row.resize_with(self.width, || None);
            row.fill(None);
        }

        if self.gpu.is_none() {
            self.gpu = Some(Ton618Gpu::new());
        }
        self.gpu
            .as_mut()
            .expect("TON 618 GPU renderer was initialized")
            .update_frame(self.width, self.height, self.time, self.cell_aspect);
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
