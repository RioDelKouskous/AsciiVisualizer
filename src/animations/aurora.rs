use crate::engine::{Animation, Cell, Frame};

pub struct Aurora {
    width: usize,
    height: usize,
    time: f32,
}

impl Aurora {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width: width.max(1), height: height.max(1), time: 0.0 }
    }

    fn put(frame: &mut Frame, x: usize, y: usize, character: char, color: [u8; 3]) {
        if y < frame.len() && x < frame[y].len() {
            frame[y][x] = Some(Cell { character, color });
        }
    }

    fn hash(x: usize, y: usize) -> u32 {
        let mut n = (x as u32).wrapping_mul(374_761_393)
            ^ (y as u32).wrapping_mul(668_265_263);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^ (n >> 16)
    }

    fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
        let t = t.clamp(0.0, 1.0);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
    }

    fn color_for(intensity: f32, hue: f32) -> [u8; 3] {
        let stops = [
            [32.0, 226.0, 142.0],
            [43.0, 211.0, 218.0],
            [83.0, 151.0, 239.0],
            [177.0, 111.0, 226.0],
        ];
        let scaled = hue.clamp(0.0, 0.999) * 3.0;
        let segment = scaled.floor() as usize;
        let base = Self::mix(stops[segment], stops[(segment + 1).min(3)], scaled - segment as f32);
        let brightness = intensity.clamp(0.0, 1.0).powf(0.78);
        [
            (base[0] * brightness).clamp(0.0, 255.0) as u8,
            (base[1] * brightness).clamp(0.0, 255.0) as u8,
            (base[2] * brightness).clamp(0.0, 255.0) as u8,
        ]
    }

    fn mountain_height(&self, x: f32) -> f32 {
        let w = self.width.max(1) as f32;
        let h = self.height as f32;
        let nx = x / w;
        h * (0.80 - 0.030 * (nx * 8.0 + 0.4).sin() - 0.018 * (nx * 17.0 + 2.0).sin())
    }
}

impl Animation for Aurora {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
        let mut frame = vec![vec![None; self.width]; self.height];
        let width = self.width as f32;
        let height = self.height as f32;

        for x in 0..self.width {
            let xf = x as f32;
            let nx = xf / width.max(1.0);
            let slow_wave = (xf * 0.036 + self.time * 0.19).sin();
            let medium_wave = (xf * 0.071 - self.time * 0.14 + 1.8).sin();
            let fine_wave = (xf * 0.13 + self.time * 0.10 + 3.2).sin();

            let curtain_a = height * (0.285 + slow_wave * 0.075 + medium_wave * 0.030);
            let curtain_b = height * (0.405 + medium_wave * 0.070 + fine_wave * 0.024);
            let curtain_c = height * (0.185 + slow_wave * 0.045 - fine_wave * 0.035);
            let curtain_d = height * (0.515 + fine_wave * 0.035 + slow_wave * 0.018);

            let vertical_rays = 0.55
                + 0.45 * (xf * 0.39 + self.time * 0.62 + medium_wave * 1.8).sin().abs().powf(2.5);
            let broad_shimmer = 0.90 + 0.10 * (xf * 0.055 - self.time * 0.28).sin();

            for y in 0..self.height {
                let yf = y as f32;
                let d_a = (yf - curtain_a) / (height * 0.21).max(1.0);
                let d_b = (yf - curtain_b) / (height * 0.24).max(1.0);
                let d_c = (yf - curtain_c) / (height * 0.17).max(1.0);
                let d_d = (yf - curtain_d) / (height * 0.20).max(1.0);

                let layer_a = (-d_a * d_a * 3.8).exp();
                let layer_b = (-d_b * d_b * 4.5).exp();
                let layer_c = (-d_c * d_c * 5.2).exp();
                let layer_d = (-d_d * d_d * 4.2).exp();

                let folds = 0.66
                    + 0.34 * (xf * 0.72 + self.time * 0.85 + d_a * 1.9).sin().abs().powf(1.8);
                let scallop = 0.90 + 0.10 * (xf * 0.17 - self.time * 0.31).sin();
                let fade = (1.0 - (yf / height).powf(2.1) * 0.30).clamp(0.0, 1.0);

                let energy = (layer_a * 0.52 + layer_b * 0.42 + layer_c * 0.24 + layer_d * 0.20)
                    * folds * scallop * vertical_rays * broad_shimmer * fade;

                let hash = Self::hash(x / 2, y / 2);
                let dither = ((hash % 1000) as f32 / 999.0 - 0.5) * 0.045;
                let intensity = (energy + dither).clamp(0.0, 1.0);
                if intensity < 0.105 { continue; }

                let hue = (nx * 0.92 + self.time * 0.012 + medium_wave * 0.075).rem_euclid(1.0);
                let color = Self::color_for(intensity, hue);
                let character = if intensity > 0.86 { '@' }
                    else if intensity > 0.69 { '#' }
                    else if intensity > 0.52 { '*' }
                    else if intensity > 0.36 { '+' }
                    else if intensity > 0.22 { ':' }
                    else { '.' };
                Self::put(&mut frame, x, y, character, color);
            }
        }

        for y in 0..(self.height * 2 / 3) {
            for x in 0..self.width {
                let hash = Self::hash(x, y);
                if hash % 131 != 0 { continue; }
                let twinkle = ((self.time * 1.25 + (hash % 97) as f32 * 0.17).sin() + 1.0) * 0.5;
                if twinkle > 0.60 {
                    Self::put(&mut frame, x, y,
                        if twinkle > 0.91 { '+' } else { '.' }, [142, 175, 215]);
                }
            }
        }

        if self.height >= 8 {
            for x in 0..self.width {
                let xf = x as f32;
                let far_peak = (height * (0.765 - 0.018 * (xf * 0.055).sin())).round() as usize;
                let near_peak = self.mountain_height(xf).round() as usize;
                for y in far_peak.min(self.height)..self.height {
                    Self::put(&mut frame, x, y, if y == far_peak { '/' } else { ' ' }, [18, 30, 43]);
                }
                for y in near_peak.min(self.height)..self.height {
                    Self::put(&mut frame, x, y, if y == near_peak { '_' } else { ' ' }, [9, 20, 32]);
                }
            }
        }
        frame
    }
}
