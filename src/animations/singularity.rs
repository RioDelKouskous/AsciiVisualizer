
use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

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
}

impl Singularity {
    const CELL_ASPECT: f32 = 0.5;

    pub fn new(width: usize, height: usize) -> Self {
        let mut singularity = Self {
            width,
            height,
            time: 0.0,
            stars: Vec::new(),
            glows: Vec::new(),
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
        let t = ((value - edge_a) / (edge_b - edge_a))
            .clamp(0.0, 1.0);

        t * t * (3.0 - 2.0 * t)
    }

    // Continuous colour gradient:
    // dark red at the edges, orange in the middle,
    // and hot gold near the brightest part of the disk.
    fn disk_color(heat: f32, angle: f32, time: f32) -> [u8; 3] {
        let wave_a = (angle * 4.0 - time * 1.3).sin() * 0.5 + 0.5;
        let wave_b = (angle * 9.0 + time * 0.8).sin() * 0.5 + 0.5;
        let wave_c = (angle * 17.0 - time * 1.9).cos() * 0.5 + 0.5;

        let turbulence =
            wave_a * 0.45 + wave_b * 0.35 + wave_c * 0.20;

        let heat = (heat + (turbulence - 0.5) * 0.10)
            .clamp(0.0, 1.0);

        let outer = [105, 20, 9];
        let orange = [255, 82, 17];
        let gold = [255, 177, 69];
        let hot = [255, 232, 185];

        let mut color = Self::mix(
            outer,
            orange,
            Self::smoothstep(0.0, 0.72, heat),
        );

        color = Self::mix(
            color,
            gold,
            Self::smoothstep(0.38, 0.94, heat) * 0.88,
        );

        Self::mix(
            color,
            hot,
            Self::smoothstep(0.86, 1.0, heat) * 0.42,
        )
    }
    
    fn draw_disk(
        frame: &mut Frame,
        glows: &mut Vec<Glow>,
        width: usize,
        height: usize,
        time: f32,
        front: bool,
    ) {
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;

        if scale < 1.0 {
            return;
        }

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
                let nx =
                    (x as f32 - cx) * Self::CELL_ASPECT / scale;
                let ny = (y as f32 - cy) / scale;

                // Rotate into the disk's local coordinate system.
                let local_x = nx * cos_t + ny * sin_t;
                let local_y = -nx * sin_t + ny * cos_t;

                let u = local_x / extent;
                let abs_u = u.abs();

                if abs_u >= 1.0 {
                    continue;
                }

                // Join the rear arcs into the foreground band.
                let join = Self::smoothstep(0.62, 0.99, abs_u);
                let bend = (-((u / 0.43).powi(2))).exp();

                let centerline = if front {
                    0.0
                } else {
                    (0.14 + 0.42 * bend) * (1.0 - join * 0.94)
                };

                // Much thicker disk, with a little extra width near the joins.
                let base_thickness = if front {
                    0.205
                } else {
                    0.125 + bend * 0.035 + join * 0.045
                };

                let taper =
                    1.0 - Self::smoothstep(0.84, 1.0, abs_u) * 0.85;

                let thickness = base_thickness * taper;

                // Organic, moving irregularities along the disk edges.
                let edge_noise =
                    (local_x * 17.0 + time * 0.65).sin() * 0.012
                    + (local_x * 31.0 - time * 0.9).cos() * 0.008;

                let distance =
                    (local_y.abs() - centerline).abs();

                let normalized_distance =
                    (distance - edge_noise).max(0.0) / thickness;

                if normalized_distance >= 1.0 {
                    continue;
                }

                let heat = 1.0 - normalized_distance;

                // Several layers of turbulent motion.
                let wave_a =
                    (local_x * 19.0 - time * 1.8).sin()
                    * (local_y * 32.0 + time * 0.9).cos();

                let wave_b =
                    (local_x * 37.0 + time * 1.25).sin()
                    * (local_y * 15.0 - time * 0.75).sin();

                let wave_c =
                    (local_x * 8.0 + local_y * 23.0 - time * 0.55).cos();

                let wave_d =
                    (local_x * 53.0 - time * 2.2
                    + (local_y * 9.0).sin()).sin();

                let turbulence =
                    wave_a * 0.34
                    + wave_b * 0.25
                    + wave_c * 0.16
                    + wave_d * 0.25;

                // Bright, irregular filaments inside the disk.
                let filament = (
                    (local_x * 44.0
                    + local_y * 12.0
                    - time * 2.5
                    + turbulence * 2.0).sin()
                ).powi(8);

                let inner_heat = (heat + filament * 0.22)
                    .clamp(0.0, 1.0);

                let mut brightness =
                    0.32 + heat * 0.57 + turbulence * 0.12
                    + filament * 0.13;

                // The front side is more intense and visually dominant.
                if front {
                    brightness *= 1.16;
                } else {
                    brightness *= 0.88;
                }

                // Gentle asymmetry adds depth.
                brightness *=
                    (1.0 + u * 0.13).clamp(0.78, 1.18);

                let end_fade =
                    1.0 - Self::smoothstep(0.80, 1.0, abs_u);

                brightness =
                    (brightness * end_fade).clamp(0.0, 1.0);

                if brightness < 0.025 {
                    continue;
                }

                let angle = local_y.atan2(local_x);

                let mut color = Self::disk_color(
                    inner_heat,
                    angle + turbulence * 0.12,
                    time,
                );

                // Add hot golden-white filaments.
                let hot_mix = filament * heat * 0.48;

                color = Self::mix(
                    color,
                    [255, 224, 160],
                    hot_mix,
                );

                // Outer edge becomes darker and more reddish.
                let outer_fade =
                    Self::smoothstep(0.0, 0.32, heat);

                color = Self::mix(
                    [120, 25, 12],
                    color,
                    outer_fade,
                );

                color = [
                    (color[0] as f32 * brightness).min(255.0) as u8,
                    (color[1] as f32 * brightness).min(255.0) as u8,
                    (color[2] as f32 * brightness).min(255.0) as u8,
                ];

                let characters = [
                    '.', ':', '-', '=', '+', '*', '#', '@',
                ];

                let index = (brightness * 7.0) as usize;

                frame[y][x] = Some(Cell {
                    character: characters[index.min(7)],
                    color,
                });
            }
        }

        // Much stronger bloom, spread along the full disk.
        // Sampling remains limited to avoid excessive rendering cost.
        let glow_step = (width / 16).max(1);

        for x in (0..width).step_by(glow_step) {
            let nx =
                (x as f32 - cx) * Self::CELL_ASPECT / scale;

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

            let fade =
                1.0 - Self::smoothstep(0.55, 0.97, abs_u);

            let positions: &[f32] = if front {
                &[0.0]
            } else {
                &[-1.0, 1.0]
            };

            for &sign in positions {
                let local_x = u * extent;
                let local_y = sign * centerline;

                let screen_x =
                    local_x * cos_t - local_y * sin_t;

                let screen_y =
                    local_x * sin_t + local_y * cos_t;

                let glow_x =
                    cx + screen_x * scale / Self::CELL_ASPECT;

                let glow_y = cy + screen_y * scale;

                glows.push(Glow {
                    x: glow_x,
                    y: glow_y,
                    radius: if front { 7.0 } else { 6.0 },
                    color: if front {
                        [255, 165, 75]
                    } else {
                        [255, 105, 38]
                    },
                    intensity: if front {
                        0.88 * fade
                    } else {
                        0.72 * fade
                    },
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
    ) {
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;

        if scale < 1.0 {
            return;
        }

        let radius = 0.405 + (time * 0.65).sin() * 0.002;

        for y in 0..height {
            for x in 0..width {
                let dx =
                    (x as f32 - cx) * Self::CELL_ASPECT / scale;

                let dy = (y as f32 - cy) / scale;

                let distance = (dx * dx + dy * dy).sqrt();
                let difference = (distance - radius).abs();

                if difference > 0.045 {
                    continue;
                }

                let intensity =
                    1.0 - Self::smoothstep(0.0, 0.045, difference);

                let color = Self::mix(
                    [25, 100, 160],
                    [225, 250, 255],
                    intensity.powf(0.65),
                );

                frame[y][x] = Some(Cell {
                    character: if intensity > 0.78 {
                        '@'
                    } else if intensity > 0.42 {
                        '*'
                    } else {
                        '.'
                    },
                    color,
                });
            }
        }
        
        // Stronger blue-white bloom around the photon ring.
        for i in 0..32 {
            let angle =
                i as f32 / 32.0 * std::f32::consts::TAU;

            let x = cx
                + angle.cos() * radius * scale / Self::CELL_ASPECT;

            let y = cy
                + angle.sin() * radius * scale;

            glows.push(Glow {
                x,
                y,
                radius: 3.8,
                color: [90, 190, 255],
                intensity: 0.62,
            });
        }
    }

    fn draw_event_horizon(
        frame: &mut Frame,
        width: usize,
        height: usize,
    ) {
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let scale = height as f32 * 0.5;

        if scale < 1.0 {
            return;
        }

        let radius = 0.365;

        for y in 0..height {
            for x in 0..width {
                let dx =
                    (x as f32 - cx) * Self::CELL_ASPECT / scale;

                let dy = (y as f32 - cy) / scale;

                let distance = (dx * dx + dy * dy).sqrt();

                if distance <= radius {
                    // Solid black glyph masks the graphical bloom behind it.
                    frame[y][x] = Some(Cell {
                        character: '█',
                        color: [0, 0, 0],
                    });
                }
            }
        }
    }
}

impl Animation for Singularity {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.create_stars();
        }
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let width = self.width;
        let height = self.height;

        let mut frame = vec![vec![None; width]; height];

        if width == 0 || height == 0 {
            return frame;
        }

        self.glows.clear();

        // Background stars.
        for star in &mut self.stars {
            star.phase += delta * 1.2;

            let twinkle =
                (star.phase.sin() * 0.5 + 0.5) * star.brightness;

            let x = star.x as usize;
            let y = star.y as usize;

            if x < width && y < height && twinkle > 0.35 {
                frame[y][x] = Some(Cell {
                    character: if twinkle > 0.75 { '*' } else { '.' },
                    color: [125, 145, 175],
                });
            }
        }

        // 1. Rear disk: two curved, gravitationally lensed arcs.
        Self::draw_disk(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.time,
            false,
        );

        // 2. Photon ring and its blue-white glow.
        Self::draw_photon_ring(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.time,
        );

        // 3. Black event horizon masks the glow and rear disk.
        Self::draw_event_horizon(
            &mut frame,
            width,
            height,
        );

        // 4. Foreground disk crosses over the event horizon.
        Self::draw_disk(
            &mut frame,
            &mut self.glows,
            width,
            height,
            self.time,
            true,
        );

        frame
    }
}