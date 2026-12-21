use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};

struct Star {
    x: f32,
    y: f32,
    brightness: f32,
    phase: f32,
}

pub struct Singularity {
    width: usize,
    height: usize,
    time: f32,
    stars: Vec<Star>,
    glows: Vec<Glow>,

    // One particle travels against the apparent flow of the accretion disk.
    anomaly_angle: f32,

    // The trigger is deliberately limited to a small area at the exact centre.
    interaction_enabled: bool,
    center_hold_qualifying: bool,
    center_hold_time: f32,
    collapse_active: bool,
    collapse_elapsed: f32,
    audio_stop_request: bool,
    singularity_record_unlock_request: bool,
    exit_request_sent: bool,
}

impl Singularity {
    const CELL_ASPECT: f32 = 0.5;
    const CENTER_HOLD_SECONDS: f32 = 2.15;

    pub fn new(width: usize, height: usize) -> Self {
        let mut rng = rand::rng();
        let settings = crate::settings::load();
        let mut singularity = Self {
            width,
            height,
            time: 0.0,
            stars: Vec::new(),
            glows: Vec::new(),
            anomaly_angle: rng.random_range(0.0_f32..std::f32::consts::TAU),
            interaction_enabled: !settings.archive_singularity_record_unlocked
                || settings.singularity_black_hole_enabled,
            center_hold_qualifying: false,
            center_hold_time: 0.0,
            collapse_active: false,
            collapse_elapsed: 0.0,
            audio_stop_request: false,
            singularity_record_unlock_request: false,
            exit_request_sent: false,
        };

        singularity.create_stars();
        singularity
    }

    fn create_stars(&mut self) {
        let mut rng = rand::rng();

        self.stars = (0..110)
            .map(|_| Star {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.0..self.height.max(1) as f32),
                brightness: rng.random_range(0.25..0.9),
                phase: rng.random_range(0.0..6.28),
            })
            .collect();
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn smoothstep(edge_a: f32, edge_b: f32, value: f32) -> f32 {
        let t = ((value - edge_a) / (edge_b - edge_a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn disk_color(heat: f32, angle: f32, time: f32) -> [u8; 3] {
        let wave_a = (angle * 4.0 - time * 1.3).sin() * 0.5 + 0.5;
        let wave_b = (angle * 9.0 + time * 0.8).sin() * 0.5 + 0.5;
        let wave_c = (angle * 17.0 - time * 1.9).cos() * 0.5 + 0.5;
        let turbulence = wave_a * 0.45 + wave_b * 0.35 + wave_c * 0.20;
        let heat = (heat + (turbulence - 0.5) * 0.10).clamp(0.0, 1.0);

        let outer = [105, 20, 9];
        let orange = [255, 82, 17];
        let gold = [255, 177, 69];
        let hot = [255, 232, 185];

        let mut color = Self::mix(outer, orange, Self::smoothstep(0.0, 0.72, heat));
        color = Self::mix(color, gold, Self::smoothstep(0.38, 0.94, heat) * 0.88);
        Self::mix(color, hot, Self::smoothstep(0.86, 1.0, heat) * 0.42)
    }

    fn draw_disk(
        frame: &mut Frame,
        glows: &mut Vec<Glow>,
        width: usize,
        height: usize,
        time: f32,
        front: bool,
        collapse_scale: f32,
    ) {
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;
        if scale < 1.0 {
            return;
        }

        let collapse_scale = collapse_scale.clamp(0.018, 1.0);
        let tilt: f32 = 0.17;
        let cos_t = tilt.cos();
        let sin_t = tilt.sin();
        let max_x = width as f32 * Self::CELL_ASPECT / (2.0 * scale);
        let extent = max_x * 0.94;
        if extent <= 0.0 {
            return;
        }

        for y in 0..height {
            for x in 0..width {
                // Dividing by collapse_scale contracts the disk toward the centre.
                let nx = (x as f32 - cx) * Self::CELL_ASPECT / scale / collapse_scale;
                let ny = (y as f32 - cy) / scale / collapse_scale;
                let local_x = nx * cos_t + ny * sin_t;
                let local_y = -nx * sin_t + ny * cos_t;
                let u = local_x / extent;
                let abs_u = u.abs();
                if abs_u >= 1.0 {
                    continue;
                }

                let join = Self::smoothstep(0.62, 0.99, abs_u);
                let bend = (-((u / 0.43).powi(2))).exp();
                let centerline = if front {
                    0.0
                } else {
                    (0.14 + 0.42 * bend) * (1.0 - join * 0.94)
                };
                let base_thickness = if front {
                    0.205
                } else {
                    0.125 + bend * 0.035 + join * 0.045
                };
                let taper = 1.0 - Self::smoothstep(0.84, 1.0, abs_u) * 0.85;
                let thickness = base_thickness * taper;
                let edge_noise = (local_x * 17.0 + time * 0.65).sin() * 0.012
                    + (local_x * 31.0 - time * 0.9).cos() * 0.008;
                let distance = (local_y.abs() - centerline).abs();
                let normalized_distance = (distance - edge_noise).max(0.0) / thickness;
                if normalized_distance >= 1.0 {
                    continue;
                }

                let heat = 1.0 - normalized_distance;
                let wave_a = (local_x * 19.0 - time * 1.8).sin()
                    * (local_y * 32.0 + time * 0.9).cos();
                let wave_b = (local_x * 37.0 + time * 1.25).sin()
                    * (local_y * 15.0 - time * 0.75).sin();
                let wave_c = (local_x * 8.0 + local_y * 23.0 - time * 0.55).cos();
                let wave_d = (local_x * 53.0 - time * 2.2 + (local_y * 9.0).sin()).sin();
                let turbulence = wave_a * 0.34 + wave_b * 0.25 + wave_c * 0.16 + wave_d * 0.25;
                let filament = ((local_x * 44.0 + local_y * 12.0 - time * 2.5
                    + turbulence * 2.0).sin()).powi(8);
                let inner_heat = (heat + filament * 0.22).clamp(0.0, 1.0);
                let mut brightness = 0.32 + heat * 0.57 + turbulence * 0.12 + filament * 0.13;
                if front {
                    brightness *= 1.16;
                } else {
                    brightness *= 0.88;
                }
                brightness *= (1.0 + u * 0.13).clamp(0.78, 1.18);
                let end_fade = 1.0 - Self::smoothstep(0.80, 1.0, abs_u);
                brightness = (brightness * end_fade).clamp(0.0, 1.0);
                if brightness < 0.025 {
                    continue;
                }

                let angle = local_y.atan2(local_x);
                let mut color = Self::disk_color(inner_heat, angle + turbulence * 0.12, time);
                let hot_mix = filament * heat * 0.48;
                color = Self::mix(color, [255, 224, 160], hot_mix);
                let outer_fade = Self::smoothstep(0.0, 0.32, heat);
                color = Self::mix([120, 25, 12], color, outer_fade);
                color = [
                    (color[0] as f32 * brightness).min(255.0) as u8,
                    (color[1] as f32 * brightness).min(255.0) as u8,
                    (color[2] as f32 * brightness).min(255.0) as u8,
                ];
                let characters = ['.', ':', '-', '=', '+', '*', '#', '@'];
                let index = (brightness * 7.0) as usize;
                frame[y][x] = Some(Cell {
                    character: characters[index.min(7)],
                    color,
                });
            }
        }

        let glow_step = (width / 16).max(1);
        for x in (0..width).step_by(glow_step) {
            let nx = (x as f32 - cx) * Self::CELL_ASPECT / scale;
            let u = (nx / cos_t) / extent;
            let abs_u = u.abs();
            if abs_u > 0.90 {
                continue;
            }
            let join = Self::smoothstep(0.62, 0.99, abs_u);
            let bend = (-((u / 0.43).powi(2))).exp();
            let centerline = if front {
                0.0
            } else {
                (0.14 + 0.42 * bend) * (1.0 - join * 0.94)
            };
            let fade = 1.0 - Self::smoothstep(0.55, 0.97, abs_u);
            let positions: &[f32] = if front { &[0.0] } else { &[-1.0, 1.0] };
            for &sign in positions {
                let local_x = u * extent;
                let local_y = sign * centerline;
                let screen_x = local_x * cos_t - local_y * sin_t;
                let screen_y = local_x * sin_t + local_y * cos_t;
                let glow_x = cx + screen_x * scale / Self::CELL_ASPECT * collapse_scale;
                let glow_y = cy + screen_y * scale * collapse_scale;
                glows.push(Glow {
                    x: glow_x,
                    y: glow_y,
                    radius: (if front { 7.0 } else { 6.0 }) * collapse_scale,
                    color: if front { [255, 165, 75] } else { [255, 105, 38] },
                    intensity: (if front { 0.88 } else { 0.72 }) * fade * collapse_scale,
                });
            }
        }
    }

    fn draw_photon_ring(
        frame: &mut Frame,
        glows: &mut Vec<Glow>,
        width: usize,
        height: usize,
        time: f32,
        collapse_scale: f32,
    ) {
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;
        if scale < 1.0 {
            return;
        }
        let radius = (0.405 + (time * 0.65).sin() * 0.002) * collapse_scale;
        for y in 0..height {
            for x in 0..width {
                let dx = (x as f32 - cx) * Self::CELL_ASPECT / scale;
                let dy = (y as f32 - cy) / scale;
                let distance = (dx * dx + dy * dy).sqrt();
                let difference = (distance - radius).abs();
                if difference > 0.045 * collapse_scale.max(0.08) {
                    continue;
                }
                let intensity = 1.0 - Self::smoothstep(
                    0.0,
                    0.045 * collapse_scale.max(0.08),
                    difference,
                );
                let color = Self::mix([25, 100, 160], [225, 250, 255], intensity.powf(0.65));
                frame[y][x] = Some(Cell {
                    character: if intensity > 0.78 { '@' } else if intensity > 0.42 { '*' } else { '.' },
                    color,
                });
            }
        }
        for i in 0..32 {
            let angle = i as f32 / 32.0 * std::f32::consts::TAU;
            let x = cx + angle.cos() * radius * scale / Self::CELL_ASPECT;
            let y = cy + angle.sin() * radius * scale;
            glows.push(Glow {
                x,
                y,
                radius: 3.8 * collapse_scale,
                color: [90, 190, 255],
                intensity: 0.62 * collapse_scale,
            });
        }
    }

    fn draw_event_horizon(frame: &mut Frame, width: usize, height: usize, collapse_scale: f32) {
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;
        if scale < 1.0 {
            return;
        }
        let radius = 0.365 * collapse_scale;
        for y in 0..height {
            for x in 0..width {
                let dx = (x as f32 - cx) * Self::CELL_ASPECT / scale;
                let dy = (y as f32 - cy) / scale;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance <= radius {
                    frame[y][x] = Some(Cell {
                        character: '█',
                        color: [0, 0, 0],
                    });
                }
            }
        }
    }

    fn draw_anomaly_particle(
        frame: &mut Frame,
        glows: &mut Vec<Glow>,
        width: usize,
        height: usize,
        angle: f32,
        hold_progress: f32,
        collapse_scale: f32,
    ) {
        if width == 0 || height == 0 {
            return;
        }
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;
        if scale < 1.0 {
            return;
        }

        // The small pale particle counter-orbits on the inner edge of the disk.
        // As the player holds the centre, its orbit tightens toward the singularity.
        let pull = hold_progress.clamp(0.0, 1.0).powf(1.7);
        let orbit = (0.50 * (1.0 - pull * 0.91)) * collapse_scale;
        let x = cx + angle.cos() * orbit * scale / Self::CELL_ASPECT;
        let y = cy + angle.sin() * orbit * 0.31 * scale;
        let xi = x.round() as isize;
        let yi = y.round() as isize;

        let trail_colors = [[74, 113, 143], [101, 153, 183], [151, 196, 218]];
        for (index, color) in trail_colors.iter().enumerate() {
            let trail_angle = angle + (index as f32 + 1.0) * 0.075;
            let trail_orbit = orbit + (index as f32 + 1.0) * 0.004;
            let tx = cx + trail_angle.cos() * trail_orbit * scale / Self::CELL_ASPECT;
            let ty = cy + trail_angle.sin() * trail_orbit * 0.31 * scale;
            let tx = tx.round() as isize;
            let ty = ty.round() as isize;
            if tx >= 0 && ty >= 0 && tx < width as isize && ty < height as isize {
                frame[ty as usize][tx as usize] = Some(Cell {
                    character: if index == 2 { ':' } else { '.' },
                    color: *color,
                });
            }
        }

        if xi >= 0 && yi >= 0 && xi < width as isize && yi < height as isize {
            frame[yi as usize][xi as usize] = Some(Cell {
                character: '*',
                color: [232, 246, 255],
            });
        }
        glows.push(Glow {
            x,
            y,
            radius: 2.8 * collapse_scale,
            color: [174, 218, 255],
            intensity: 0.68 * collapse_scale,
        });
    }

    fn fade_frame(frame: &mut Frame, amount: f32) {
        let amount = amount.clamp(0.0, 1.0);
        for row in frame.iter_mut() {
            for cell in row.iter_mut().flatten() {
                cell.color = [
                    (cell.color[0] as f32 * amount) as u8,
                    (cell.color[1] as f32 * amount) as u8,
                    (cell.color[2] as f32 * amount) as u8,
                ];
            }
        }
    }

    fn draw_final_point(&self, frame: &mut Frame) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        for row in frame.iter_mut() {
            row.fill(None);
        }
        let x = (self.width / 2).min(self.width - 1);
        let y = (self.height / 2).min(self.height - 1);
        frame[y][x] = Some(Cell {
            character: '·',
            color: [245, 245, 250],
        });
    }

    fn hold_progress(&self) -> f32 {
        (self.center_hold_time / Self::CENTER_HOLD_SECONDS).clamp(0.0, 1.0)
    }
}

impl Default for Singularity {
    fn default() -> Self {
        Self::new(80, 40)
    }
}

impl Animation for Singularity {
    fn handle_interaction(&mut self, input: Interaction) {
        self.center_hold_qualifying = false;
        if !self.interaction_enabled {
            self.center_hold_time = 0.0;
            return;
        }
        if self.collapse_active || self.exit_request_sent || !input.primary_down {
            return;
        }
        let Some([x, y]) = input.cursor else {
            self.center_hold_time = 0.0;
            return;
        };

        let scale = self.height as f32 * 0.5;
        if scale <= 0.0 {
            return;
        }
        let center_x = self.width as f32 * 0.5;
        let center_y = self.height as f32 * 0.5;
        let dx = (x - center_x) * Self::CELL_ASPECT / scale;
        let dy = (y - center_y) / scale;
        let distance = (dx * dx + dy * dy).sqrt();

        // Only a very small zone inside the event horizon counts as the centre.
        self.center_hold_qualifying = distance <= 0.10;
        if !self.center_hold_qualifying {
            self.center_hold_time = 0.0;
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.create_stars();
            self.center_hold_time = 0.0;
            self.center_hold_qualifying = false;
        }
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn blocks_escape(&self) -> bool {
        self.collapse_active
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.08);
        self.time += dt;

        if !self.collapse_active {
            if self.center_hold_qualifying {
                self.center_hold_time += dt;
            } else {
                self.center_hold_time = 0.0;
            }
            if self.center_hold_time >= Self::CENTER_HOLD_SECONDS {
                self.collapse_active = true;
                self.collapse_elapsed = 0.0;
                self.audio_stop_request = true;
            }
        } else {
            self.collapse_elapsed += dt;
        }

        let width = self.width;
        let height = self.height;
        let mut frame = vec![vec![None; width]; height];
        if width == 0 || height == 0 {
            return frame;
        }
        self.glows.clear();

        // The anomaly drifts opposite to the disk's apparent rotational flow.
        let hold_progress = if self.collapse_active { 1.0 } else { self.hold_progress() };
        let anomaly_speed = 1.28 + hold_progress * 3.8;
        self.anomaly_angle = (self.anomaly_angle - anomaly_speed * dt)
            .rem_euclid(std::f32::consts::TAU);

        let collapse_t = if self.collapse_active {
            (self.collapse_elapsed / 1.55).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let collapse_ease = collapse_t * collapse_t * (3.0 - 2.0 * collapse_t);
        let collapse_scale = 1.0 - collapse_ease * 0.985;
        let fade = if self.collapse_active {
            1.0 - Self::smoothstep(1.02, 1.88, self.collapse_elapsed)
        } else {
            1.0
        };

        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let star_pull = collapse_ease * 0.94;

        // Background stars are gradually drawn toward the centre as space folds.
        for star in &mut self.stars {
            star.phase += dt * 1.2;
            let twinkle = (star.phase.sin() * 0.5 + 0.5) * star.brightness;
            let x = cx + (star.x - cx) * (1.0 - star_pull);
            let y = cy + (star.y - cy) * (1.0 - star_pull);
            let x = x.round() as usize;
            let y = y.round() as usize;
            let visible = twinkle > 0.35 && fade > 0.025;
            if x < width && y < height && visible {
                let brightness = (twinkle * fade).clamp(0.0, 1.0);
                frame[y][x] = Some(Cell {
                    character: if brightness > 0.75 { '*' } else { '.' },
                    color: [
                        (125.0 * brightness) as u8,
                        (145.0 * brightness) as u8,
                        (175.0 * brightness) as u8,
                    ],
                });
            }
        }

        // Once the point appears, all environmental detail is gone.
        if self.collapse_active && self.collapse_elapsed >= 1.88 {
            self.glows.clear();
            self.draw_final_point(&mut frame);
            if self.collapse_elapsed >= 3.45 && !self.exit_request_sent {
                self.singularity_record_unlock_request = true;
                self.exit_request_sent = true;
            }
            return frame;
        }

        // 1. Rear disk: two curved, gravitationally lensed arcs.
        Self::draw_disk(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.time,
            false,
            collapse_scale,
        );

        // 2. Photon ring and its blue-white glow.
        Self::draw_photon_ring(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.time,
            collapse_scale,
        );

        // 3. Black event horizon masks the glow and rear disk.
        Self::draw_event_horizon(&mut frame, width, height, collapse_scale);

        // 4. Foreground disk crosses over the event horizon.
        Self::draw_disk(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.time,
            true,
            collapse_scale,
        );

        // 5. The counter-orbiting particle remains visible above the disk layers.
        Self::draw_anomaly_particle(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.anomaly_angle,
            hold_progress,
            collapse_scale,
        );

        if self.collapse_active {
            Self::fade_frame(&mut frame, fade);
            for glow in &mut self.glows {
                glow.intensity *= fade;
            }
        }

        frame
    }

    fn take_audio_stop_request(&mut self) -> bool {
        std::mem::take(&mut self.audio_stop_request)
    }

    fn take_singularity_record_unlock_request(&mut self) -> bool {
        std::mem::take(&mut self.singularity_record_unlock_request)
    }

    fn take_exit_to_library(&mut self) -> Option<bool> {
        if self.exit_request_sent {
            Some(false)
        } else {
            None
        }
    }
}
