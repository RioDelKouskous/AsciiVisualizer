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
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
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
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    }

    fn aurora_color(hue: f32, intensity: f32) -> [u8; 3] {
        let stops = [
            [32.0, 255.0, 132.0],
            [34.0, 246.0, 205.0],
            [43.0, 190.0, 255.0],
            [105.0, 125.0, 255.0],
            [196.0, 104.0, 255.0],
        ];
        let scaled = hue.rem_euclid(1.0) * (stops.len() - 1) as f32;
        let index = (scaled.floor() as usize).min(stops.len() - 2);
        let base = Self::mix(stops[index], stops[index + 1], scaled - index as f32);
        let brightness = (0.36 + intensity.clamp(0.0, 1.0) * 0.78).clamp(0.0, 1.0);
        [
            (base[0] * brightness).clamp(0.0, 255.0) as u8,
            (base[1] * brightness).clamp(0.0, 255.0) as u8,
            (base[2] * brightness).clamp(0.0, 255.0) as u8,
        ]
    }

    fn mountain_height(&self, x: f32) -> f32 {
        let w = self.width as f32;
        let h = self.height as f32;
        let nx = x / w.max(1.0);
        h * (0.805
            - 0.030 * (nx * 8.0 + 0.4).sin()
            - 0.018 * (nx * 17.0 + 2.0).sin()
            - 0.010 * (nx * 29.0 - 1.1).sin())
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        let w = self.width as f32;
        let h = self.height as f32;
        if w <= 1.0 || h <= 1.0 {
            return;
        }

        for i in 0..7 {
            let nx = 0.08 + i as f32 * 0.14;
            let x = w * nx;
            let wave = (x * 0.031 + self.time * 0.20).sin();
            let y = h * (0.36 + wave * 0.085);
            let hue = (nx * 0.72 + self.time * 0.008).rem_euclid(1.0);
            let color = if hue < 0.35 {
                [45, 255, 145]
            } else if hue < 0.62 {
                [38, 225, 238]
            } else {
                [103, 140, 255]
            };
            let pulse = 0.5 + 0.5 * (self.time * 0.43 + i as f32 * 0.9).sin();
            self.glows.push(Glow {
                x,
                y,
                radius: (h * (0.17 + pulse * 0.045)).max(4.0),
                color,
                intensity: 0.34 + pulse * 0.20,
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
        let w = self.width as f32;
        let h = self.height as f32;

        // A deep polar-night sky gives the saturated curtains room to shine.
        for y in 0..self.height {
            for x in 0..self.width {
                let seed = Self::hash(x / 2, y / 2);
                if seed % 173 == 0 && y < self.height * 3 / 4 {
                    let twinkle = 0.5 + 0.5 * (self.time * 1.2 + (seed % 91) as f32 * 0.13).sin();
                    if twinkle > 0.42 {
                        Self::put(
                            &mut frame,
                            x as i32,
                            y as i32,
                            if twinkle > 0.9 { '+' } else { '.' },
                            [135, 174, 218],
                        );
                    }
                }
            }
        }

        // Five broad, overlapping curtains with bright vertical folds and
        // narrow luminous cores. Every band has its own drift and phase.
        for x in 0..self.width {
            let xf = x as f32;
            let nx = xf / w.max(1.0);
            let long_wave = (xf * 0.025 + self.time * 0.17).sin();
            let mid_wave = (xf * 0.052 - self.time * 0.13 + 1.7).sin();
            let fine_wave = (xf * 0.105 + self.time * 0.11 + 3.1).sin();

            let centers = [
                h * (0.285 + long_wave * 0.085 + mid_wave * 0.030),
                h * (0.385 + mid_wave * 0.095 + fine_wave * 0.025),
                h * (0.475 + long_wave * 0.065 - fine_wave * 0.045),
                h * (0.335 + fine_wave * 0.055 + mid_wave * 0.030),
                h * (0.555 + mid_wave * 0.045 + long_wave * 0.025),
            ];
            let spreads = [
                (h * 0.145).max(2.0),
                (h * 0.175).max(2.0),
                (h * 0.135).max(2.0),
                (h * 0.155).max(2.0),
                (h * 0.120).max(2.0),
            ];

            let fold_a = (xf * 0.47 + self.time * 0.75 + long_wave * 2.0).sin().abs().powf(1.6);
            let fold_b = (xf * 0.83 - self.time * 0.58 + mid_wave * 1.6).sin().abs().powf(2.0);
            let vertical_rays = 0.18 + fold_a * 0.62 + fold_b * 0.28;
            let slow_breath = 0.82 + 0.18 * (xf * 0.035 - self.time * 0.20).sin();

            for y in 0..self.height {
                let yf = y as f32;
                let mut energy = 0.0_f32;
                let mut hue = nx * 0.72 + self.time * 0.010;

                for layer in 0..centers.len() {
                    let d = (yf - centers[layer]) / spreads[layer];
                    let envelope = (-d * d * 2.75).exp();
                    let core = (-d * d * 11.0).exp();
                    let layer_strength = [0.82, 0.72, 0.66, 0.58, 0.50][layer];
                    let ripple = 0.76 + 0.24 * (xf * 0.16 + self.time * 0.38 + layer as f32).sin();
                    energy += envelope * layer_strength * (0.40 + vertical_rays * 0.72) * ripple;
                    energy += core * layer_strength * 0.34;
                    hue += layer as f32 * 0.033;
                }

                energy *= slow_breath;
                energy = (energy * 0.72).clamp(0.0, 1.0);
                if energy < 0.075 {
                    continue;
                }

                let color = Self::aurora_color(hue, energy);
                let character = if energy > 0.78 {
                    '@'
                } else if energy > 0.60 {
                    '#'
                } else if energy > 0.42 {
                    '*'
                } else if energy > 0.27 {
                    '+'
                } else if energy > 0.15 {
                    ':'
                } else {
                    '.'
                };
                Self::put(&mut frame, x as i32, y as i32, character, color);
            }
        }

        // Two overlapping mountain ridges anchor the scene without covering
        // the lower folds of the aurora.
        if self.height >= 8 {
            for x in 0..self.width {
                let xf = x as f32;
                let far_peak = (h * (0.835 - 0.018 * (xf * 0.045).sin())).round() as usize;
                let near_peak = self.mountain_height(xf).round() as usize;
                for y in far_peak.min(self.height)..self.height {
                    Self::put(
                        &mut frame,
                        x as i32,
                        y as i32,
                        if y == far_peak { '/' } else { ' ' },
                        [19, 34, 49],
                    );
                }
                for y in near_peak.min(self.height)..self.height {
                    Self::put(
                        &mut frame,
                        x as i32,
                        y as i32,
                        if y == near_peak { '_' } else { ' ' },
                        [8, 19, 31],
                    );
                }
            }
        }

        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
