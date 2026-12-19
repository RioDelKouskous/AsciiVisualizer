//! NEXUS / WAVES
//!
//! A continuously flowing, layered ocean. Mouse clicks add expanding ripple
//! rings and holding the button emits smaller overlapping pulses. Moving the
//! pointer without pressing anything has no effect.

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};

#[derive(Clone, Copy)]
struct Ripple {
    x: f32,
    y: f32,
    radius: f32,
    life: f32,
    max_life: f32,
    speed: f32,
    strength: f32,
}

#[derive(Clone, Copy)]
struct Spray {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    brightness: f32,
}

pub struct Waves {
    width: usize,
    height: usize,
    time: f32,
    cursor: Option<[f32; 2]>,
    holding: bool,
    hold_emit_timer: f32,
    ripples: Vec<Ripple>,
    spray: Vec<Spray>,
    glows: Vec<Glow>,
}

impl Waves {
    pub fn new(width: usize, height: usize) -> Self {
        let mut waves = Self {
            width: 1,
            height: 1,
            time: 0.0,
            cursor: None,
            holding: false,
            hold_emit_timer: 0.0,
            ripples: Vec::with_capacity(32),
            spray: Vec::with_capacity(36),
            glows: Vec::with_capacity(10),
        };
        waves.resize(width, height);
        waves
    }

    #[inline]
    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    #[inline]
    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    #[inline]
    fn noise(x: usize, y: usize, seed: u32) -> f32 {
        let mut n = (x as u32).wrapping_mul(374_761_393)
            ^ (y as u32).wrapping_mul(668_265_263)
            ^ seed.wrapping_mul(2_246_822_519);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        (n & 0x00ff_ffff) as f32 / 16_777_215.0
    }

    fn add_ripple(&mut self, x: f32, y: f32, strength: f32, speed: f32, life: f32) {
        if self.ripples.len() >= 34 {
            self.ripples.remove(0);
        }
        self.ripples.push(Ripple {
            x,
            y,
            radius: 0.65,
            life,
            max_life: life,
            speed,
            strength,
        });
    }

    fn splash(&mut self, x: f32, y: f32, strength: f32) {
        self.add_ripple(x, y, strength, 12.5 + strength * 1.3, 2.65);
        self.add_ripple(x, y, strength * 0.66, 9.0 + strength * 0.7, 2.9);

        // A small fan of droplets gives a click a physical point of impact.
        // Their trajectories are deterministic and very cheap to update.
        for i in 0..12 {
            if self.spray.len() >= 42 {
                self.spray.remove(0);
            }
            let angle = i as f32 / 12.0 * std::f32::consts::TAU;
            let variation = 0.72 + ((i * 17 % 7) as f32 / 10.0);
            let speed = (2.0 + strength * 1.9) * variation;
            let life = 0.48 + (i % 4) as f32 * 0.105;
            self.spray.push(Spray {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 1.1,
                life,
                max_life: life,
                brightness: variation,
            });
        }
    }

    fn draw_ring(&self, frame: &mut Frame, ripple: &Ripple, scale: f32, fade: f32) {
        let radius_x = (ripple.radius * scale).max(0.5);
        let radius_y = radius_x * 0.48;
        let segments = ((radius_x * 5.0).ceil() as usize).clamp(24, 112);

        for i in 0..segments {
            let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
            let wobble = 1.0
                + (angle * 5.0 + self.time * 2.1 + ripple.strength).sin() * 0.025;
            let x = ripple.x + angle.cos() * radius_x * wobble;
            let y = ripple.y + angle.sin() * radius_y * wobble;

            let crest = (angle.sin().abs() * 0.35 + 0.65) * fade;
            let strength = ripple.strength.clamp(0.35, 2.2);
            let color = [
                (27.0 + 34.0 * crest * strength).clamp(0.0, 255.0) as u8,
                (92.0 + 132.0 * crest).clamp(0.0, 255.0) as u8,
                (132.0 + 116.0 * crest).clamp(0.0, 255.0) as u8,
            ];
            let character = if fade > 0.72 && i % 13 == 0 {
                '*'
            } else if i % 4 == 0 {
                '~'
            } else if i % 2 == 0 {
                '.'
            } else {
                ':'
            };

            Self::put(frame, x.round() as i32, y.round() as i32, character, color);
        }
    }

    fn make_ocean(width: usize, height: usize, time: f32) -> (Frame, Vec<Glow>) {
        // Rebuild the layered ocean from a time-varying phase. The three
        // surfaces drift at different speeds, while the texture currents and
        // light shafts move independently to keep the water feeling alive.
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let mut frame = vec![vec![None; width.max(1)]; height.max(1)];

        let mut far_surface = vec![0.0_f32; width.max(1)];
        let mut middle_surface = vec![0.0_f32; width.max(1)];
        let mut near_surface = vec![0.0_f32; width.max(1)];
        let mut flow_a = vec![0.0_f32; width.max(1)];
        let mut flow_b = vec![0.0_f32; width.max(1)];
        let mut vertical_a = vec![0.0_f32; height.max(1)];
        let mut vertical_b = vec![0.0_f32; height.max(1)];

        // Three broad swells use separate time scales, so the layers drift
        // independently instead of moving as one flat sheet.
        for x in 0..width.max(1) {
            let xf = x as f32;
            flow_a[x] = (xf * 0.105 - time * 0.82).sin();
            flow_b[x] = (xf * 0.047 + time * 0.49).cos();

            far_surface[x] = h * (
                0.305
                    + (xf * 0.047 - time * 0.43).sin() * 0.043
                    + (xf * 0.116 + 0.7 + time * 0.27).sin() * 0.013
            );
            middle_surface[x] = h * (
                0.545
                    + (xf * 0.035 + 1.7 - time * 0.34).sin() * 0.052
                    + (xf * 0.091 + time * 0.21).cos() * 0.018
            );
            near_surface[x] = h * (
                0.775
                    + (xf * 0.027 + 3.0 - time * 0.24).sin() * 0.058
                    + (xf * 0.078 + 0.8 + time * 0.37).sin() * 0.020
            );
        }

        for y in 0..height.max(1) {
            let yf = y as f32;
            vertical_a[y] = (yf * 0.19 + time * 0.29).sin();
            vertical_b[y] = (yf * 0.073 - time * 0.23).cos();
        }

        for x in 0..width.max(1) {
            let far = far_surface[x].round() as usize;
            let middle = middle_surface[x].round() as usize;
            let near = near_surface[x].round() as usize;

            for y in 0..height.max(1) {
                let yf = y as f32;

                // Calm blue haze above the distant waterline, with sparse
                // glints so the upper region never looks like an empty void.
                if y < far {
                    let n = Self::noise(x / 2, y / 2, 0);
                    if n > 0.958 {
                        let haze = (yf / h).clamp(0.0, 1.0);
                        let color = [
                            (16.0 + haze * 9.0) as u8,
                            (64.0 + haze * 35.0) as u8,
                            (91.0 + haze * 43.0) as u8,
                        ];
                        Self::put(
                            &mut frame,
                            x as i32,
                            y as i32,
                            if n > 0.989 { '*' } else { '.' },
                            color,
                        );
                    }
                    continue;
                }

                let (layer, surface, depth_end, top_color, deep_color) = if y >= near {
                    (2_usize, near_surface[x], h, [49, 190, 202], [4, 43, 76])
                } else if y >= middle {
                    (1_usize, middle_surface[x], near_surface[x], [43, 164, 190], [5, 58, 91])
                } else {
                    (0_usize, far_surface[x], middle_surface[x], [40, 139, 176], [7, 42, 75])
                };

                let band_depth = (depth_end - surface).max(2.0);
                let depth = ((yf - surface) / band_depth).clamp(0.0, 1.0);
                let horizontal = flow_a[x] * (0.58 + vertical_a[y] * 0.22)
                    + flow_b[x] * vertical_b[y] * 0.28;
                let cross_current = flow_b[x] * vertical_a[y] * 0.10;
                let shimmer = horizontal * 0.18 + cross_current;
                let crest_light = 1.0 - depth;
                let brightness = (0.25 + crest_light * crest_light * 0.47 + shimmer)
                    .clamp(0.08, 0.96);
                let color = Self::mix(deep_color, top_color, brightness);
                let foam = (1.0 - depth) * (0.58 + flow_a[x].abs() * 0.42)
                    + shimmer * 0.45;

                let character = if depth < 0.045 && foam > 0.61 {
                    if (x + y) % 5 == 0 { '^' } else { '~' }
                } else if depth < 0.15 && foam > 0.48 {
                    if (x + y) % 4 == 0 { '*' } else { '~' }
                } else if brightness > 0.70 {
                    if (x + y) % 3 == 0 { '=' } else { '+' }
                } else if brightness > 0.53 {
                    if (x + y + layer) % 4 == 0 { ':' } else { '-' }
                } else if brightness > 0.36 {
                    if (x * 3 + y + layer) % 5 == 0 { ';' } else { '.' }
                } else if Self::noise(x, y, 3) > 0.83 {
                    ','
                } else {
                    ' '
                };

                if character != ' ' {
                    Self::put(&mut frame, x as i32, y as i32, character, color);
                }
            }

            // Foreground waterline, followed by two receding crests. These
            // fixed silhouettes keep all three sheets of water recognizable.
            let next_x = (x + 1).min(width.max(1) - 1);
            let slope = (near_surface[next_x] - near_surface[x]).abs();
            let foam = (0.42 + flow_a[x].abs() * 0.30 + slope * 0.045).clamp(0.0, 1.0);
            Self::put(
                &mut frame,
                x as i32,
                near_surface[x].round() as i32,
                if foam > 0.70 { if x % 4 == 0 { '*' } else { '^' } } else { '~' },
                if foam > 0.70 { [178, 246, 239] } else { [75, 204, 213] },
            );

            for (layer, surface) in [(0_usize, far_surface[x]), (1_usize, middle_surface[x])] {
                let sy = surface.round() as i32;
                let n = Self::noise(x, layer + 5, 1);
                if n > 0.70 {
                    Self::put(
                        &mut frame,
                        x as i32,
                        sy,
                        if n > 0.93 { '*' } else { '~' },
                        if layer == 0 { [81, 169, 197] } else { [104, 215, 218] },
                    );
                }
                if n > 0.91 && sy > 1 {
                    Self::put(&mut frame, x as i32, sy - 1, '.', [105, 204, 215]);
                }
            }
        }

        // Four stationary shafts of filtered light descend from the surface.
        let ray_count = 4.min(width.max(1));
        for i in 0..ray_count {
            let base_x = width.max(1) as f32 * (i + 1) as f32 / (ray_count + 1) as f32;
            let drift = (time * 0.31 + i as f32 * 1.7).sin() * (w * 0.012).max(1.0);
            let x = (base_x + drift).round().clamp(0.0, (w - 1.0).max(0.0)) as usize;
            let start_y = near_surface[x].round() as usize;
            let ray_len = ((h * (0.13 + (i % 3) as f32 * 0.035)) as usize).max(2);
            for step in 1..ray_len {
                let y = start_y.saturating_add(step);
                if y >= height.max(1) || (step + i) % 3 != 0 {
                    continue;
                }
                let alpha = 1.0 - step as f32 / ray_len as f32;
                Self::put(
                    &mut frame,
                    x as i32,
                    y as i32,
                    if step % 2 == 0 { ':' } else { '.' },
                    [
                        (40.0 + alpha * 35.0) as u8,
                        (116.0 + alpha * 90.0) as u8,
                        (142.0 + alpha * 90.0) as u8,
                    ],
                );
            }
        }

        // Stationary underwater plankton and glints add depth without motion.
        for y in 0..height.max(1) {
            for x in (0..width.max(1)).step_by(3) {
                let n = Self::noise(x + 37, y + 71, 9);
                if n > 0.992 && y > (h * 0.42) as usize {
                    Self::put(
                        &mut frame,
                        x as i32,
                        y as i32,
                        if n > 0.997 { '*' } else { '.' },
                        [84, 162, 183],
                    );
                }
            }
        }

        let mut glows = Vec::with_capacity(4);
        for i in 0..4 {
            let x = (w * (0.12 + i as f32 * 0.245)).clamp(0.0, (w - 1.0).max(0.0));
            let xi = x.round() as usize;
            glows.push(Glow {
                x,
                y: near_surface[xi],
                radius: 2.5 + (i % 2) as f32 * 0.8,
                color: [43, 190, 209],
                intensity: 0.10,
            });
        }

        (frame, glows)
    }

    fn draw_effects(&mut self, frame: &mut Frame) {
        for ripple in &self.ripples {
            let fade = (ripple.life / ripple.max_life).clamp(0.0, 1.0);
            // Two offset-strength rings create a layered wavefront rather than
            // a single perfect circle. Both remain attached to the click point.
            self.draw_ring(frame, ripple, 1.0, fade);
            self.draw_ring(frame, ripple, 0.70, fade * 0.72);
        }

        for drop in &self.spray {
            let fade = (drop.life / drop.max_life).clamp(0.0, 1.0);
            let color = [
                (75.0 * fade * drop.brightness) as u8,
                (166.0 * fade * drop.brightness) as u8,
                (215.0 * fade) as u8,
            ];
            let character = if fade > 0.68 { '\'' } else { '.' };
            Self::put(frame, drop.x.round() as i32, drop.y.round() as i32, character, color);
        }

        // A few restrained bloom points make the strongest active rings feel
        // wet and luminous; the base ocean glows are rebuilt separately.
        for ripple in self.ripples.iter().rev().take(4) {
            let fade = (ripple.life / ripple.max_life).clamp(0.0, 1.0);
            self.glows.push(Glow {
                x: ripple.x,
                y: ripple.y,
                radius: 2.4 + ripple.strength * 1.2,
                color: [39, 153, 205],
                intensity: fade * 0.16 * ripple.strength.clamp(0.4, 1.4),
            });
        }
    }
}

impl Animation for Waves {
    fn handle_interaction(&mut self, input: Interaction) {
        self.cursor = input.cursor;
        self.holding = input.primary_down;

        if let Some([x, y]) = input.cursor {
            if input.primary_pressed {
                self.splash(x, y, 1.45);
                self.hold_emit_timer = 0.24;
            }

            if input.secondary_pressed {
                self.splash(x, y, 2.0);
                self.add_ripple(x, y, 0.9, 7.5, 3.1);
            }
        }

        if !self.holding {
            self.hold_emit_timer = 0.0;
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.ripples.clear();
        self.spray.clear();
        self.cursor = None;
        self.holding = false;
        self.hold_emit_timer = 0.0;
        self.glows.clear();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.08);

        // The ocean always flows. This is independent of pointer input; only
        // the additional ripple and spray effects require a click or hold.
        self.time += dt;
        let (mut frame, base_glows) = Self::make_ocean(self.width, self.height, self.time);
        self.glows = base_glows;

        // While the left mouse button is held, emit a stream of overlapping
        // small waves at the pointer. Pointer movement alone does nothing.
        if self.holding {
            if let Some([x, y]) = self.cursor {
                self.hold_emit_timer -= dt;
                if self.hold_emit_timer <= 0.0 {
                    self.add_ripple(x, y, 0.72, 10.0, 2.15);
                    self.hold_emit_timer = 0.245;
                }
            }
        }

        let active = !self.ripples.is_empty() || !self.spray.is_empty();
        if active {
            for ripple in &mut self.ripples {
                ripple.radius += ripple.speed * dt;
                ripple.life -= dt;
            }
            self.ripples.retain(|ripple| {
                ripple.life > 0.0 && ripple.radius < self.width.max(self.height) as f32 * 0.82
            });

            for drop in &mut self.spray {
                drop.x += drop.vx * dt;
                drop.y += drop.vy * dt;
                drop.vy -= 1.7 * dt;
                drop.life -= dt;
            }
            self.spray.retain(|drop| drop.life > 0.0);

            self.draw_effects(&mut frame);
        } else {
            // Keep the subtle, fixed crest glows even while idle.
            // The underlying ocean itself remains completely motionless.
        }

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
