use crate::engine::{Animation, Cell, Frame, Glow};

pub struct DeadChannel {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
}

impl DeadChannel {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            glows: Vec::with_capacity(5),
        }
    }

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

    fn line(frame: &mut Frame, start: (f32, f32), end: (f32, f32), ch: char, color: [u8; 3]) {
        let (mut x0, mut y0) = (start.0.round() as i32, start.1.round() as i32);
        let (x1, y1) = (end.0.round() as i32, end.1.round() as i32);
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            Self::put(frame, x0, y0, ch, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice = 2 * err;
            if twice >= dy {
                err += dy;
                x0 += sx;
            }
            if twice <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn hash(x: i32, y: i32) -> f32 {
        let mut n = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        n as u32 as f32 / u32::MAX as f32
    }

    fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
        let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn beacon_level(&self) -> f32 {
        // A recognisable aviation-style double flash with a short dark pause.
        let phase = (self.time * 1.15).rem_euclid(1.0);
        if phase < 0.10 {
            1.0
        } else if phase < 0.17 {
            0.10
        } else if phase < 0.28 {
            0.88
        } else {
            0.16
        }
    }

    fn draw_sky(&self, frame: &mut Frame) {
        let h = self.height as f32;
        for y in 0..self.height {
            let vertical = y as f32 / h.max(1.0);
            for x in (0..self.width).step_by(2) {
                let noise = Self::hash(x as i32, y as i32);
                if noise > 0.994 {
                    Self::put(frame, x as i32, y as i32, '.', [94, 103, 121]);
                } else if noise > 0.976 && vertical < 0.60 {
                    Self::put(frame, x as i32, y as i32, ':', [46, 58, 76]);
                }
            }
        }

        // A weak moon is almost swallowed by the cloud cover.
        if self.width > 24 && self.height > 14 {
            let cx = (self.width as f32 * 0.19) as i32;
            let cy = (self.height as f32 * 0.18) as i32;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    if dx * dx + dy * dy <= 5 {
                        Self::put(frame, cx + dx, cy + dy, if dx.abs() + dy.abs() < 2 { 'O' } else { 'o' }, [126, 139, 151]);
                    }
                }
            }
        }

        // Low clouds drift across the moon and break the empty sky.
        for band in 0..4 {
            let y = self.height as f32 * (0.30 + band as f32 * 0.075)
                + (self.time * (0.10 + band as f32 * 0.025) + band as f32).sin() * 1.5;
            let drift = (self.time * (0.65 + band as f32 * 0.11) + band as f32 * 4.0)
                .rem_euclid(self.width as f32 + 24.0);
            let start = drift - 24.0;
            for step in 0..(self.width.min(90) + 24) {
                let x = start + step as f32;
                if x >= 0.0 && x < self.width as f32 && step % 2 == 0 {
                    Self::put(frame, x.round() as i32, y.round() as i32, '~', [32, 42, 57]);
                }
            }
        }
    }

    fn draw_distant_land(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let ridges = [
            (0.0, 0.69), (0.15, 0.65), (0.31, 0.68), (0.47, 0.63),
            (0.64, 0.67), (0.82, 0.64), (1.0, 0.68),
        ];
        for pair in ridges.windows(2) {
            Self::line(
                frame,
                (w * pair[0].0, h * pair[0].1),
                (w * pair[1].0, h * pair[1].1),
                '_',
                [31, 42, 56],
            );
        }

        // A few low, half-collapsed structures replace the repetitive skyline.
        for (i, fraction) in [0.075_f32, 0.285, 0.885].iter().enumerate() {
            let left = (w * *fraction) as i32;
            let width = (w * (0.038 + i as f32 * 0.006)).max(4.0) as i32;
            let height = (h * (0.045 + i as f32 * 0.012)).max(2.0) as i32;
            let base = (h * (0.685 + i as f32 * 0.008)) as i32;
            let top = base - height;

            for y in top..base {
                for x in left..(left + width) {
                    let edge = x == left || x == left + width - 1 || y == top;
                    if edge || (x + y + i as i32) % 4 == 0 {
                        Self::put(
                            frame,
                            x,
                            y,
                            if edge { '#' } else { ':' },
                            [31, 42, 55],
                        );
                    }
                }
            }
            Self::line(
                frame,
                ((left - 2) as f32, top as f32),
                ((left + width / 2) as f32, (top - 2) as f32),
                '/',
                [38, 49, 62],
            );
            Self::line(
                frame,
                ((left + width / 2) as f32, (top - 2) as f32),
                ((left + width + 2) as f32, top as f32),
                '\\',
                [38, 49, 62],
            );
        }

        // Sparse dead trees break the horizon without competing with the mast.
        for (i, fraction) in [0.205_f32, 0.405, 0.835].iter().enumerate() {
            let x = (w * *fraction) as i32;
            let base = (h * (0.695 + i as f32 * 0.006)) as i32;
            let height = (h * (0.075 + (i % 2) as f32 * 0.025)).max(3.0) as i32;
            Self::line(
                frame,
                (x as f32, base as f32),
                ((x - 1) as f32, (base - height) as f32),
                '|',
                [34, 45, 59],
            );
            Self::line(
                frame,
                ((x - 1) as f32, (base - height + 2) as f32),
                ((x - 5) as f32, (base - height + 5) as f32),
                '/',
                [34, 45, 59],
            );
            Self::line(
                frame,
                ((x - 1) as f32, (base - height + 3) as f32),
                ((x + 3) as f32, (base - height + 7) as f32),
                '\\',
                [34, 45, 59],
            );
        }
    }

    fn draw_fog(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for y in (self.height / 2)..self.height {
            let ny = y as f32 / h.max(1.0);
            let lower_bias = ((ny - 0.46) / 0.54).clamp(0.0, 1.0);

            for x in (0..self.width).step_by(2) {
                let nx = x as f32 / w.max(1.0);
                let drift = self.time * 0.075;
                let bank_a = (nx * 6.8 + ny * 2.2 - drift).sin();
                let bank_b = (nx * 11.2 - ny * 3.8 + drift * 0.72).cos();
                let bank_c = (nx * 3.1 + ny * 8.0 + drift * 0.43).sin();
                let density = (0.49
                    + bank_a * 0.19
                    + bank_b * 0.14
                    + bank_c * 0.08
                    + lower_bias * 0.19)
                    .clamp(0.0, 1.0);
                let coverage = Self::smoothstep(0.45, 0.77, density);

                if coverage > 0.025 {
                    let color = [
                        (23.0 + coverage * 27.0) as u8,
                        (33.0 + coverage * 31.0) as u8,
                        (49.0 + coverage * 37.0) as u8,
                    ];
                    let glyph = if coverage > 0.72 {
                        '~'
                    } else if coverage > 0.38 {
                        ':'
                    } else {
                        '.'
                    };
                    Self::put(frame, x as i32, y as i32, glyph, color);
                }
            }
        }
    }

    fn draw_tower(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if self.width < 14 || self.height < 12 {
            return;
        }
        let cx = w * 0.70;
        let top = h * 0.095;
        let base = h * 0.79;
        let span = (w * 0.115).max(5.0);
        let left_top = cx - span * 0.16;
        let right_top = cx + span * 0.16;
        let left_base = cx - span;
        let right_base = cx + span;
        let steel = [84, 96, 110];
        let steel_dark = [43, 53, 67];

        Self::line(frame, (left_base, base), (left_top, top), '/', steel);
        Self::line(frame, (right_base, base), (right_top, top), '\\', steel);
        Self::line(frame, (left_top, top), (right_top, top), '-', [127, 133, 143]);
        Self::line(frame, (cx, top - 6.0), (cx, top + 4.0), '|', [121, 127, 137]);

        for step in 1..10 {
            let t = step as f32 / 10.0;
            let y = top + (base - top) * t;
            let lx = left_top + (left_base - left_top) * t;
            let rx = right_top + (right_base - right_top) * t;
            Self::line(frame, (lx, y), (rx, y), '-', steel_dark);
            Self::line(frame, (lx, y), (rx - (rx - lx) * 0.22, y - (base - top) / 10.0), '/', steel);
            Self::line(frame, (rx, y), (lx + (rx - lx) * 0.22, y - (base - top) / 10.0), '\\', steel);
        }

        // Tiny service platforms and cables break up the bare mast.
        for fraction in [0.28_f32, 0.48, 0.67] {
            let y = top + (base - top) * fraction;
            let half = span * (0.16 + fraction * 0.84);
            Self::line(frame, (cx - half, y), (cx + half, y), '=', [71, 82, 96]);
            Self::line(frame, (cx - half * 0.8, y - 1.0), (cx - half * 0.8, y + 1.0), '|', [54, 65, 79]);
        }

        let level = self.beacon_level();
        let beacon_color = [
            (76.0 + level * 179.0) as u8,
            (4.0 + level * 24.0) as u8,
            (12.0 + level * 28.0) as u8,
        ];
        let beacon_x = cx.round() as i32;
        let beacon_y = (top - 7.0).round() as i32;
        Self::put(
            frame,
            beacon_x,
            beacon_y,
            if level > 0.72 { '@' } else if level > 0.30 { '*' } else { '.' },
            beacon_color,
        );
        let red_dim = [104, 22, 34];
        Self::put(frame, beacon_x - 1, beacon_y + 1, '.', red_dim);
        Self::put(frame, beacon_x + 1, beacon_y + 1, '.', red_dim);

        // A faint pair of radio arcs flickers around the beacon during each flash.
        if level > 0.70 {
            for radius in [2.0_f32, 4.0] {
                for step in 0..5 {
                    let t = step as f32 / 4.0;
                    let dy = -radius * (0.25 + t * 0.75);
                    let dx = radius * (1.0 - t * 0.55);
                    Self::put(frame, beacon_x - dx.round() as i32, beacon_y + dy.round() as i32, ')', [111, 28, 43]);
                    Self::put(frame, beacon_x + dx.round() as i32, beacon_y + dy.round() as i32, '(', [111, 28, 43]);
                }
            }
        }

        // Lower cross-brace warning lamps blink in sync with the red mast beacon.
        for (index, fraction) in [0.42_f32, 0.72].iter().enumerate() {
            let y = top + (base - top) * *fraction;
            let half = span * *fraction;
            let warning = if index == 0 { level } else { (level * 0.82 + 0.08).clamp(0.0, 1.0) };
            let lamp = [
                (45.0 + warning * 192.0) as u8,
                (3.0 + warning * 16.0) as u8,
                (12.0 + warning * 24.0) as u8,
            ];
            Self::put(frame, (cx - half).round() as i32, y.round() as i32, if warning > 0.3 { '*' } else { '.' }, lamp);
            Self::put(frame, (cx + half).round() as i32, y.round() as i32, if warning > 0.3 { '*' } else { '.' }, lamp);
        }
    }

    fn draw_station(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if self.width < 28 || self.height < 18 {
            return;
        }
        let left = (w * 0.48) as i32;
        let right = (w * 0.66) as i32;
        let top = (h * 0.70) as i32;
        let base = (h * 0.835) as i32;

        for y in top..base {
            for x in left..right {
                let edge = x == left || x == right - 1 || y == top || y == base - 1;
                let window = (x == left + 4 || x == right - 5) && y > top + 2 && y < base - 3;
                let ch = if edge { '#' } else if window { 'o' } else if (x + y) % 6 == 0 { ':' } else { '.' };
                let color = if edge { [72, 79, 91] } else if window { [151, 130, 99] } else { [27, 34, 46] };
                Self::put(frame, x, y, ch, color);
            }
        }

        Self::line(frame, ((left - 2) as f32, top as f32), (((left + right) / 2) as f32, (top - (h * 0.065) as i32) as f32), '/', [81, 88, 100]);
        Self::line(frame, (((left + right) / 2) as f32, (top - (h * 0.065) as i32) as f32), ((right + 2) as f32, top as f32), '\\', [81, 88, 100]);
        Self::line(frame, (left as f32, base as f32), ((right + 2) as f32, base as f32), '-', [52, 61, 74]);

        // Dish, feeder cable and an exterior flood lamp.
        let dish_x = right - 3;
        let dish_y = top - 3;
        Self::line(frame, ((dish_x - 3) as f32, (dish_y - 2) as f32), ((dish_x + 2) as f32, (dish_y + 1) as f32), '/', [121, 130, 144]);
        Self::line(frame, ((dish_x + 2) as f32, (dish_y + 1) as f32), ((dish_x - 1) as f32, (dish_y + 2) as f32), '\\', [95, 106, 120]);
        Self::line(frame, (dish_x as f32, (dish_y + 1) as f32), ((dish_x - 1) as f32, (dish_y + 6) as f32), '|', [79, 89, 103]);
        Self::put(frame, left + 2, top + 2, '*', [176, 147, 106]);
    }

    fn draw_power_lines(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let poles = [w * 0.12, w * 0.39, w * 0.91];
        for (i, px) in poles.iter().enumerate() {
            let base = h * (0.82 + (i as f32 * 0.005));
            let top = h * (0.54 + (i as f32 % 2.0) * 0.035);
            Self::line(frame, (*px, top), (*px, base), '|', [61, 69, 82]);
            Self::line(frame, (*px - 4.0, top + 2.0), (*px + 4.0, top + 2.0), '-', [71, 79, 91]);
            for offset in [-3.0_f32, 0.0, 3.0] {
                Self::line(frame, (*px + offset, top + 2.0), (*px + offset, top + 4.0), '|', [60, 68, 80]);
            }
        }
        Self::line(frame, (poles[0], h * 0.59), (poles[1], h * 0.62), '~', [52, 61, 75]);
        Self::line(frame, (poles[1], h * 0.62), (poles[2], h * 0.585), '~', [52, 61, 75]);
    }

    fn draw_fence_and_debris(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let y = (h * 0.865) as i32;

        // Only broken sections of the old perimeter fence remain visible.
        Self::line(frame, (0.0, y as f32), (w * 0.35, y as f32), '-', [49, 59, 73]);
        Self::line(frame, (w * 0.77, (y + 2) as f32), (w, (y + 2) as f32), '-', [45, 55, 68]);
        for x in (4..(self.width as i32 * 35 / 100).max(5)).step_by(12) {
            Self::line(frame, (x as f32, (y - 3) as f32), (x as f32, (y + 5) as f32), '|', [57, 68, 82]);
        }
        for x in ((self.width as i32 * 79 / 100)..self.width as i32).step_by(13) {
            Self::line(frame, (x as f32, (y - 2) as f32), (x as f32, (y + 5) as f32), '|', [53, 63, 77]);
        }

        // A few quiet fragments of old equipment sit half-buried in the grass.
        for i in 0..9 {
            let x = (w * (0.045 + i as f32 * 0.112)) as i32;
            let debris_y = (h * (0.915 + Self::hash(i * 31, 8) * 0.035)) as i32;
            let ch = ['.', ':', '/', '_'][(i as usize) % 4];
            Self::put(frame, x, debris_y, ch, [59, 68, 81]);
        }
        Self::line(frame, (w * 0.43, h * 0.96), (w * 0.63, h * 0.935), '_', [46, 55, 68]);
    }

    fn draw_signal_waves(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cycle = self.time.rem_euclid(10.0);
        let duration = 3.2;
        let cx = w * 0.70;
        let cy = h * 0.095;

        // Each ring has its own age and fades into the night before the next
        // broadcast cycle. No radius-based hard cutoff leaves a broken arc.
        for ring in 0..3 {
            let age = cycle - ring as f32 * 0.48;
            if age < 0.0 || age >= duration {
                continue;
            }

            let progress = age / duration;
            let fade_in = Self::smoothstep(0.0, 0.13, progress);
            let fade_out = 1.0 - Self::smoothstep(0.60, 1.0, progress);
            let opacity = fade_in * fade_out;
            if opacity < 0.012 {
                continue;
            }

            let radius = age * w * 0.082;
            for step in 0..=120 {
                let angle = std::f32::consts::PI * (step as f32 / 120.0);
                let x = cx + angle.cos() * radius;
                let y = cy - angle.sin() * radius * 0.34;
                if (0.0..w).contains(&x) && (0.0..h * 0.60).contains(&y) {
                    let color = [
                        (29.0 + opacity * 42.0) as u8,
                        (40.0 + opacity * 49.0) as u8,
                        (56.0 + opacity * 58.0) as u8,
                    ];
                    let glyph = if opacity > 0.58 { '·' } else { '.' };
                    Self::put(frame, x.round() as i32, y.round() as i32, glyph, color);
                }
            }
        }
    }

    fn draw_interference(&self, frame: &mut Frame) {
        let phase = self.time.rem_euclid(19.0);
        if phase > 1.15 {
            return;
        }
        let fade_in = Self::smoothstep(0.0, 0.16, phase);
        let fade_out = 1.0 - Self::smoothstep(0.70, 1.15, phase);
        let opacity = fade_in * fade_out;
        if opacity < 0.015 {
            return;
        }

        let band_y = (self.height as f32 * (0.27 + Self::hash(9, 17) * 0.25)) as i32;
        for x in 0..self.width {
            let n = Self::hash(x as i32, (phase * 62.0) as i32);
            if n > 0.20 {
                let ch = if n > 0.83 { '#' } else if n > 0.58 { ':' } else { '.' };
                let color = if n > 0.83 {
                    [
                        (30.0 + opacity * 94.0) as u8,
                        (42.0 + opacity * 102.0) as u8,
                        (58.0 + opacity * 112.0) as u8,
                    ]
                } else {
                    [
                        (25.0 + opacity * 51.0) as u8,
                        (36.0 + opacity * 57.0) as u8,
                        (52.0 + opacity * 66.0) as u8,
                    ]
                };
                Self::put(frame, x as i32, band_y + ((n * 5.0) as i32 - 2), ch, color);
            }
        }

        if self.width > 26 && self.height > 10 && phase < 0.86 {
            let message = "NO CARRIER";
            let start_x = (self.width as i32 - message.len() as i32) / 2;
            let y = (self.height as f32 * 0.34) as i32;
            let text_strength = opacity * (1.0 - Self::smoothstep(0.48, 0.86, phase));
            let color = [
                (38.0 + text_strength * 118.0) as u8,
                (49.0 + text_strength * 121.0) as u8,
                (65.0 + text_strength * 128.0) as u8,
            ];
            for (offset, ch) in message.chars().enumerate() {
                Self::put(frame, start_x + offset as i32, y, ch, color);
            }
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }
        let w = self.width as f32;
        let h = self.height as f32;
        let beacon = self.beacon_level();

        // Saturated red spill makes the antenna beacon visible against the cold sky.
        self.glows.push(Glow {
            x: w * 0.70,
            y: h * 0.095,
            radius: (w * (0.10 + beacon * 0.035)).max(5.0),
            color: [255, 24, 42],
            intensity: 0.12 + beacon * 0.34,
        });
        self.glows.push(Glow {
            x: w * 0.70,
            y: h * 0.095,
            radius: (h * 0.055).max(2.5),
            color: [255, 55, 62],
            intensity: 0.18 + beacon * 0.42,
        });
        self.glows.push(Glow {
            x: w * 0.57,
            y: h * 0.77,
            radius: (w * 0.09).max(4.0),
            color: [126, 143, 157],
            intensity: 0.045,
        });
        self.glows.push(Glow {
            x: w * 0.46,
            y: h * 0.72,
            radius: (w * 0.27).max(9.0),
            color: [81, 105, 132],
            intensity: 0.055,
        });
    }
}

impl Animation for DeadChannel {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.1);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        self.draw_sky(&mut frame);
        self.draw_distant_land(&mut frame);
        self.draw_fog(&mut frame);
        self.draw_power_lines(&mut frame);
        self.draw_tower(&mut frame);
        self.draw_station(&mut frame);
        self.draw_fence_and_debris(&mut frame);
        self.draw_signal_waves(&mut frame);
        self.draw_interference(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
