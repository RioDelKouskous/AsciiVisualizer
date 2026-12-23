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
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            stars: Vec::new(),
            shooting_stars: Vec::new(),
        };
        scene.seed_stars();
        scene
    }

    fn seed_stars(&mut self) {
        let mut rng = rand::rng();
        self.stars = (0..145).map(|_| {
            let tint = match rng.random_range(0..5) {
                0 => [166, 191, 255],
                1 => [102, 222, 255],
                2 => [255, 164, 220],
                3 => [255, 207, 151],
                _ => [216, 207, 255],
            };
            Star {
                x: rng.random_range(0.0..self.width as f32),
                y: rng.random_range(0.0..self.height as f32),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                frequency: rng.random_range(0.65..2.2),
                brightness: rng.random_range(0.35..1.0),
                tint,
            }
        }).collect();
    }

    fn hash_noise(x: i32, y: i32) -> f32 {
        let mut n = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        n as u32 as f32 / u32::MAX as f32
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
        let mut sum = 0.0;
        let mut amplitude = 0.54;
        let mut frequency = 1.0;
        let mut total = 0.0;
        for _ in 0..4 {
            sum += Self::smooth_noise(x * frequency, y * frequency) * amplitude;
            total += amplitude;
            amplitude *= 0.48;
            frequency *= 2.03;
        }
        sum / total
    }

    fn cloud_field(x: f32, y: f32, time: f32) -> (f32, f32) {
        let base_x = x * 3.5;
        let base_y = y * 2.7;
        let warp_a = Self::fbm(base_x * 0.66 + time * 0.024, base_y * 0.66 - time * 0.012);
        let warp_b = Self::fbm(base_x * 0.66 - 1.7, base_y * 0.66 + time * 0.018 + 3.2);
        let px = base_x + (warp_a - 0.5) * 1.45;
        let py = base_y + (warp_b - 0.5) * 1.35;
        let broad = Self::fbm(px + time * 0.013, py - time * 0.009);
        let detail = Self::fbm(px * 2.1 - time * 0.02, py * 2.0 + time * 0.014);
        let filament = (px * 7.3 + (py * 2.5 + time * 0.07).sin() * 1.9).sin()
            * (py * 5.2 - time * 0.05).cos();
        (broad * 0.70 + detail * 0.30 + filament * 0.045, broad)
    }

    fn ramp(value: f32) -> [u8; 3] {
        const STOPS: [(f32, [u8; 3]); 8] = [
            (0.00, [5, 7, 23]),
            (0.18, [19, 17, 61]),
            (0.31, [49, 39, 130]),
            (0.44, [98, 56, 184]),
            (0.56, [181, 67, 174]),
            (0.68, [67, 151, 210]),
            (0.80, [44, 209, 205]),
            (1.00, [255, 192, 166]),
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
}

impl Animation for Nebula {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.seed_stars();
            self.shooting_stars.clear();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let aspect = width as f32 / height as f32;
        let mut frame = vec![vec![None; width]; height];

        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let (field, broad) = Self::cloud_field(nx, ny, self.time);
                let center = ((nx - 0.48) * aspect * 0.72 + (ny - 0.49) * 0.20).abs();
                let cloud_band = 1.0 - (center / 0.58).clamp(0.0, 1.0);
                let rift = ((nx * 5.4 - ny * 2.1 + (ny * 8.0 + self.time * 0.06).sin() * 0.38).sin() * 0.5 + 0.5);
                let sculpted = field * 0.78 + cloud_band * 0.12 + rift * 0.08 + broad * 0.12;
                let density = ((sculpted - 0.38) / 0.40).clamp(0.0, 1.0);
                let wisps = ((field * 17.0 + self.time * 0.11).sin() * 0.5 + 0.5)
                    * (density * 0.20);
                let intensity = (density + wisps).clamp(0.0, 1.0);
                if intensity > 0.025 {
                    let color_value = (0.12 + intensity * 0.78 + cloud_band * 0.08).clamp(0.0, 1.0);
                    let color = Self::ramp(color_value);
                    let band = (field * 19.0 + broad * 7.0 + self.time * 0.12).sin().abs();
                    let character = if intensity > 0.82 {
                        if band > 0.72 { '@' } else { '#' }
                    } else if intensity > 0.61 {
                        if band > 0.64 { '%' } else { '*' }
                    } else if intensity > 0.38 {
                        if band > 0.58 { '+' } else { '=' }
                    } else if intensity > 0.15 {
                        if band > 0.70 { ':' } else { '.' }
                    } else {
                        '.'
                    };
                    frame[y][x] = Some(Cell { character, color });
                }
            }
        }

        // Stars have their own colour temperature and restrained, individual twinkle.
        for star in &mut self.stars {
            star.phase += dt * star.frequency;
            let twinkle = (star.phase.sin() * 0.5 + 0.5) * star.brightness;
            let x = star.x as usize;
            let y = star.y as usize;
            if x < width && y < height && twinkle > 0.30 {
                let scale = if twinkle > 0.82 { 1.0 } else { 0.66 };
                let color = [
                    (star.tint[0] as f32 * scale) as u8,
                    (star.tint[1] as f32 * scale) as u8,
                    (star.tint[2] as f32 * scale) as u8,
                ];
                frame[y][x] = Some(Cell {
                    character: if twinkle > 0.82 { '*' } else if twinkle > 0.58 { '+' } else { '.' },
                    color,
                });
            }
        }

        let mut rng = rand::rng();
        if rng.random_range(0..1400) < 2 {
            self.shooting_stars.push(ShootingStar {
                x: rng.random_range(0.0..width as f32),
                y: rng.random_range(0.0..(height as f32 * 0.55)),
                vx: rng.random_range(14.0..24.0),
                vy: rng.random_range(4.0..10.0),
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
                        color: [(185.0 + strength * 70.0) as u8, (195.0 + strength * 60.0) as u8, 255],
                    });
                }
            }
        }
        self.shooting_stars.retain(|star| star.life > 0.0 && star.x < width as f32 && star.y < height as f32);
        frame
    }
}
