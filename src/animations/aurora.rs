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
            glows: Vec::with_capacity(7),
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

    fn aurora_color(position: f32, intensity: f32) -> [u8; 3] {
        // The palette is a continuous gradient. Its final stop deliberately
        // returns to the first colour, so animation drift cannot create a
        // purple-to-green discontinuity when the palette wraps around.
        let stops = [
            [58.0, 226.0, 145.0],
            [52.0, 218.0, 183.0],
            [55.0, 178.0, 218.0],
            [86.0, 139.0, 224.0],
            [137.0, 108.0, 207.0],
            [91.0, 166.0, 207.0],
            [58.0, 226.0, 145.0],
        ];
        let scaled = position.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
        let index = (scaled.floor() as usize).min(stops.len() - 2);
        let base = Self::mix(stops[index], stops[index + 1], scaled - index as f32);
        let brightness = (0.12 + intensity.clamp(0.0, 1.0) * 0.62).clamp(0.0, 0.82);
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
        h * (0.835
            - 0.030 * (nx * 7.0 + 0.4).sin()
            - 0.020 * (nx * 15.0 + 2.0).sin()
            - 0.009 * (nx * 27.0 - 1.1).sin())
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
            let wave = (x * 0.024 + self.time * 0.16).sin();
            let y = h * (0.37 + wave * 0.075);
            let pulse = 0.5 + 0.5 * (self.time * 0.34 + i as f32 * 0.8).sin();
            self.glows.push(Glow {
                x,
                y,
                radius: (h * (0.15 + pulse * 0.035)).max(4.0),
                color: Self::aurora_color(nx, 0.82),
                intensity: 0.22 + pulse * 0.13,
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

        // Sparse stars keep the sky quiet and let the curtains carry the scene.
        for y in 0..self.height {
            for x in (0..self.width).step_by(2) {
                let seed = Self::hash(x / 2, y / 2);
                if seed % 211 == 0 && y < self.height * 3 / 4 {
                    let twinkle = 0.5 + 0.5 * (self.time * 1.05 + (seed % 91) as f32 * 0.13).sin();
                    if twinkle > 0.55 {
                        Self::put(
                            &mut frame,
                            x as i32,
                            y as i32,
                            if twinkle > 0.91 { '+' } else { '.' },
                            [113, 151, 190],
                        );
                    }
                }
            }
        }

        // Four broad, flowing curtains. Their centre lines drift at different
        // speeds, while narrow vertical folds provide the familiar silk-like rays.
        for x in 0..self.width {
            let xf = x as f32;
            let nx = xf / w.max(1.0);

            let slow_wave = (xf * 0.020 + self.time * 0.13).sin();
            let middle_wave = (xf * 0.041 - self.time * 0.095 + 1.8).sin();
            let fine_wave = (xf * 0.073 + self.time * 0.075 + 3.0).sin();

            let centers = [
                h * (0.31 + slow_wave * 0.105 + middle_wave * 0.025),
                h * (0.43 + middle_wave * 0.090 + fine_wave * 0.025),
                h * (0.54 + slow_wave * 0.060 - fine_wave * 0.035),
                h * (0.37 + fine_wave * 0.050 + middle_wave * 0.030),
            ];
            let spreads = [
                (h * 0.135).max(2.0),
                (h * 0.155).max(2.0),
                (h * 0.125).max(2.0),
                (h * 0.145).max(2.0),
            ];
            let strengths = [0.64_f32, 0.48, 0.34, 0.22];

            let fold_a = (xf * 0.31 + self.time * 0.52 + slow_wave * 1.7).sin();
            let fold_b = (xf * 0.57 - self.time * 0.37 + middle_wave * 1.3).sin();
            let fold_c = (xf * 0.91 + self.time * 0.24).sin();
            let vertical_folds = 0.44
                + 0.30 * fold_a.abs().powf(1.7)
                + 0.19 * fold_b.abs().powf(2.0)
                + 0.07 * fold_c.abs();

            for y in 0..self.height {
                let yf = y as f32;
                let vertical_phase = (yf * 0.015 + xf * 0.19 + self.time * 0.43).sin();
                let ray_strength = 0.62 + 0.38 * (0.5 + 0.5 * vertical_phase).powf(1.5);
                let mut energy = 0.0_f32;

                for layer in 0..centers.len() {
                    let d = (yf - centers[layer]) / spreads[layer];
                    let envelope = (-d * d * 2.55).exp();
                    let bright_core = (-d * d * 9.0).exp();
                    energy += envelope * strengths[layer] * vertical_folds * ray_strength;
                    energy += bright_core * strengths[layer] * 0.16;
                }

                energy = (energy * 0.48).clamp(0.0, 0.78);
                if energy < 0.045 {
                    continue;
                }

                // Position across the sky controls colour. It is clamped rather
                // than wrapped, preventing a hard seam in the moving gradient.
                let colour_position =
                    (0.045 + nx * 0.91 + slow_wave * 0.022).clamp(0.0, 1.0);
                let colour = Self::aurora_color(colour_position, energy);
                let character = if energy > 0.72 {
                    '@'
                } else if energy > 0.54 {
                    '#'
                } else if energy > 0.36 {
                    '*'
                } else if energy > 0.22 {
                    '+'
                } else if energy > 0.11 {
                    ':'
                } else {
                    '.'
                };
                Self::put(&mut frame, x as i32, y as i32, character, colour);
            }
        }

        // Layered mountain silhouettes anchor the bottom without swallowing
        // the lower edge of the aurora.
        if self.height >= 8 {
            for x in 0..self.width {
                let xf = x as f32;
                let far_peak = (h * (0.805 - 0.016 * (xf * 0.037).sin())).round() as usize;
                let near_peak = self.mountain_height(xf).round() as usize;
                for y in far_peak.min(self.height)..self.height {
                    Self::put(
                        &mut frame,
                        x as i32,
                        y as i32,
                        if y == far_peak { '/' } else { ' ' },
                        [17, 29, 43],
                    );
                }
                for y in near_peak.min(self.height)..self.height {
                    Self::put(
                        &mut frame,
                        x as i32,
                        y as i32,
                        if y == near_peak { '_' } else { ' ' },
                        [7, 16, 27],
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
