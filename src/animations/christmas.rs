
use crate::engine::{Animation, Cell, Frame};
use rand::Rng;

struct Snowflake {
    x: f32,
    y: f32,
    speed: f32,
    drift: f32,
    character: char,
}

pub struct Christmas {
    width: usize,
    height: usize,
    snow: Vec<Snowflake>,
    ground: Vec<usize>,
    time: f32,
}

impl Christmas {
    pub fn new(width: usize, height: usize) -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            snow: Vec::new(),
            ground: Vec::new(),
            time: 0.0,
        };

        this.resize(width, height);
        this
    }

    fn put(
        frame: &mut Frame,
        x: i32,
        y: i32,
        character: char,
        color: [u8; 3],
    ) {
        if y < 0 || x < 0 {
            return;
        }

        let y = y as usize;
        let x = x as usize;

        if y < frame.len() && x < frame[y].len() {
            frame[y][x] = Some(Cell { character, color });
        }
    }

    fn make_snowflake(
        rng: &mut impl Rng,
        width: usize,
        height: usize,
    ) -> Snowflake {
        Snowflake {
            x: rng.random_range(0.0..width.max(1) as f32),
            y: rng.random_range(0.0..height.max(1) as f32),
            speed: rng.random_range(3.0..9.0),
            drift: rng.random_range(-0.5..0.5),
            character: if rng.random_bool(0.2) { '*' } else { '.' },
        }
    }
}

impl Animation for Christmas {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);

        let mut rng = rand::rng();

        let snow_count =
            (self.width * self.height / 90).clamp(8, 100);

        self.snow = (0..snow_count)
            .map(|_| Self::make_snowflake(
                &mut rng,
                self.width,
                self.height,
            ))
            .collect();

        self.ground = (0..self.width)
            .map(|_| rng.random_range(0..3))
            .collect();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let mut rng = rand::rng();
        let dt = delta.clamp(0.0, 0.05);

        self.time += dt;

        let mut frame =
            vec![vec![None; self.width]; self.height];

        let center = (self.width / 2) as i32;
        let ground_y = self.height.saturating_sub(3);

        // 1. Night sky: stars.
        for i in 0..(self.width * self.height / 180).max(3) {
            let x = (i * 37 + 11) % self.width;
            let y = (i * 19 + 3) % self.height.max(1);

            let twinkle =
                ((self.time * 2.0 + i as f32).sin() + 1.0) * 0.5;

            if twinkle > 0.45 && y < ground_y {
                Self::put(
                    &mut frame,
                    x as i32,
                    y as i32,
                    if twinkle > 0.85 { '+' } else { '.' },
                    [130, 165, 205],
                );
            }
        }

        // 2. Moon.
        if self.width > 12 && self.height > 8 {
            let moon_x = (self.width as i32 * 4 / 5).min(
                self.width as i32 - 4,
            );
            let moon_y = 3;

            for (dx, dy, ch) in [
                (0, 0, '('),
                (1, 0, '_'),
                (2, 0, ')'),
                (0, 1, '('),
                (1, 1, '_'),
                (2, 1, ')'),
            ] {
                Self::put(
                    &mut frame,
                    moon_x + dx,
                    moon_y + dy,
                    ch,
                    [190, 215, 245],
                );
            }
        }

        // 3. Snowy ground.
        for x in 0..self.width {
            let ground_height = self.ground[x];
            let top = ground_y.saturating_sub(ground_height);

            for y in top..self.height {
                let ch = if y == top { '_' } else { '.' };

                Self::put(
                    &mut frame,
                    x as i32,
                    y as i32,
                    ch,
                    [190, 215, 240],
                );
            }
        }

        // 4. Christmas tree.
        if self.width >= 9 && self.height >= 10 {
            let tree_height =
                ((self.height as f32 * 0.65) as usize)
                    .clamp(5, self.height.saturating_sub(5));

            let max_half_width =
                ((self.width as f32 * 0.32) as usize).max(2);

            let tree_top =
                ground_y.saturating_sub(tree_height);

            for row in 0..tree_height {
                let y = tree_top + row;

                let half_width =
                    ((row as f32 * 0.58) as usize)
                        .min(max_half_width);

                for dx in -(half_width as i32)..=(half_width as i32) {
                    let x = center + dx;

                    let edge = dx.abs() == half_width as i32;

                    let character = if edge {
                        if dx < 0 { '/' } else { '\\' }
                    } else if (row + dx.unsigned_abs() as usize) % 4 == 0 {
                        '*'
                    } else {
                        '^'
                    };

                    let color = if edge {
                        [35, 155, 90]
                    } else {
                        [25, 115, 65]
                    };

                    Self::put(
                        &mut frame,
                        x,
                        y as i32,
                        character,
                        color,
                    );
                }
            }

            // Trunk.
            for y in ground_y.saturating_sub(2)..ground_y {
                Self::put(
                    &mut frame,
                    center,
                    y as i32,
                    '|',
                    [135, 85, 45],
                );
            }

            // Star.
            Self::put(
                &mut frame,
                center,
                tree_top as i32 - 1,
                '*',
                [255, 220, 80],
            );

            // Blinking Christmas lights.
            let light_colors = [
                [255, 65, 65],
                [255, 220, 70],
                [70, 180, 255],
                [255, 110, 190],
            ];

            for row in (2..tree_height).step_by(3) {
                let half_width =
                    ((row as f32 * 0.58) as usize)
                        .min(max_half_width);

                let offset = ((row * 7) % (half_width * 2 + 1)) as i32
                    - half_width as i32;

                let x = center + offset;
                let y = tree_top + row;

                let color_index =
                    ((row / 3) + (self.time * 2.0) as usize)
                        % light_colors.len();

                Self::put(
                    &mut frame,
                    x,
                    y as i32,
                    'o',
                    light_colors[color_index],
                );
            }
        }

        // 5. Falling snow particles.
        let wind = (self.time * 0.7).sin() * 1.5;

        for flake in &mut self.snow {
            flake.y += flake.speed * dt;
            flake.x += (flake.drift + wind) * dt;

            if flake.y >= self.height as f32 {
                *flake = Self::make_snowflake(
                    &mut rng,
                    self.width,
                    1,
                );
                flake.y = 0.0;
            }

            if flake.x < 0.0 {
                flake.x = self.width as f32 - 1.0;
            } else if flake.x >= self.width as f32 {
                flake.x = 0.0;
            }

            let color = if flake.character == '*' {
                [225, 240, 255]
            } else {
                [155, 190, 220]
            };

            Self::put(
                &mut frame,
                flake.x.round() as i32,
                flake.y.round() as i32,
                flake.character,
                color,
            );
        }

        frame
    }
}
