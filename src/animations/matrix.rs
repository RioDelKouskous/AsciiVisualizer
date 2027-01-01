use crate::engine::{Animation, Cell, Frame, Glow, Interaction};
use rand::Rng;

#[derive(Clone, Copy)]
struct RedSignal {
    column: usize,
    y: f32,
    speed: f32,
    trail_length: usize,
    glyph: char,
}

pub struct Matrix {
    width: usize,
    height: usize,
    drops: Vec<f32>,
    speeds: Vec<f32>,
    lengths: Vec<usize>,

    secret_enabled: bool,
    red_signal: Option<RedSignal>,

    last_frame: Frame,
    frozen_frame: Option<Frame>,
    secret_elapsed: Option<f32>,
    impact_x: f32,
    impact_y: f32,

    audio_stop_request: bool,
    hack_unlock_request: bool,
    exit_request_pending: bool,
    glows: Vec<Glow>,
}

impl Matrix {
    pub fn new(width: usize, height: usize) -> Self {
        let settings = crate::settings::load();
        let mut this = Self {
            width: 0,
            height: 0,
            drops: Vec::new(),
            speeds: Vec::new(),
            lengths: Vec::new(),

            // The anomaly is a one-time discovery by default; replays are optional in System Settings.
            secret_enabled: !settings.matrix_hack_unlocked || settings.matrix_red_digit_enabled,
            red_signal: None,

            last_frame: Vec::new(),
            frozen_frame: None,
            secret_elapsed: None,
            impact_x: 0.0,
            impact_y: 0.0,

            audio_stop_request: false,
            hack_unlock_request: false,
            exit_request_pending: false,
            glows: Vec::with_capacity(8),
        };
        this.resize(width, height);
        this
    }

    fn write_cell(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    fn draw_red_signal(frame: &mut Frame, signal: RedSignal) {
        let head = signal.y.round() as i32;
        let trail = signal.trail_length as i32;
        for distance in 0..trail {
            let y = head - distance;
            let (glyph, color) = if distance == 0 {
                (signal.glyph, [255, 66, 75])
            } else if distance == 1 {
                ('│', [245, 45, 59])
            } else if distance < 4 {
                ('┊', [190, 31, 47])
            } else {
                ('·', [112, 22, 38])
            };
            Self::write_cell(frame, signal.column as i32, y, glyph, color);
        }
    }

    fn draw_crack_segment(frame: &mut Frame, from: [f32; 2], to: [f32; 2], color: [u8; 3]) {
        let mut x0 = from[0].round() as i32;
        let mut y0 = from[1].round() as i32;
        let x1 = to[0].round() as i32;
        let y1 = to[1].round() as i32;

        let segment_dx = x1 - x0;
        let segment_dy = y1 - y0;
        let glyph = if segment_dx.abs() > segment_dy.abs() * 2 {
            '─'
        } else if segment_dy.abs() > segment_dx.abs() * 2 {
            '│'
        } else if segment_dx * segment_dy >= 0 {
            '╲'
        } else {
            '╱'
        };

        let dx = segment_dx.abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -segment_dy.abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            Self::write_cell(frame, x0, y0, glyph, color);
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

    fn draw_screen_crack(frame: &mut Frame, cx: f32, cy: f32, width: usize, height: usize) {
        if width == 0 || height == 0 {
            return;
        }

        let w = width as f32;
        let h = height as f32;
        let radius = w.max(h) * 1.18;

        // Eighteen uneven fractures radiate from the impact point. Their
        // branching paths are deliberately angular, like shattered glass.
        for ray in 0..18 {
            let angle = ray as f32 * std::f32::consts::TAU / 18.0
                + (ray as f32 * 1.73).sin() * 0.075;
            let dx = angle.cos();
            let dy = angle.sin();
            let mut previous = [cx, cy];
            let pieces = 10;

            for piece in 1..=pieces {
                let t = piece as f32 / pieces as f32;
                let wobble = (piece as f32 * 1.91 + ray as f32 * 2.37).sin()
                    * (0.55 + piece as f32 * 0.24);
                let point = [
                    cx + dx * radius * t - dy * wobble,
                    cy + dy * radius * t + dx * wobble,
                ];
                let brightness = if piece <= 2 { 255 } else if piece <= 5 { 225 } else { 175 };
                let tint = if ray % 4 == 0 { 28 } else { 0 };
                Self::draw_crack_segment(
                    frame,
                    previous,
                    point,
                    [brightness, 212_u8.saturating_sub(tint), 205_u8.saturating_sub(tint)],
                );
                previous = point;

                // Short secondary fissures split away from selected main cracks.
                if piece == 3 || piece == 6 || (piece == 8 && ray % 2 == 0) {
                    let side = if (ray + piece) % 2 == 0 { 1.0 } else { -1.0 };
                    let branch_length = 2.2 + ((ray * 7 + piece * 3) % 5) as f32;
                    let branch_angle = angle + side * (0.48 + piece as f32 * 0.025);
                    let branch_end = [
                        point[0] + branch_angle.cos() * branch_length,
                        point[1] + branch_angle.sin() * branch_length,
                    ];
                    Self::draw_crack_segment(frame, point, branch_end, [205, 91, 94]);
                }
            }
        }

        // A tight impact ring and bright glass splinters make the hit readable.
        let center_x = cx.round() as i32;
        let center_y = cy.round() as i32;
        for (dx, dy, glyph) in [
            (0, -2, '✧'), (2, -1, '╱'), (3, 0, '✦'), (2, 2, '╲'),
            (0, 3, '✧'), (-2, 2, '╱'), (-3, 0, '✦'), (-2, -2, '╲'),
            (1, -1, '·'), (-1, 1, '·'), (1, 1, '·'), (-1, -1, '·'),
        ] {
            Self::write_cell(frame, center_x + dx, center_y + dy, glyph, [255, 245, 225]);
        }
        Self::write_cell(frame, center_x, center_y, '✹', [255, 255, 245]);
    }

    fn update_secret_sequence(&mut self, delta: f32) -> Frame {
        let elapsed = self.secret_elapsed.unwrap_or(0.0) + delta.max(0.0).min(0.05);
        self.secret_elapsed = Some(elapsed);

        let mut frame = self.frozen_frame.clone().unwrap_or_else(|| {
            vec![vec![None; self.width]; self.height]
        });
        Self::draw_screen_crack(
            &mut frame,
            self.impact_x,
            self.impact_y,
            self.width,
            self.height,
        );

        // Hold the fracture for two seconds, then fade the entire display to black.
        let fade = if elapsed <= 2.0 {
            1.0
        } else {
            (1.0 - (elapsed - 2.0) / 0.82).clamp(0.0, 1.0)
        };
        for row in &mut frame {
            for cell in row {
                if let Some(cell) = cell {
                    for channel in &mut cell.color {
                        *channel = (*channel as f32 * fade) as u8;
                    }
                }
            }
        }

        self.glows.clear();
        if fade > 0.001 {
            self.glows.push(Glow {
                x: self.impact_x,
                y: self.impact_y,
                radius: 8.0 + (1.0 - fade) * 5.0,
                color: [255, 235, 225],
                intensity: fade * 1.8,
            });
            self.glows.push(Glow {
                x: self.impact_x,
                y: self.impact_y,
                radius: 17.0,
                color: [255, 40, 55],
                intensity: fade * 0.55,
            });
        }

        if elapsed >= 2.86 {
            self.exit_request_pending = true;
        }

        self.last_frame = frame.clone();
        frame
    }
}

impl Animation for Matrix {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);

        if self.secret_elapsed.is_some() {
            return;
        }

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
        self.red_signal = None;
        self.last_frame = vec![vec![None; self.width]; self.height];
    }

    fn update(&mut self, delta: f32) -> Frame {
        if self.secret_elapsed.is_some() {
            return self.update_secret_sequence(delta);
        }

        let mut rng = rand::rng();
        let mut frame = vec![vec![None; self.width]; self.height];
        self.glows.clear();

        // The red anomaly moves independently, but replaces the green stream
        // in its own column while it is visible.
        let red_signal_expired = if let Some(signal) = &mut self.red_signal {
            signal.y += signal.speed * delta;
            signal.y > self.height as f32 + signal.trail_length as f32
        } else {
            false
        };
        if red_signal_expired {
            self.red_signal = None;
        }

        let chars = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ@#$%";
        for x in 0..self.width {
            self.drops[x] += self.speeds[x] * delta;

            if let Some(signal) = self.red_signal.filter(|signal| signal.column == x) {
                Self::draw_red_signal(&mut frame, signal);
                continue;
            }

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
                    .unwrap_or('0');
                frame[y as usize][x] = Some(Cell {
                    character,
                    color: [brightness / 3, brightness, brightness / 3],
                });
            }

            if head > self.height as isize + length {
                self.drops[x] = rng.random_range(-30.0..0.0);
                self.speeds[x] = rng.random_range(8.0..18.0);
                self.lengths[x] = rng.random_range(8..22);

                // While the secret is armed, each stream reset has a 1-in-2 chance of
                // sending the red glyph (only one can be on screen at a time).
                if self.secret_enabled
                    && self.red_signal.is_none()
                    && rng.random_range(0..2_u32) == 0
                {
                    self.red_signal = Some(RedSignal {
                        column: x,
                        y: -rng.random_range(3.0..12.0),
                        speed: rng.random_range(12.0..16.5),
                        trail_length: rng.random_range(7..11),
                        glyph: chars
                            .chars()
                            .nth(rng.random_range(0..chars.len()))
                            .unwrap_or('1'),
                    });
                }
            }
        }

        self.last_frame = frame.clone();
        frame
    }

    fn handle_interaction(&mut self, input: Interaction) {
        if !self.secret_enabled || self.secret_elapsed.is_some() || !input.primary_pressed {
            return;
        }
        let (Some(cursor), Some(signal)) = (input.cursor, self.red_signal) else {
            return;
        };

        // A ~3-column by ~5-row elliptical hit region: forgiving for a fast
        // falling glyph, but still requires a deliberate click near its head.
        let dx = (cursor[0] - signal.column as f32) / 1.45;
        let dy = (cursor[1] - signal.y) / 2.35;
        if dx * dx + dy * dy > 1.0 {
            return;
        }

        self.impact_x = cursor[0].clamp(0.0, self.width.saturating_sub(1) as f32);
        self.impact_y = cursor[1].clamp(0.0, self.height.saturating_sub(1) as f32);
        self.frozen_frame = Some(self.last_frame.clone());
        self.secret_elapsed = Some(0.0);
        self.red_signal = None;
        self.audio_stop_request = true;
        self.hack_unlock_request = true;
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn take_audio_stop_request(&mut self) -> bool {
        std::mem::replace(&mut self.audio_stop_request, false)
    }

    fn take_hack_unlock_request(&mut self) -> bool {
        std::mem::replace(&mut self.hack_unlock_request, false)
    }

    fn take_exit_to_library(&mut self) -> Option<bool> {
        if std::mem::replace(&mut self.exit_request_pending, false) {
            // false means keep all other one-time unlocks intact.
            Some(false)
        } else {
            None
        }
    }
}
