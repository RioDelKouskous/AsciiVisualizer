
use crate::engine::{Animation, Cell, Frame, Glow};

struct Particle {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
    size: f32,
}

struct Jellyfish {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
    drift: f32,
    phase: f32,
    color: [u8; 3],
}

pub struct Abyss {
    width: usize,
    height: usize,
    time: f32,
    particles: Vec<Particle>,
    jellyfish: Vec<Jellyfish>,
    glows: Vec<Glow>,
}

impl Abyss {
    pub fn new(width: usize, height: usize) -> Self {
        let particles = (0..100)
            .map(|i| {
                let seed = i as f32;
                Particle {
                    x: seed * 37.17_f32.sin() * 0.5 + 0.5,
                    y: seed * 19.73_f32.cos() * 0.5 + 0.5,
                    speed: 0.025 + (seed * 0.71).sin().abs() * 0.07,
                    phase: seed * 2.31,
                    size: 0.5 + (seed * 1.17).sin().abs() * 1.5,
                }
            })
            .collect();

        let jellyfish = vec![
            Jellyfish {
                x: 0.20,
                y: 0.34,
                size: 1.0,
                speed: 0.20,
                drift: 0.035,
                phase: 0.0,
                color: [70, 220, 255],
            },
            Jellyfish {
                x: 0.73,
                y: 0.25,
                size: 0.78,
                speed: 0.16,
                drift: 0.025,
                phase: 2.1,
                color: [155, 115, 255],
            },
            Jellyfish {
                x: 0.48,
                y: 0.63,
                size: 1.25,
                speed: 0.13,
                drift: 0.045,
                phase: 4.2,
                color: [90, 235, 220],
            },
            Jellyfish {
                x: 0.88,
                y: 0.70,
                size: 0.65,
                speed: 0.18,
                drift: 0.03,
                phase: 1.3,
                color: [245, 135, 220],
            },
            Jellyfish {
                x: 0.12,
                y: 0.78,
                size: 0.58,
                speed: 0.15,
                drift: 0.025,
                phase: 3.4,
                color: [125, 160, 255],
            },
        ];

        Self {
            width,
            height,
            time: 0.0,
            particles,
            jellyfish,
            glows: Vec::new(),
        }
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if y < 0 || x < 0 {
            return;
        }

        let x = x as usize;
        let y = y as usize;

        if y < frame.len() && x < frame[y].len() {
            frame[y][x] = Some(Cell { character, color });
        }
    }

    fn scale_color(color: [u8; 3], amount: f32) -> [u8; 3] {
        [
            (color[0] as f32 * amount).clamp(0.0, 255.0) as u8,
            (color[1] as f32 * amount).clamp(0.0, 255.0) as u8,
            (color[2] as f32 * amount).clamp(0.0, 255.0) as u8,
        ]
    }

    fn draw_background(&self, frame: &mut Frame) {
        let height = self.height.max(1);
        let width = self.width.max(1);

        for y in 0..height {
            let depth = y as f32 / height as f32;

            let color = Self::mix(
                [8, 28, 54],
                [2, 8, 25],
                Self::smoothstep(0.0, 1.0, depth),
            );

            for x in 0..width {
                let wave = ((x as f32 * 0.045 + self.time * 0.12).sin()
                    + (y as f32 * 0.08 - self.time * 0.08).cos())
                    * 0.5;

                let variation = (wave * 2.0 + 2.0).max(0.0);

                let final_color = [
                    color[0],
                    color[1].saturating_add(variation as u8),
                    color[2].saturating_add((variation * 2.0) as u8),
                ];

                let character = if (x + y * 3) % 17 == 0 {
                    '·'
                } else if (x * 7 + y * 11) % 43 == 0 {
                    '.'
                } else {
                    ' '
                };

                Self::put(frame, x as i32, y as i32, character, final_color);
            }
        }
    }

    fn draw_light_rays(&self, frame: &mut Frame) {
        let width = self.width as f32;
        let height = self.height as f32;

        if width < 2.0 || height < 2.0 {
            return;
        }

        for ray in 0..5 {
            let origin = width * (0.12 + ray as f32 * 0.19);
            let sway = (self.time * 0.12 + ray as f32).sin() * 2.5;
            let spread = 0.08 + ray as f32 * 0.012;

            for y in 0..self.height {
                let depth = y as f32 / height;
                let x = origin + sway + depth * width * spread;

                let fade = (1.0 - depth).powf(1.7) * 0.65;
                if fade < 0.08 {
                    continue;
                }

                let color = [
                    (25.0 * fade) as u8,
                    (95.0 * fade) as u8,
                    (145.0 * fade) as u8,
                ];

                let character = if y % 3 == 0 { '╲' } else { ' ' };
                Self::put(frame, x as i32, y as i32, character, color);
            }
        }
    }

    fn draw_particles(&self, frame: &mut Frame) {
        let width = self.width as f32;
        let height = self.height as f32;

        for particle in &self.particles {
            let x = particle.x * width;
            let drift = (self.time * 0.25 + particle.phase).sin() * 1.2;

            let y = (particle.y * height - self.time * particle.speed * height)
                .rem_euclid(height.max(1.0));

            let twinkle =
                0.45 + 0.55 * (self.time * 1.3 + particle.phase).sin().abs();

            let brightness = twinkle * (0.55 + particle.size * 0.18);

            let color = [
                (45.0 * brightness) as u8,
                (150.0 * brightness) as u8,
                (205.0 * brightness) as u8,
            ];

            let character = if particle.size > 1.5 { '✦' } else { '·' };

            Self::put(
                frame,
                (x + drift) as i32,
                y as i32,
                character,
                color,
            );
        }
    }

    fn draw_jellyfish(&self, frame: &mut Frame, jelly: &Jellyfish) {
        let width = self.width as f32;
        let height = self.height as f32;

        let pulse = (self.time * jelly.speed * 3.0 + jelly.phase).sin();
        let bob = (self.time * jelly.speed + jelly.phase).sin() * 1.6;

        let center_x = jelly.x * width
            + (self.time * 0.12 + jelly.phase).sin() * jelly.drift * width;

        let center_y = jelly.y * height + bob;

        let bell_width = (3.0 * jelly.size * (1.0 + pulse * 0.10)).max(1.5);
        let bell_height = (2.0 * jelly.size).max(1.0);

        // Soft outer bell silhouette.
        for row in 0..=3 {
            let vertical = row as f32 / 3.0;
            let half_width = bell_width * (1.0 - vertical * 0.65);

            for offset in -(half_width.ceil() as i32)..=(half_width.ceil() as i32) {
                let normalized = offset as f32 / half_width.max(0.5);

                if normalized.abs() > 1.0 {
                    continue;
                }

                let edge = 1.0 - normalized.abs();
                let brightness = 0.35 + edge * 0.45 + pulse * 0.08;
                let color = Self::scale_color(jelly.color, brightness);

                let character = if row == 0 {
                    if offset.abs() <= 1 { '▄' } else { ' ' }
                } else if edge > 0.65 {
                    '▒'
                } else if edge > 0.25 {
                    '░'
                } else {
                    '·'
                };

                Self::put(
                    frame,
                    center_x as i32 + offset,
                    (center_y - bell_height + vertical * bell_height) as i32,
                    character,
                    color,
                );
            }
        }

        // Bright rim underneath the bell.
        let rim_y = center_y as i32;

        for offset in -(bell_width.ceil() as i32)..=(bell_width.ceil() as i32) {
            let edge = 1.0 - (offset as f32 / bell_width.max(0.5)).abs();

            if edge >= 0.0 {
                let brightness = 0.55 + edge * 0.45;

                Self::put(
                    frame,
                    center_x as i32 + offset,
                    rim_y,
                    '━',
                    Self::scale_color(jelly.color, brightness),
                );
            }
        }

        // Independent, gently swaying tentacles.
        let tentacle_count = 5;

        for tentacle in 0..tentacle_count {
            let anchor = (tentacle as f32 - 2.0) * jelly.size * 1.05;

            let length = (5.0
                + (tentacle as f32 * 1.7 + jelly.phase).sin().abs() * 3.0)
                * jelly.size;

            for segment in 1..=length as i32 {
                let progress = segment as f32 / length.max(1.0);

                let sway = (self.time * (0.8 + tentacle as f32 * 0.13)
                    + jelly.phase
                    + tentacle as f32 * 1.4
                    + progress * 2.5)
                    .sin()
                    * (0.7 + progress * 1.8)
                    * jelly.size;

                let x = center_x + anchor + sway;
                let y = center_y + segment as f32;

                let brightness = (0.75 - progress * 0.35).max(0.25);
                let color = Self::scale_color(jelly.color, brightness);

                let character = if segment % 3 == 0 { '∿' } else { '╎' };

                Self::put(frame, x as i32, y as i32, character, color);
            }
        }
    }

    fn draw_algae(&self, frame: &mut Frame) {
        let width = self.width as f32;
        let height = self.height as f32;

        if width < 4.0 || height < 5.0 {
            return;
        }

        // Several clusters of long, swaying seaweed.
        for cluster in 0..9 {
            let base_x = width * (cluster as f32 + 0.5) / 9.0;
            let base_y = height - 1.0;

            let length =
                height * (0.12 + (cluster as f32 * 1.73).sin().abs() * 0.12);

            for segment in 0..length as usize {
                let progress = segment as f32 / length.max(1.0);

                let sway = (self.time * (0.65 + cluster as f32 * 0.06)
                    + cluster as f32 * 1.8
                    + progress * 2.4)
                    .sin()
                    * (0.8 + progress * 2.0);

                let x = base_x + sway;
                let y = base_y - segment as f32;

                let color = Self::mix(
                    [5, 28, 23],
                    [24, 83, 53],
                    0.25 + progress * 0.35,
                );

                let character = if segment % 4 == 0 {
                    '⌁'
                } else if segment % 3 == 0 {
                    '╱'
                } else {
                    '│'
                };

                Self::put(frame, x as i32, y as i32, character, color);
            }
        }
    }

    fn draw_coral(&self, frame: &mut Frame) {
        let width = self.width as f32;
        let height = self.height as f32;

        if width < 12.0 || height < 8.0 {
            return;
        }

        // Three scattered reef formations.
        let reefs = [
            (0.08, 0.85, [35, 91, 91]),
            (0.89, 0.75, [75, 65, 112]),
            (0.57, 0.48, [35, 83, 88]),
        ];

        for (reef_index, (position, size, color)) in reefs.iter().enumerate() {
            let base_x = width * position;
            let base_y = height - 1.0;
            let branches = 5 + reef_index * 2;

            for branch in 0..branches {
                let direction = if branch % 2 == 0 { -1.0 } else { 1.0 };

                let branch_height =
                    (3.0 + (branch as f32 * 1.7).sin().abs() * 4.0) * size;

                let start_x =
                    base_x + (branch as f32 - branches as f32 / 2.0) * 1.1;

                for step in 0..branch_height as usize {
                    let progress = step as f32 / branch_height.max(1.0);

                    let x = start_x
                        + direction * progress * (1.0 + branch as f32 * 0.08);

                    let y = base_y - step as f32;

                    let brightness = 0.45 + progress * 0.4;
                    let branch_color = Self::scale_color(*color, brightness);

                    let character = if step == branch_height as usize - 1 {
                        if branch % 2 == 0 { '✧' } else { '·' }
                    } else if step % 3 == 0 {
                        '╱'
                    } else {
                        '│'
                    };

                    Self::put(
                        frame,
                        x as i32,
                        y as i32,
                        character,
                        branch_color,
                    );
                }
            }

            // A small, darker reef base.
            for offset in -3..=3 {
                Self::put(
                    frame,
                    base_x as i32 + offset,
                    base_y as i32,
                    '▄',
                    Self::scale_color(*color, 0.55),
                );
            }
        }
    }

    fn draw_sardines(&self, frame: &mut Frame) {
        let width = self.width as f32;
        let height = self.height as f32;

        if width < 15.0 || height < 10.0 {
            return;
        }

        // One small school appears occasionally, then disappears.
        let cycle = self.time.rem_euclid(48.0);

        let fade_in = Self::smoothstep(0.0, 2.0, cycle);
        let fade_out = 1.0 - Self::smoothstep(8.0, 11.0, cycle);
        let visibility = fade_in * fade_out;

        if visibility <= 0.01 {
            return;
        }

        let travel = (cycle / 11.0).clamp(0.0, 1.0);

        let direction = if (self.time / 48.0) as i32 % 2 == 0 {
            1.0
        } else {
            -1.0
        };

        let start_x = if direction > 0.0 {
            -5.0
        } else {
            width + 5.0
        };

        let center_x = start_x + direction * (width + 10.0) * travel;

        let center_y = height * 0.43
            + (self.time * 0.35).sin() * 1.5;

        // A compact, loose formation of small fish.
        let fish = [
            (-3.0, -1.0),
            (-1.0, -2.0),
            (1.0, -1.0),
            (3.0, -2.0),
            (-2.0, 1.0),
            (0.0, 2.0),
            (2.0, 1.0),
            (4.0, 0.0),
            (-4.0, 0.0),
            (0.0, -3.0),
        ];

        for (index, (offset_x, offset_y)) in fish.iter().enumerate() {
            let flutter = (self.time * 2.0 + index as f32).sin() * 0.35;

            let x = center_x + offset_x * 1.4 * direction;
            let y = center_y + offset_y + flutter;

            let brightness = visibility * (0.55 + (index % 3) as f32 * 0.12);

            let color = [
                (95.0 * brightness) as u8,
                (165.0 * brightness) as u8,
                (190.0 * brightness) as u8,
            ];

            let character = if direction > 0.0 { '›' } else { '‹' };

            Self::put(frame, x as i32, y as i32, character, color);
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();

        // Soft sunlight filtering down from the ocean surface.
        let width = self.width as f32;

        for i in 0..5 {
            let x = width * (0.08 + i as f32 * 0.21);

            self.glows.push(Glow {
                x: x + (self.time * 0.12 + i as f32).sin() * 1.5,
                y: -1.0,
                radius: 12.0 + (i % 2) as f32 * 3.0,
                color: [55, 155, 205],
                intensity: 0.10,
            });
        }

        // Jellyfish bioluminescence.
        for jelly in &self.jellyfish {
            let pulse = (self.time * jelly.speed * 3.0 + jelly.phase).sin();

            let x = jelly.x * self.width as f32
                + (self.time * 0.12 + jelly.phase).sin()
                    * jelly.drift
                    * self.width as f32;

            let y = jelly.y * self.height as f32
                + (self.time * jelly.speed + jelly.phase).sin() * 1.6;

            self.glows.push(Glow {
                x,
                y: y - 1.0,
                radius: 5.0 * jelly.size,
                color: jelly.color,
                intensity: 0.28 + (pulse + 1.0) * 0.10,
            });

            self.glows.push(Glow {
                x,
                y,
                radius: 2.5 * jelly.size,
                color: jelly.color,
                intensity: 0.45,
            });
        }
    }
}

impl Animation for Abyss {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.max(0.0);

        let mut frame = vec![vec![None; self.width]; self.height];

        self.draw_background(&mut frame);
        self.draw_light_rays(&mut frame);
        self.draw_particles(&mut frame);
        self.draw_sardines(&mut frame);

        for jelly in &self.jellyfish {
            self.draw_jellyfish(&mut frame, jelly);
        }

        self.draw_algae(&mut frame);
        self.draw_coral(&mut frame);

        self.update_glows();

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
