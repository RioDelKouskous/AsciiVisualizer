//! CLOUDSPIRE
//!
//! A solitary, needle-topped skyscraper rising above an endless ocean of clouds.
//! The scene is viewed almost straight-on from an impossible altitude: only the
//! upper tower remains visible while drifting cloud banks swallow its lower half.

use crate::engine::{Animation, Cell, Frame, Glow};

#[derive(Clone, Copy)]
struct CloudBand {
    base: f32,
    amplitude: f32,
    thickness: f32,
    speed: f32,
    phase: f32,
    drift: f32,
    color: [u8; 3],
    shadow: [u8; 3],
}

pub struct Cloudspire {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
    bands: [CloudBand; 4],
}

impl Cloudspire {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            glows: Vec::with_capacity(4),
            bands: [
                // High, distant cloud shelf. It begins just below the tower's crown,
                // so the building appears to emerge from the cloud sea.
                CloudBand {
                    base: 0.625,
                    amplitude: 0.038,
                    thickness: 0.155,
                    speed: 0.016,
                    phase: 0.7,
                    drift: 0.48,
                    color: [151, 194, 222],
                    shadow: [77, 123, 163],
                },
                // Middle layer moves independently and adds depth around the shaft.
                CloudBand {
                    base: 0.735,
                    amplitude: 0.044,
                    thickness: 0.190,
                    speed: 0.027,
                    phase: 2.4,
                    drift: -0.78,
                    color: [185, 214, 233],
                    shadow: [99, 148, 183],
                },
                // Near cloud deck: broad, dense and softly illuminated.
                CloudBand {
                    base: 0.835,
                    amplitude: 0.040,
                    thickness: 0.235,
                    speed: 0.038,
                    phase: 4.1,
                    drift: 1.02,
                    color: [212, 231, 242],
                    shadow: [121, 164, 194],
                },
                // Foreground vapor fills the bottom edge and gives a strong sense of height.
                CloudBand {
                    base: 0.925,
                    amplitude: 0.032,
                    thickness: 0.285,
                    speed: 0.050,
                    phase: 5.3,
                    drift: -1.16,
                    color: [229, 240, 246],
                    shadow: [143, 180, 204],
                },
            ],
        }
    }

    #[inline]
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

    fn line(
        frame: &mut Frame,
        start: (f32, f32),
        end: (f32, f32),
        character: char,
        color: [u8; 3],
    ) {
        let mut x0 = start.0.round() as i32;
        let mut y0 = start.1.round() as i32;
        let x1 = end.0.round() as i32;
        let y1 = end.1.round() as i32;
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
            let twice = error * 2;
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

    fn scale(color: [u8; 3], factor: f32) -> [u8; 3] {
        [
            (color[0] as f32 * factor).clamp(0.0, 255.0) as u8,
            (color[1] as f32 * factor).clamp(0.0, 255.0) as u8,
            (color[2] as f32 * factor).clamp(0.0, 255.0) as u8,
        ]
    }

    fn lerp(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn draw_sky(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 1.0 || h < 1.0 {
            return;
        }

        // Sparse high-altitude atmosphere: the colours gradually deepen toward
        // the top, while the tiny flecks keep the sky from looking completely flat.
        for y in 0..self.height {
            let t = y as f32 / h;
            let sky = Self::lerp([12, 73, 132], [76, 174, 220], (t * 0.92).clamp(0.0, 1.0));
            for x in 0..self.width {
                let seed = ((x * 37 + y * 91 + (x * y) % 29) % 97) as f32;
                if seed < 25.0 && y < (h * 0.56) as usize {
                    let shimmer = 0.78 + 0.18 * (self.time * 0.38 + seed).sin().abs();
                    Self::put(frame, x as i32, y as i32, if seed < 8.0 { '.' } else { ',' }, Self::scale(sky, shimmer));
                }
            }
        }

        // Long, very faint cirrus threads drift slowly across the blue field.
        for strand in 0..5 {
            let y = h * (0.105 + strand as f32 * 0.078)
                + (self.time * 0.15 + strand as f32).sin() * 1.6;
            let length = (w * (0.16 + (strand % 3) as f32 * 0.055)).max(4.0);
            let travel = (self.time * (1.3 + strand as f32 * 0.13) * if strand % 2 == 0 { 1.0 } else { -1.0 })
                .rem_euclid(w + length);
            let x0 = if strand % 2 == 0 { travel - length } else { w - travel };
            for step in 0..length as usize {
                let x = x0 + step as f32;
                if x >= 0.0 && x < w {
                    let fade = (1.0 - (step as f32 / length).powi(2)).clamp(0.0, 1.0);
                    if step % 3 == 0 {
                        Self::put(frame, x.round() as i32, y.round() as i32, '~', [
                            (115.0 + 60.0 * fade) as u8,
                            (188.0 + 42.0 * fade) as u8,
                            (222.0 + 28.0 * fade) as u8,
                        ]);
                    }
                }
            }
        }
    }

    fn draw_sun(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.785;
        let cy = h * 0.205;
        let rx = (w * 0.043).max(3.0);
        let ry = (h * 0.070).max(2.5);
        let pulse = 0.5 + 0.5 * (self.time * 0.42).sin();

        // Thin radial rays are drawn first so the bright disc remains the focal point.
        for ray in 0..12 {
            let angle = ray as f32 * std::f32::consts::TAU / 12.0 + self.time * 0.014;
            let inner = 1.12;
            let outer = 1.38 + pulse * 0.10;
            let start = (cx + angle.cos() * rx * inner, cy + angle.sin() * ry * inner);
            let end = (cx + angle.cos() * rx * outer, cy + angle.sin() * ry * outer);
            Self::line(frame, start, end, if ray % 2 == 0 { '.' } else { '\'' }, [242, 207, 123]);
        }

        let min_x = (cx - rx * 1.18).floor() as i32;
        let max_x = (cx + rx * 1.18).ceil() as i32;
        let min_y = (cy - ry * 1.18).floor() as i32;
        let max_y = (cy + ry * 1.18).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let nx = (x as f32 - cx) / rx;
                let ny = (y as f32 - cy) / ry;
                let d = nx * nx + ny * ny;
                if d <= 1.18 {
                    let (character, color) = if d < 0.43 {
                        ('O', [255, 227, 133])
                    } else if d < 0.78 {
                        ('o', [255, 207, 99])
                    } else {
                        ('.', [246, 187, 83])
                    };
                    Self::put(frame, x, y, character, color);
                }
            }
        }

        // A delicate horizon glint ties the sun to the cloud tops.
        let glint_y = (cy + ry * 1.30).round() as i32;
        for offset in -3..=3 {
            let x = cx.round() as i32 + offset;
            if offset.abs() <= 1 || (offset + 3) % 3 == 0 {
                Self::put(frame, x, glint_y, '-', [248, 211, 135]);
            }
        }
    }

    fn draw_distant_clouds(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        // Soft, far-away cloud banks sit behind the tower, low on the horizon.
        for x in 0..self.width {
            let xf = x as f32;
            let wave = (xf * 0.052 + self.time * 0.15).sin() * 2.0
                + (xf * 0.021 - self.time * 0.10).sin() * 2.6;
            let ridge = h * 0.625 + wave;
            let max_y = (h * 0.94).min(h) as i32;
            for y in ridge.floor() as i32..max_y {
                let depth = (y as f32 - ridge) / (h * 0.285).max(1.0);
                if depth < 0.0 {
                    continue;
                }
                let puff = (xf * 0.11 + self.time * 0.20).sin();
                let char = if depth < 0.045 {
                    if (x + y as usize) % 4 == 0 { '_' } else { '.' }
                } else if depth < 0.24 && puff > 0.12 {
                    if (x + y as usize) % 4 == 0 { 'O' } else { 'o' }
                } else if (x * 7 + y as usize * 3) % 9 == 0 {
                    ':'
                } else if (x + y as usize) % 3 == 0 {
                    '.'
                } else {
                    '~'
                };
                let color = if depth < 0.15 {
                    [178, 213, 232]
                } else {
                    [112, 163, 199]
                };
                Self::put(frame, x as i32, y, char, color);
            }
        }

        // Separate cloud crowns add dimensionality around the tower's silhouette.
        let clouds = [
            (0.04, 0.655, 0.19, 0.105, 0.2),
            (0.20, 0.635, 0.17, 0.095, 1.7),
            (0.37, 0.675, 0.15, 0.090, 2.8),
            (0.68, 0.665, 0.17, 0.100, 3.4),
            (0.84, 0.635, 0.18, 0.105, 2.3),
            (0.99, 0.675, 0.17, 0.100, 0.9),
        ];
        for (x, y, rx, ry, phase) in clouds {
            self.draw_cloud_blob(
                frame,
                w * x + (self.time * 0.8 + phase).sin() * w * 0.008,
                h * y,
                w * rx,
                h * ry,
                [146, 190, 218],
                [91, 143, 183],
            );
        }
    }

    fn draw_cloud_blob(
        &self,
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        light: [u8; 3],
        shadow: [u8; 3],
    ) {
        let min_x = (cx - rx).floor() as i32;
        let max_x = (cx + rx).ceil() as i32;
        let min_y = (cy - ry).floor() as i32;
        let max_y = (cy + ry).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let nx = (x as f32 - cx) / rx.max(1.0);
                let ny = (y as f32 - cy) / ry.max(1.0);
                let d = nx * nx + ny * ny;
                if d <= 1.0 {
                    let edge = d.sqrt();
                    let character = if edge < 0.48 {
                        if (x + y) % 4 == 0 { 'O' } else { 'o' }
                    } else if edge < 0.78 {
                        if (x + y) % 3 == 0 { 'o' } else { '.' }
                    } else {
                        '_'
                    };
                    let color = if ny < -0.12 {
                        Self::scale(light, 1.0 - edge * 0.16)
                    } else {
                        Self::lerp(light, shadow, ((ny + 0.12) / 1.12).clamp(0.0, 1.0))
                    };
                    Self::put(frame, x, y, character, color);
                }
            }
        }
    }

    fn draw_tower_section(
        frame: &mut Frame,
        cx: i32,
        top: i32,
        bottom: i32,
        width: i32,
        bright: [u8; 3],
        dark: [u8; 3],
        window_phase: f32,
        time: f32,
        floor_step: usize,
    ) {
        let half = (width / 2).max(2);
        for y in top..=bottom {
            for dx in -half..=half {
                let x = cx + dx;
                let abs_dx = dx.abs();
                let edge = abs_dx == half;
                let side = dx > half - 3;
                let floor_line = (y - top) >= 0
                    && (y - top) as usize % floor_step.max(3) == 0;

                let is_window_column = (dx + half - 1) >= 0 && (dx + half - 1) % 3 == 0;
                let window_row = (y - top) >= 2 && (y - top) % 4 == 2;
                let pulse = 0.86 + (time * 0.75 + window_phase + dx as f32 * 0.23 + y as f32 * 0.08).sin() * 0.10;

                let (character, color) = if y == top || y == bottom {
                    ('=', Self::scale(bright, 1.06))
                } else if edge {
                    ('|', if dx < 0 { Self::scale(bright, 1.10) } else { dark })
                } else if floor_line {
                    ('-', if side { dark } else { Self::scale(bright, 0.92) })
                } else if is_window_column && window_row {
                    let window_color = if (dx * 11 + y * 7).rem_euclid(9) < 3 {
                        [255, 220, 147]
                    } else {
                        [164, 208, 235]
                    };
                    ('o', Self::scale(window_color, pulse))
                } else if dx.rem_euclid(5) == 0 {
                    (':', if side { dark } else { Self::scale(bright, 0.82) })
                } else {
                    ('#', if side { dark } else { Self::scale(bright, 0.70) })
                };
                Self::put(frame, x, y, character, color);
            }
        }

        // Crown lips and outer ribs make each architectural tier read clearly.
        Self::line(
            frame,
            ((cx - half - 1) as f32, (top + 1) as f32),
            ((cx + half + 1) as f32, (top + 1) as f32),
            '=',
            Self::scale(bright, 1.15),
        );
        Self::line(
            frame,
            ((cx - half - 1) as f32, (bottom - 1) as f32),
            ((cx + half + 1) as f32, (bottom - 1) as f32),
            '_',
            Self::scale(bright, 1.12),
        );
    }

    fn draw_tower(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = (w * 0.49).round() as i32;

        // A narrow mast rises far above the crown, with a tiny aircraft beacon.
        let tip_y = (h * 0.014).round();
        let mast_base = (h * 0.145).round();
        let mast_color = [174, 196, 209];
        Self::line(
            frame,
            (cx as f32, tip_y),
            (cx as f32, mast_base),
            '|',
            mast_color,
        );
        Self::line(
            frame,
            ((cx - 2) as f32, (h * 0.052).round()),
            ((cx + 2) as f32, (h * 0.052).round()),
            '-',
            [126, 166, 190],
        );
        Self::line(
            frame,
            ((cx - 3) as f32, (h * 0.102).round()),
            ((cx + 3) as f32, (h * 0.102).round()),
            '-',
            [143, 178, 197],
        );
        Self::put(
            frame,
            cx,
            tip_y.round() as i32,
            if (self.time * 2.1).sin() > 0.1 { '*' } else { '+' },
            if (self.time * 2.1).sin() > 0.1 { [255, 104, 86] } else { [255, 205, 126] },
        );

        // Antenna housing and needle-shaped crown.
        Self::draw_tower_section(
            frame,
            cx,
            (h * 0.135).round() as i32,
            (h * 0.225).round() as i32,
            (w * 0.132).round() as i32,
            [111, 143, 164],
            [38, 63, 83],
            0.5,
            self.time,
            4,
        );

        // The broad crown deck is a deliberate horizontal break in the tower.
        let deck_top = (h * 0.230).round() as i32;
        let deck_bottom = (h * 0.270).round() as i32;
        let deck_half = (w * 0.165).round() as i32;
        for y in deck_top..=deck_bottom {
            for dx in -deck_half..=deck_half {
                let x = cx + dx;
                let color = if y == deck_top || y == deck_bottom {
                    [171, 194, 207]
                } else if dx.abs() > deck_half - 3 {
                    [48, 73, 93]
                } else {
                    [82, 112, 137]
                };
                let character = if y == deck_top || y == deck_bottom { '=' } else if dx % 4 == 0 { ':' } else { '#' };
                Self::put(frame, x, y, character, color);
            }
        }
        Self::line(
            frame,
            ((cx - deck_half - 2) as f32, (deck_top + 1) as f32),
            ((cx + deck_half + 2) as f32, (deck_top + 1) as f32),
            '_',
            [195, 214, 221],
        );

        // Main upper shaft: long, symmetrical, and readable from a distance.
        Self::draw_tower_section(
            frame,
            cx,
            deck_bottom + 1,
            (h * 0.705).round() as i32,
            (w * 0.235).round() as i32,
            [113, 145, 165],
            [35, 57, 76],
            1.8,
            self.time,
            5,
        );

        // A second setback tier gives the lower visible part a strong silhouette.
        let setback_top = (h * 0.705).round() as i32;
        let setback_bottom = (h * 0.770).round() as i32;
        let setback_half = (w * 0.255).round() as i32;
        for y in setback_top..=setback_bottom {
            for dx in -setback_half..=setback_half {
                let x = cx + dx;
                let edge = dx.abs() >= setback_half - 1;
                let color = if edge { [40, 65, 85] } else if y == setback_top { [161, 185, 202] } else { [68, 98, 122] };
                let character = if y == setback_top || y == setback_bottom { '=' } else if dx % 4 == 0 { ':' } else { '#' };
                Self::put(frame, x, y, character, color);
            }
        }

        // Structural aerials and a few roof lights on the visible setback.
        for offset in [-5, -2, 2, 5] {
            let x = cx + (w * 0.255).round() as i32 * offset / 7;
            Self::line(
                frame,
                (x as f32, (setback_top - 2) as f32),
                (x as f32, (setback_top + 1) as f32),
                '|',
                [126, 158, 177],
            );
        }
        Self::put(frame, cx - 2, setback_top - 2, '*', [255, 220, 145]);
        Self::put(frame, cx + 2, setback_top - 2, '*', [255, 220, 145]);
    }

    fn draw_cloud_band(&self, frame: &mut Frame, band: CloudBand) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 1.0 || h < 1.0 {
            return;
        }

        let time_shift = self.time * band.speed;
        for x in 0..self.width {
            let xf = x as f32;
            let wave = (xf * 0.052 + time_shift + band.phase).sin() * band.amplitude * h
                + (xf * 0.019 - time_shift * 0.72 + band.phase * 1.7).sin() * band.amplitude * h * 0.62
                + (xf * 0.108 + time_shift * 1.3).sin() * band.amplitude * h * 0.19;

            // Broad, slow cloud humps rise above the main rolling cloud deck.
            let cloud_pulse = (xf * 0.027 + self.time * band.drift + band.phase).sin();
            let secondary = (xf * 0.013 - self.time * band.drift * 0.63 + band.phase * 0.8).cos();
            let puffy_lift = (cloud_pulse.max(0.0).powi(2) * 0.045
                + secondary.max(0.0).powi(2) * 0.026) * h;
            let ridge = h * band.base + wave - puffy_lift;
            let bottom = (ridge + h * band.thickness).min(h - 1.0);
            let start_y = ridge.floor().max(0.0) as i32;
            let end_y = bottom.ceil().min(h - 1.0) as i32;

            for y in start_y..=end_y {
                let depth = (y as f32 - ridge) / (h * band.thickness).max(1.0);
                let top_shine = (1.0 - depth * 5.2).clamp(0.0, 1.0);
                let moving_luma = 0.94 + 0.06 * (xf * 0.045 + self.time * 0.42 + band.phase).sin();

                let (character, base_color) = if depth < 0.035 {
                    (if (x + y as usize) % 4 == 0 { '_' } else { '.' }, band.color)
                } else if depth < 0.13 && cloud_pulse > 0.28 {
                    (if (x + y as usize) % 5 == 0 { 'O' } else { 'o' }, band.color)
                } else if depth < 0.26 && secondary > 0.42 && (x + y as usize) % 3 == 0 {
                    ('o', Self::scale(band.color, 0.95))
                } else if (x * 5 + y as usize * 11) % 19 == 0 {
                    (':', band.shadow)
                } else if (x + y as usize * 2) % 11 == 0 {
                    ('.', band.color)
                } else {
                    ('~', Self::lerp(band.color, band.shadow, (depth * 0.8).clamp(0.0, 0.62)))
                };

                let final_color = Self::scale(
                    Self::lerp(base_color, [255, 255, 255], top_shine * 0.30),
                    moving_luma,
                );
                Self::put(frame, x as i32, y, character, final_color);
            }
        }
    }

    fn draw_cloud_wrap(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 1.0 || h < 1.0 {
            return;
        }

        // These banks deliberately rise on either side of the tower. Their
        // inner edges nearly meet around the lower shaft, framing the crown
        // while making the building feel embedded in the cloud sea.
        let side_banks = [
            (0.075, 0.665, 0.255, 0.135, 0.0),
            (0.925, 0.675, 0.255, 0.140, 1.8),
            (0.155, 0.785, 0.295, 0.155, 2.5),
            (0.845, 0.795, 0.295, 0.160, 4.2),
        ];
        for (x, y, rx, ry, phase) in side_banks {
            let drift_x = (self.time * 0.16 + phase).sin() * w * 0.012;
            let drift_y = (self.time * 0.12 + phase * 0.7).cos() * h * 0.009;
            let cx = w * x + drift_x;
            let cy = h * y + drift_y;
            let light = [222, 237, 245];
            let shadow = [126, 171, 199];

            // Overlapping lobes keep each bank irregular rather than a single oval.
            self.draw_cloud_blob(frame, cx, cy, w * rx, h * ry, light, shadow);
            self.draw_cloud_blob(
                frame,
                cx - w * rx * 0.42,
                cy + h * ry * 0.18,
                w * rx * 0.60,
                h * ry * 0.72,
                [210, 230, 241],
                [111, 158, 191],
            );
            self.draw_cloud_blob(
                frame,
                cx + w * rx * 0.38,
                cy + h * ry * 0.22,
                w * rx * 0.57,
                h * ry * 0.68,
                [235, 244, 248],
                [139, 179, 203],
            );
        }

        // A broad foreground swell closes the bottom of the view like a sea of vapor.
        let foreground_x = w * 0.50 + (self.time * 0.09).sin() * w * 0.014;
        let foreground_y = h * 0.925 + (self.time * 0.11).cos() * h * 0.010;
        self.draw_cloud_blob(
            frame,
            foreground_x,
            foreground_y,
            w * 0.59,
            h * 0.235,
            [239, 246, 249],
            [147, 184, 207],
        );
    }

    fn draw_cloud_highlights(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        // Individual near-field puffs sweep across the front of the building.
        let puffs = [
            (0.015, 0.635, 0.18, 0.105, 0.0),
            (0.20, 0.675, 0.17, 0.105, 1.4),
            (0.39, 0.735, 0.15, 0.100, 2.6),
            (0.62, 0.720, 0.16, 0.105, 3.2),
            (0.82, 0.670, 0.18, 0.110, 3.9),
            (0.99, 0.645, 0.19, 0.110, 5.0),
            (0.12, 0.835, 0.21, 0.135, 5.8),
            (0.48, 0.875, 0.22, 0.140, 1.1),
            (0.88, 0.825, 0.21, 0.140, 2.1),
        ];
        for (x, y, rx, ry, phase) in puffs {
            let drift = (self.time * 0.19 + phase).sin() * w * 0.012;
            self.draw_cloud_blob(
                frame,
                w * x + drift,
                h * y + (self.time * 0.13 + phase).cos() * h * 0.006,
                w * rx,
                h * ry,
                [230, 242, 247],
                [133, 174, 200],
            );
        }

        // A few sunlit wisps catch the light near the tower's crown.
        for strand in 0..7 {
            let start = (self.time * (0.55 + strand as f32 * 0.10) + strand as f32 * 0.31)
                .rem_euclid(w + w * 0.22);
            let y = h * (0.555 + strand as f32 * 0.030)
                + (self.time * 0.32 + strand as f32).sin() * 1.3;
            for step in 0..(w * 0.20).max(4.0) as usize {
                let x = start + step as f32 - w * 0.10;
                if x >= 0.0 && x < w && step % 2 == 0 {
                    let fade = (1.0 - (step as f32 / (w * 0.20).max(4.0))).clamp(0.0, 1.0);
                    Self::put(frame, x.round() as i32, y.round() as i32, '~', [
                        (170.0 + 60.0 * fade) as u8,
                        (211.0 + 34.0 * fade) as u8,
                        (232.0 + 20.0 * fade) as u8,
                    ]);
                }
            }
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }
        let w = self.width as f32;
        let h = self.height as f32;
        let sun_pulse = 0.5 + 0.5 * (self.time * 0.42).sin();
        self.glows.push(Glow {
            x: w * 0.785,
            y: h * 0.205,
            radius: (w * 0.105).max(7.0),
            color: [255, 197, 91],
            intensity: 0.13 + sun_pulse * 0.035,
        });
        self.glows.push(Glow {
            x: w * 0.49,
            y: h * 0.205,
            radius: (w * 0.15).max(8.0),
            color: [123, 194, 231],
            intensity: 0.075,
        });
        self.glows.push(Glow {
            x: w * 0.50,
            y: h * 0.79,
            radius: (w * 0.33).max(14.0),
            color: [177, 220, 239],
            intensity: 0.115,
        });
    }
}

impl Animation for Cloudspire {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.1);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        self.draw_sky(&mut frame);
        self.draw_sun(&mut frame);
        self.draw_distant_clouds(&mut frame);
        self.draw_tower(&mut frame);

        // Successive moving cloud layers hide the lower structure and create
        // the impression that the tower is floating high above the world.
        self.draw_cloud_band(&mut frame, self.bands[0]);
        self.draw_cloud_band(&mut frame, self.bands[1]);
        self.draw_cloud_band(&mut frame, self.bands[2]);
        self.draw_cloud_band(&mut frame, self.bands[3]);
        self.draw_cloud_wrap(&mut frame);
        self.draw_cloud_highlights(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
