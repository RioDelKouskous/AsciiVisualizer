
use rand::Rng;

use crate::engine::{Animation, Cell, Frame};

pub struct Nebula {
    width: usize,
    height: usize,
    time: f32,
    stars: Vec<Star>,
    shooting_stars: Vec<ShootingStar>,
}

struct Star {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
    brightness: f32,
}

struct ShootingStar {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

impl Nebula {
    pub fn new(width: usize, height: usize) -> Self {
        let mut nebula = Self {
            width,
            height,
            time: 0.0,
            stars: Vec::new(),
            shooting_stars: Vec::new(),
        };

        nebula.create_stars();
        nebula
    }

    fn create_stars(&mut self) {
        let mut rng = rand::rng();

        self.stars = (0..65)
            .map(|_| Star {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.0..self.height.max(1) as f32),
                speed: rng.random_range(0.15..0.65),
                phase: rng.random_range(0.0..6.28),
                brightness: rng.random_range(0.3..0.8),
            })
            .collect();
    }

    fn hash_noise(x: i32, y: i32) -> f32 {
        let mut n = x
            .wrapping_mul(374761393)
            .wrapping_add(y.wrapping_mul(668265263));

        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        n ^= n >> 16;

        (n as u32) as f32 / u32::MAX as f32
    }

    fn smooth_noise(x: f32, y: f32) -> f32 {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;

        let fx = x - x.floor();
        let fy = y - y.floor();

        let sx = fx * fx * (3.0 - 2.0 * fx);
        let sy = fy * fy * (3.0 - 2.0 * fy);

        let a = Self::hash_noise(ix, iy);
        let b = Self::hash_noise(ix + 1, iy);
        let c = Self::hash_noise(ix, iy + 1);
        let d = Self::hash_noise(ix + 1, iy + 1);

        let top = a + (b - a) * sx;
        let bottom = c + (d - c) * sx;

        top + (bottom - top) * sy
    }

    fn fbm(x: f32, y: f32) -> f32 {
        let mut value = 0.0;
        let mut amplitude = 0.5;
        let mut frequency = 1.0;
        let mut total = 0.0;

        for _ in 0..4 {
            value += Self::smooth_noise(
                x * frequency,
                y * frequency,
            ) * amplitude;

            total += amplitude;
            amplitude *= 0.5;
            frequency *= 2.0;
        }

        value / total
    }

    fn cloud_field(x: f32, y: f32, time: f32) -> f32 {
        // Normalized coordinates make the clouds resize correctly.
        let nx = x * 3.2;
        let ny = y * 2.0;

        // Slowly moving distortion.
        let warp_x = Self::fbm(
            nx * 0.7 + time * 0.025,
            ny * 0.7,
        );

        let warp_y = Self::fbm(
            nx * 0.7,
            ny * 0.7 - time * 0.018,
        );

        let px = nx + (warp_x - 0.5) * 1.1;
        let py = ny + (warp_y - 0.5) * 1.1;

        // Large-scale formations.
        let large = Self::fbm(
            px + time * 0.012,
            py - time * 0.008,
        );

        // Smaller wisps.
        let detail = Self::fbm(
            px * 2.2 - time * 0.018,
            py * 2.2 + time * 0.012,
        );

        // Combine the large clouds and their details.
        large * 0.78 + detail * 0.22
    }

    fn cloud_color(value: f32) -> [u8; 3] {
        let stops = [
            (0.00, [5, 6, 18]),
            (0.20, [14, 9, 38]),
            (0.35, [48, 19, 92]),
            (0.48, [115, 34, 145]),
            (0.60, [190, 55, 155]),
            (0.72, [85, 100, 195]),
            (0.84, [35, 185, 195]),
            (1.00, [190, 155, 240]),
        ];

        let value = value.clamp(0.0, 1.0);

        for pair in stops.windows(2) {
            let (start, color_a) = pair[0];
            let (end, color_b) = pair[1];

            if value <= end {
                let t = (value - start) / (end - start);

                return [
                    (color_a[0] as f32
                        + (color_b[0] as f32 - color_a[0] as f32) * t) as u8,
                    (color_a[1] as f32
                        + (color_b[1] as f32 - color_a[1] as f32) * t) as u8,
                    (color_a[2] as f32
                        + (color_b[2] as f32 - color_a[2] as f32) * t) as u8,
                ];
            }
        }

        stops[stops.len() - 1].1
    }
}

impl Animation for Nebula {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.create_stars();
            self.shooting_stars.clear();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let width = self.width;
        let height = self.height;

        let mut frame = vec![vec![None; width]; height];

        if width == 0 || height == 0 {
            return frame;
        }

        // Draw the cosmic clouds.
        for y in 0..height {
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let ny = y as f32 / height as f32;

                let field = Self::cloud_field(nx, ny, self.time);

                let intensity = ((field - 0.15) / 0.20)
                    .clamp(0.0, 1.0);

                if intensity > 0.03 {
                    let characters = [
                        '.', '.', ':', ':', '-', '=', '+', '*', '#', '@',
                    ];

                    let index = (intensity * 9.0) as usize;

                    frame[y][x] = Some(Cell {
                        character: characters[index.min(9)],
                        color: Self::cloud_color(intensity),
                    });
                }
            }
        }

        // Twinkling background stars.
        for star in &mut self.stars {
            star.phase += delta * 1.5;
            star.y += star.speed * delta;

            if star.y >= height as f32 {
                star.y = 0.0;
            }

            let twinkle =
                (star.phase.sin() * 0.5 + 0.5) * star.brightness;

            let x = star.x as usize;
            let y = star.y as usize;

            if x < width && y < height && twinkle > 0.48 {
                frame[y][x] = Some(Cell {
                    character: if twinkle > 0.7 { '*' } else { '.' },
                    color: [170, 190, 255],
                });
            }
        }

        // Occasionally spawn shooting stars.
        let mut rng = rand::rng();

        if rng.random_range(0..1000) < 2 {
            self.shooting_stars.push(ShootingStar {
                x: rng.random_range(0.0..width as f32),
                y: rng.random_range(0.0..(height / 2).max(1) as f32),
                vx: 18.0,
                vy: 7.0,
                life: 1.0,
            });
        }

        // Update shooting stars.
        for star in &mut self.shooting_stars {
            star.x += star.vx * delta;
            star.y += star.vy * delta;
            star.life -= delta * 0.65;

            for trail in 0..5 {
                let x = star.x as isize - trail;
                let y = star.y as isize - trail / 3;

                if x >= 0
                    && y >= 0
                    && (x as usize) < width
                    && (y as usize) < height
                {
                    frame[y as usize][x as usize] = Some(Cell {
                        character: if trail == 0 { '*' } else { '.' },
                        color: [210, 220, 255],
                    });
                }
            }
        }

        self.shooting_stars.retain(|star| {
            star.life > 0.0
                && star.x < width as f32
                && star.y < height as f32
        });

        frame
    }
}