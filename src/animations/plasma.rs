use crate::engine::{Animation, Cell, Frame};

pub struct Plasma {
    width: usize,
    height: usize,
    time: f32,
}

impl Plasma {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
        }
    }

    #[inline]
    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    #[inline]
    fn palette(value: f32) -> [u8; 3] {
        const STOPS: [(f32, [u8; 3]); 7] = [
            (0.00, [2, 2, 9]),
            (0.18, [7, 5, 22]),
            (0.34, [19, 10, 48]),
            (0.50, [43, 19, 91]),
            (0.66, [82, 38, 148]),
            (0.82, [145, 86, 207]),
            (1.00, [225, 190, 255]),
        ];
        for pair in STOPS.windows(2) {
            if value <= pair[1].0 {
                let t = (value - pair[0].0) / (pair[1].0 - pair[0].0);
                return Self::mix(pair[0].1, pair[1].1, t);
            }
        }
        STOPS[STOPS.len() - 1].1
    }

    fn render(&mut self, delta: f32, frame: &mut Frame) {
        self.time += delta.clamp(0.0, 0.05);
        let width = self.width.max(1);
        let height = self.height.max(1);
        frame.resize_with(height, || Vec::with_capacity(width));
        for row in frame.iter_mut() {
            row.resize(width, None);
            row.fill(None);
        }

        let t = self.time;
        for y in 0..height {
            let yf = y as f32 * 0.135;
            let vertical = (yf * 1.35 - t * 0.46).cos();
            for x in 0..width {
                let xf = x as f32 * 0.105;
                // Keep the original flowing plasma structure, but make its
                // palette deliberately violet-on-black instead of rainbow.
                let a = (xf + t * 0.52).sin();
                let b = vertical;
                let c = ((xf + yf) * 0.68 + t * 0.31).sin();
                let d = (xf * 0.47 - yf * 0.83 + t * 0.19).cos();
                let value = (a * 0.34 + b * 0.32 + c * 0.24 + d * 0.10) * 0.5 + 0.5;
                let value = value.clamp(0.0, 1.0);

                let contour = (value * 10.0).fract();
                let ridge = (1.0 - (contour - 0.5).abs() * 2.0).max(0.0);
                let ridge = ridge * ridge * ridge;
                let lifted = (value * 0.88 + ridge * 0.12).clamp(0.0, 1.0);
                let mut color = Self::palette(lifted);

                // The brightest filaments get a small lavender phosphor lift.
                let glow = ((ridge - 0.72) / 0.28).clamp(0.0, 1.0) * 0.18;
                color[0] = (color[0] as f32 + 255.0 * glow).min(255.0) as u8;
                color[1] = (color[1] as f32 + 220.0 * glow).min(255.0) as u8;
                color[2] = (color[2] as f32 + 255.0 * glow).min(255.0) as u8;

                let characters = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
                let index = (lifted * 9.0) as usize;
                frame[y][x] = Some(Cell {
                    character: characters[index.min(9)],
                    color,
                });
            }
        }
    }
}

impl Animation for Plasma {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        let mut frame = Vec::new();
        self.render(delta, &mut frame);
        frame
    }

    fn update_into(&mut self, delta: f32, frame: &mut Frame) {
        self.render(delta, frame);
    }
}
