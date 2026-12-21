use crate::engine::{Animation, Cell, Frame, Glow};
use rand::Rng;

struct Snowflake {
    x: f32,
    y: f32,
    speed: f32,
    drift: f32,
    character: char,
}

pub struct Christmas {
    width: usize,
    height: usize,
    snow: Vec<Snowflake>,
    time: f32,
    glows: Vec<Glow>,
}

impl Christmas {
    pub fn new(width: usize, height: usize) -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            snow: Vec::new(),
            time: 0.0,
            glows: Vec::with_capacity(5),
        };
        this.resize(width, height);
        this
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

    fn line(frame: &mut Frame, start: (i32, i32), end: (i32, i32), ch: char, color: [u8; 3]) {
        let (mut x0, mut y0) = start;
        let (x1, y1) = end;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        loop {
            Self::put(frame, x0, y0, ch, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice = error * 2;
            if twice >= dy {
                error += dy;
                x0 += sx;
            }
            if twice <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn make_snowflake(rng: &mut impl Rng, width: usize, height: usize) -> Snowflake {
        Snowflake {
            x: rng.random_range(0.0..width.max(1) as f32),
            y: rng.random_range(0.0..height.max(1) as f32),
            speed: rng.random_range(3.0..10.0),
            drift: rng.random_range(-0.65..0.65),
            character: if rng.random_bool(0.18) { '*' } else if rng.random_bool(0.5) { '+' } else { '.' },
        }
    }

    fn draw_stars(&self, frame: &mut Frame) {
        let w = self.width.max(1);
        let h = self.height.max(1);
        for i in 0..(w * h / 115).max(8) {
            let x = (i * 43 + 17) % w;
            let y = (i * 29 + 5) % (h * 3 / 5).max(1);
            let pulse = 0.5 + 0.5 * (self.time * 1.4 + i as f32 * 0.77).sin();
            if pulse > 0.30 {
                Self::put(
                    frame,
                    x as i32,
                    y as i32,
                    if pulse > 0.9 { '+' } else { '.' },
                    [115 + (pulse * 70.0) as u8, 153 + (pulse * 65.0) as u8, 205 + (pulse * 45.0) as u8],
                );
            }
        }

        if self.width > 18 && self.height > 14 {
            let cx = (self.width as f32 * 0.84) as i32;
            let cy = (self.height as f32 * 0.17) as i32;
            for dy in -2..=2 {
                for dx in -3..=3 {
                    if dx * dx + dy * dy <= 8 {
                        Self::put(frame, cx + dx, cy + dy, if dx.abs() + dy.abs() < 2 { 'O' } else { 'o' }, [237, 228, 198]);
                    }
                }
            }
            Self::put(frame, cx - 1, cy - 1, '.', [103, 128, 169]);
            Self::put(frame, cx, cy - 1, '.', [103, 128, 169]);
        }
    }

    fn ground_y(&self, x: usize) -> i32 {
        let w = self.width.max(1) as f32;
        let h = self.height as f32;
        (h * (0.835 + (x as f32 / w * 9.0).sin() * 0.010)).round() as i32
    }

    fn draw_ground(&self, frame: &mut Frame) {
        for x in 0..self.width {
            let top = self.ground_y(x);
            for y in top..self.height as i32 {
                let ch = if y == top {
                    if x % 4 == 0 { '_' } else { '.' }
                } else if (x * 7 + y as usize * 3) % 13 == 0 {
                    ':'
                } else {
                    ' '
                };
                Self::put(
                    frame,
                    x as i32,
                    y,
                    ch,
                    if y == top { [221, 237, 249] } else { [113, 151, 185] },
                );
            }
        }
    }

    fn draw_pine(&self, frame: &mut Frame, cx: i32, base: i32, height: i32, tint: [u8; 3]) {
        if height < 4 {
            return;
        }
        let top = base - height;
        for row in 0..height {
            let half = ((row as f32 / height as f32) * height as f32 * 0.43).round() as i32;
            let y = top + row;
            for dx in -half..=half {
                let x = cx + dx;
                let edge = dx.abs() == half;
                let lit = (dx * 3 + row * 5).rem_euclid(7) == 0;
                let color = if lit {
                    [tint[0].saturating_add(18), tint[1].saturating_add(26), tint[2].saturating_add(14)]
                } else {
                    tint
                };
                Self::put(frame, x, y, if edge { if dx < 0 { '/' } else { '\\' } } else if lit { '*' } else { '^' }, color);
            }
        }
        Self::put(frame, cx, base, '|', [114, 76, 53]);
    }

    fn draw_forest(&self, frame: &mut Frame) {
        let h = self.height as i32;
        let trees = [
            (0.03, 0.80, 0.29), (0.15, 0.81, 0.22), (0.34, 0.82, 0.25),
            (0.61, 0.82, 0.22), (0.93, 0.81, 0.28),
        ];
        for (x, base, height) in trees {
            self.draw_pine(
                frame,
                (self.width as f32 * x) as i32,
                (h as f32 * base) as i32,
                (h as f32 * height) as i32,
                [19, 55, 62],
            );
        }
    }

    fn draw_cabin(&self, frame: &mut Frame) {
        let w = self.width as i32;
        let h = self.height as i32;
        if w < 32 || h < 20 {
            return;
        }
        let left = (w as f32 * 0.70) as i32;
        let right = (w as f32 * 0.94) as i32;
        let base = (h as f32 * 0.835) as i32;
        let top = (h as f32 * 0.575) as i32;
        let roof_peak = top - (h as f32 * 0.13) as i32;

        for y in top..base {
            for x in left..right {
                let edge = x == left || x == right - 1 || y == top || y == base - 1;
                Self::put(frame, x, y, if edge { '#' } else if (x + y) % 5 == 0 { ':' } else { '=' },
                    if edge { [117, 91, 77] } else { [70, 56, 57] });
            }
        }

        Self::line(frame, (left - 3, top + 1), ((left + right) / 2, roof_peak), '/', [174, 133, 102]);
        Self::line(frame, ((left + right) / 2, roof_peak), (right + 3, top + 1), '\\', [174, 133, 102]);
        Self::line(frame, (left - 3, top + 1), (right + 3, top + 1), '_', [205, 222, 233]);

        let window_y = top + (base - top) / 3;
        for (wx, wy) in [(left + 5, window_y), (right - 7, window_y)] {
            for dy in 0..4 {
                for dx in 0..4 {
                    Self::put(frame, wx + dx, wy + dy, if dx == 0 || dx == 3 || dy == 0 || dy == 3 { '+' } else { 'o' },
                        if dx == 0 || dx == 3 || dy == 0 || dy == 3 { [184, 142, 93] } else { [255, 190, 86] });
                }
            }
            Self::put(frame, wx + 2, wy + 1, '|', [255, 223, 145]);
        }

        let door_x = (left + right) / 2 - 2;
        for y in base - 8..base {
            Self::put(frame, door_x, y, '|', [144, 105, 78]);
            Self::put(frame, door_x + 4, y, '|', [144, 105, 78]);
        }
        Self::put(frame, door_x + 3, base - 4, 'o', [255, 194, 98]);

        let chimney_x = left + 6;
        for y in roof_peak - 4..roof_peak {
            Self::put(frame, chimney_x, y, '|', [115, 91, 81]);
        }
        for puff in 0..4 {
            let drift = (self.time * 0.45 + puff as f32).sin() * 1.5;
            Self::put(frame, (chimney_x as f32 + drift).round() as i32, roof_peak - 6 - puff, '.', [123, 151, 174]);
        }

        // A small snow cap makes the roof read as a winter cabin.
        Self::line(frame, (left - 3, top + 1), ((left + right) / 2, roof_peak), '*', [220, 239, 249]);
        Self::line(frame, ((left + right) / 2, roof_peak), (right + 3, top + 1), '*', [220, 239, 249]);
    }

    fn draw_christmas_tree(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if self.width < 18 || self.height < 18 {
            return;
        }
        let cx = (w * 0.49) as i32;
        let base = (h * 0.825) as i32;
        let tree_height = (h * 0.55).round() as i32;
        let top = base - tree_height;
        let half_max = (w * 0.15).round().max(5.0) as i32;

        for row in 0..tree_height {
            let tier = row * 3 / tree_height.max(1);
            let tier_half = ((row as f32 / tree_height as f32) * half_max as f32 * 1.45).round() as i32;
            let half = if tier == 0 { tier_half.max(1) } else { (tier_half - (tier - 1) * 2).max(2) };
            let y = top + row;
            for dx in -half..=half {
                let x = cx + dx;
                let edge = dx.abs() == half;
                let snow_dusted = (row * 7 + dx * 3).rem_euclid(11) == 0;
                let character = if snow_dusted { '*' } else if edge { if dx < 0 { '/' } else { '\\' } } else { '^' };
                let color = if snow_dusted { [166, 216, 222] } else if tier == 1 { [20, 111, 79] } else { [14, 86, 65] };
                Self::put(frame, x, y, character, color);
            }
        }

        for y in base - 3..base {
            Self::put(frame, cx, y, '|', [135, 91, 59]);
            Self::put(frame, cx - 1, y, '|', [135, 91, 59]);
        }
        Self::put(frame, cx, top - 1, '*', [255, 227, 119]);
        Self::put(frame, cx, top - 2, '+', [255, 244, 177]);

        let lights = [
            [255, 74, 81], [255, 205, 82], [83, 190, 255], [232, 116, 255],
            [106, 255, 177],
        ];
        for i in 0..20 {
            let row = 3 + (i * 7 % (tree_height as usize - 5)) as i32;
            let half = ((row as f32 / tree_height as f32) * half_max as f32 * 1.45).round() as i32;
            let seed = (i as i32 * 17 + (self.time * 2.3) as i32 * 11).rem_euclid(half * 2 + 1);
            let dx = seed - half;
            let pulse = (self.time * 3.0 + i as f32 * 1.7).sin() * 0.5 + 0.5;
            let color = lights[i % lights.len()];
            Self::put(frame, cx + dx, top + row, if pulse > 0.5 { 'o' } else { '*' },
                [
                    (color[0] as f32 * (0.68 + pulse * 0.32)) as u8,
                    (color[1] as f32 * (0.68 + pulse * 0.32)) as u8,
                    (color[2] as f32 * (0.68 + pulse * 0.32)) as u8,
                ]);
        }
    }

    fn draw_snowman(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 28.0 || h < 22.0 {
            return;
        }
        let cx = (w * 0.205) as i32;
        let base = (h * 0.815) as i32;
        let body_rx = (w * 0.035).round().max(2.0);
        let body_ry = (h * 0.105).round().max(3.0);
        let head_rx = (w * 0.025).round().max(2.0);
        let head_ry = (h * 0.065).round().max(2.0);
        let body_cy = base - body_ry as i32;
        let head_cy = body_cy - body_ry as i32 - head_ry as i32 + 1;

        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let body = ((x - cx) as f32 / body_rx).powi(2)
                    + ((y - body_cy) as f32 / body_ry).powi(2);
                let head = ((x - cx) as f32 / head_rx).powi(2)
                    + ((y - head_cy) as f32 / head_ry).powi(2);
                if body <= 1.0 {
                    let edge = body > 0.72;
                    Self::put(frame, x, y, if edge { 'O' } else { 'o' },
                        if edge { [223, 239, 247] } else { [177, 207, 226] });
                }
                if head <= 1.0 {
                    let edge = head > 0.70;
                    Self::put(frame, x, y, if edge { 'O' } else { 'o' },
                        if edge { [241, 248, 252] } else { [194, 220, 237] });
                }
            }
        }

        // Top hat, face, carrot nose and scarf.
        Self::line(frame, (cx - 3, head_cy - head_ry as i32 - 1), (cx + 3, head_cy - head_ry as i32 - 1), '-', [27, 38, 53]);
        for y in head_cy - head_ry as i32 - 5..head_cy - head_ry as i32 {
            Self::put(frame, cx - 2, y, '|', [31, 43, 59]);
            Self::put(frame, cx + 2, y, '|', [31, 43, 59]);
        }
        Self::put(frame, cx - 1, head_cy - 1, '.', [23, 35, 49]);
        Self::put(frame, cx + 1, head_cy - 1, '.', [23, 35, 49]);
        Self::line(frame, (cx + 2, head_cy + 1), (cx + 5, head_cy + 2), '>', [255, 151, 77]);
        Self::line(frame, (cx - 3, body_cy - 1), (cx + 3, body_cy - 1), '=', [137, 54, 62]);
        Self::put(frame, cx, body_cy + 2, 'o', [35, 48, 62]);
        Self::put(frame, cx, body_cy + 5, 'o', [35, 48, 62]);
        Self::put(frame, cx, body_cy + 8, 'o', [35, 48, 62]);

        // Twig arms reach out from the middle snowball.
        Self::line(frame, (cx - 3, body_cy - 1), (cx - 8, body_cy - 5), '/', [112, 78, 56]);
        Self::line(frame, (cx + 3, body_cy - 1), (cx + 8, body_cy - 5), '\\', [112, 78, 56]);
        Self::put(frame, cx - 8, body_cy - 5, 'Y', [132, 89, 61]);
        Self::put(frame, cx + 8, body_cy - 5, 'Y', [132, 89, 61]);
    }

    fn draw_lamppost(&self, frame: &mut Frame) {
        let x = (self.width as f32 * 0.075) as i32;
        let base = (self.height as f32 * 0.83) as i32;
        let top = (self.height as f32 * 0.42) as i32;
        Self::line(frame, (x, top), (x, base), '|', [62, 82, 102]);
        Self::line(frame, (x - 3, top + 1), (x + 3, top + 1), '-', [85, 108, 126]);
        Self::put(frame, x, top - 1, '*', [255, 230, 151]);
        Self::put(frame, x, top, 'O', [255, 190, 91]);
        Self::put(frame, x - 1, top, '.', [255, 236, 181]);
        Self::put(frame, x + 1, top, '.', [255, 236, 181]);
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        let w = self.width as f32;
        let h = self.height as f32;
        if w <= 1.0 || h <= 1.0 {
            return;
        }
        let pulse = 0.5 + 0.5 * (self.time * 2.8).sin();
        self.glows.push(Glow { x: w * 0.49, y: h * 0.53, radius: (h * 0.20).max(5.0), color: [255, 129, 70], intensity: 0.20 + pulse * 0.12 });
        self.glows.push(Glow { x: w * 0.78, y: h * 0.68, radius: (h * 0.16).max(4.0), color: [255, 170, 83], intensity: 0.22 });
        self.glows.push(Glow { x: w * 0.075, y: h * 0.42, radius: (h * 0.12).max(3.0), color: [255, 207, 127], intensity: 0.20 });
        self.glows.push(Glow { x: w * 0.84, y: h * 0.17, radius: (h * 0.08).max(3.0), color: [195, 220, 255], intensity: 0.12 });
    }
}

impl Animation for Christmas {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        let mut rng = rand::rng();
        let count = (self.width * self.height / 115).clamp(16, 180);
        self.snow = (0..count)
            .map(|_| Self::make_snowflake(&mut rng, self.width, self.height))
            .collect();
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        let mut rng = rand::rng();
        let mut frame = vec![vec![None; self.width]; self.height];

        self.draw_stars(&mut frame);
        self.draw_forest(&mut frame);
        self.draw_ground(&mut frame);
        self.draw_cabin(&mut frame);
        self.draw_christmas_tree(&mut frame);
        self.draw_snowman(&mut frame);
        self.draw_lamppost(&mut frame);

        // Snow has multiple depths: larger flakes drift faster in the foreground.
        let wind = (self.time * 0.42).sin() * 1.45;
        for flake in &mut self.snow {
            flake.y += flake.speed * dt;
            flake.x += (flake.drift + wind) * dt;
            if flake.y >= self.height as f32 {
                *flake = Self::make_snowflake(&mut rng, self.width, 1);
                flake.y = 0.0;
            }
            if flake.x < 0.0 {
                flake.x = self.width as f32 - 1.0;
            } else if flake.x >= self.width as f32 {
                flake.x = 0.0;
            }
            let color = if flake.character == '*' { [231, 245, 255] } else { [156, 190, 222] };
            Self::put(&mut frame, flake.x.round() as i32, flake.y.round() as i32, flake.character, color);
        }

        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
