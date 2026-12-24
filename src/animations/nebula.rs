use rand::Rng;

use crate::engine::{Animation, Cell, Frame};

pub struct Nebula {
    width: usize,
    height: usize,
    time: f32,
    stars: Vec<Star>,
    shooting_stars: Vec<ShootingStar>,
    field_width: usize,
    field_height: usize,
    cloud_field: Vec<f32>,
}

struct Star {
    x: f32,
    y: f32,
    phase: f32,
    frequency: f32,
    brightness: f32,
    tint: [u8; 3],
}

struct ShootingStar {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

impl Nebula {
    const FIELD_STEP: usize = 3;

    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            stars: Vec::new(),
            shooting_stars: Vec::new(),
            field_width: 0,
            field_height: 0,
            cloud_field: Vec::new(),
        };
        scene.seed_stars();
        scene
    }

    fn seed_stars(&mut self) {
        let mut rng = rand::rng();
        self.stars = (0..112)
            .map(|_| {
                let tint = match rng.random_range(0..5) {
                    0 => [164, 184, 255],
                    1 => [207, 190, 255],
                    2 => [255, 171, 211],
                    3 => [255, 213, 176],
                    _ => [134, 202, 255],
                };
                Star {
                    x: rng.random_range(0.0..self.width as f32),
                    y: rng.random_range(0.0..self.height as f32),
                    phase: rng.random_range(0.0..std::f32::consts::TAU),
                    frequency: rng.random_range(0.45..1.6),
                    brightness: rng.random_range(0.38..1.0),
                    tint,
                }
            })
            .collect();
    }

    #[inline]
    fn hash_noise(x: i32, y: i32) -> f32 {
        let mut n = x.wrapping_mul(374_761_393)
            .wrapping_add(y.wrapping_mul(668_265_263));
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        n as u32 as f32 / u32::MAX as f32
    }

    #[inline]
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

    #[inline]
    fn fbm(x: f32, y: f32) -> f32 {
        let a = Self::smooth_noise(x, y);
        let b = Self::smooth_noise(x * 2.03 + 13.7, y * 2.03 - 7.1);
        let c = Self::smooth_noise(x * 4.11 - 5.3, y * 4.11 + 19.2);
        a * 0.57 + b * 0.29 + c * 0.14
    }

    #[inline]
    fn sample_cloud(x: f32, y: f32, time: f32) -> f32 {
        let nx = x * 2.8;
        let ny = y * 2.1;
        let warp = Self::smooth_noise(nx * 0.55 + time * 0.018, ny * 0.55 - time * 0.011);
        let warp_y = Self::smooth_noise(nx * 0.55 - 8.4, ny * 0.55 + time * 0.014 + 4.2);
        let px = nx + (warp - 0.5) * 1.25;
        let py = ny + (warp_y - 0.5) * 1.05;
        let broad = Self::fbm(px + time * 0.009, py - time * 0.006);
        let filament = (px * 5.1 + (py * 2.6 + time * 0.035).sin() * 1.15).sin()
            * (py * 3.4 - time * 0.025).cos();
        let ribbon = 1.0 - (((y - (0.49 + (x - 0.5) * 0.19)) / 0.30).powi(2)).min(1.0);
        (broad * 0.78 + filament * 0.045 + ribbon * 0.16).clamp(0.0, 1.0)
    }

    fn rebuild_cloud_field(&mut self) {
        self.field_width = self.width.div_ceil(Self::FIELD_STEP).max(2);
        self.field_height = self.height.div_ceil(Self::FIELD_STEP).max(2);
        self.cloud_field.resize(self.field_width * self.field_height, 0.0);

        let fw = self.field_width;
        let fh = self.field_height;
        for gy in 0..fh {
            let ny = gy as f32 / (fh - 1) as f32;
            for gx in 0..fw {
                let nx = gx as f32 / (fw - 1) as f32;
                self.cloud_field[gy * fw + gx] = Self::sample_cloud(nx, ny, self.time);
            }
        }
    }

    #[inline]
    fn sample_cached_field(&self, x: usize, y: usize) -> f32 {
        let nx = x as f32 / self.width.saturating_sub(1).max(1) as f32;
        let ny = y as f32 / self.height.saturating_sub(1).max(1) as f32;
        let gx = nx * (self.field_width - 1) as f32;
        let gy = ny * (self.field_height - 1) as f32;
        let x0 = gx.floor() as usize;
        let y0 = gy.floor() as usize;
        let x1 = (x0 + 1).min(self.field_width - 1);
        let y1 = (y0 + 1).min(self.field_height - 1);
        let tx = gx - x0 as f32;
        let ty = gy - y0 as f32;
        let a = self.cloud_field[y0 * self.field_width + x0];
        let b = self.cloud_field[y0 * self.field_width + x1];
        let c = self.cloud_field[y1 * self.field_width + x0];
        let d = self.cloud_field[y1 * self.field_width + x1];
        let top = a + (b - a) * tx;
        let bottom = c + (d - c) * tx;
        top + (bottom - top) * ty
    }

    #[inline]
    fn ramp(value: f32) -> [u8; 3] {
        const STOPS: [(f32, [u8; 3]); 8] = [
            (0.00, [4, 5, 20]),
            (0.16, [13, 12, 49]),
            (0.30, [35, 29, 94]),
            (0.43, [77, 42, 139]),
            (0.56, [151, 59, 164]),
            (0.68, [218, 104, 186]),
            (0.82, [104, 151, 226]),
            (1.00, [224, 206, 255]),
        ];
        let value = value.clamp(0.0, 1.0);
        for pair in STOPS.windows(2) {
            let (a, ca) = pair[0];
            let (b, cb) = pair[1];
            if value <= b {
                let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
                return [
                    (ca[0] as f32 + (cb[0] as f32 - ca[0] as f32) * t) as u8,
                    (ca[1] as f32 + (cb[1] as f32 - ca[1] as f32) * t) as u8,
                    (ca[2] as f32 + (cb[2] as f32 - ca[2] as f32) * t) as u8,
                ];
            }
        }
        STOPS[STOPS.len() - 1].1
    }

    fn render(&mut self, delta: f32, frame: &mut Frame) {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.rebuild_cloud_field();

        frame.resize_with(self.height, || Vec::with_capacity(self.width));
        for row in frame.iter_mut() {
            row.resize(self.width, None);
            row.fill(None);
        }

        let width = self.width;
        let height = self.height;
        let aspect = width as f32 / height.max(1) as f32;

        for y in 0..height {
            let ny = y as f32 / height.max(1) as f32;
            for x in 0..width {
                let nx = x as f32 / width.max(1) as f32;
                let field = self.sample_cached_field(x, y);

                let cloud_a = (-(((nx - 0.34) / 0.28).powi(2)
                    + ((ny - 0.43) / 0.34).powi(2)) * 0.75).exp();
                let cloud_b = (-(((nx - 0.72) / 0.22).powi(2)
                    + ((ny - 0.61) / 0.25).powi(2)) * 0.85).exp();
                let filament = ((field * 18.0 + ny * 7.0 - self.time * 0.09).sin() * 0.5 + 0.5);
                let density = (field * 0.66 + cloud_a * 0.16 + cloud_b * 0.13
                    + filament * 0.055 - 0.24).clamp(0.0, 0.72);
                let intensity = (density / 0.72).clamp(0.0, 1.0);

                if intensity > 0.045 {
                    let bright_knot = ((intensity - 0.58) / 0.42).clamp(0.0, 1.0);
                    let color = Self::ramp((intensity * 0.92 + bright_knot * 0.08).clamp(0.0, 1.0));
                    let turbulence = (field * 15.0 + nx * 9.0 + self.time * 0.12).sin().abs();
                    let character = if bright_knot > 0.72 {
                        if turbulence > 0.56 { '@' } else { '#' }
                    } else if intensity > 0.68 {
                        if turbulence > 0.62 { '%' } else { '*' }
                    } else if intensity > 0.45 {
                        if turbulence > 0.70 { '+' } else { '=' }
                    } else if intensity > 0.22 {
                        if turbulence > 0.64 { ':' } else { '.' }
                    } else {
                        '.'
                    };
                    frame[y][x] = Some(Cell { character, color });
                }
            }
        }

        for star in &mut self.stars {
            star.phase += dt * star.frequency;
            let twinkle = (star.phase.sin() * 0.5 + 0.5) * star.brightness;
            let x = star.x as usize;
            let y = star.y as usize;
            if x < width && y < height && twinkle > 0.34 {
                let scale = if twinkle > 0.82 { 1.0 } else { 0.62 };
                frame[y][x] = Some(Cell {
                    character: if twinkle > 0.86 { '*' } else if twinkle > 0.58 { '+' } else { '.' },
                    color: [
                        (star.tint[0] as f32 * scale) as u8,
                        (star.tint[1] as f32 * scale) as u8,
                        (star.tint[2] as f32 * scale) as u8,
                    ],
                });
            }
        }

        let mut rng = rand::rng();
        if rng.random_range(0..1800) < 1 {
            self.shooting_stars.push(ShootingStar {
                x: rng.random_range(0.0..width as f32),
                y: rng.random_range(0.0..(height as f32 * 0.52)),
                vx: rng.random_range(13.0..22.0),
                vy: rng.random_range(3.0..8.0),
                life: 1.0,
            });
        }
        for star in &mut self.shooting_stars {
            star.x += star.vx * dt;
            star.y += star.vy * dt;
            star.life -= dt * 0.72;
            for trail in 0..7 {
                let px = star.x as isize - trail;
                let py = star.y as isize - trail / 3;
                if px >= 0 && py >= 0 && (px as usize) < width && (py as usize) < height {
                    let strength = (1.0 - trail as f32 / 7.0) * star.life.clamp(0.0, 1.0);
                    frame[py as usize][px as usize] = Some(Cell {
                        character: if trail == 0 { '*' } else { '.' },
                        color: [
                            (178.0 + strength * 77.0) as u8,
                            (188.0 + strength * 67.0) as u8,
                            255,
                        ],
                    });
                }
            }
        }
        self.shooting_stars.retain(|star| {
            star.life > 0.0 && star.x < width as f32 && star.y < height as f32
        });

        let _ = aspect;
    }
}

impl Animation for Nebula {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.field_width = 0;
            self.field_height = 0;
            self.cloud_field.clear();
            self.seed_stars();
            self.shooting_stars.clear();
        }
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
