
use crate::engine::{Animation, Frame, Cell};
use rand::Rng;

pub struct Matrix {
    width: usize,
    height: usize,
    drops: Vec<f32>,
    speeds: Vec<f32>,
    lengths: Vec<usize>,
}

impl Matrix {
    pub fn new(width: usize, height: usize) -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            drops: Vec::new(),
            speeds: Vec::new(),
            lengths: Vec::new(),
        };
        this.resize(width, height);
        this
    }
}

impl Animation for Matrix {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);

        let mut rng = rand::rng();

        self.drops = (0..self.width)
            .map(|_| rng.random_range(-30.0..self.height as f32))
            .collect();

        self.speeds = (0..self.width)
            .map(|_| rng.random_range(8.0..18.0))
            .collect();

        self.lengths = (0..self.width)
            .map(|_| rng.random_range(8..22))
            .collect();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let mut rng = rand::rng();
        let mut frame = vec![vec![None; self.width]; self.height];

        let chars = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ@#$%";

        for x in 0..self.width {
            self.drops[x] += self.speeds[x] * delta;

            let head = self.drops[x] as isize;
            let length = self.lengths[x] as isize;

            for distance in 0..length {
                let y = head - distance;

                if y < 0 || y >= self.height as isize {
                    continue;
                }

                let brightness = if distance == 0 {
                    255
                } else {
                    ((1.0 - distance as f32 / length as f32) * 190.0) as u8
                };

                let character = chars
                    .chars()
                    .nth(rng.random_range(0..chars.len()))
                    .unwrap();

                frame[y as usize][x] = Some(Cell {
                    character,
                    color: [brightness / 3, brightness, brightness / 3],
                });
            }

            if head > self.height as isize + length {
                self.drops[x] = rng.random_range(-30.0..0.0);
                self.speeds[x] = rng.random_range(8.0..18.0);
                self.lengths[x] = rng.random_range(8..22);
            }
        }

        frame
    }
}
