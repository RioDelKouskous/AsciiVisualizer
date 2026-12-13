
use crate::engine::{Animation, Frame, Cell};

pub struct Plasma {
    width: usize,
    height: usize,
    time: f32,
}

impl Plasma {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, time: 0.0 }
    }
}

impl Animation for Plasma {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let chars = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
        let mut frame = vec![vec![None; self.width]; self.height];

        for y in 0..self.height {
            for x in 0..self.width {
                let xf = x as f32 * 0.12;
                let yf = y as f32 * 0.16;

                let value = (
                    (xf + self.time).sin()
                    + (yf * 1.5 - self.time).cos()
                    + ((xf + yf) * 0.7 + self.time).sin()
                ) / 3.0;

                let intensity = (value + 1.0) / 2.0;
                let index = (intensity * 9.0) as usize;

                frame[y][x] = Some(Cell {
                    character: chars[index.min(9)],
                    color: [
                        (intensity * 255.0) as u8,
                        ((1.0 - intensity) * 120.0) as u8,
                        (180.0 + intensity * 75.0) as u8,
                    ],
                });
            }
        }

        frame
    }
}
