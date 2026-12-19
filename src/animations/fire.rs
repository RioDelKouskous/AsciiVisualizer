//! NEXUS / FIRE — irregular flame tongues with a continuous ember bed.
//!
//! The simulation is deliberately column-driven: every horizontal column has
//! a minimum flame body, while several moving waveforms and smooth hash noise
//! create taller tongues. This avoids the broken/cropped-looking gaps that can
//! appear when heat diffusion randomly starves a section of the base.

use crate::engine::{Animation, Cell, Frame, Glow};

pub struct Fire {
    width: usize,
    height: usize,
    time: f32,
    tick: u32,
    flame_heights: Vec<f32>,
    column_flicker: Vec<f32>,
    glows: Vec<Glow>,
}

impl Fire {
    pub fn new(width: usize, height: usize) -> Self {
        let mut fire = Self {
            width: 1,
            height: 1,
            time: 0.0,
            tick: 0,
            flame_heights: Vec::new(),
            column_flicker: Vec::new(),
            glows: Vec::with_capacity(4),
        };
        fire.resize(width, height);
        fire
    }

    /// Stable integer hash mapped to 0..1. No RNG state or heap work per cell.
    #[inline]
    fn hash01(x: u32, y: u32, tick: u32, salt: u32) -> f32 {
        let mut n = x.wrapping_mul(374_761_393)
            ^ y.wrapping_mul(668_265_263)
            ^ tick.wrapping_mul(2_246_822_519)
            ^ salt.wrapping_mul(1_274_126_177);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        (n & 0x00ff_ffff) as f32 / 16_777_215.0
    }

    /// Smooth one-dimensional value noise, used only once per screen column.
    #[inline]
    fn smooth_noise(x: f32, tick: u32, salt: u32) -> f32 {
        let cell = x.floor();
        let index = cell as i32;
        let t = x - cell;
        let smooth = t * t * (3.0 - 2.0 * t);
        let a = Self::hash01(index as u32, 0, tick, salt);
        let b = Self::hash01(index.wrapping_add(1) as u32, 0, tick, salt);
        a + (b - a) * smooth
    }

    #[inline]
    fn fire_color(heat: f32) -> [u8; 3] {
        let h = heat.clamp(0.0, 1.0);
        if h < 0.24 {
            let t = h / 0.24;
            [110 + (110.0 * t) as u8, (7.0 + 18.0 * t) as u8, 2]
        } else if h < 0.52 {
            let t = (h - 0.24) / 0.28;
            [220 + (35.0 * t) as u8, (25.0 + 76.0 * t) as u8, 3]
        } else if h < 0.80 {
            let t = (h - 0.52) / 0.28;
            [255, (101.0 + 116.0 * t) as u8, (3.0 + 34.0 * t) as u8]
        } else {
            let t = (h - 0.80) / 0.20;
            [255, 217 + (34.0 * t) as u8, 37 + (185.0 * t) as u8]
        }
    }

    #[inline]
    fn flame_character(heat: f32, grain: f32) -> char {
        // Tips stay light and fine; the dense lower body gets broader glyphs.
        if heat > 0.91 && grain > 0.55 {
            '@'
        } else if heat > 0.78 {
            '#'
        } else if heat > 0.62 {
            '*'
        } else if heat > 0.45 {
            '+'
        } else if heat > 0.30 {
            '='
        } else if grain > 0.62 {
            '~'
        } else {
            '.'
        }
    }
}

impl Animation for Fire {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.flame_heights = vec![0.0; self.width];
        self.column_flicker = vec![0.0; self.width];
        self.glows.clear();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.08);
        self.time = (self.time + dt).rem_euclid(100_000.0);
        // Separate slow shape movement from fast surface flicker.
        self.tick = (self.time * 24.0) as u32;

        let w = self.width;
        let h = self.height;
        let bottom = h - 1;
        let active_height = ((h as f32 * 0.53).ceil() as usize).max(1).min(h);
        let render_top = h.saturating_sub(active_height);
        let max_flame_height = active_height as f32;
        let min_flame_height = (h as f32 * 0.19).max(1.0).min(max_flame_height);

        // Each column receives a smoothly changing height. The baseline is
        // intentionally non-zero across the entire width, keeping the fire
        // connected even when the taller tongues flicker independently.
        for x in 0..w {
            let u = if w <= 1 { 0.5 } else { x as f32 / (w - 1) as f32 };
            let xf = x as f32;

            let broad = Self::smooth_noise(xf / 10.0, self.tick / 5, 17);
            let medium = Self::smooth_noise(xf / 4.0, self.tick / 3, 43);
            let fine = Self::hash01(x as u32, 9, self.tick / 2, 71);

            // Overlapping moving ridges make separate tongues with unequal
            // widths and heights, rather than a repeating flat wall.
            let ridge = 0.50
                + 0.22 * (u * std::f32::consts::TAU * 4.3 - self.time * 0.73).sin()
                + 0.15 * (u * std::f32::consts::TAU * 8.1 + self.time * 0.51 + 1.2).sin()
                + 0.08 * (u * std::f32::consts::TAU * 13.7 - self.time * 0.34 + 2.1).cos();
            let ridge = ridge.clamp(0.08, 0.92);
            let irregularity = (broad - 0.5) * 0.13
                + (medium - 0.5) * 0.075
                + (fine - 0.5) * 0.045;

            // Around 20% of the viewport stays as a continuous body; peaks
            // rise to roughly 48–53%, with a little headroom for the sparks.
            let height_ratio = (0.205 + ridge * 0.265 + irregularity).clamp(0.19, 0.52);
            let target = (h as f32 * height_ratio)
                .clamp(min_flame_height, max_flame_height);
            let previous = self.flame_heights[x];
            let response = (dt * if target > previous { 7.5 } else { 5.2 }).clamp(0.0, 1.0);
            self.flame_heights[x] = if previous <= 0.0 {
                target
            } else {
                previous + (target - previous) * response
            };
            // Precompute this once per column instead of evaluating sin() for
            // every individual cell in the flame body.
            self.column_flicker[x] = (self.time * 2.0 + xf * 0.19).sin() * 0.025;
        }

        let mut frame = vec![vec![None; w]; h];

        // Draw the body from the base upward. Since every column has a minimum
        // height, the bottom band cannot split into two disconnected halves.
        for y in render_top..h {
            let row_distance = (bottom - y) as f32;
            let row = &mut frame[y];

            for x in 0..w {
                let tip_height = self.flame_heights[x].max(1.0);
                let position = row_distance / tip_height;
                if position > 1.0 {
                    continue;
                }

                let grain = Self::hash01(x as u32, y as u32, self.tick / 2, 101);
                let flutter = (grain - 0.5) * (0.07 + position * 0.10);
                // Heat falls toward the tip. A little turbulence changes the
                // contour without punching holes through the middle of the fire.
                let body = (1.0 - position).clamp(0.0, 1.0);
                // A cheap smooth curve keeps the flame core full without powf()
                // in the inner render loop.
                let body_shape = body.sqrt() * 0.62 + body * 0.38;
                let heat = (0.22 + body_shape * 0.76 + self.column_flicker[x] + flutter)
                    .clamp(0.12, 1.0);

                // Only the very top edge is allowed to break into wisps.
                if position > 0.88 && grain < (position - 0.88) * 0.42 {
                    continue;
                }

                row[x] = Some(Cell {
                    character: Self::flame_character(heat, grain),
                    color: Self::fire_color(heat),
                });
            }
        }

        // A narrow, hot ember line anchors the flames visually across the base.
        if h > 0 {
            for x in 0..w {
                let grain = Self::hash01(x as u32, 211, self.tick / 2, 127);
                let color = if grain > 0.82 {
                    [255, 235, 150]
                } else if grain > 0.48 {
                    [255, 164, 45]
                } else {
                    [219, 64, 13]
                };
                frame[bottom][x] = Some(Cell {
                    character: if grain > 0.88 { '*' } else if grain > 0.35 { '=' } else { '-' },
                    color,
                });
            }
        }

        // A small number of deterministic sparks rise above the main flame.
        // Their positions are calculated directly, avoiding particle updates.
        let spark_count = (w / 8).clamp(3, 20);
        let spark_span = (h as f32 * 0.36).max(1.0);
        for i in 0..spark_count {
            let seed = Self::hash01(i as u32, 313, 0, 149);
            let speed = 0.20 + seed * 0.22;
            let phase = (self.time * speed + seed * 1.71 + i as f32 * 0.137).rem_euclid(1.0);
            let drift = (self.time * (0.65 + seed) + i as f32 * 1.7).sin()
                * (w as f32 * 0.012).max(1.0);
            let base_x = seed * w as f32;
            let x = (base_x + drift).round().clamp(0.0, (w - 1) as f32) as usize;
            let y = bottom.saturating_sub((phase * spark_span) as usize);

            if y < render_top && y < h {
                continue;
            }
            if y < h && frame[y][x].is_none() {
                frame[y][x] = Some(Cell {
                    character: if i % 4 == 0 { '*' } else { '.' },
                    color: [255, 220, 132],
                });
            }
        }

        // Restrained warm bloom at the base: enough to add depth, not enough
        // to wash out the ASCII texture or make the environment look oversized.
        self.glows.clear();
        for i in 0..4 {
            let fraction = 0.12 + i as f32 * 0.255;
            let pulse = 0.5 + 0.5 * (self.time * (0.9 + i as f32 * 0.12) + i as f32).sin();
            self.glows.push(Glow {
                x: w as f32 * fraction,
                y: h as f32 * 0.91,
                radius: (h as f32 * 0.075).max(1.5),
                color: [255, 76 + (pulse * 38.0) as u8, 15],
                intensity: 0.10 + pulse * 0.045,
            });
        }

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
