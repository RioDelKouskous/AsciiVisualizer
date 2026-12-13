use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

pub struct Starfall {
    width: usize,
    height: usize,
    time: f32,
    stars: Vec<BackgroundStar>,
    meteors: Vec<Meteor>,
    spawn_timer: f32,

    // New graphical effects
    flashes: Vec<SpawnFlash>,
    glows: Vec<Glow>,
}

struct SpawnFlash {
    x: f32,
    y: f32,
    life: f32,
    max_life: f32,
}

struct BackgroundStar {
    x: usize,
    y: usize,
    brightness: f32,
    phase: f32,
}

struct Meteor {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    length: usize,
    large: bool,
    anomaly: bool,
}

impl Starfall {
    pub fn new(width: usize, height: usize) -> Self {
        let mut animation = Self {
            width,
            height,
            time: 0.0,
            stars: Vec::new(),
            meteors: Vec::new(),
            flashes: Vec::new(),
            glows: Vec::new(),
            spawn_timer: 3.0,
        };

        animation.create_stars();
        animation
    }

    fn create_stars(&mut self) {
        let mut rng = rand::rng();

        self.stars = (0..110)
            .map(|_| BackgroundStar {
                x: rng.random_range(0..self.width.max(1)),
                y: rng.random_range(0..self.height.max(1)),
                brightness: rng.random_range(0.35..0.9),
                phase: rng.random_range(0.0..6.28),
            })
            .collect();
    }

    fn sky_color(y: usize, height: usize, time: f32) -> [u8; 3] {
        let t = y as f32 / height.max(1) as f32;

        // Almost imperceptible atmospheric colour drift.
        let drift = (time * 0.035).sin() * 1.5;

        let top = [2.0, 3.0, 12.0];
        let bottom = [10.0, 16.0, 37.0];

        [
            (top[0] + (bottom[0] - top[0]) * t + drift * 0.2) as u8,
            (top[1] + (bottom[1] - top[1]) * t + drift * 0.5) as u8,
            (top[2] + (bottom[2] - top[2]) * t + drift) as u8,
        ]
    }
    
    
    fn galaxy_glow(
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        time: f32,
    ) -> [u8; 3] {
        let nx = x as f32 / width.max(1) as f32;
        let ny = y as f32 / height.max(1) as f32;

        // Wider, gently curved galactic band.
        let center = 0.64
            - nx * 0.30
            + (nx * 8.0).sin() * 0.018;

        let distance = (ny - center) / 0.24;

        // Wide atmospheric glow and bright inner band.
        let outer = (-distance * distance * 1.35).exp();
        let inner = (-distance * distance * 5.0).exp();

        // Irregular galactic clouds.
        let clouds = (
            0.85
            + 0.10 * (nx * 17.0 + ny * 13.0).sin()
            + 0.08 * (nx * 31.0 - ny * 27.0).sin()
            + 0.06 * (nx * 61.0 + ny * 43.0).sin()
        ).clamp(0.55, 1.10);

        // Subtle dust lane.
        let dust_center = center + (nx * 15.0).sin() * 0.012;
        let dust_distance = (ny - dust_center) / 0.035;
        let dust = 1.0 - 0.18
            * (-dust_distance * dust_distance * 2.0).exp();

        // Slow global breathing.
        let pulse = 0.96 + 0.04 * (time * 0.22).sin();

        let atmosphere = outer * clouds * dust * pulse;
        let bright_band = inner * clouds * dust * pulse;

        // Random-looking localized brightness events.
        // Each time window gets a different position and intensity.
        let cycle = (time / 6.0).floor();

        let seed_a = (cycle * 127.1).sin() * 43758.5453;
        let seed_b = (cycle * 269.5 + 17.0).sin() * 24634.6345;
        let seed_c = (cycle * 93.7 + 41.0).sin() * 56445.234;

        let random_a = seed_a.rem_euclid(1.0);
        let random_b = seed_b.rem_euclid(1.0);
        let random_c = seed_c.rem_euclid(1.0);

        let event_start = cycle * 6.0 + random_a * 3.0;
        let event_progress = (time - event_start) / 1.8;

        let event_pulse = if (0.0..1.0).contains(&event_progress) {
            (event_progress * std::f32::consts::PI).sin().powi(2)
        } else {
            0.0
        };

        // Random location along the central galactic band.
        let event_x = 0.25 + random_b * 0.50;
        let event_y = center + (random_c - 0.5) * 0.12;

        let dx = (nx - event_x) / 0.12;
        let dy = (ny - event_y) / 0.065;

        let event_area = (-(dx * dx + dy * dy) * 1.5).exp();

        let flare = event_pulse * event_area * random_c.mul_add(0.45, 0.55);

        // Main galactic core.
        let core_dx = (nx - 0.64) / 0.22;
        let core_dy = (ny - center) / 0.085;
        let core = (-(core_dx * core_dx + core_dy * core_dy) * 1.3).exp();

        [
            (atmosphere * 17.0
                + bright_band * 18.0
                + core * 15.0
                + flare * 32.0) as u8,

            (atmosphere * 20.0
                + bright_band * 27.0
                + core * 20.0
                + flare * 43.0) as u8,

            (atmosphere * 36.0
                + bright_band * 42.0
                + core * 28.0
                + flare * 60.0) as u8,
        ]
    }


    fn put_cell(
        frame: &mut Frame,
        x: isize,
        y: isize,
        width: usize,
        height: usize,
        character: char,
        color: [u8; 3],
    ) {
        if x >= 0 && y >= 0
            && x < width as isize
            && y < height as isize
        {
            frame[y as usize][x as usize] = Some(Cell {
                character,
                color,
            });
        }
    }

    fn draw_meteor(
        frame: &mut Frame,
        width: usize,
        height: usize,
        meteor: &Meteor,
    ) {
        let magnitude = (meteor.vx * meteor.vx + meteor.vy * meteor.vy)
            .sqrt()
            .max(0.001);

        let dx = meteor.vx / magnitude;
        let dy = meteor.vy / magnitude;

        let elapsed = meteor.max_life - meteor.life;

        let fade_in = (
            elapsed / if meteor.anomaly { 0.35 } else { 0.20 }
        ).clamp(0.0, 1.0);

        let fade_duration = if meteor.anomaly { 2.5 } else { 1.35 };

        let fade_out = (meteor.life / fade_duration).clamp(0.0, 1.0);
        let fade_out = fade_out * fade_out * (3.0 - 2.0 * fade_out);

        let envelope = fade_in * fade_out;

        // Draw the soft trail glow first.
        let glow_radius: isize = if meteor.anomaly {
            2
        } else if meteor.large {
            2
        } else {
            1
        };

        for i in 0..meteor.length {
            let trail_fade = 1.0 - i as f32 / meteor.length.max(1) as f32;
            let power = trail_fade * envelope;

            let px = meteor.x - dx * i as f32;
            let py = meteor.y - dy * i as f32;

            for side in -glow_radius..=glow_radius {
                if side == 0 {
                    continue;
                }

                let gx = (px - dy * side as f32).round() as isize;
                let gy = (py + dx * side as f32).round() as isize;

                let strength = power * if meteor.anomaly {
                    0.30
                } else if meteor.large {
                    0.45
                } else {
                    0.25
                };

                let color = if meteor.anomaly {
                    [
                        (strength * 110.0) as u8,
                        (strength * 155.0) as u8,
                        (strength * 210.0) as u8,
                    ]
                } else {
                    [
                        (strength * 150.0) as u8,
                        (strength * 195.0) as u8,
                        (strength * 255.0) as u8,
                    ]
                };

                Self::put_cell(
                    frame,
                    gx,
                    gy,
                    width,
                    height,
                    '·',
                    color,
                );
            }
        }

        // Draw the luminous trail itself.
        for i in 0..meteor.length {
            let trail_fade = 1.0 - i as f32 / meteor.length.max(1) as f32;
            let power = trail_fade * envelope;

            let x = (meteor.x - dx * i as f32).round() as isize;
            let y = (meteor.y - dy * i as f32).round() as isize;

            let character = if power < 0.08 {
                ' '
            } else if i == 0 {
                if meteor.large { '@' } else { '*' }
            } else if meteor.anomaly && i < 10 {
                '*'
            } else if meteor.anomaly && i < 25 {
                '+'
            } else if i < 3 {
                '*'
            } else if i < 8 {
                '+'
            } else {
                '.'
            };

            let color = if meteor.anomaly {
                [
                    (power * 110.0) as u8,
                    (power * 155.0) as u8,
                    (power * 210.0) as u8,
                ]
            } else {
                [
                    (power * 150.0) as u8,
                    (power * 195.0) as u8,
                    (power * 255.0) as u8,
                ]
            };

            Self::put_cell(
                frame,
                x,
                y,
                width,
                height,
                character,
                color,
            );
        }

        // Special four-point star for the secret anomaly.
        if meteor.anomaly {
            let x = meteor.x.round() as isize;
            let y = meteor.y.round() as isize;

            // White-hot center.
            Self::put_cell(
                frame, x, y, width, height,
                '@', [255, 255, 255],
            );

            // Four brilliant cardinal rays.
            for distance in 1..=3 {
                let brightness = 1.0 - distance as f32 * 0.17;

                let color = [
                    (255.0 * brightness) as u8,
                    (250.0 * brightness) as u8,
                    255,
                ];

                let character = if distance == 1 { '*' } else { '+' };

                Self::put_cell(frame, x + distance, y, width, height, character, color);
                Self::put_cell(frame, x - distance, y, width, height, character, color);
                Self::put_cell(frame, x, y + distance, width, height, character, color);
                Self::put_cell(frame, x, y - distance, width, height, character, color);
            }

            // Softer diagonal rays.
            for &(ox, oy) in &[
                (-1, -1), (1, -1), (-1, 1), (1, 1),
                (-2, -2), (2, -2), (-2, 2), (2, 2),
            ] {
                Self::put_cell(
                    frame,
                    x + ox,
                    y + oy,
                    width,
                    height,
                    '+',
                    [145, 205, 255],
                );
            }
        } else if meteor.large {
            // Normal large meteor halo.
            let x = meteor.x.round() as isize;
            let y = meteor.y.round() as isize;

            let halo_color = [
                (envelope * 115.0) as u8,
                (envelope * 155.0) as u8,
                (envelope * 255.0) as u8,
            ];

            for side in -2..=2 {
                if side == 0 {
                    continue;
                }

                Self::put_cell(
                    frame,
                    x + side,
                    y,
                    width,
                    height,
                    '+',
                    halo_color,
                );
            }
        }
    }

    
    fn spawn_meteor(&mut self) {
        let mut rng = rand::rng();

        // THE SECRET: one chance in 69.
        let anomaly = rng.random_range(0..69) == 0;

        let large = anomaly || rng.random_range(0..100) < 15;

        let (speed, length, lifetime) = if anomaly {
            (
                24.0,
                rng.random_range(45..66),
                10.0,
            )
        } else if large {
            (55.0, rng.random_range(20..34), 3.0)
        } else {
            (42.0, rng.random_range(7..13), 2.2)
        };

        let pi = std::f32::consts::PI;

        
        // Choose a random screen edge.
        let (x, y, angle) = match rng.random_range(0..4) {
            0 => (
                0.0,
                rng.random_range(0.0..self.height.max(1) as f32),
                rng.random_range(-0.45..0.45),
            ),

            1 => (
                self.width as f32 - 1.0,
                rng.random_range(0.0..self.height.max(1) as f32),
                rng.random_range(pi - 0.45..pi + 0.45),
            ),

            2 => (
                rng.random_range(0.0..self.width.max(1) as f32),
                0.0,
                rng.random_range(0.35..pi - 0.35),
            ),

            _ => (
                rng.random_range(0.0..self.width.max(1) as f32),
                self.height as f32 - 1.0,
                rng.random_range(-pi + 0.35..-0.35),
            ),
        };

        // Create the meteor.
        self.meteors.push(Meteor {
            x,
            y,
            vx: speed * angle.cos(),
            vy: speed * angle.sin(),
            life: lifetime,
            max_life: lifetime,
            length,
            large,
            anomaly,
        });

        // Bright flash at the meteor's entry point.
        self.flashes.push(SpawnFlash {
            x,
            y,
            life: if anomaly { 1.5 } else { 0.8 },
            max_life: if anomaly { 1.5 } else { 0.8 },
        });

        // Wait longer before spawning another large meteor.
        self.spawn_timer = if large {
            rng.random_range(9.0..16.0)
        } else {
            rng.random_range(3.0..7.0)
        };
    }
}


impl Animation for Starfall {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;

            self.create_stars();
            self.meteors.clear();
            self.flashes.clear();
            self.glows.clear();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let width = self.width;
        let height = self.height;

        let mut frame = vec![vec![None; width]; height];
        self.glows.clear();

        if width == 0 || height == 0 {
            return frame;
        }


        
        // Midnight sky with visible Milky Way dust and glow.
        for y in 0..height {
            for x in 0..width {
                let sky = Self::sky_color(y, height, self.time);
            
                let galaxy = Self::galaxy_glow(
                    x,
                    y,
                    width,
                    height,
                    self.time,
                );
            
                let color = [
                    sky[0].saturating_add(galaxy[0]),
                    sky[1].saturating_add(galaxy[1]),
                    sky[2].saturating_add(galaxy[2]),
                ];
            
                // Turn the galaxy's brightness into visible dust.
                let strength = galaxy[2];
            
                let character = if strength > 75 {
                    '·'
                } else if strength > 42 {
                    '.'
                } else {
                    ' '
                };
            
                frame[y][x] = Some(Cell {
                    character,
                    color,
                });
            }
        }



        // Stationary background stars with extremely subtle twinkling.
        for star in &mut self.stars {
            star.phase += delta * 0.35;

            let twinkle = star.phase.sin() * 0.045;
            let brightness = (star.brightness + twinkle).clamp(0.0, 1.0);

            let level = (brightness * 255.0) as u8;

            frame[star.y][star.x] = Some(Cell {
                character: if brightness > 0.78 { '*' } else { '.' },
                color: [
                    level.saturating_sub(15),
                    level.saturating_sub(5),
                    level,
                ],
            });
        }

        // Wait between shooting stars.
        self.spawn_timer -= delta;

        if self.spawn_timer <= 0.0 {
            self.spawn_meteor();
        }

        // Update and draw active meteors.
        for meteor in &mut self.meteors {
            meteor.x += meteor.vx * delta;
            meteor.y += meteor.vy * delta;
            meteor.life -= delta;

            Self::draw_meteor(
                &mut frame,
                width,
                height,
                meteor,
            );
        }

        self.meteors.retain(|meteor| {
            meteor.life > 0.0
                && meteor.x < width as f32 + 40.0
                && meteor.y < height as f32 + 40.0
        });

        // Update spawn flashes.
        for flash in &mut self.flashes {
            flash.life -= delta;
        
            let progress = 1.0 - flash.life / flash.max_life;
            let fade = (flash.life / flash.max_life).clamp(0.0, 1.0);
        
            self.glows.push(Glow {
                x: flash.x,
                y: flash.y,
                radius: 1.5 + progress * 4.0,
                color: [125, 170, 255],
                intensity: fade * (1.0 - progress * 0.25),
            });
        }

        self.flashes.retain(|flash| flash.life > 0.0);

        
        
        // Glow around active meteor heads and their trails.
        for meteor in &self.meteors {
            let fade_in = (
                (meteor.max_life - meteor.life)
                    / if meteor.anomaly { 0.35 } else { 0.22 }
            ).clamp(0.0, 1.0);
        
            let fade_duration = if meteor.anomaly { 2.5 } else { 1.35 };
        
            let fade_out = (meteor.life / fade_duration).clamp(0.0, 1.0);
            let fade_out = fade_out * fade_out * (3.0 - 2.0 * fade_out);
        
            let power = fade_in * fade_out;
        
            let color = if meteor.anomaly {
                [195, 230, 255]
            } else if meteor.large {
                [145, 185, 255]
            } else {
                [105, 155, 255]
            };
        
            // Main glow around the meteor head.
            self.glows.push(Glow {
                x: meteor.x,
                y: meteor.y,
                radius: if meteor.anomaly {
                    12.0
                } else if meteor.large {
                    3.8
                } else {
                    2.0
                },
                color,
                intensity: power * if meteor.anomaly {
                    3.0
                } else if meteor.large {
                    1.0
                } else {
                    0.65
                },
            });
        
            // Additional glow points along the trail.
            let magnitude = (
                meteor.vx * meteor.vx + meteor.vy * meteor.vy
            ).sqrt().max(0.001);
        
            let dx = meteor.vx / magnitude;
            let dy = meteor.vy / magnitude;
        
            let trail_points: &[f32] = if meteor.anomaly {
                &[8.0, 18.0, 30.0, 42.0, 54.0]
            } else {
                &[5.0, 11.0, 17.0]
            };
        
            for &i in trail_points {
                if i >= meteor.length as f32 {
                    continue;
                }
            
                let trail_fade = 1.0 - i / meteor.length as f32;
            
                self.glows.push(Glow {
                    x: meteor.x - dx * i,
                    y: meteor.y - dy * i,
                    radius: if meteor.anomaly { 2.0 } else if meteor.large { 1.8 } else { 1.0 },
                    color,
                    intensity: power * trail_fade * if meteor.anomaly {
                        0.25
                    } else {
                        0.35
                    },
                });
            }
        }


        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}