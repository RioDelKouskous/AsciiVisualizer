
use crate::engine::{Animation, Frame, Cell};

pub struct Waves {
    width: usize,
    height: usize,
    time: f32,
}

impl Waves {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, time: 0.0 }
    }
}

impl Animation for Waves {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let mut frame = vec![vec![None; self.width]; self.height];
        let chars = [' ', '.', ':', '-', '=', '+', '*', '#', '@'];

        for x in 0..self.width {
            let wave = (
                (x as f32 * 0.12 + self.time * 2.0).sin()
                + (x as f32 * 0.045 - self.time).cos()
            ) * 0.25 + 0.5;

            let center = wave * self.height as f32;

            for y in 0..self.height {
                let distance = (y as f32 - center).abs();
                let intensity = (1.0 - distance / 12.0).clamp(0.0, 1.0);

                if intensity > 0.05 {
                    let index = (intensity * 8.0) as usize;

                    frame[y][x] = Some(Cell {
                        character: chars[index.min(8)],
                        color: [
                            0,
                            (intensity * 220.0) as u8,
                            (120.0 + intensity * 135.0) as u8,
                        ],
                    });
                }
            }
        }

        frame
    }
}
