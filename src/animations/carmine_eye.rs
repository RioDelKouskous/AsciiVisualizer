//! CARMINE EYE — a high-density procedural ASCII environment.
//!
//! Visual inspiration: excepterr/asciieye (MIT). This NEXUS implementation is
//! written for the existing cell renderer and interaction model; it does not
//! transplant the reference project's renderer or simulation code.

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PupilMode {
    Natural,
    Slit,
    Dilated,
}

pub struct CarmineEye {
    width: usize,
    height: usize,
    time: f32,
    gaze: [f32; 2],
    gaze_velocity: [f32; 2],
    gaze_target: [f32; 2],
    primary_down: bool,
    secondary_down: bool,
    slit: f32,
    dilation: f32,
    glows: Vec<Glow>,
}

impl CarmineEye {
    pub fn new() -> Self {
        Self {
            width: 120,
            height: 48,
            time: 0.0,
            gaze: [0.0, 0.0],
            gaze_velocity: [0.0, 0.0],
            gaze_target: [0.0, 0.0],
            primary_down: false,
            secondary_down: false,
            slit: 0.0,
            dilation: 0.0,
            glows: Vec::with_capacity(4),
        }
    }

    fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
        let difference = b - a;
        if difference.abs() < 0.0001 {
            return if value >= b { 1.0 } else { 0.0 };
        }
        let t = ((value - a) / difference).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn hash(x: i32, y: i32) -> f32 {
        let mut value = (x as u32).wrapping_mul(374_761_393)
            .wrapping_add((y as u32).wrapping_mul(668_265_263));
        value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
        value ^= value >> 16;
        value as f32 / u32::MAX as f32
    }

    fn ramp(value: f32, variant: usize) -> char {
        const DENSE: [char; 11] = ['.', ',', ':', ';', '+', '*', 'x', 'o', '%', '#', '@'];
        const FIBRE: [char; 11] = [' ', '.', ':', '-', '=', '+', '*', 'x', '%', '#', '@'];
        let index = (value.clamp(0.0, 1.0) * 10.0).round() as usize;
        if variant % 2 == 0 { DENSE[index] } else { FIBRE[index] }
    }

    fn put(frame: &mut Frame, x: usize, y: usize, character: char, color: [u8; 3]) {
        if let Some(row) = frame.get_mut(y) {
            if let Some(cell) = row.get_mut(x) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn update_glows(&mut self, iris_x: f32, iris_y: f32) {
        self.glows.clear();
        let width = self.width as f32;
        let height = self.height as f32;
        self.glows.push(Glow {
            x: width * 0.50,
            y: height * 0.50,
            radius: height * 0.31,
            color: [170, 5, 18],
            intensity: 0.16,
        });
        self.glows.push(Glow {
            x: iris_x,
            y: iris_y,
            radius: height * 0.135,
            color: [255, 18, 12],
            intensity: 0.62,
        });
        self.glows.push(Glow {
            x: iris_x - height * 0.045,
            y: iris_y - height * 0.065,
            radius: height * 0.045,
            color: [255, 105, 50],
            intensity: 0.38,
        });
    }

    fn draw_cell(&self, frame: &mut Frame, x: usize, y: usize, nx: f32, ny: f32, eye_open: f32, iris_x: f32, iris_y: f32) {
        let ax = nx.abs();
        let arch = (1.0 - ax * ax).max(0.0).sqrt();
        let upper = -0.025 - 0.61 * arch * eye_open;
        let lower = -0.015 + 0.50 * arch * eye_open;
        let inside = ax < 1.0 && ny >= upper && ny <= lower;

        let grain = Self::hash(x as i32, y as i32);

        if inside {
            let dx = nx - iris_x;
            // Correct for the rectangular shape of terminal/monospace character cells.
            let dy = (ny - iris_y) * 1.88;
            let radius = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx);
            let cloud = (0.5
                + 0.22 * (nx * 19.0 + ny * 11.0 + self.time * 0.12).sin()
                + 0.16 * (nx * 37.0 - ny * 23.0).cos()
                + 0.12 * (nx * 71.0 + ny * 49.0 + 1.8).sin())
                .clamp(0.0, 1.0);
            let iris_radius = 0.355;
            let pupil_radius = 0.151 + self.dilation * 0.112 - self.slit * 0.020;
            let round_pupil = 1.0 - Self::smoothstep(pupil_radius - 0.012, pupil_radius + 0.012, radius);

            let slit_distance = ((dx / 0.043).powi(2) + (dy / 0.235).powi(2)).sqrt();
            let slit_pupil = 1.0 - Self::smoothstep(0.82, 1.04, slit_distance);
            let pupil = (round_pupil * (1.0 - self.slit) + slit_pupil * self.slit).clamp(0.0, 1.0);

            if radius < iris_radius {
                let edge = Self::smoothstep(iris_radius, iris_radius - 0.035, radius);
                let spokes = (angle * 61.0
                    + (angle * 7.0 + self.time * 0.055).sin() * 2.1
                    + radius * 19.0)
                    .sin()
                    .abs()
                    .powf(10.0);
                let hairline = (angle * 113.0 + radius * 58.0 + (angle * 13.0).sin())
                    .sin()
                    .abs()
                    .powf(18.0);
                let rings = (radius * 102.0 + (angle * 8.0).sin() * 2.0 + self.time * 0.08)
                    .sin()
                    .abs()
                    .powf(5.0);
                let radial_fibres = (0.36 + 0.64 * (angle * 29.0 + radius * 17.0).sin().abs());
                let texture = (0.14 + spokes * 0.58 + hairline * 0.30 + rings * 0.16)
                    * radial_fibres
                    * (0.72 + grain * 0.42);
                let inner_heat = 1.0 - Self::smoothstep(0.055, 0.31, radius);
                let outer_limbal = Self::smoothstep(iris_radius - 0.045, iris_radius, radius);
                let brightness = (texture + inner_heat * 0.16).clamp(0.0, 1.0) * edge;

                let iris_color = [
                    (62.0 + brightness * 159.0 + inner_heat * 26.0).clamp(0.0, 247.0) as u8,
                    (2.0 + brightness * 47.0 + rings * 15.0).clamp(0.0, 92.0) as u8,
                    (4.0 + brightness * 25.0).clamp(0.0, 52.0) as u8,
                ];
                let limbal = [49, 0, 7];
                let iris_color = Self::mix(iris_color, limbal, outer_limbal * 0.88);

                let highlight_a = ((dx + 0.115).powi(2) / 0.0032 + (dy + 0.155).powi(2) / 0.0024).sqrt();
                let highlight_b = ((dx - 0.105).powi(2) / 0.0012 + (dy - 0.085).powi(2) / 0.0010).sqrt();
                let glint = (1.0 - Self::smoothstep(0.75, 1.10, highlight_a))
                    .max((1.0 - Self::smoothstep(0.82, 1.12, highlight_b)) * 0.62);
                let pupil_color = [5, 0, 2];
                let base = Self::mix(iris_color, pupil_color, pupil);
                let color = Self::mix(base, [255, 204, 158], glint * (1.0 - pupil * 0.45));
                let luminance = (color[0] as f32 * 0.72 + color[1] as f32 * 0.19 + color[2] as f32 * 0.09) / 255.0;
                let glyph = if pupil > 0.82 { ' ' } else if glint > 0.42 { '@' } else { Self::ramp(luminance, 1) };
                Self::put(frame, x, y, glyph, color);
                return;
            }

            // The sclera is deliberately carmine rather than white: marbled reds,
            // hot vermilion highlights, fine capillaries and darker wet folds.
            let sclera_veins = (angle * 17.0 + radius * 32.0 + (radius * 13.0).sin() * 1.7)
                .sin()
                .abs()
                .powf(19.0)
                * Self::smoothstep(iris_radius + 0.02, 0.76, radius);
            let capillary = (angle * 43.0 + radius * 59.0 + (angle * 5.0).sin())
                .sin()
                .abs()
                .powf(28.0);
            let mottling = (cloud * 0.58 + grain * 0.42).clamp(0.0, 1.0);
            let warmth = (0.30 + mottling * 0.55 + sclera_veins * 0.16).clamp(0.0, 1.0);
            let mut color = [
                (145.0 + warmth * 110.0).clamp(0.0, 255.0) as u8,
                (8.0 + warmth * 82.0 + capillary * 48.0).clamp(0.0, 150.0) as u8,
                (10.0 + warmth * 38.0 + capillary * 18.0).clamp(0.0, 88.0) as u8,
            ];
            let wet_highlight = (1.0 - Self::smoothstep(0.94, 1.02, grain))
                * (1.0 - Self::smoothstep(0.83, 1.03, radius));
            color = Self::mix(color, [255, 174, 126], wet_highlight * 0.52);
            color = Self::mix(color, [67, 0, 9], sclera_veins * 0.62);
            let luminance = (color[0] as f32 * 0.72 + color[1] as f32 * 0.20 + color[2] as f32 * 0.08) / 255.0;
            let glyph = if capillary > 0.78 { '/' } else { Self::ramp(luminance * (0.78 + grain * 0.28), x % 2) };
            Self::put(frame, x, y, glyph, color);
            return;
        }

        // Sculpted upper and lower lids, with a smoky socket that falls back into black.
        let upper_distance = (ny - upper).abs();
        let lower_distance = (ny - lower).abs();
        let lid_distance = upper_distance.min(lower_distance);
        if ax < 1.10 && lid_distance < 0.105 {
            let upper_lid = upper_distance <= lower_distance;
            let line = 1.0 - Self::smoothstep(0.010, 0.095, lid_distance);
            let ember = (0.5 + 0.5 * (nx * 68.0 + self.time * 0.08).sin()).powf(5.0);
            let color = if line > 0.72 {
                [255, (42.0 + ember * 48.0) as u8, 29]
            } else {
                [78, 1, 10]
            };
            let lash_wave = (nx * 117.0 + (nx * 21.0).sin() * 2.0).sin().abs();
            let lash = upper_lid && ny < upper - 0.018 && ny > upper - 0.11 && lash_wave > 0.64;
            let glyph = if lash { if nx > 0.0 { '/' } else { '\\' } }
                else if line > 0.55 { if upper_lid { '_' } else { '-' } }
                else { '.' };
            Self::put(frame, x, y, glyph, color);
            return;
        }

        // Sparse drifting embers keep the silhouette alive without filling the void.
        if ax < 1.28 && ny.abs() < 1.18 && grain > 0.986 {
            let shimmer = (0.5 + 0.5 * (self.time * 1.2 + nx * 9.0 + ny * 5.0).sin()).clamp(0.0, 1.0);
            let color = [102 + (shimmer * 120.0) as u8, (2.0 + shimmer * 16.0) as u8, 7];
            let glyph = if grain > 0.996 { '*' } else { '.' };
            Self::put(frame, x, y, glyph, color);
        }
    }

    fn mode(&self) -> PupilMode {
        if self.primary_down {
            PupilMode::Slit
        } else if self.secondary_down {
            PupilMode::Dilated
        } else {
            PupilMode::Natural
        }
    }
}

impl Animation for CarmineEye {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;

        // A damped spring gives the iris weight and overshoot rather than
        // snapping directly to the pointer position.
        for axis in 0..2 {
            let acceleration = (self.gaze_target[axis] - self.gaze[axis]) * 48.0
                - self.gaze_velocity[axis] * 13.5;
            self.gaze_velocity[axis] += acceleration * dt;
            self.gaze[axis] += self.gaze_velocity[axis] * dt;
            self.gaze[axis] = self.gaze[axis].clamp(-0.48, 0.48);
        }

        let mode = self.mode();
        let slit_target = if mode == PupilMode::Slit { 1.0 } else { 0.0 };
        let dilation_target = if mode == PupilMode::Dilated { 1.0 } else { 0.0 };
        let blend = 1.0 - (-dt * 13.0).exp();
        self.slit += (slit_target - self.slit) * blend;
        self.dilation += (dilation_target - self.dilation) * blend;

        let phase = (self.time / 6.7).fract();
        let blink = Self::smoothstep(0.925, 0.944, phase)
            * (1.0 - Self::smoothstep(0.953, 0.974, phase));
        let eye_open = 1.0 - blink;

        let micro_x = (self.time * 0.47).sin() * 0.006 + (self.time * 1.13).sin() * 0.002;
        let micro_y = (self.time * 0.39 + 1.4).sin() * 0.004;
        // The image-space gaze is normalized to the same coordinate system as
        // each character cell; the glow coordinates are converted back below.
        let iris_nx = self.gaze[0] * 0.235 + micro_x;
        let iris_ny = self.gaze[1] * 0.115 + micro_y;

        let mut frame = vec![vec![None; self.width]; self.height];
        let w = self.width as f32;
        let h = self.height as f32;
        for y in 0..self.height {
            let ny = (y as f32 + 0.5 - h * 0.5) / (h * 0.40);
            for x in 0..self.width {
                let nx = (x as f32 + 0.5 - w * 0.5) / (w * 0.47);
                self.draw_cell(&mut frame, x, y, nx, ny, eye_open, iris_nx, iris_ny);
            }
        }

        let iris_screen_x = w * (0.50 + iris_nx * 0.47);
        let iris_screen_y = h * (0.50 + iris_ny * 0.40);
        self.update_glows(iris_screen_x, iris_screen_y);
        frame
    }

    fn handle_interaction(&mut self, input: Interaction) {
        if let Some(cursor) = input.cursor {
            self.gaze_target = [
                ((cursor[0] / self.width.max(1) as f32) * 2.0 - 1.0) * 0.46,
                ((cursor[1] / self.height.max(1) as f32) * 2.0 - 1.0) * 0.40,
            ];
        }
        self.primary_down = input.primary_down;
        self.secondary_down = input.secondary_down;
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn music_path_override(&self) -> Option<&'static str> {
        Some("assets/music/pressure/pressure.ogg")
    }
}
