use crate::engine::{Animation, Cell, Frame, Glow};

pub struct Aurora {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
}

impl Aurora {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            glows: Vec::with_capacity(8),
        }
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 { return; }
        if let Some(cell) = frame.get_mut(y as usize).and_then(|row| row.get_mut(x as usize)) {
            *cell = Some(Cell { character, color });
        }
    }

    fn line(frame: &mut Frame, a: (f32, f32), b: (f32, f32), ch: char, color: [u8; 3]) {
        let (mut x0, mut y0) = (a.0.round() as i32, a.1.round() as i32);
        let (x1, y1) = (b.0.round() as i32, b.1.round() as i32);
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

    fn hash(x: i32, y: i32) -> u32 {
        let mut n = (x as u32).wrapping_mul(374_761_393)
            ^ (y as u32).wrapping_mul(668_265_263);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^ (n >> 16)
    }

    fn smooth(a: f32, b: f32, value: f32) -> f32 {
        let t = ((value - a) / (b - a).max(0.0001)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn aurora_color(position: f32, energy: f32) -> [u8; 3] {
        let stops = [
            [32, 235, 137],
            [42, 226, 194],
            [49, 184, 232],
            [93, 130, 239],
            [163, 106, 231],
            [217, 105, 190],
            [56, 224, 153],
        ];
        let scaled = position.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
        let index = (scaled.floor() as usize).min(stops.len() - 2);
        let base = Self::mix(stops[index], stops[index + 1], scaled - index as f32);
        let brightness = (0.18 + energy.clamp(0.0, 1.0) * 0.96).clamp(0.0, 0.98);
        [
            (base[0] as f32 * brightness).clamp(0.0, 255.0) as u8,
            (base[1] as f32 * brightness).clamp(0.0, 255.0) as u8,
            (base[2] as f32 * brightness).clamp(0.0, 255.0) as u8,
        ]
    }

    fn mountain_height(&self, x: f32, layer: usize) -> f32 {
        let w = self.width.max(1) as f32;
        let h = self.height as f32;
        let nx = x / w;
        match layer {
            0 => h * (0.755
                - 0.055 * (nx * 5.2 + 0.4).sin().powi(2)
                - 0.025 * (nx * 12.0 - 1.3).sin().powi(2)),
            _ => h * (0.825
                - 0.045 * (nx * 4.7 - 0.6).sin().powi(2)
                - 0.020 * (nx * 13.0 + 1.1).sin().powi(2)),
        }
    }

    fn draw_sky(&self, frame: &mut Frame) {
        let h = self.height as f32;
        let w = self.width as f32;
        for y in 0..self.height {
            let ny = y as f32 / h.max(1.0);
            let tint = Self::smooth(0.0, 0.78, ny);
            let base = Self::mix([3, 8, 24], [14, 33, 54], tint * 0.78);
            for x in 0..self.width {
                let hash = Self::hash(x as i32 / 2, y as i32 / 2);
                let mut color = base;
                let mut glyph = ' ';
                if ny < 0.68 && hash % 173 == 0 {
                    let phase = self.time * 0.75 + (hash % 311) as f32 * 0.021;
                    let twinkle = 0.5 + 0.5 * phase.sin();
                    if twinkle > 0.25 {
                        glyph = if twinkle > 0.88 { '+' } else { '.' };
                        color = Self::mix([55, 87, 124], [184, 214, 240], twinkle);
                    }
                } else if ny < 0.58 && hash % 271 == 0 {
                    glyph = '.';
                    color = [99, 134, 168];
                }
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }

        // Very thin high-altitude cloud streaks drift behind the curtains.
        for band in 0..3 {
            let y = h * (0.18 + band as f32 * 0.075)
                + (self.time * 0.18 + band as f32).sin() * 1.4;
            let drift = (self.time * (0.55 + band as f32 * 0.12) + band as f32 * 8.0)
                .rem_euclid(w + 30.0) - 30.0;
            for step in 0..(self.width + 30) {
                let x = drift + step as f32;
                if x >= 0.0 && x < w && step % 4 == 0 {
                    Self::put(frame, x as i32, y as i32, '.', [29, 49, 68]);
                }
            }
        }
    }

    fn draw_curtains(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 1.0 || h < 1.0 { return; }

        for x in 0..self.width {
            let xf = x as f32;
            let nx = xf / w.max(1.0);
            let wave_a = (xf * 0.018 + self.time * 0.18).sin();
            let wave_b = (xf * 0.037 - self.time * 0.13 + 1.9).sin();
            let wave_c = (xf * 0.066 + self.time * 0.09 + 2.7).sin();
            let wave_d = (xf * 0.105 - self.time * 0.07 + 0.8).sin();

            let centers = [
                h * (0.25 + wave_a * 0.105 + wave_b * 0.035),
                h * (0.37 + wave_b * 0.115 + wave_c * 0.025),
                h * (0.49 + wave_a * 0.075 - wave_c * 0.045),
                h * (0.31 + wave_c * 0.075 + wave_d * 0.030),
                h * (0.43 + wave_d * 0.060 - wave_b * 0.025),
            ];
            let spreads = [
                (h * 0.13).max(2.0),
                (h * 0.145).max(2.0),
                (h * 0.12).max(2.0),
                (h * 0.105).max(2.0),
                (h * 0.085).max(2.0),
            ];
            let strengths = [0.72_f32, 0.61, 0.48, 0.36, 0.28];
            let fold_1 = (xf * 0.29 + self.time * 0.50 + wave_a * 1.8).sin();
            let fold_2 = (xf * 0.53 - self.time * 0.39 + wave_b * 1.4).sin();
            let fold_3 = (xf * 0.89 + self.time * 0.23 + wave_d).sin();
            let vertical_folds = 0.42
                + 0.30 * fold_1.abs().powf(1.7)
                + 0.20 * fold_2.abs().powf(2.0)
                + 0.08 * fold_3.abs();

            for y in 0..self.height {
                let yf = y as f32;
                if yf > h * 0.70 { continue; }
                let vertical_phase = (yf * 0.014 + xf * 0.17 + self.time * 0.42).sin();
                let ray_strength = 0.58 + 0.42 * (0.5 + 0.5 * vertical_phase).powf(1.4);
                let mut energy = 0.0_f32;
                let mut color_position = 0.08 + nx * 0.84;

                for layer in 0..centers.len() {
                    let d = (yf - centers[layer]) / spreads[layer];
                    let envelope = (-d * d * (2.35 + layer as f32 * 0.16)).exp();
                    let bright_core = (-d * d * (8.5 + layer as f32 * 0.8)).exp();
                    energy += envelope * strengths[layer] * vertical_folds * ray_strength;
                    energy += bright_core * strengths[layer] * 0.22;
                    color_position += (layer as f32 - 2.0) * envelope * 0.028;
                }

                // Separate translucent folds make the curtains look layered rather than like one solid band.
                let folds = (xf * 0.23 + self.time * 0.21 + (yf * 0.025 + wave_a).sin() * 2.4).sin();
                energy *= 0.72 + folds.abs() * 0.44;
                energy = energy.clamp(0.0, 0.96);
                if energy < 0.045 { continue; }

                let palette_position = (color_position + wave_c * 0.032).clamp(0.0, 1.0);
                let mut color = Self::aurora_color(palette_position, energy);
                let core = Self::smooth(0.48, 0.88, energy);
                if core > 0.0 {
                    color = Self::mix(color, [195, 255, 220], core * 0.42);
                }
                let glyph = if energy > 0.80 {
                    '@'
                } else if energy > 0.62 {
                    '#'
                } else if energy > 0.43 {
                    '*'
                } else if energy > 0.27 {
                    '+'
                } else if energy > 0.14 {
                    ':'
                } else {
                    '.'
                };
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }
    }

    fn draw_mountains(&self, frame: &mut Frame) {
        let h = self.height as f32;
        for x in 0..self.width {
            let xf = x as f32;
            let far = self.mountain_height(xf, 0).round() as i32;
            let near = self.mountain_height(xf, 1).round() as i32;
            for y in far.max(0)..self.height as i32 {
                if y < near {
                    let color = if y == far { [62, 83, 106] } else { [18, 35, 54] };
                    Self::put(frame, x as i32, y, if y == far { '/' } else { ' ' }, color);
                } else {
                    let color = if y == near { [41, 64, 83] } else { [7, 17, 31] };
                    Self::put(frame, x as i32, y, if y == near { '_' } else { ' ' }, color);
                }
            }
        }

        // Sparse snow-lit peaks break the otherwise dark silhouette.
        for peak in [0.13_f32, 0.42, 0.73, 0.91] {
            let x = self.width as f32 * peak;
            let y = self.mountain_height(x, 0);
            for offset in -2..=2 {
                let px = x.round() as i32 + offset;
                let py = (y + offset.abs() as f32 * 0.75).round() as i32;
                Self::put(frame, px, py, if offset.abs() < 2 { ':' } else { '.' }, [93, 127, 149]);
            }
        }

        let _ = h;
    }

    fn draw_pines(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for (index, fraction) in [0.04_f32, 0.10, 0.22, 0.80, 0.90, 0.97].iter().enumerate() {
            let x = (w * *fraction) as i32;
            let base = (h * (0.87 + (index % 2) as f32 * 0.025)) as i32;
            let height = (h * (0.10 + (index % 3) as f32 * 0.025)).max(4.0) as i32;
            let trunk_top = base - height;
            Self::line(frame, (x as f32, base as f32), (x as f32, trunk_top as f32), '|', [16, 36, 50]);
            for tier in 0..4 {
                let y = trunk_top + tier * (height / 4).max(1);
                let half = (height as f32 * (0.19 + tier as f32 * 0.075)).max(1.0);
                Self::line(frame, (x as f32 - half, y as f32 + half * 0.55),
                    (x as f32, y as f32 - half * 0.80), '/', [15, 44, 56]);
                Self::line(frame, (x as f32, y as f32 - half * 0.80),
                    (x as f32 + half, y as f32 + half * 0.55), '\\', [13, 39, 51]);
            }
        }
    }

    fn draw_lake(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let shore = h * 0.90;
        for y in shore as usize..self.height {
            let depth = (y as f32 - shore) / (h - shore).max(1.0);
            for x in 0..self.width {
                let nx = x as f32 / w.max(1.0);
                let reflection_axis = (nx * 7.0 + self.time * 0.15).sin();
                let reflection = (reflection_axis.abs() < 0.18)
                    || ((nx * 17.0 - self.time * 0.26).sin().abs() < 0.09);
                let ripple = (x as f32 * 0.18 + y as f32 * 0.67 + self.time * 1.8).sin();
                let color = if reflection && ripple > 0.2 {
                    Self::mix([10, 43, 62], [49, 142, 144], 0.25 + ripple * 0.42)
                } else {
                    Self::mix([5, 23, 42], [12, 39, 55], depth * 0.5)
                };
                let glyph = if reflection && ripple > 0.35 {
                    if ripple > 0.78 { '~' } else { '-' }
                } else if ripple > 0.90 && (x + y) % 4 == 0 { '.' } else { ' ' };
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }
        // A broken near-shore edge catches a thin glimmer.
        for x in (0..self.width).step_by(2) {
            let y = shore + (x as f32 * 0.032 + self.time * 0.12).sin() * 1.2;
            Self::put(frame, x as i32, y as i32, '-', [36, 83, 101]);
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        let w = self.width as f32;
        let h = self.height as f32;
        for i in 0..7 {
            let nx = 0.07 + i as f32 * 0.142;
            let pulse = 0.5 + 0.5 * (self.time * 0.48 + i as f32 * 0.72).sin();
            let x = w * nx;
            let y = h * (0.32 + (x * 0.019 + self.time * 0.17).sin() * 0.085);
            let palette = Self::aurora_color(nx, 0.90);
            self.glows.push(Glow {
                x,
                y,
                radius: (h * (0.15 + pulse * 0.045)).max(4.0),
                color: palette,
                intensity: 0.20 + pulse * 0.17,
            });
        }
    }
}

impl Animation for Aurora {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 { return frame; }
        self.draw_sky(&mut frame);
        self.draw_curtains(&mut frame);
        self.draw_mountains(&mut frame);
        self.draw_pines(&mut frame);
        self.draw_lake(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
