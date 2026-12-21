use crate::engine::{Animation, Cell, Frame, Glow};

pub struct DeadChannel {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
}

impl DeadChannel {
    pub fn new() -> Self {
        Self { width: 0, height: 0, time: 0.0, glows: Vec::new() }
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 { return; }
        let (x, y) = (x as usize, y as usize);
        if y < frame.len() && x < frame[y].len() {
            frame[y][x] = Some(Cell { character, color });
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
            if x0 == x1 && y0 == y1 { break; }
            let twice = 2 * err;
            if twice >= dy { err += dy; x0 += sx; }
            if twice <= dx { err += dx; y0 += sy; }
        }
    }

    fn hash(x: i32, y: i32) -> f32 {
        let mut n = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        n as u32 as f32 / u32::MAX as f32
    }

    fn draw_sky(&self, frame: &mut Frame) {
        let h = self.height as f32;
        for y in 0..self.height {
            let shade = (y as f32 / h.max(1.0)).clamp(0.0, 1.0);
            let color = [
                (8.0 + shade * 5.0) as u8,
                (12.0 + shade * 7.0) as u8,
                (20.0 + shade * 11.0) as u8,
            ];
            for x in (0..self.width).step_by(3) {
                let noise = Self::hash(x as i32, y as i32);
                if noise > 0.992 {
                    Self::put(frame, x as i32, y as i32, '.', [87, 100, 116]);
                } else if noise > 0.975 {
                    Self::put(frame, x as i32, y as i32, ':', color);
                }
            }
        }
    }

    fn draw_tower(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if self.width < 12 || self.height < 10 { return; }
        let cx = w * 0.69;
        let top = h * 0.105;
        let base = h * 0.80;
        let span = (w * 0.105).max(4.0);
        let left_top = cx - span * 0.17;
        let right_top = cx + span * 0.17;
        let left_base = cx - span;
        let right_base = cx + span;
        let steel = [79, 91, 107];
        let steel_dark = [44, 55, 69];

        Self::line(frame, (left_base, base), (left_top, top), '/', steel);
        Self::line(frame, (right_base, base), (right_top, top), '\\', steel);
        Self::line(frame, (left_top, top), (right_top, top), '-', steel);
        Self::line(frame, (cx, top - 5.0), (cx, top + 4.0), '|', [108, 119, 132]);

        for step in 1..8 {
            let t = step as f32 / 8.0;
            let y = top + (base - top) * t;
            let lx = left_top + (left_base - left_top) * t;
            let rx = right_top + (right_base - right_top) * t;
            Self::line(frame, (lx, y), (rx, y), '-', steel_dark);
            if step % 2 == 0 {
                Self::line(frame, (lx, y), (rx - (rx - lx) * 0.24, y - (base - top) / 8.0), '/', steel);
                Self::line(frame, (rx, y), (lx + (rx - lx) * 0.24, y - (base - top) / 8.0), '\\', steel);
            }
        }

        let hut_left = (w * 0.56) as i32;
        let hut_right = (w * 0.82) as i32;
        let hut_top = (h * 0.72) as i32;
        let hut_base = (h * 0.84) as i32;
        for y in hut_top..hut_base {
            for x in hut_left..hut_right {
                let edge = x == hut_left || x == hut_right - 1 || y == hut_top || y == hut_base - 1;
                Self::put(frame, x, y,
                    if edge { '#' } else if (x + y) % 7 == 0 { ':' } else { '.' },
                    if edge { [66, 75, 88] } else { [24, 31, 42] });
            }
        }

        Self::line(frame, (left_base - 3.0, base - 2.0), (cx, top + 2.0), '-', [39, 49, 62]);
        Self::line(frame, (right_base + 3.0, base - 2.0), (cx, top + 2.0), '-', [39, 49, 62]);
        Self::put(frame, cx.round() as i32, (top - 6.0) as i32, '*', [205, 69, 76]);
        Self::put(frame, (cx - 1.0) as i32, (top - 4.0) as i32, '.', [138, 64, 69]);
        Self::put(frame, (cx + 1.0) as i32, (top - 4.0) as i32, '.', [138, 64, 69]);
    }

    fn draw_distant_land(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let ridges = [(0.0, 0.67), (0.13, 0.61), (0.26, 0.65), (0.41, 0.59),
            (0.55, 0.64), (0.70, 0.60), (0.86, 0.65), (1.0, 0.62)];
        for pair in ridges.windows(2) {
            Self::line(frame, (w * pair[0].0, h * pair[0].1),
                (w * pair[1].0, h * pair[1].1), '_', [25, 34, 47]);
        }
        for x in 0..self.width {
            let ny = 0.69 + (x as f32 / w.max(1.0) * 9.0).sin() * 0.018;
            let y = (h * ny) as i32;
            if Self::hash(x as i32, 127) > 0.82 {
                Self::put(frame, x as i32, y, '.', [48, 59, 72]);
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
                let density = (bank_a * 0.45 + bank_b * 0.25 + 0.22 * (ny - 0.5)).abs();
                if density > 0.52 && Self::hash(x as i32 / 2, y as i32 / 2) > 0.44 {
                    let color = if ny > 0.78 { [33, 42, 55] } else { [24, 33, 47] };
                    Self::put(frame, x as i32, y as i32,
                        if density > 0.78 { '~' } else { '.' }, color);
                }
            }
        }
    }

    fn draw_signal_waves(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.time.rem_euclid(12.0);
        if pulse > 1.2 { return; }
        let cx = w * 0.69;
        let cy = h * 0.11;
        for ring in 0..2 {
            let radius = (pulse * 18.0 + ring as f32 * 9.0 + 4.0).min(w * 0.32);
            for step in 0..90 {
                let angle = std::f32::consts::PI * (step as f32 / 89.0);
                let x = cx + angle.cos() * radius;
                let y = cy - angle.sin() * radius * 0.32;
                if (0.0..w).contains(&x) && (0.0..h * 0.56).contains(&y) {
                    Self::put(frame, x.round() as i32, y.round() as i32, '.', [48, 61, 78]);
                }
            }
        }
    }

    fn draw_interference(&self, frame: &mut Frame) {
        let phase = self.time.rem_euclid(19.0);
        if phase > 0.58 { return; }
        let w = self.width;
        let h = self.height;
        let band_y = (h as f32 * (0.28 + Self::hash(9, 17) * 0.28)) as i32;
        for x in 0..w {
            let n = Self::hash(x as i32, (phase * 100.0) as i32);
            if n > 0.23 {
                let ch = if n > 0.82 { '#' } else if n > 0.57 { ':' } else { '.' };
                Self::put(frame, x as i32, band_y + ((n * 5.0) as i32 - 2), ch,
                    if n > 0.82 { [153, 166, 180] } else { [75, 89, 106] });
            }
        }
        if w > 26 && h > 10 && phase < 0.28 {
            let message = "NO CARRIER";
            let start_x = (w as i32 - message.len() as i32) / 2;
            let y = (h as f32 * 0.34) as i32;
            for (offset, ch) in message.chars().enumerate() {
                Self::put(frame, start_x + offset as i32, y, ch, [136, 148, 160]);
            }
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 { return; }
        self.glows.push(Glow {
            x: self.width as f32 * 0.69, y: self.height as f32 * 0.105,
            radius: (self.width as f32 * 0.055).max(3.0), color: [205, 65, 73], intensity: 0.11,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.68, y: self.height as f32 * 0.73,
            radius: (self.width as f32 * 0.20).max(6.0), color: [91, 115, 145], intensity: 0.035,
        });
    }
}

impl Animation for DeadChannel {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.max(0.0);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 { return frame; }
        self.draw_sky(&mut frame);
        self.draw_distant_land(&mut frame);
        self.draw_tower(&mut frame);
        self.draw_fog(&mut frame);
        self.draw_signal_waves(&mut frame);
        self.draw_interference(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] { &self.glows }
}
