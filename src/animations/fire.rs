
use crate::engine::{Animation, Cell, Frame};

pub struct Fire {
    width: usize,
    height: usize,
    heat: Vec<Vec<f32>>,
    next_heat: Vec<Vec<f32>>,
    fuel: Vec<f32>,
    tick: u32,
}

impl Fire {
    pub fn new(width: usize, height: usize) -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            heat: Vec::new(),
            next_heat: Vec::new(),
            fuel: Vec::new(),
            tick: 0,
        };

        this.resize(width, height);
        this
    }

    // Cheap deterministic noise: avoids expensive random generation
    // for every individual character.
    fn noise(x: usize, y: usize, tick: u32) -> f32 {
        let mut n = (x as u32).wrapping_mul(374761393)
            ^ (y as u32).wrapping_mul(668265263)
            ^ tick.wrapping_mul(2246822519);

        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        n ^= n >> 16;

        (n as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn fire_color(heat: f32) -> [u8; 3] {
        let heat = heat.clamp(0.0, 1.0);

        if heat < 0.35 {
            let t = heat / 0.35;
            [100 + (155.0 * t) as u8, (25.0 * t) as u8, 5]
        } else if heat < 0.7 {
            let t = (heat - 0.35) / 0.35;
            [255, 25 + (155.0 * t) as u8, 5]
        } else {
            let t = (heat - 0.7) / 0.3;
            [255, 180 + (75.0 * t) as u8, 5 + (220.0 * t) as u8]
        }
    }
}

impl Animation for Fire {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);

        self.heat = vec![vec![0.0; self.width]; self.height];
        self.next_heat = vec![vec![0.0; self.width]; self.height];
        self.fuel = vec![0.3; self.width];
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.tick = self.tick.wrapping_add(1);

        let step = (delta * 60.0).clamp(0.0, 3.0);

        // 1. Independent fuel sources along the bottom.
        for x in 0..self.width {
            let variation = Self::noise(x, 0, self.tick);

            self.fuel[x] += variation * 0.025 * step;

            // Sudden bursts create irregular flame peaks.
            if Self::noise(x, 3, self.tick) > 0.975 {
                self.fuel[x] += 0.28 * step;
            }

            // Gradually return towards normal fuel levels.
            self.fuel[x] += (0.62 - self.fuel[x]) * 0.025 * step;
            self.fuel[x] = self.fuel[x].clamp(0.35, 0.85);

            self.heat[self.height - 1][x] = self.fuel[x];
        }

        // 2. Rising heat with irregular turbulence.
        for y in (0..self.height - 1).rev() {
            for x in 0..self.width {
                let drift_noise = Self::noise(x, y, self.tick);

                let drift: i32 = if drift_noise > 0.35 {
                    1
                } else if drift_noise < -0.35 {
                    -1
                } else {
                    0
                };

                let source_x = (x as i32 + drift)
                    .clamp(0, self.width as i32 - 1) as usize;

                let left = source_x.saturating_sub(1);
                let right = (source_x + 1).min(self.width - 1);

                let center = self.heat[y + 1][source_x];
                let left_heat = self.heat[y + 1][left];
                let right_heat = self.heat[y + 1][right];

                let side_noise = Self::noise(x, y + 100, self.tick);
                let side_weight = 0.12 + (side_noise + 1.0) * 0.06;

                let mut rising_heat =
                    center * (1.0 - side_weight * 2.0)
                    + left_heat * side_weight
                    + right_heat * side_weight;

                // Less cooling means taller flames.
                let height_factor = 1.0 - y as f32 / self.height as f32;
                let cooling = 0.006
                    + (Self::noise(x, y + 200, self.tick) + 1.0) * 0.009
                    + height_factor * 0.025;
                
                let turbulence =
                    Self::noise(x, y + 300, self.tick) * 0.085;

                rising_heat += turbulence * step;
                rising_heat -= cooling * step;

                // Occasional extra flare-ups.
                if Self::noise(x, y + 400, self.tick) > 0.985
                    && rising_heat > 0.3
                {
                    rising_heat += 0.12 * step;
                }

                self.next_heat[y][x] = rising_heat.clamp(0.0, 1.0);
            }
        }

        self.next_heat[self.height - 1] =
            self.heat[self.height - 1].clone();

        std::mem::swap(&mut self.heat, &mut self.next_heat);

        // 3. Render the ASCII frame.
        let chars = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
        let mut frame = vec![vec![None; self.width]; self.height];

        for y in 0..self.height {
            for x in 0..self.width {
                let heat = self.heat[y][x];

                if heat < 0.08 {
                    continue;
                }

                let index = (heat * 9.0) as usize;

                frame[y][x] = Some(Cell {
                    character: chars[index.min(9)],
                    color: Self::fire_color(heat),
                });
            }
        }

        frame
    }
}
