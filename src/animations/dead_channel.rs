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

    fn beacon_level(&self) -> f32 {
        let phase = (self.time * 1.22).rem_euclid(1.0);
        if phase < 0.16 {
            1.0
        } else if phase < 0.23 {
            0.18
        } else if phase < 0.34 {
            0.88
        } else {
            0.10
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
        let ridges = [(0.0, 0.69), (0.12, 0.64), (0.25, 0.68), (0.40, 0.62),
            (0.56, 0.67), (0.72, 0.63), (0.88, 0.67), (1.0, 0.64)];
        for pair in ridges.windows(2) {
            Self::line(frame, (w * pair[0].0, h * pair[0].1),
                (w * pair[1].0, h * pair[1].1), '_', [29, 38, 52]);
        }

        // Distant ruined buildings and dead trees give the horizon a silhouette.
        for i in 0..7 {
            let x = (w * (0.035 + i as f32 * 0.135)) as i32;
            let height = (h * (0.055 + Self::hash(i * 19, 51) * 0.065)).max(2.0) as i32;
            let base = (h * (0.68 + Self::hash(i * 37, 17) * 0.025)) as i32;
            for y in base - height..base {
                let broken = (x + y + i * 7).rem_euclid(5) == 0;
                Self::put(frame, x, y, if broken { ':' } else { '#' }, [29, 40, 54]);
                if i % 2 == 0 {
                    Self::put(frame, x + 1, y, '|', [24, 34, 47]);
                }
            }
            if i % 3 == 0 {
                Self::line(frame, ((x - 2) as f32, (base - height + 1) as f32),
                    ((x + 3) as f32, (base - height + 4) as f32), '/', [37, 48, 61]);
            }
        }

        for x in 0..self.width {
            let ny = 0.715 + (x as f32 / w.max(1.0) * 9.0).sin() * 0.016;
            let y = (h * ny) as i32;
            if Self::hash(x as i32, 127) > 0.80 {
                Self::put(frame, x as i32, y, '.', [52, 61, 72]);
            }
        }
    }

    fn draw_fog(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for y in (self.height / 2)..self.height {
            let ny = y as f32 / h.max(1.0);
            for x in (0..self.width).step_by(2) {
                let nx = x as f32 / w.max(1.0);
                let drift = self.time * 0.018;
                let bank_a = (nx * 8.0 + ny * 5.0 - drift).sin();
                let bank_b = (nx * 13.0 - ny * 7.0 + drift * 0.7).cos();
                let bank_c = (nx * 3.5 + ny * 13.0 + drift * 0.5).sin();
                let density = (bank_a * 0.36 + bank_b * 0.25 + bank_c * 0.20 + 0.19 * (ny - 0.5)).abs();
                if density > 0.47 && Self::hash(x as i32 / 2, y as i32 / 2) > 0.37 {
                    let color = if ny > 0.82 { [43, 51, 65] } else { [28, 38, 53] };
                    Self::put(frame, x as i32, y as i32,
                        if density > 0.76 { '~' } else if density > 0.61 { ':' } else { '.' }, color);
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
        let steel = [94, 103, 115];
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
        let beacon_color = if level > 0.5 { [255, 42, 51] } else { [125, 35, 45] };
        Self::put(frame, cx.round() as i32, (top - 7.0) as i32, if level > 0.5 { '@' } else { '*' }, beacon_color);
        Self::put(frame, (cx - 1.0) as i32, (top - 5.0) as i32, '.', [166, 45, 52]);
        Self::put(frame, (cx + 1.0) as i32, (top - 5.0) as i32, '.', [166, 45, 52]);

        // Red obstruction lights on the lower cross-braces.
        for fraction in [0.42_f32, 0.72] {
            let y = top + (base - top) * fraction;
            let half = span * fraction;
            Self::put(frame, (cx - half).round() as i32, y.round() as i32, '*', [204, 43, 51]);
            Self::put(frame, (cx + half).round() as i32, y.round() as i32, '*', [204, 43, 51]);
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
                let color = if edge { [72, 79, 91] } else if window { [203, 40, 52] } else { [27, 34, 46] };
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
        Self::put(frame, left + 2, top + 2, '*', [255, 58, 66]);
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
        Self::line(frame, (0.0, y as f32), (w, y as f32), '-', [54, 63, 76]);
        Self::line(frame, (0.0, (y + 3) as f32), (w, (y + 3) as f32), '-', [44, 53, 66]);
        for x in (3..self.width as i32).step_by(9) {
            Self::line(frame, (x as f32, (y - 4) as f32), (x as f32, (y + 5) as f32), '|', [65, 74, 87]);
            Self::line(frame, (x as f32, (y - 2) as f32), ((x + 5) as f32, (y + 3) as f32), '/', [56, 66, 79]);
        }

        // Broken panels, cable drums and stones in the foreground.
        for i in 0..12 {
            let x = (w * (0.035 + i as f32 * 0.082)) as i32;
            let y = (h * (0.91 + Self::hash(i * 31, 8) * 0.035)) as i32;
            let ch = ['.', ':', '/', '_'][(i as usize) % 4];
            Self::put(frame, x, y, ch, [66, 71, 81]);
        }
        Self::line(frame, (w * 0.44, h * 0.96), (w * 0.73, h * 0.92), '_', [51, 58, 70]);
        Self::line(frame, (w * 0.46, h * 0.985), (w * 0.78, h * 0.945), '_', [47, 55, 67]);
    }

    fn draw_signal_waves(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.time.rem_euclid(10.0);
        if pulse > 1.35 {
            return;
        }
        let cx = w * 0.70;
        let cy = h * 0.095;
        for ring in 0..3 {
            let radius = (pulse * 17.0 + ring as f32 * 8.0 + 4.0).min(w * 0.38);
            for step in 0..100 {
                let angle = std::f32::consts::PI * (step as f32 / 99.0);
                let x = cx + angle.cos() * radius;
                let y = cy - angle.sin() * radius * 0.34;
                if (0.0..w).contains(&x) && (0.0..h * 0.60).contains(&y) {
                    Self::put(frame, x.round() as i32, y.round() as i32, '.', [63, 40, 53]);
                }
            }
        }
    }

    fn draw_interference(&self, frame: &mut Frame) {
        let phase = self.time.rem_euclid(17.0);
        if phase > 0.62 {
            return;
        }
        let band_y = (self.height as f32 * (0.27 + Self::hash(9, 17) * 0.25)) as i32;
        for x in 0..self.width {
            let n = Self::hash(x as i32, (phase * 100.0) as i32);
            if n > 0.20 {
                let ch = if n > 0.83 { '#' } else if n > 0.58 { ':' } else { '.' };
                Self::put(frame, x as i32, band_y + ((n * 5.0) as i32 - 2), ch,
                    if n > 0.83 { [190, 91, 99] } else { [78, 75, 88] });
            }
        }
        if self.width > 26 && self.height > 10 && phase < 0.30 {
            let message = "NO CARRIER";
            let start_x = (self.width as i32 - message.len() as i32) / 2;
            let y = (self.height as f32 * 0.34) as i32;
            for (offset, ch) in message.chars().enumerate() {
                Self::put(frame, start_x + offset as i32, y, ch, [182, 160, 164]);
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
        let broad_radius = (w * (0.20 + beacon * 0.07)).max(7.0);
        self.glows.push(Glow {
            x: w * 0.70,
            y: h * 0.095,
            radius: broad_radius,
            color: [255, 18, 38],
            intensity: 0.48 + beacon * 0.48,
        });
        self.glows.push(Glow {
            x: w * 0.70,
            y: h * 0.095,
            radius: (h * 0.075).max(3.0),
            color: [255, 72, 78],
            intensity: 0.58 + beacon * 0.38,
        });
        self.glows.push(Glow {
            x: w * 0.57,
            y: h * 0.77,
            radius: (w * 0.11).max(5.0),
            color: [255, 35, 48],
            intensity: 0.17,
        });
        self.glows.push(Glow {
            x: w * 0.46,
            y: h * 0.72,
            radius: (w * 0.30).max(10.0),
            color: [77, 95, 125],
            intensity: 0.075,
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
