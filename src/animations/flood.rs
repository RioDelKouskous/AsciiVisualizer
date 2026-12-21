//! THE FLOOD
//!
//! A derelict installation slowly consumed by an alien colony. The scene
//! layers abandoned metal architecture beneath pulsing growth, hanging
//! tendrils, drifting spores, and small crawling organisms.

use crate::engine::{Animation, Cell, Frame, Glow};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Spore {
    x: f32,
    y: f32,
    speed: f32,
    drift: f32,
    phase: f32,
    brightness: f32,
}

#[derive(Clone, Copy)]
struct Crawler {
    path: u8,
    phase: f32,
    speed: f32,
    scale: f32,
}

pub struct Flood {
    width: usize,
    height: usize,
    time: f32,
    spores: Vec<Spore>,
    crawlers: Vec<Crawler>,
    glows: Vec<Glow>,
}

impl Flood {
    pub fn new() -> Self {
        let mut scene = Self {
            width: 80,
            height: 40,
            time: 0.0,
            spores: Vec::with_capacity(36),
            crawlers: Vec::with_capacity(10),
            glows: Vec::with_capacity(6),
        };
        scene.create_particles();
        scene.update_glows();
        scene
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    fn hash(x: i32, y: i32) -> u32 {
        let mut value = (x as u32).wrapping_mul(374_761_393)
            ^ (y as u32).wrapping_mul(668_265_263);
        value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
        value ^ (value >> 16)
    }

    fn hash01(x: i32, y: i32) -> f32 {
        Self::hash(x, y) as f32 / u32::MAX as f32
    }

    fn blend(a: [u8; 3], b: [u8; 3], amount: f32) -> [u8; 3] {
        let t = amount.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn line(
        frame: &mut Frame,
        start: (f32, f32),
        end: (f32, f32),
        character: char,
        color: [u8; 3],
    ) {
        let (mut x0, mut y0) = (start.0.round() as i32, start.1.round() as i32);
        let (x1, y1) = (end.0.round() as i32, end.1.round() as i32);
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            Self::put(frame, x0, y0, character, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x0 += sx;
            }
            if twice <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn ellipse(
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        character: char,
        color: [u8; 3],
    ) {
        let mut previous = None;
        for step in 0..=96 {
            let angle = step as f32 / 96.0 * TAU;
            let point = (cx + angle.cos() * rx, cy + angle.sin() * ry);
            if let Some(last) = previous {
                Self::line(frame, last, point, character, color);
            }
            previous = Some(point);
        }
    }

    fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
        let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    // Two closely spaced thumps make the colony feel alive without a harsh flash.
    fn heartbeat(&self) -> f32 {
        let phase = self.time.rem_euclid(2.45);
        let first = (-((phase - 0.16) / 0.105).powi(2)).exp();
        let second = (-((phase - 0.43) / 0.115).powi(2)).exp() * 0.68;
        (first + second).clamp(0.0, 1.0)
    }

    fn create_particles(&mut self) {
        self.spores.clear();
        for index in 0..34 {
            let seed = Self::hash(index * 17 + 3, 91);
            let seed_b = Self::hash(index * 29 + 11, 37);
            self.spores.push(Spore {
                x: (seed as f32 / u32::MAX as f32),
                y: (seed_b as f32 / u32::MAX as f32) * 0.88,
                speed: 0.45 + (seed % 100) as f32 * 0.006,
                drift: -0.10 + (seed_b % 100) as f32 * 0.002,
                phase: (seed.rotate_left(7) % 1000) as f32 * 0.013,
                brightness: 0.35 + (seed_b % 100) as f32 * 0.006,
            });
        }

        self.crawlers.clear();
        for index in 0..9 {
            let seed = Self::hash(index * 23 + 5, 151);
            self.crawlers.push(Crawler {
                path: (index % 5) as u8,
                phase: (seed % 1000) as f32 * 0.006,
                speed: 0.34 + (seed % 100) as f32 * 0.004,
                scale: if index % 4 == 0 { 1.15 } else { 1.0 },
            });
        }
    }

    fn draw_backdrop(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        // Nearly-black green air, with just enough texture to avoid a flat void.
        for y in 0..self.height {
            let vertical = y as f32 / h.max(1.0);
            for x in 0..self.width {
                let noise = Self::hash01(x as i32, y as i32);
                if noise > 0.988 {
                    let color = Self::blend([5, 13, 12], [29, 53, 30], vertical * 0.6);
                    Self::put(frame, x as i32, y as i32, '.', color);
                } else if noise > 0.966 && y < self.height * 3 / 4 {
                    Self::put(frame, x as i32, y as i32, '·', [12, 27, 21]);
                }
            }
        }

        // Distant bulkhead panels remain visible beneath the organic coating.
        let steel = [24, 39, 38];
        let steel_light = [39, 58, 52];
        Self::line(frame, (w * 0.08, h * 0.13), (w * 0.92, h * 0.13), '-', steel_light);
        Self::line(frame, (w * 0.08, h * 0.70), (w * 0.92, h * 0.70), '-', steel);
        for fraction in [0.17_f32, 0.31, 0.69, 0.83] {
            let x = w * fraction;
            Self::line(frame, (x, h * 0.13), (x, h * 0.70), '|', steel);
            Self::line(frame, (x - 2.0, h * 0.23), (x + 2.0, h * 0.23), '-', steel_light);
        }

        // A sealed doorway gives the viewer a clear sense of scale and depth.
        let left = w * 0.385;
        let right = w * 0.615;
        let top = h * 0.245;
        let bottom = h * 0.755;
        Self::line(frame, (left, top), (right, top), '#', steel_light);
        Self::line(frame, (left, top), (left, bottom), '|', steel);
        Self::line(frame, (right, top), (right, bottom), '|', steel);
        Self::line(frame, (left, bottom), (right, bottom), '_', steel);
        Self::line(frame, (w * 0.5, top + 2.0), (w * 0.5, bottom - 1.0), '|', [20, 33, 32]);
        Self::line(frame, (left + 2.0, h * 0.48), (right - 2.0, h * 0.48), '-', [17, 29, 28]);

        // Broken floor rails converge toward the doorway.
        let horizon = h * 0.69;
        for edge in [0.0_f32, 1.0] {
            Self::line(
                frame,
                (w * edge, h * 0.99),
                (w * 0.5, horizon),
                '/',
                [27, 43, 39],
            );
        }
        for band in 0..4 {
            let t = band as f32 / 4.0;
            let y = horizon + (h * 0.99 - horizon) * t;
            let half = w * (0.035 + t * 0.47);
            Self::line(
                frame,
                (w * 0.5 - half, y),
                (w * 0.5 + half, y),
                if band % 2 == 0 { '-' } else { '_' },
                [18, 31, 29],
            );
        }
    }

    fn draw_growth_cluster(
        &self,
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        pulse: f32,
        seed: i32,
    ) {
        let min_x = (cx - rx - 1.0).floor() as i32;
        let max_x = (cx + rx + 1.0).ceil() as i32;
        let min_y = (cy - ry - 1.0).floor() as i32;
        let max_y = (cy + ry + 1.0).ceil() as i32;

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let nx = (x as f32 - cx) / rx.max(1.0);
                let ny = (y as f32 - cy) / ry.max(1.0);
                let distance = (nx * nx + ny * ny).sqrt();
                let grain = Self::hash01(x + seed * 31, y - seed * 19);
                let uneven_edge = 0.88 + grain * 0.18;
                if distance > uneven_edge {
                    continue;
                }

                let depth = (1.0 - distance).clamp(0.0, 1.0);
                let color = if depth > 0.72 {
                    Self::blend([22, 56, 31], [66, 119, 49], pulse * 0.38 + grain * 0.22)
                } else if depth > 0.36 {
                    Self::blend([13, 37, 27], [42, 91, 42], grain * 0.58)
                } else {
                    Self::blend([8, 24, 21], [25, 61, 31], grain * 0.55)
                };
                let character = if depth > 0.77 && grain > 0.68 {
                    'o'
                } else if depth > 0.54 && grain > 0.56 {
                    'O'
                } else if grain > 0.78 {
                    '*'
                } else if grain > 0.39 {
                    '░'
                } else {
                    '.'
                };
                Self::put(frame, x, y, character, color);
            }
        }
    }

    fn draw_organic_tendrils(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let dark = [18, 54, 31];
        let mid = [36, 91, 43];
        let bright = [77, 139, 57];

        // Thick root systems climb both walls, branching into finer capillaries.
        for side in [1.0_f32, -1.0] {
            let edge = if side > 0.0 { w * 0.025 } else { w * 0.975 };
            for strand in 0..5 {
                let offset = strand as f32 * 0.018;
                let mut previous = (edge, h * 0.96);
                for step in 1..=26 {
                    let t = step as f32 / 26.0;
                    let x = edge
                        + side
                            * w
                            * (offset + 0.115 * (t * std::f32::consts::PI).sin()
                                + (t * 12.0 + strand as f32).sin() * 0.012);
                    let y = h * (0.95 - t * (0.76 + strand as f32 * 0.012));
                    let color = if step % 5 == 0 { bright } else { mid };
                    let glyph = if step % 3 == 0 { '/' } else { '\\' };
                    Self::line(frame, previous, (x, y), glyph, color);
                    previous = (x, y);
                }

                // Short branches fork away from the main tendril at irregular intervals.
                for branch in 0..3 {
                    let t = 0.22 + branch as f32 * 0.23 + offset * 2.0;
                    let x = edge
                        + side * w * (offset + 0.115 * (t * std::f32::consts::PI).sin());
                    let y = h * (0.95 - t * 0.76);
                    let end = (
                        x + side * w * (0.035 + branch as f32 * 0.009),
                        y - h * (0.055 + (branch % 2) as f32 * 0.025),
                    );
                    Self::line(frame, (x, y), end, if branch % 2 == 0 { '/' } else { '\\' }, dark);
                }
            }
        }

        // Sagging cords descend from the ceiling and twitch subtly in the draft.
        for index in 0..7 {
            let x = w * (0.12 + index as f32 * 0.125);
            let length = h * (0.10 + (index % 3) as f32 * 0.075);
            let sway = (self.time * 0.36 + index as f32 * 1.7).sin() * w * 0.012;
            let mut previous = (x, h * 0.13);
            for step in 1..=10 {
                let t = step as f32 / 10.0;
                let point = (
                    x + sway * t + (t * 8.0 + index as f32).sin() * w * 0.004,
                    h * 0.13 + length * t,
                );
                Self::line(
                    frame,
                    previous,
                    point,
                    if step % 3 == 0 { ':' } else { '|' },
                    if index % 3 == 0 { bright } else { dark },
                );
                previous = point;
            }
            Self::put(
                frame,
                previous.0.round() as i32,
                previous.1.round() as i32,
                'o',
                mid,
            );
        }
    }

    fn draw_wall_colonies(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();

        self.draw_growth_cluster(frame, w * 0.13, h * 0.36, w * 0.105, h * 0.19, pulse, 4);
        self.draw_growth_cluster(frame, w * 0.88, h * 0.72, w * 0.13, h * 0.17, pulse * 0.5, 12);
        self.draw_growth_cluster(frame, w * 0.31, h * 0.16, w * 0.10, h * 0.075, pulse * 0.35, 23);
        self.draw_growth_cluster(frame, w * 0.48, h * 0.88, w * 0.22, h * 0.10, pulse * 0.3, 31);
    }

    fn draw_heartbeat_node(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();
        let cx = w * 0.735;
        let cy = h * 0.445;
        let expansion = 1.0 + pulse * 0.10;

        // A living wall sac expands on each double beat. It is intentionally
        // abstract and alien rather than a literal anatomical heart.
        self.draw_growth_cluster(
            frame,
            cx,
            cy,
            w * 0.105 * expansion,
            h * 0.165 * expansion,
            pulse,
            77,
        );

        let rx = w * 0.072 * expansion;
        let ry = h * 0.112 * expansion;
        Self::ellipse(frame, cx, cy, rx, ry, 'o', [54, 114, 52]);
        Self::ellipse(frame, cx, cy, rx * 0.72, ry * 0.72, 'O', [79, 143, 57]);
        Self::ellipse(frame, cx, cy, rx * 0.43, ry * 0.43, '.', [112, 163, 72]);

        let core_color = Self::blend([32, 76, 39], [125, 185, 71], pulse);
        Self::put(frame, cx.round() as i32, cy.round() as i32, '@', core_color);
        Self::put(frame, (cx - 2.0).round() as i32, cy.round() as i32, 'o', [83, 145, 57]);
        Self::put(frame, (cx + 2.0).round() as i32, cy.round() as i32, 'o', [83, 145, 57]);

        // Fine veins carry the pulse outward into the surrounding wall.
        for index in 0..8 {
            let angle = index as f32 / 8.0 * TAU;
            let start = (cx + angle.cos() * rx * 0.82, cy + angle.sin() * ry * 0.82);
            let end = (cx + angle.cos() * rx * 1.38, cy + angle.sin() * ry * 1.38);
            Self::line(
                frame,
                start,
                end,
                if index % 2 == 0 { '/' } else { '\\' },
                [36, 89, 42],
            );
        }
    }

    fn draw_floor_growth(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        // Irregular mats creep over the deck plates without hiding the corridor.
        for index in 0..8 {
            let x = w * (0.035 + index as f32 * 0.132);
            let y = h * (0.84 + (index % 3) as f32 * 0.045);
            let rx = w * (0.045 + (index % 2) as f32 * 0.018);
            let ry = h * 0.035;
            self.draw_growth_cluster(
                frame,
                x,
                y,
                rx,
                ry,
                self.heartbeat() * 0.25,
                110 + index,
            );
        }

        // Slender filaments stretch across the deck between the colonies.
        for index in 0..6 {
            let x = w * (0.06 + index as f32 * 0.16);
            let y = h * (0.91 + (index % 2) as f32 * 0.025);
            Self::line(
                frame,
                (x, y),
                (x + w * 0.11, y - h * 0.025),
                '~',
                [42, 99, 45],
            );
        }
    }

    fn draw_slime_drips(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for index in 0..8 {
            let x = w * (0.10 + index as f32 * 0.112);
            let phase = self.time * (0.22 + index as f32 * 0.013) + index as f32 * 1.91;
            let travel = phase.rem_euclid(h * 0.42);
            let y = h * 0.15 + travel;
            let length = 1 + (index % 3) as i32;
            for step in 0..length {
                let drip_y = y.round() as i32 + step;
                Self::put(
                    frame,
                    (x + (phase * 0.4).sin() * 0.8).round() as i32,
                    drip_y,
                    if step == length - 1 { 'o' } else { '|' },
                    if index % 3 == 0 { [91, 151, 59] } else { [46, 104, 45] },
                );
            }
        }
    }

    fn draw_spores(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for spore in &self.spores {
            let x = (spore.x * w
                + self.time * spore.drift * w * 0.08
                + (self.time * 0.31 + spore.phase).sin() * 1.8)
                .rem_euclid(w.max(1.0));
            let y = (spore.y * h - self.time * spore.speed).rem_euclid((h * 0.88).max(1.0));
            let shimmer = 0.70 + 0.30 * (self.time * 0.8 + spore.phase).sin().abs();
            let color = Self::blend([36, 85, 43], [125, 174, 76], spore.brightness * shimmer);
            Self::put(
                frame,
                x.round() as i32,
                y.round() as i32,
                if spore.brightness > 0.78 { '+' } else { '.' },
                color,
            );
        }
    }

    fn draw_crawler(&self, frame: &mut Frame, x: f32, y: f32, phase: f32, scale: f32) {
        let cx = x.round() as i32;
        let cy = y.round() as i32;
        let bob = (phase * 8.0).sin().round() as i32;
        let dark = [23, 58, 34];
        let body = [76, 127, 55];
        let shell = [119, 160, 69];

        Self::put(frame, cx - 2, cy + bob, '<', dark);
        Self::put(frame, cx - 1, cy + bob, '(', body);
        Self::put(frame, cx, cy + bob, if scale > 1.0 { 'O' } else { 'o' }, shell);
        Self::put(frame, cx + 1, cy + bob, ')', body);
        Self::put(frame, cx + 2, cy + bob, '>', dark);

        let leg = if (phase * 11.0).sin() > 0.0 { '/' } else { '\\' };
        Self::put(frame, cx - 1, cy + 1 + bob, leg, dark);
        Self::put(frame, cx + 1, cy + 1 + bob, if leg == '/' { '\\' } else { '/' }, dark);
        Self::put(frame, cx - 1, cy - 1 + bob, if leg == '/' { '\\' } else { '/' }, dark);
        Self::put(frame, cx + 1, cy - 1 + bob, leg, dark);
    }

    fn draw_crawlers(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for crawler in &self.crawlers {
            let phase = self.time * crawler.speed + crawler.phase;
            let travel = 0.5 + 0.5 * phase.sin();
            let (x, y) = match crawler.path {
                0 => (w * (0.10 + travel * 0.78), h * 0.805),
                1 => (w * (0.16 + travel * 0.68), h * 0.925),
                2 => (w * 0.105, h * (0.29 + travel * 0.43)),
                3 => (w * 0.895, h * (0.25 + travel * 0.48)),
                _ => (w * (0.19 + travel * 0.62), h * 0.175),
            };
            self.draw_crawler(frame, x, y, phase, crawler.scale);
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();

        self.glows.push(Glow {
            x: w * 0.735,
            y: h * 0.445,
            radius: (w * (0.085 + pulse * 0.035)).max(4.0),
            color: [91, 177, 63],
            intensity: 0.10 + pulse * 0.27,
        });
        self.glows.push(Glow {
            x: w * 0.13,
            y: h * 0.36,
            radius: (w * 0.13).max(5.0),
            color: [47, 126, 62],
            intensity: 0.11,
        });
        self.glows.push(Glow {
            x: w * 0.88,
            y: h * 0.72,
            radius: (w * 0.12).max(5.0),
            color: [60, 137, 57],
            intensity: 0.10,
        });
        self.glows.push(Glow {
            x: w * 0.49,
            y: h * 0.91,
            radius: (w * 0.20).max(7.0),
            color: [46, 109, 49],
            intensity: 0.065,
        });
    }
}

impl Animation for Flood {
    fn resize(&mut self, width: usize, height: usize) {
        let width = width.max(1);
        let height = height.max(1);
        if self.width != width || self.height != height {
            self.width = width;
            self.height = height;
            self.create_particles();
            self.update_glows();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.1);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        self.draw_backdrop(&mut frame);
        self.draw_organic_tendrils(&mut frame);
        self.draw_wall_colonies(&mut frame);
        self.draw_heartbeat_node(&mut frame);
        self.draw_floor_growth(&mut frame);
        self.draw_slime_drips(&mut frame);
        self.draw_spores(&mut frame);
        self.draw_crawlers(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
