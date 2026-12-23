use crate::engine::{Animation, Cell, Frame};

pub struct Plasma {
    width: usize,
    height: usize,
    time: f32,
}

impl Plasma {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width: width.max(1), height: height.max(1), time: 0.0 }
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn palette(value: f32) -> [u8; 3] {
        const STOPS: [(f32, [u8; 3]); 7] = [
            (0.00, [5, 8, 28]),
            (0.18, [35, 29, 112]),
            (0.34, [81, 57, 190]),
            (0.50, [24, 155, 218]),
            (0.66, [41, 222, 192]),
            (0.82, [231, 91, 174]),
            (1.00, [255, 203, 123]),
        ];
        let value = value.clamp(0.0, 1.0);
        for pair in STOPS.windows(2) {
            if value <= pair[1].0 {
                let t = (value - pair[0].0) / (pair[1].0 - pair[0].0);
                return Self::mix(pair[0].1, pair[1].1, t);
            }
        }
        STOPS[STOPS.len() - 1].1
    }
}

impl Animation for Plasma {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
        let width = self.width.max(1);
        let height = self.height.max(1);
        let aspect = width as f32 / height as f32;
        let mut frame = vec![vec![None; width]; height];

        // A pair of orbiting vortices creates a living, three-dimensional interference field.
        let orbit_a = (self.time * 0.31).sin() * 0.22;
        let orbit_b = (self.time * 0.23 + 2.1).cos() * 0.19;
        for y in 0..height {
            let ny = (y as f32 / height as f32 - 0.5) * 2.0;
            for x in 0..width {
                let nx = (x as f32 / width as f32 - 0.5) * 2.0 * aspect;
                let r1 = ((nx - orbit_a).powi(2) + (ny + 0.12).powi(2)).sqrt();
                let r2 = ((nx + orbit_b).powi(2) + (ny - 0.16).powi(2)).sqrt();
                let angle = ny.atan2(nx);
                let radial = (r1 * 8.2 - self.time * 1.2).sin();
                let orbital = (r2 * 6.4 + angle * 2.6 + self.time * 0.82).cos();
                let woven = ((nx * 5.0 + ny * 3.7 + self.time * 0.34).sin()
                    * (ny * 6.4 - nx * 2.2 - self.time * 0.26).cos());
                let interference = (radial * 0.36 + orbital * 0.30 + woven * 0.34);
                let rings = (r1 * 13.0 - r2 * 4.0 + angle * 2.0).sin().abs();
                let value = ((interference * 0.5 + 0.5) * 0.82 + rings * 0.18).clamp(0.0, 1.0);

                let depth = (1.0 - (nx * nx * 0.13 + ny * ny * 0.16)).clamp(0.58, 1.0);
                let highlight = ((value - 0.72) / 0.28).clamp(0.0, 1.0);
                let mut color = Self::palette(value);
                for component in &mut color {
                    *component = (*component as f32 * depth) as u8;
                }

                // Isolines keep the field tactile instead of reading as a flat gradient.
                let contour = (value * 18.0).fract();
                let line = (1.0 - (contour - 0.5).abs() * 2.0).powi(10);
                let glow = highlight * 0.28 + line * 0.10;
                color = [
                    (color[0] as f32 + 255.0 * glow).min(255.0) as u8,
                    (color[1] as f32 + 225.0 * glow).min(255.0) as u8,
                    (color[2] as f32 + 255.0 * glow).min(255.0) as u8,
                ];

                let glyph = if highlight > 0.72 {
                    '@'
                } else if line > 0.75 {
                    if value > 0.62 { '#' } else { '*' }
                } else if value > 0.68 {
                    '+'
                } else if value > 0.42 {
                    '='
                } else if value > 0.22 {
                    ':'
                } else {
                    '.'
                };
                frame[y][x] = Some(Cell { character: glyph, color });
            }
        }

        // A few tiny white glints orbit the brighter vortices.
        for index in 0..5 {
            let phase = self.time * (0.22 + index as f32 * 0.025)
                + index as f32 * std::f32::consts::TAU / 5.0;
            let x = (width as f32 * (0.5 + phase.cos() * (0.18 + index as f32 * 0.015))) as usize;
            let y = (height as f32 * (0.5 + phase.sin() * 0.23)) as usize;
            if let Some(row) = frame.get_mut(y.min(height - 1)) {
                if let Some(slot) = row.get_mut(x.min(width - 1)) {
                    *slot = Some(Cell { character: '*', color: [221, 239, 255] });
                }
            }
        }

        frame
    }
}
