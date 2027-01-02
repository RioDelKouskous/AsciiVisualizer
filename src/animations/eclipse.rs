//! ECLIPSE: a black sun over a blood-red sky, and a field of hands reaching
//! up toward it.

use rand::Rng;

use crate::engine::paint::{Paint, alpha, rgb};
use crate::engine::{Animation, Cell, Frame};

const TAU: f32 = std::f32::consts::TAU;
const DEFAULT_ASPECT: f32 = 0.52;

#[derive(Clone, Copy)]
struct Ember {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
}

pub struct Eclipse {
    width: usize,
    height: usize,
    aspect: f32,
    time: f32,
    embers: Vec<Ember>,
    paint: Paint,
}

fn hash(a: u32, b: u32) -> f32 {
    let mut v = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 65535.0
}

impl Eclipse {
    pub fn new() -> Self {
        let mut scene = Self {
            width: 80,
            height: 40,
            aspect: DEFAULT_ASPECT,
            time: 0.0,
            embers: Vec::new(),
            paint: Paint::default(),
        };
        scene.rebuild_embers();
        scene
    }

    fn rebuild_embers(&mut self) {
        let mut rng = rand::rng();
        let count = (self.width * self.height / 40).clamp(40, 220);
        self.embers = (0..count)
            .map(|_| Ember {
                x: rng.random_range(0.0..self.width as f32),
                y: rng.random_range(0.0..self.height as f32),
                speed: rng.random_range(0.6..3.2),
                phase: rng.random_range(0.0..TAU),
            })
            .collect();
    }

    /// Horizontal cells covering the same screen distance as `rows` cells do
    /// vertically.
    fn across(&self, rows: f32) -> f32 {
        rows / self.aspect
    }

    fn sun(&self) -> ([f32; 2], f32) {
        let h = self.height as f32;
        ([self.width as f32 * 0.5, h * 0.34], h * 0.215)
    }

    fn paint_sky(&mut self) {
        let (w, h) = (self.width as f32, self.height as f32);
        let bands = [
            (0.00, [10, 1, 3]),
            (0.22, [48, 4, 8]),
            (0.46, [128, 14, 10]),
            (0.66, [196, 44, 14]),
            (0.80, [92, 10, 8]),
            (1.00, [20, 2, 3]),
        ];
        for pair in bands.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            self.paint.rect(0.0, h * a.0, w, h * (b.0 - a.0), rgb(a.1), rgb(b.1));
        }

        // Clouds: long soft smears dragged toward the sun.
        for i in 0..70u32 {
            let speed = 0.4 + hash(i, 1) * 1.1;
            let x = (hash(i, 2) * (w + 60.0) + self.time * speed) % (w + 60.0) - 30.0;
            let y = h * (0.02 + hash(i, 3) * 0.62);
            let ry = h * (0.012 + hash(i, 4) * 0.040);
            let rx = self.across(ry * (3.0 + hash(i, 5) * 5.0));
            let dark = hash(i, 6) > 0.42;
            let color = if dark { [22, 0, 4] } else { [226, 66, 26] };
            let strength = if dark { 0.62 } else { 0.20 };
            self.paint.ring([x, y], [0.0, 0.0], [rx, ry], alpha(color, strength), alpha(color, 0.0));
        }
    }

    fn paint_sun(&mut self) {
        let (c, r) = self.sun();
        let across = 1.0 / self.aspect;
        let round = |radius: f32| [radius * across, radius];
        let breath = 1.0 + (self.time * 0.9).sin() * 0.025;

        // Broad halo.
        self.paint.ring(c, round(r), round(r * 2.9), alpha([255, 72, 20], 0.55), alpha([200, 20, 8], 0.0));

        // Corona: tongues of fire that stretch and curl.
        for i in 0..150u32 {
            let a = i as f32 / 150.0 * TAU + (hash(i, 7) - 0.5) * 0.06;
            let swell = (self.time * (0.5 + hash(i, 8)) + hash(i, 9) * TAU).sin() * 0.5 + 0.5;
            let long = if i % 13 == 0 { 1.5 } else { 0.55 };
            let reach = r * (1.12 + hash(i, 10) * long * (0.45 + swell * 0.55));
            let curl = (hash(i, 11) - 0.5) * 0.5 + (self.time * 0.7 + i as f32).sin() * 0.07;
            let at = |dist: f32, angle: f32| [c[0] + angle.cos() * dist * across, c[1] + angle.sin() * dist];
            self.paint.limb(
                &[at(r * 0.98, a), at((r + reach) * 0.5, a + curl * 0.4), at(reach, a + curl)],
                &[r * 0.085, r * 0.04, 0.0],
                self.aspect,
                alpha([255, 150, 50], 0.85),
                alpha([220, 26, 10], 0.0),
            );
        }

        // Rim, then the dead black disc.
        self.paint.ring(c, round(r * 0.99), round(r * 1.09 * breath), alpha([255, 236, 190], 1.0), alpha([255, 90, 24], 0.0));
        self.paint.ring(c, [0.0, 0.0], round(r), rgb([2, 0, 0]), rgb([2, 0, 0]));
        self.paint.ring(c, round(r * 0.86), round(r), alpha([120, 8, 4], 0.0), alpha([190, 30, 10], 0.75));

    }

    fn paint_ridge(&mut self, base: f32, rise: f32, salt: u32, top: [u8; 3], bottom: [u8; 3]) {
        let (w, h) = (self.width as f32, self.height as f32);
        const STEPS: u32 = 110;
        let height_at = |i: u32| {
            let u = i as f32 / STEPS as f32;
            let s = salt as f32;
            let shape = (u * 7.0 + s).sin() * 0.45 + (u * 17.0 + s * 3.1).sin() * 0.3 + (hash(i, salt) - 0.5) * 0.6;
            // Dip in the middle so the horizon opens under the sun.
            let dip = 1.0 - (-((u - 0.5) * 4.2).powi(2)).exp() * 0.75;
            h * (base - rise * (0.6 + shape) * dip)
        };
        for i in 0..STEPS {
            let x0 = w * i as f32 / STEPS as f32;
            let x1 = w * (i + 1) as f32 / STEPS as f32;
            self.paint.quad(
                [[x0, height_at(i)], [x1, height_at(i + 1)], [x1, h], [x0, h]],
                [rgb(top), rgb(top), rgb(bottom), rgb(bottom)],
            );
        }
    }

    /// One arm rising from `base`, ending in an open hand. `size` is in rows.
    fn hand(&mut self, base: [f32; 2], size: f32, lean: f32, seed: u32, body: [u8; 3], rim: [u8; 3]) {
        let sway = (self.time * (0.35 + hash(seed, 1) * 0.5) + hash(seed, 2) * TAU).sin() * 0.07;
        let lean = lean + sway;
        let across = 1.0 / self.aspect;
        // A point `up` along the arm and `side` away from it.
        let at = |up: f32, side: f32| {
            let (sin, cos) = lean.sin_cos();
            [
                base[0] + (sin * up + cos * side) * size * across,
                base[1] + (-cos * up + sin * side) * size,
            ]
        };
        let grip = 0.15 + 0.35 * hash(seed, 3) + (self.time * 0.8 + seed as f32).sin() * 0.06;

        // Each part is drawn twice: a lit edge first, the silhouette over it.
        for (grow, color) in [(1.45, rim), (1.0, body)] {
            let shade = rgb(color);
            let low = rgb(body);
            let arm = [at(0.0, 0.0), at(0.32, -0.02), at(0.62, 0.0)];
            let widths = [0.20 * size * grow, 0.11 * size * grow, 0.10 * size * grow];
            self.paint.limb(&arm, &widths, self.aspect, low, shade);
            self.paint.limb(
                &[at(0.58, 0.0), at(0.70, 0.0), at(0.79, 0.0)],
                &[0.10 * size * grow, 0.19 * size * grow, 0.15 * size * grow],
                self.aspect,
                shade,
                shade,
            );
            for (finger, reach) in [0.22_f32, 0.28, 0.26, 0.19].into_iter().enumerate() {
                let spread = finger as f32 - 1.5;
                let side = spread * 0.052;
                let bend = grip * reach * 0.5;
                let points = [
                    at(0.76, side),
                    at(0.76 + reach * 0.6, side + spread * 0.030),
                    at(0.76 + reach * (1.0 - grip * 0.35), side + spread * 0.042 - bend * spread.signum()),
                ];
                let w = 0.052 * size * grow;
                self.paint.limb(&points, &[w, w * 0.8, w * 0.18], self.aspect, shade, shade);
            }
            let thumb = if hash(seed, 4) > 0.5 { 1.0 } else { -1.0 };
            let points = [at(0.65, thumb * 0.06), at(0.74, thumb * 0.17), at(0.84, thumb * 0.20)];
            let w = 0.062 * size * grow;
            self.paint.limb(&points, &[w, w * 0.7, w * 0.16], self.aspect, shade, shade);
        }
    }

    fn paint_hands(&mut self, count: u32, base: f32, size: f32, salt: u32, body: [u8; 3], rim: [u8; 3]) {
        let (w, h) = (self.width as f32, self.height as f32);
        for i in 0..count {
            let seed = i.wrapping_mul(97).wrapping_add(salt);
            let x = w * (i as f32 + hash(seed, 5) * 0.9) / count as f32;
            let scale = 0.55 + hash(seed, 6) * 0.75;
            // Everything leans in toward the sun.
            let lean = (0.5 - x / w) * 0.75 + (hash(seed, 7) - 0.5) * 0.5;
            let y = h * (base + hash(seed, 8) * 0.035);
            self.hand([x, y], h * size * scale, lean, seed, body, rim);
        }
    }

    fn compose(&mut self) {
        let (w, h) = (self.width as f32, self.height as f32);
        self.paint.clear();
        self.paint_sky();
        self.paint_sun();

        // Light falling from the sun to the ground.
        let (c, r) = self.sun();
        let spread = self.across(r);
        self.paint.quad(
            [[c[0] - spread * 0.3, c[1] + r], [c[0] + spread * 0.3, c[1] + r], [c[0] + spread * 1.6, h * 0.78], [c[0] - spread * 1.6, h * 0.78]],
            [alpha([255, 130, 60], 0.30), alpha([255, 130, 60], 0.30), alpha([255, 60, 20], 0.0), alpha([255, 60, 20], 0.0)],
        );

        self.paint_ridge(0.735, 0.10, 3, [74, 7, 8], [38, 3, 5]);
        self.paint_hands(38, 0.775, 0.13, 100, [50, 4, 6], [138, 22, 12]);
        self.paint_ridge(0.805, 0.055, 9, [36, 2, 4], [18, 1, 3]);
        self.paint_hands(20, 0.90, 0.24, 900, [22, 1, 3], [150, 28, 12]);
        self.paint_ridge(0.915, 0.04, 17, [12, 0, 2], [3, 0, 0]);
        self.paint_hands(9, 1.06, 0.40, 4000, [5, 0, 1], [120, 18, 10]);

        // Red haze lying between the rows.
        self.paint.rect(0.0, h * 0.70, w, h * 0.09, alpha([255, 60, 20], 0.0), alpha([190, 24, 10], 0.22));
        self.paint.rect(0.0, h * 0.79, w, h * 0.07, alpha([190, 24, 10], 0.22), alpha([190, 24, 10], 0.0));
    }

    fn embers(&mut self, frame: &mut Frame, delta: f32) {
        let (w, h) = (self.width as f32, self.height as f32);
        for ember in &mut self.embers {
            ember.y -= ember.speed * delta;
            ember.x += (self.time * 0.8 + ember.phase).sin() * delta * 1.6;
            if ember.y < 0.0 {
                ember.y += h;
                ember.x = (ember.x + w * 0.37).rem_euclid(w);
            }
            let flicker = (self.time * 3.0 + ember.phase * 5.0).sin() * 0.5 + 0.5;
            // Brighter near the ground, dying as they rise.
            let heat = (ember.y / h).clamp(0.15, 1.0) * (0.45 + 0.55 * flicker);
            let color = [(110.0 + 145.0 * heat) as u8, (20.0 + 130.0 * heat * heat) as u8, (10.0 + 40.0 * heat) as u8];
            let character = if heat > 0.8 { '*' } else if heat > 0.5 { '+' } else { '.' };
            let (x, y) = (ember.x.round(), ember.y.round());
            if x >= 0.0 && y >= 0.0 && let Some(cell) = frame.get_mut(y as usize).and_then(|row| row.get_mut(x as usize)) {
                *cell = Some(Cell { character, color });
            }
        }
    }
}

impl Animation for Eclipse {
    fn resize(&mut self, width: usize, height: usize) {
        let (width, height) = (width.max(1), height.max(1));
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.rebuild_embers();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.compose();
        let mut frame = vec![vec![None; self.width]; self.height];
        self.embers(&mut frame, dt);
        frame
    }

    fn underpaint(&self) -> Option<&Paint> {
        Some(&self.paint)
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.aspect = aspect.max(0.1);
    }

    fn cell_size_scale(&self) -> f32 {
        0.75
    }
}
