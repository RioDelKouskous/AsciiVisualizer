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
            spores: Vec::with_capacity(96),
            crawlers: Vec::with_capacity(24),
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
        // A compact double beat: quick contraction, softer second thump,
        // then a noticeably longer resting interval.
        let phase = (self.time / 2.65).rem_euclid(1.0);
        let first = Self::smoothstep(0.035, 0.085, phase)
            * (1.0 - Self::smoothstep(0.12, 0.225, phase));
        let second = Self::smoothstep(0.245, 0.295, phase)
            * (1.0 - Self::smoothstep(0.34, 0.455, phase));
        (first + second * 0.58).clamp(0.0, 1.0)
    }

    fn create_particles(&mut self) {
        self.spores.clear();
        for index in 0..88 {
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
        for index in 0..21 {
            let seed = Self::hash(index * 23 + 5, 151);
            self.crawlers.push(Crawler {
                path: (index % 8) as u8,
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
                let angle = ny.atan2(nx);
                let grain = Self::hash01(x + seed * 31, y - seed * 19);
                let folds = (nx * 5.4 + ny * 3.2 + angle * 1.7 + self.time * 0.12).sin();
                let radial_warp = folds * 0.055 + (grain - 0.5) * 0.16;
                let distance = (nx * nx * 0.92 + ny * ny * 1.08).sqrt();
                let edge = 0.91 + radial_warp;
                if distance > edge {
                    continue;
                }

                let depth = ((edge - distance) / edge.max(0.01)).clamp(0.0, 1.0);
                let fold_light = (0.5 + folds * 0.5).clamp(0.0, 1.0);
                let vein_wave = (nx * 8.0 - ny * 5.0 + angle * 2.0).sin().abs();
                let vein = vein_wave < 0.105 && depth > 0.13;

                // Bruised olive, damp brown-green and muted tissue highlights:
                // deliberately flesh-like rather than bright moss or leaves.
                let mut color = if depth > 0.76 {
                    Self::blend([37, 48, 29], [91, 101, 48], pulse * 0.16 + grain * 0.25)
                } else if depth > 0.48 {
                    Self::blend([31, 43, 30], [80, 83, 45], fold_light * 0.42 + grain * 0.18)
                } else if depth > 0.22 {
                    Self::blend([20, 33, 27], [65, 66, 42], grain * 0.50)
                } else {
                    Self::blend([13, 25, 22], [45, 47, 34], grain * 0.48)
                };

                if vein {
                    color = Self::blend(color, [88, 57, 43], 0.34 + fold_light * 0.18);
                } else if fold_light > 0.91 && depth > 0.32 {
                    color = Self::blend(color, [126, 116, 72], 0.22);
                }

                let character = if vein && grain > 0.36 {
                    if folds > 0.0 { '/' } else { '\\' }
                } else if depth > 0.72 && grain > 0.70 {
                    'O'
                } else if depth > 0.48 && fold_light > 0.58 {
                    '▒'
                } else if depth > 0.28 {
                    '░'
                } else if grain > 0.82 {
                    ':'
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
        let dark = [27, 45, 31];
        let mid = [54, 72, 39];
        let bright = [104, 103, 58];
        let bruised = [69, 48, 38];

        // Thick, uneven tissue ropes climb the walls. Parallel edge strands
        // make them read as sinewy growth instead of simple vines.
        for side in [1.0_f32, -1.0] {
            let edge = if side > 0.0 { w * 0.025 } else { w * 0.975 };
            for strand in 0..5 {
                let offset = strand as f32 * 0.018;
                let mut previous = (edge, h * 0.96);
                let mut previous_ridge = (edge + side * 0.8, h * 0.96);
                for step in 1..=28 {
                    let t = step as f32 / 28.0;
                    let sway = (t * 12.0 + strand as f32 * 1.7).sin() * 0.014;
                    let x = edge + side * w * (
                        offset + 0.12 * (t * std::f32::consts::PI).sin() + sway
                    );
                    let y = h * (0.95 - t * (0.77 + strand as f32 * 0.009));
                    let point = (x, y);
                    let ridge = (x + side * (0.8 + (t * 5.0).sin() * 0.45), y - 0.25);
                    let color = if step % 7 == 0 { bright } else { mid };
                    Self::line(frame, previous, point, if step % 3 == 0 { '▓' } else { '▒' }, color);
                    Self::line(frame, previous_ridge, ridge, '/', dark);
                    previous = point;
                    previous_ridge = ridge;
                }

                // Short, crooked capillaries branch away from the main cords.
                for branch in 0..3 {
                    let t = 0.20 + branch as f32 * 0.24 + offset;
                    let x = edge + side * w * (offset + 0.12 * (t * std::f32::consts::PI).sin());
                    let y = h * (0.95 - t * 0.77);
                    let end = (
                        x + side * w * (0.028 + branch as f32 * 0.012),
                        y - h * (0.045 + (branch % 2) as f32 * 0.026),
                    );
                    Self::line(frame, (x, y), end, if branch % 2 == 0 { '/' } else { '\\' }, bruised);
                }
            }
        }

        // Sagging cords descend from the ceiling, with swollen tips and slow sway.
        for index in 0..8 {
            let x = w * (0.09 + index as f32 * 0.118);
            let length = h * (0.12 + (index % 3) as f32 * 0.065);
            let sway = (self.time * 0.29 + index as f32 * 1.7).sin() * w * 0.014;
            let mut previous = (x, h * 0.13);
            for step in 1..=12 {
                let t = step as f32 / 12.0;
                let point = (
                    x + sway * t + (t * 7.0 + index as f32).sin() * w * 0.005,
                    h * 0.13 + length * t,
                );
                Self::line(
                    frame,
                    previous,
                    point,
                    if step % 4 == 0 { ':' } else { '|' },
                    if index % 3 == 0 { bright } else { dark },
                );
                previous = point;
            }
            Self::put(frame, previous.0.round() as i32, previous.1.round() as i32, 'o', mid);
        }
    }

    fn draw_membrane_sheets(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        // Thin membranes sag between the larger wall colonies. Their layered,
        // uneven edges and branching veins make the infestation feel continuous.
        let sheets = [
            (0.025_f32, 0.37_f32, 0.285_f32, 0.085_f32),
            (0.68_f32, 0.985_f32, 0.48_f32, 0.072_f32),
            (0.19_f32, 0.48_f32, 0.79_f32, 0.050_f32),
        ];

        for (index, (left, right, base_y, sag)) in sheets.iter().copied().enumerate() {
            let mut previous = [(0.0_f32, 0.0_f32); 3];
            for step in 0..=32 {
                let t = step as f32 / 32.0;
                let x = w * (left + (right - left) * t);
                let wave = (t * 9.0 + self.time * 0.18 + index as f32 * 2.1).sin();
                let droop = (t * std::f32::consts::PI).sin() * sag;
                let y = h * (base_y + droop + wave * 0.010);
                let points = [
                    (x, y),
                    (x, y + h * 0.018 + wave * 0.35),
                    (x, y + h * 0.038 + wave * 0.50),
                ];

                if step > 0 {
                    Self::line(frame, previous[0], points[0], '~', [89, 84, 55]);
                    Self::line(frame, previous[1], points[1], '▒', [53, 65, 39]);
                    Self::line(frame, previous[2], points[2], '.', [31, 47, 32]);
                }
                previous = points;

                if step % 8 == 3 {
                    let vein_end = (x + (w * 0.018), y + h * (0.07 + (index % 2) as f32 * 0.025));
                    Self::line(frame, (x, y + h * 0.012), vein_end, if step % 2 == 0 { '/' } else { '\\'}, [76, 57, 41]);
                }
            }
        }
    }

    fn draw_ceiling_growth(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();

        // The ceiling is no longer bare metal: broad sheets of tissue overlap
        // above the doorway, forming a low, uneven canopy.
        let ceiling_colonies = [
            (0.12_f32, 0.145_f32, 0.105_f32, 0.11_f32),
            (0.31, 0.155, 0.12, 0.095),
            (0.53, 0.115, 0.13, 0.10),
            (0.76, 0.16, 0.12, 0.11),
            (0.94, 0.20, 0.10, 0.12),
        ];
        for (index, (x, y, rx, ry)) in ceiling_colonies.into_iter().enumerate() {
            self.draw_growth_cluster(
                frame,
                w * x,
                h * y,
                w * rx,
                h * ry,
                pulse * 0.10,
                180 + index as i32 * 13,
            );
        }

        // Thin cords web the gaps between the larger ceiling masses.
        for index in 0..9 {
            let t = index as f32 / 8.0;
            let x = w * (0.035 + t * 0.93);
            let sag = h * (0.075 + (index % 3) as f32 * 0.022);
            let sway = (self.time * 0.23 + index as f32 * 1.4).sin() * w * 0.012;
            let start = (x - w * 0.055, h * 0.105);
            let middle = (x + sway, h * 0.105 + sag);
            let end = (x + w * 0.045 + sway, h * 0.105);
            Self::line(frame, start, middle, '~', [54, 68, 42]);
            Self::line(frame, middle, end, '▒', [40, 54, 35]);
            if index % 2 == 0 {
                Self::put(frame, middle.0.round() as i32, middle.1.round() as i32, 'o', [99, 98, 56]);
            }
        }
    }

    fn draw_hanging_sacs(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();

        // Immature growths hang at different depths from the ceiling and walls.
        let sacs = [
            (0.235_f32, 0.315_f32, 0.030_f32, 0.062_f32),
            (0.405, 0.265, 0.023, 0.050),
            (0.585, 0.335, 0.026, 0.057),
            (0.925, 0.405, 0.031, 0.066),
            (0.055, 0.565, 0.026, 0.058),
            (0.865, 0.205, 0.022, 0.047),
        ];

        for (index, (x, y, rx, ry)) in sacs.into_iter().enumerate() {
            let cx = w * x;
            let cy = h * y;
            let sway = (self.time * 0.29 + index as f32 * 1.8).sin() * w * 0.004;
            let top = (cx + sway, h * 0.13);
            let neck = (cx + sway * 0.6, cy - h * ry * 0.68);
            Self::line(frame, top, neck, '|', [55, 69, 40]);
            Self::line(frame, (top.0 - 1.0, top.1), (neck.0 - 1.0, neck.1), ':', [86, 82, 48]);

            let local_pulse = (pulse * (0.65 + (index % 3) as f32 * 0.12)).clamp(0.0, 1.0);
            self.draw_growth_cluster(
                frame,
                cx + sway,
                cy,
                w * rx * (1.0 + local_pulse * 0.04),
                h * ry * (1.0 + local_pulse * 0.07),
                local_pulse * 0.25,
                240 + index as i32 * 7,
            );
            Self::ellipse(
                frame,
                cx + sway,
                cy,
                w * rx * 0.72,
                h * ry * 0.72,
                'o',
                [75, 79, 45],
            );
            Self::put(
                frame,
                (cx + sway).round() as i32,
                (cy + h * ry * 0.18).round() as i32,
                if index % 2 == 0 { '·' } else { 'o' },
                [115, 108, 62],
            );
        }
    }

    fn draw_crossing_tendrils(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let sway = (self.time * 0.19).sin() * w * 0.012;

        // Rooted cords reach out from the side walls and cross the passage.
        // They are deliberately uneven, leaving only broken glimpses of the
        // doorway beyond them.
        let tendrils = [
            ((0.015_f32, 0.30_f32), (0.40_f32, 0.415_f32), (0.55_f32, 0.51_f32)),
            ((0.985, 0.24), (0.73, 0.32), (0.58, 0.39)),
            ((0.015, 0.66), (0.28, 0.57), (0.43, 0.53)),
            ((0.985, 0.59), (0.79, 0.55), (0.65, 0.62)),
            ((0.22, 0.99), (0.34, 0.82), (0.48, 0.72)),
            ((0.80, 0.99), (0.72, 0.82), (0.61, 0.73)),
        ];

        for (index, (start, bend, end)) in tendrils.into_iter().enumerate() {
            let p0 = (w * start.0, h * start.1);
            let p1 = (w * bend.0 + sway * (index as f32 * 0.15), h * bend.1);
            let p2 = (w * end.0 + sway * 0.5, h * end.1);
            let color = if index % 2 == 0 { [58, 73, 41] } else { [75, 69, 43] };
            Self::line(frame, p0, p1, if index % 2 == 0 { '▒' } else { '~' }, color);
            Self::line(frame, p1, p2, if index % 2 == 0 { '\\' } else { '/' }, [38, 55, 35]);

            // Fine offshoots give the cords a branching, root-like silhouette.
            let branch_a = (p1.0 + w * 0.045, p1.1 - h * 0.075);
            let branch_b = (p1.0 - w * 0.025, p1.1 + h * 0.055);
            Self::line(frame, p1, branch_a, '/', [68, 70, 42]);
            Self::line(frame, p1, branch_b, '\\', [45, 59, 36]);
        }
    }

    fn draw_foreground_overgrowth(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();

        // Large close-up lobes intrude from the bottom corners, creating a
        // sense that the viewer is already standing inside the colony.
        let foreground = [
            (0.035_f32, 0.965_f32, 0.105_f32, 0.105_f32),
            (0.20, 0.985, 0.105, 0.075),
            (0.48, 0.975, 0.16, 0.095),
            (0.79, 0.985, 0.12, 0.085),
            (0.97, 0.95, 0.11, 0.13),
        ];
        for (index, (x, y, rx, ry)) in foreground.into_iter().enumerate() {
            self.draw_growth_cluster(
                frame,
                w * x,
                h * y,
                w * rx,
                h * ry,
                pulse * 0.18,
                310 + index as i32 * 19,
            );
        }

        // A tangled network of low, wet-looking cords runs between the mats.
        for index in 0..12 {
            let x = w * (0.015 + index as f32 * 0.082);
            let y = h * (0.905 + (index % 3) as f32 * 0.022);
            let bend = (
                x + w * (0.025 + (index % 2) as f32 * 0.018),
                y - h * (0.025 + (index % 4) as f32 * 0.009),
            );
            let end = (bend.0 + w * 0.045, bend.1 + h * 0.012);
            Self::line(frame, (x, y), bend, '~', [64, 77, 43]);
            Self::line(frame, bend, end, if index % 2 == 0 { ':' } else { '.' }, [91, 87, 50]);
        }
    }

    fn draw_airborne_haze(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        // Suspended organic dust drifts in loose, overlapping banks. The
        // darkness stays readable, but the open centre no longer feels sterile.
        for band in 0..7 {
            let center_y = h * (0.29 + band as f32 * 0.062)
                + (self.time * (0.10 + band as f32 * 0.013) + band as f32).sin() * h * 0.018;
            let drift = self.time * (0.55 + band as f32 * 0.09) + band as f32 * 8.3;
            for step in 0..(self.width * 3 / 4) {
                let x = (drift * 7.0 + step as f32 * 1.37).rem_euclid(w);
                let noise = Self::hash01((x * 3.0) as i32 + band * 31, band * 19 + step as i32);
                if noise > 0.72 {
                    let y = center_y + (noise - 0.72) * h * 0.25;
                    let glyph = if noise > 0.93 { ':' } else { '.' };
                    let color = if noise > 0.93 { [60, 71, 43] } else { [33, 48, 34] };
                    Self::put(frame, x.round() as i32, y.round() as i32, glyph, color);
                }
            }
        }
    }

    fn draw_wall_colonies(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();

        // Large, irregular colonies cling to the edges of the corridor.
        self.draw_growth_cluster(frame, w * 0.115, h * 0.39, w * 0.105, h * 0.20, pulse * 0.25, 4);
        self.draw_growth_cluster(frame, w * 0.905, h * 0.70, w * 0.12, h * 0.19, pulse * 0.22, 12);
        self.draw_growth_cluster(frame, w * 0.31, h * 0.17, w * 0.115, h * 0.085, pulse * 0.18, 23);
        self.draw_growth_cluster(frame, w * 0.49, h * 0.91, w * 0.24, h * 0.10, pulse * 0.16, 31);

        // Smaller attached sacs form a lumpy transition between each colony
        // and the exposed metal, with no clean circular repetition.
        for index in 0..7 {
            let side = if index % 2 == 0 { 1.0_f32 } else { -1.0 };
            let x = if side > 0.0 { w * 0.10 } else { w * 0.90 };
            let y = h * (0.22 + index as f32 * 0.082);
            let size = 0.022 + (index % 3) as f32 * 0.008;
            self.draw_growth_cluster(
                frame,
                x + side * w * size * 0.72,
                y,
                w * size,
                h * (size * 1.28),
                pulse * 0.12,
                50 + index,
            );
        }
    }

    fn draw_heartbeat_node(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = self.heartbeat();
        let cx = w * 0.765;
        let cy = h * 0.435;

        // A compact, embedded bio-sac. The quick vertical swell and slight
        // horizontal squeeze happen together, followed by a soft release.
        let expansion_x = 1.0 - pulse * 0.045;
        let expansion_y = 1.0 + pulse * 0.11;
        let rx = w * 0.048 * expansion_x;
        let ry = h * 0.082 * expansion_y;

        self.draw_growth_cluster(frame, cx, cy, rx * 1.30, ry * 1.22, pulse * 0.30, 77);
        Self::ellipse(frame, cx, cy, rx, ry, 'o', [69, 83, 45]);
        Self::ellipse(frame, cx, cy, rx * 0.76, ry * 0.78, '▒', [91, 96, 51]);
        Self::ellipse(frame, cx, cy, rx * 0.48, ry * 0.52, '.', [116, 111, 66]);

        // The centre is a small dark cleft with a sickly wet highlight, not
        // a huge glowing orb. The highlight lags slightly behind the motion.
        let delayed_glint = (pulse * 0.82 + self.heartbeat_at_offset(-0.045) * 0.18).clamp(0.0, 1.0);
        let core = Self::blend([52, 48, 35], [142, 142, 77], delayed_glint);
        Self::put(frame, cx.round() as i32, cy.round() as i32, 'o', core);
        Self::put(frame, (cx - 1.0).round() as i32, (cy - 1.0).round() as i32, '.', [105, 93, 55]);
        Self::put(frame, (cx + 1.0).round() as i32, (cy + 1.0).round() as i32, '.', [70, 76, 43]);

        // A few fine vessels run into the wall and carry a restrained echo of
        // each beat. They taper away rather than forming a bright radial halo.
        for index in 0..6 {
            let angle = index as f32 / 6.0 * TAU + 0.18;
            let start = (cx + angle.cos() * rx * 0.88, cy + angle.sin() * ry * 0.88);
            let end = (
                cx + angle.cos() * rx * (1.28 + pulse * 0.06),
                cy + angle.sin() * ry * (1.27 + pulse * 0.08),
            );
            Self::line(
                frame,
                start,
                end,
                if index % 2 == 0 { '/' } else { '\\'},
                if index % 2 == 0 { [83, 80, 47] } else { [57, 57, 38] },
            );
        }
    }

    fn heartbeat_at_offset(&self, offset: f32) -> f32 {
        let shifted = (self.time + offset) / 2.65;
        let phase = shifted.rem_euclid(1.0);
        let first = Self::smoothstep(0.035, 0.085, phase)
            * (1.0 - Self::smoothstep(0.12, 0.225, phase));
        let second = Self::smoothstep(0.245, 0.295, phase)
            * (1.0 - Self::smoothstep(0.34, 0.455, phase));
        (first + second * 0.58).clamp(0.0, 1.0)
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
        for index in 0..9 {
            let x = w * (0.075 + index as f32 * 0.105);
            let phase = self.time * (0.13 + index as f32 * 0.009) + index as f32 * 1.91;
            let travel = phase.rem_euclid(h * 0.40);
            let y = h * 0.14 + travel;
            let length = 2 + (index % 3) as i32;
            for step in 0..length {
                let drip_y = y.round() as i32 + step;
                let color = if index % 3 == 0 { [111, 106, 65] } else { [70, 78, 46] };
                Self::put(
                    frame,
                    (x + (phase * 0.31).sin() * 0.65).round() as i32,
                    drip_y,
                    if step == length - 1 { 'o' } else { '|' },
                    color,
                );
            }
            if index % 3 == 1 {
                Self::put(frame, (x + 1.0).round() as i32, (y + 1.0).round() as i32, '.', [119, 105, 65]);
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
        let gait = (phase * 13.0).sin();
        let bob = (gait * 0.65).round() as i32;
        let dark = [19, 39, 28];
        let body = [65, 83, 42];
        let shell = [112, 111, 60];

        // Tiny many-legged silhouettes: a plated body, tucked head and twitching legs.
        Self::put(frame, cx - 2, cy + bob, if gait > 0.0 { '<' } else { '(' }, dark);
        Self::put(frame, cx - 1, cy + bob, '(', body);
        Self::put(frame, cx, cy + bob, if scale > 1.0 { 'O' } else { 'o' }, shell);
        Self::put(frame, cx + 1, cy + bob, ')', body);
        Self::put(frame, cx + 2, cy + bob, if gait > 0.0 { '>' } else { ')' }, dark);

        let left_leg = if gait > 0.0 { '/' } else { '\\'};
        let right_leg = if gait > 0.0 { '\\' } else { '/'};
        Self::put(frame, cx - 1, cy + 1 + bob, left_leg, dark);
        Self::put(frame, cx + 1, cy + 1 + bob, right_leg, dark);
        Self::put(frame, cx - 1, cy - 1 + bob, right_leg, dark);
        Self::put(frame, cx + 1, cy - 1 + bob, left_leg, dark);
    }

    fn draw_crawlers(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for crawler in &self.crawlers {
            let phase = self.time * crawler.speed + crawler.phase;
            let travel = 0.5 + 0.5 * phase.sin();
            let (x, y) = match crawler.path {
                0 => (w * (0.06 + travel * 0.86), h * 0.805),
                1 => (w * (0.08 + travel * 0.83), h * 0.925),
                2 => (w * 0.105, h * (0.22 + travel * 0.61)),
                3 => (w * 0.895, h * (0.18 + travel * 0.66)),
                4 => (w * (0.08 + travel * 0.84), h * 0.175),
                5 => (w * (0.18 + travel * 0.63), h * (0.36 + (phase * 2.0).sin() * 0.08)),
                6 => (w * (0.79 - travel * 0.62), h * (0.62 + (phase * 1.7).sin() * 0.05)),
                _ => (w * (0.30 + travel * 0.38), h * (0.48 + (phase * 1.3).sin() * 0.07)),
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

        // Keep the heartbeat light close to the small sac; the surrounding
        // colonies only catch a dim trace of its pulse.
        self.glows.push(Glow {
            x: w * 0.765,
            y: h * 0.435,
            radius: (w * (0.045 + pulse * 0.012)).max(2.5),
            color: [132, 145, 70],
            intensity: 0.035 + pulse * 0.15,
        });
        self.glows.push(Glow {
            x: w * 0.13,
            y: h * 0.37,
            radius: (w * 0.095).max(4.0),
            color: [82, 112, 56],
            intensity: 0.055,
        });
        self.glows.push(Glow {
            x: w * 0.89,
            y: h * 0.70,
            radius: (w * 0.10).max(4.0),
            color: [91, 111, 59],
            intensity: 0.05,
        });
        self.glows.push(Glow {
            x: w * 0.49,
            y: h * 0.91,
            radius: (w * 0.15).max(6.0),
            color: [73, 91, 50],
            intensity: 0.035,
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
        self.draw_ceiling_growth(&mut frame);
        self.draw_organic_tendrils(&mut frame);
        self.draw_membrane_sheets(&mut frame);
        self.draw_wall_colonies(&mut frame);
        self.draw_hanging_sacs(&mut frame);
        self.draw_crossing_tendrils(&mut frame);
        self.draw_heartbeat_node(&mut frame);
        self.draw_floor_growth(&mut frame);
        self.draw_foreground_overgrowth(&mut frame);
        self.draw_slime_drips(&mut frame);
        self.draw_spores(&mut frame);
        self.draw_airborne_haze(&mut frame);
        self.draw_crawlers(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
