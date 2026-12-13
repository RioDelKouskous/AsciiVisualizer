
use crate::engine::{Animation, Cell, Frame};

pub struct Aurora {
    width: usize,
    height: usize,
    time: f32,
}

impl Aurora {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
        }
    }

    fn clamp_byte(value: f32) -> u8 {
        value.clamp(0.0, 255.0) as u8
    }

    fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
        let t = ((x - edge0) / (edge1 - edge0))
            .clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn color_for(intensity: f32, hue: f32) -> [u8; 3] {
        let green = [35.0, 245.0, 125.0];
        let cyan = [45.0, 220.0, 255.0];
        let purple = [185.0, 90.0, 255.0];

        let base = if hue < 0.5 {
            let t = hue * 2.0;
            [
                green[0] + (cyan[0] - green[0]) * t,
                green[1] + (cyan[1] - green[1]) * t,
                green[2] + (cyan[2] - green[2]) * t,
            ]
        } else {
            let t = (hue - 0.5) * 2.0;
            [
                cyan[0] + (purple[0] - cyan[0]) * t,
                cyan[1] + (purple[1] - cyan[1]) * t,
                cyan[2] + (purple[2] - cyan[2]) * t,
            ]
        };

        // Brighter areas become slightly more luminous.
        let white_mix = (intensity - 0.72).clamp(0.0, 1.0) * 0.35;

        [
            Self::clamp_byte(
                (base[0] * intensity) * (1.0 - white_mix)
                    + 255.0 * white_mix,
            ),
            Self::clamp_byte(
                (base[1] * intensity) * (1.0 - white_mix)
                    + 255.0 * white_mix,
            ),
            Self::clamp_byte(
                (base[2] * intensity) * (1.0 - white_mix)
                    + 255.0 * white_mix,
            ),
        ]
    }

    fn put(
        frame: &mut Frame,
        x: usize,
        y: usize,
        character: char,
        color: [u8; 3],
    ) {
        if y < frame.len() && x < frame[y].len() {
            frame[y][x] = Some(Cell { character, color });
        }
    }

    fn star_value(x: usize, y: usize) -> u32 {
        let mut n = (x as u32).wrapping_mul(374761393)
            ^ (y as u32).wrapping_mul(668265263);

        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        n ^ (n >> 16)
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

            let wave1 = (xf * 0.075 + self.time * 0.34).sin();
            let wave2 = (xf * 0.037 - self.time * 0.21 + 1.7).sin();
            let wave3 = (xf * 0.13 + self.time * 0.16 + 3.0).sin();

            let curtain1 =
                height * 0.28 + (wave1 * 0.12 + wave2 * 0.10) * height;
            let curtain2 =
                height * 0.43 + (wave2 * 0.7 + wave3 * 0.3) * height * 0.48;
            let curtain3 =
                height * 0.17 + (wave1 * 0.4 - wave2 * 0.6) * height * 0.45;

            for y in 0..self.height {
                let yf = y as f32;

                let d1 = (yf - curtain1).abs() / (height * 0.34).max(1.0);
                let d2 = (yf - curtain2).abs() / (height * 0.29).max(1.0);
                let d3 = (yf - curtain3).abs() / (height * 0.23).max(1.0);

                // Wide, soft atmospheric halos.
                let halo1 = 1.0 - Self::smoothstep(0.0, 1.0, d1);
                let halo2 = 1.0 - Self::smoothstep(0.0, 1.0, d2);
                let halo3 = 1.0 - Self::smoothstep(0.0, 1.0, d3);

                // Narrower, brighter inner curtains.
                let core1 = 1.0 - Self::smoothstep(0.0, 0.34, d1);
                let core2 = 1.0 - Self::smoothstep(0.0, 0.32, d2);
                let core3 = 1.0 - Self::smoothstep(0.0, 0.30, d3);

                let halo = (halo1 * 0.38
                    + halo2 * 0.32
                    + halo3 * 0.22)
                    .clamp(0.0, 1.0);

                let core = (core1 * 0.65
                    + core2 * 0.48
                    + core3 * 0.38)
                    .clamp(0.0, 1.0);

                let rays = 0.82
                    + (xf * 0.31 + self.time * 0.8 + wave2 * 2.0)
                        .sin()
                        .abs() * 0.18
                    + (xf * 0.17 - self.time * 0.5 + wave1)
                        .sin()
                        .abs() * 0.12;

                let shimmer = 0.88
                    + (xf * 0.09 + self.time * 1.2).sin().abs() * 0.12;

                let fade = (1.0 - (yf / height).powf(2.0) * 0.35)
                    .clamp(0.0, 1.0);

                // Combine glow and the brighter curtain cores.
                let intensity =
                    (halo * 0.38 + core * 0.72) * rays * shimmer * fade;

                if intensity < 0.035 {
                    continue;
                }

                let hue = (
                    xf / width.max(1.0) * 0.65
                        + self.time * 0.025
                        + wave3 * 0.12
                )
                .clamp(0.0, 0.999);

                let brightness = intensity.clamp(0.0, 1.0);
                let color = Self::color_for(brightness, hue);

                let character = if brightness > 0.88 {
                    '@'
                } else if brightness > 0.70 {
                    '#'
                } else if brightness > 0.52 {
                    '*'
                } else if brightness > 0.34 {
                    '+'
                } else if brightness > 0.18 {
                    ':'
                } else {
                    '.'
                };

                Self::put(&mut frame, x, y, character, color);
            }
        }

        // Twinkling stars.
        for y in 0..self.height {
            for x in 0..self.width {
                let hash = Self::star_value(x, y);

                if hash % 97 != 0 {
                    continue;
                }

                let twinkle =
                    ((self.time * 1.8 + (hash % 100) as f32).sin() + 1.0)
                        * 0.5;

                if twinkle > 0.55 && y < self.height * 2 / 3 {
                    let character = if twinkle > 0.9 { '+' } else { '.' };
                    Self::put(
                        &mut frame,
                        x,
                        y,
                        character,
                        [150, 190, 235],
                    );
                }
            }
        }

        // Dark mountain silhouette in the foreground.
        if self.height >= 8 {
            let horizon = (self.height * 4 / 5).min(self.height - 1);

            for x in 0..self.width {
                let xf = x as f32;

                let mountain1 = (xf * 0.10).sin() * height * 0.045;
                let mountain2 =
                    (xf * 0.045 + 2.0).sin() * height * 0.035;

                let peak =
                    (horizon as f32 - mountain1 - mountain2).max(0.0)
                        as usize;

                for y in peak..self.height {
                    Self::put(
                        &mut frame,
                        x,
                        y,
                        if y == peak { '/' } else { ' ' },
                        [12, 24, 35],
                    );
                }
            }
        }

        frame
    }
}
