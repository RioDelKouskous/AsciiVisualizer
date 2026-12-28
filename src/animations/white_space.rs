use crate::engine::{Animation, Cell, Frame, Interaction};

const INK: [u8; 3] = [18, 18, 19];
const DARK_INK: [u8; 3] = [7, 7, 8];
const MID_INK: [u8; 3] = [73, 73, 75];
const SOFT_INK: [u8; 3] = [139, 139, 142];
const PALE_INK: [u8; 3] = [207, 207, 209];

/// A quiet, hand-sketched dream room: almost everything is white paper,
/// interrupted by heavy pencil silhouettes, messy cross-hatching and a few
/// familiar objects. The only colour is the value of the graphite itself.
pub struct WhiteSpace {
    width: usize,
    height: usize,
    time: f32,
    sketch_timer: f32,
    sketch_frame: u32,
    cell_aspect: f32,
    cursor: Option<[f32; 2]>,
    lamp_on: bool,
    laptop_awake: bool,
    door_open: bool,
}

impl WhiteSpace {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            sketch_timer: 0.0,
            sketch_frame: 0,
            cell_aspect: 0.5,
            cursor: None,
            lamp_on: true,
            laptop_awake: false,
            door_open: false,
        }
    }

    fn hash(x: i32, y: i32) -> u32 {
        let mut value = (x as u32).wrapping_mul(0x9E37_79B9)
            ^ (y as u32).wrapping_mul(0x85EB_CA6B)
            ^ 0xC2B2_AE35;
        value ^= value >> 16;
        value = value.wrapping_mul(0x7FEB_352D);
        value ^= value >> 15;
        value = value.wrapping_mul(0x846C_A68B);
        value ^ (value >> 16)
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(slot) = row.get_mut(x as usize) {
                *slot = Some(Cell { character, color });
            }
        }
    }

    fn line(
        frame: &mut Frame,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        character: char,
        color: [u8; 3],
    ) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            Self::put(
                frame,
                (x1 + dx * t).round() as i32,
                (y1 + dy * t).round() as i32,
                character,
                color,
            );
        }
    }

    fn scribble_line(
        frame: &mut Frame,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        character: char,
        color: [u8; 3],
        thickness: i32,
        seed: f32,
    ) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let nx = -dy / length;
        let ny = dx / length;
        for stroke in -thickness..=thickness {
            let phase = seed + stroke as f32 * 1.73;
            let wobble = (phase.sin() * 0.9) + (phase * 0.47).cos() * 0.45;
            let offset = stroke as f32 * 0.72 + wobble;
            Self::line(
                frame,
                x1 + nx * offset,
                y1 + ny * offset,
                x2 + nx * offset,
                y2 + ny * offset,
                if stroke.abs() % 3 == 0 { character } else { '/' },
                color,
            );
        }
    }

    fn outline_rect(
        frame: &mut Frame,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        color: [u8; 3],
    ) {
        Self::line(frame, left, top, right, top, '_', color);
        Self::line(frame, right, top, right, bottom, '|', color);
        Self::line(frame, right, bottom, left, bottom, '_', color);
        Self::line(frame, left, bottom, left, top, '|', color);
        Self::line(frame, left + 1.0, top + 1.0, right - 1.0, top + 1.0, '-', MID_INK);
    }

    fn fill_rect(
        frame: &mut Frame,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        character: char,
        color: [u8; 3],
    ) {
        for y in top.min(bottom)..=top.max(bottom) {
            for x in left.min(right)..=left.max(right) {
                Self::put(frame, x, y, character, color);
            }
        }
    }

    fn ellipse(
        frame: &mut Frame,
        center_x: f32,
        center_y: f32,
        radius_x: f32,
        radius_y: f32,
        filled: bool,
        color: [u8; 3],
    ) {
        let rx = radius_x.max(1.0);
        let ry = radius_y.max(1.0);
        let left = (center_x - rx - 1.0).floor() as i32;
        let right = (center_x + rx + 1.0).ceil() as i32;
        let top = (center_y - ry - 1.0).floor() as i32;
        let bottom = (center_y + ry + 1.0).ceil() as i32;

        for y in top..=bottom {
            for x in left..=right {
                let nx = (x as f32 - center_x) / rx;
                let ny = (y as f32 - center_y) / ry;
                let distance = nx * nx + ny * ny;
                if filled && distance <= 1.0 {
                    let hash = Self::hash(x / 2, y / 2);
                    // Build dark forms from overlapping graphite marks instead
                    // of a single solid block character. The varied density is
                    // closer to pencil fill and keeps the silhouette imperfect.
                    let glyph = match hash % 9 {
                        0 | 1 => '#',
                        2 | 3 => '%',
                        4 => '@',
                        5 | 6 => 'x',
                        7 => '/',
                        _ => '\\',
                    };
                    let shade = if distance > 0.76 || hash % 7 == 0 {
                        color
                    } else {
                        DARK_INK
                    };
                    Self::put(frame, x, y, glyph, shade);
                } else if !filled && (0.82..=1.08).contains(&distance) {
                    let glyph = if (x + y) % 4 == 0 { '_' } else if (x - y) % 3 == 0 { '/' } else { '-' };
                    Self::put(frame, x, y, glyph, color);
                }
            }
        }
    }

    fn draw_star(frame: &mut Frame, x: f32, y: f32, radius: f32, rotation: f32) {
        let mut points = [(0.0_f32, 0.0_f32); 10];
        for index in 0..10 {
            let angle = rotation + index as f32 * std::f32::consts::PI / 5.0
                - std::f32::consts::FRAC_PI_2;
            let distance = if index % 2 == 0 { radius } else { radius * 0.36 };
            points[index] = (x + angle.cos() * distance, y + angle.sin() * distance);
        }
        for index in 0..10 {
            let next = (index + 1) % 10;
            Self::line(
                frame,
                points[index].0,
                points[index].1,
                points[next].0,
                points[next].1,
                if index % 2 == 0 { '/' } else { '\\' },
                MID_INK,
            );
        }
        Self::put(frame, x.round() as i32, y.round() as i32, '+', INK);
    }

    fn draw_cloud(frame: &mut Frame, cx: f32, cy: f32, scale: f32, seed: f32) {
        Self::ellipse(frame, cx - scale * 0.56, cy + scale * 0.04, scale * 0.60, scale * 0.29, false, MID_INK);
        Self::ellipse(frame, cx, cy - scale * 0.10, scale * 0.58, scale * 0.43, false, INK);
        Self::ellipse(frame, cx + scale * 0.55, cy + scale * 0.02, scale * 0.59, scale * 0.30, false, MID_INK);
        for index in 0..(scale.max(1.0) as i32 * 2) {
            let x = cx - scale + (index as f32 * 0.91);
            let y = cy + (seed + index as f32 * 0.73).sin() * scale * 0.13;
            if Self::hash(index, seed as i32) % 3 == 0 {
                Self::put(frame, x as i32, y as i32, '.', SOFT_INK);
            }
        }
    }

    fn draw_tree(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let sway = (self.time * 0.12).sin() * 0.7;

        // A broad, nearly solid scribble canopy hangs into the white void.
        let aspect_adjust = (0.5 / self.cell_aspect).clamp(0.82, 1.18);
        Self::ellipse(frame, w * 0.055, h * 0.065, w * 0.20 * aspect_adjust, h * 0.21, true, INK);
        Self::ellipse(frame, w * 0.225, h * 0.095, w * 0.145, h * 0.145, true, INK);
        Self::ellipse(frame, w * 0.015, h * 0.27, w * 0.105, h * 0.145, true, INK);

        // A dense cross-hatch keeps the silhouette recognisably hand-drawn.
        for index in 0..(self.width / 2).max(1) {
            let x = (index * 2) as i32;
            let y = (Self::hash(index as i32, 91) as usize % (self.height / 3).max(1)) as i32;
            if x < (w * 0.34) as i32 && Self::hash(x, y) % 3 != 0 {
                Self::line(frame, x as f32, y as f32, x as f32 + 3.0, y as f32 - 2.0, '/', DARK_INK);
            }
        }

        // Thick trunk, roots and crooked branches.
        let trunk_x = w * 0.105 + sway;
        Self::scribble_line(frame, trunk_x, h * 0.19, trunk_x - w * 0.015, h * 0.84, '#', DARK_INK, 5, self.time);
        Self::scribble_line(frame, trunk_x - 2.0, h * 0.43, trunk_x - w * 0.085, h * 0.56, '/', INK, 2, 4.1);
        Self::scribble_line(frame, trunk_x + 1.0, h * 0.34, trunk_x + w * 0.095, h * 0.43, '\\', INK, 2, 7.3);
        Self::scribble_line(frame, trunk_x - 1.0, h * 0.22, trunk_x + w * 0.055, h * 0.28, '\\', DARK_INK, 1, 2.5);
        Self::scribble_line(frame, trunk_x, h * 0.80, trunk_x - w * 0.085, h * 0.87, '/', DARK_INK, 2, 3.7);
        Self::scribble_line(frame, trunk_x, h * 0.81, trunk_x + w * 0.095, h * 0.88, '\\', DARK_INK, 2, 8.9);

        for index in 0..(self.height / 5).max(2) {
            let y = h * 0.27 + index as f32 * 2.0;
            let x = trunk_x + (index as f32 * 0.43).sin() * 2.0;
            Self::put(frame, x as i32, y as i32, if index % 2 == 0 { ':' } else { '\'' }, SOFT_INK);
            Self::put(frame, x as i32 + 2, y as i32 + 1, '/', MID_INK);
        }

        // An old swing under the left branch.
        let swing_x = w * 0.285;
        let swing_top = h * 0.30;
        let swing_bottom = h * 0.63 + (self.time * 0.72).sin() * 0.8;
        Self::line(frame, swing_x - 2.0, swing_top, swing_x - 1.0, swing_bottom, '|', INK);
        Self::line(frame, swing_x + 7.0, swing_top - 1.0, swing_x + 8.0, swing_bottom, '|', INK);
        Self::scribble_line(
            frame,
            swing_x - 7.0,
            swing_bottom,
            swing_x + 14.0,
            swing_bottom,
            '_',
            DARK_INK,
            1,
            self.time * 0.4,
        );
        Self::line(frame, swing_x - 5.0, swing_bottom + 2.0, swing_x + 12.0, swing_bottom + 2.0, '-', MID_INK);
    }

    fn draw_lamp(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let bulb_x = w * 0.505 + (self.time * 0.65).sin() * 0.45;
        let bulb_y = h * 0.205;
        let flicker = if self.lamp_on {
            0.94 + (self.time * 4.1).sin().abs() * 0.06
        } else {
            0.0
        };

        Self::line(frame, bulb_x, -1.0, bulb_x, bulb_y - 6.0, '|', DARK_INK);
        Self::scribble_line(frame, bulb_x - 2.0, bulb_y - 7.0, bulb_x + 2.0, bulb_y - 7.0, '=', INK, 1, 2.0);
        Self::ellipse(frame, bulb_x, bulb_y, 3.2, 5.1, false, INK);
        Self::line(frame, bulb_x - 1.2, bulb_y + 3.0, bulb_x + 1.2, bulb_y + 3.0, '_', MID_INK);
        Self::line(frame, bulb_x - 1.0, bulb_y + 1.0, bulb_x + 1.0, bulb_y + 3.8, '\\', INK);
        Self::line(frame, bulb_x + 1.0, bulb_y + 1.0, bulb_x - 1.0, bulb_y + 3.8, '/', INK);

        if self.lamp_on {
            for ray in 0..8 {
                let angle = ray as f32 * std::f32::consts::TAU / 8.0;
                let inner = 7.0;
                let outer = if ray % 2 == 0 { 13.0 } else { 10.0 };
                Self::line(
                    frame,
                    bulb_x + angle.cos() * inner,
                    bulb_y + angle.sin() * inner,
                    bulb_x + angle.cos() * outer,
                    bulb_y + angle.sin() * outer,
                    if ray % 2 == 0 { '-' } else { '.' },
                    MID_INK,
                );
            }

            // Barely-there graphite dust suggests a cone of light on white paper.
            let ray_end = (h * 0.69) as i32;
            for y in (bulb_y as i32 + 8)..ray_end {
                let t = ((y as f32 - bulb_y) / (h * 0.69 - bulb_y).max(1.0)).clamp(0.0, 1.0);
                let half_width = 3.0 + t * w * 0.13;
                let center = bulb_x + (self.time * 0.12).sin() * t * 1.4;
                for x in (center - half_width) as i32..=(center + half_width) as i32 {
                    if Self::hash(x / 2, y / 2) % 17 == 0 {
                        Self::put(frame, x, y, if Self::hash(x, y) % 2 == 0 { '.' } else { ':' }, [226, 226, 226]);
                    }
                }
            }

            let pulse = (self.time * 1.5).sin() * 0.5 + 0.5;
            if pulse > 0.92 && flicker > 0.0 {
                Self::put(frame, bulb_x as i32, bulb_y as i32, '*', INK);
            }
        } else {
            Self::put(frame, bulb_x as i32, bulb_y as i32, 'x', DARK_INK);
        }
    }

    fn draw_door_and_stairs(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.535;
        let right = w * 0.605;
        let top = h * 0.435;
        let bottom = h * 0.775;

        Self::outline_rect(frame, left, top, right, bottom, INK);
        Self::line(frame, left + 2.0, top + 2.0, right - 2.0, top + 2.0, '-', MID_INK);

        if self.door_open {
            Self::fill_rect(
                frame,
                left as i32 + 2,
                top as i32 + 3,
                (left + 5.0) as i32,
                bottom as i32 - 2,
                '█',
                DARK_INK,
            );
            Self::line(frame, left + 6.0, top + 4.0, left + 6.0, bottom - 2.0, '|', MID_INK);
            Self::put(frame, left as i32 + 4, (top + bottom) as i32 / 2, '.', [255, 255, 255]);
        } else {
            Self::line(frame, left + 5.0, top + 5.0, left + 5.0, bottom - 2.0, '|', MID_INK);
            Self::put(frame, right as i32 - 3, ((top + bottom) * 0.54) as i32, 'o', INK);
            Self::put(frame, right as i32 - 3, ((top + bottom) * 0.54) as i32 + 1, '.', SOFT_INK);
        }

        // A staircase drifts away from the door and into the blank sky.
        let count = 10;
        let start_x = right + 3.0;
        let start_y = h * 0.555;
        let step_w = w * 0.017;
        let step_h = h * 0.018;
        for step in 0..count {
            let x = start_x + step as f32 * step_w;
            let y = start_y - step as f32 * step_h;
            Self::line(frame, x, y, x + step_w * 1.9, y, '_', INK);
            Self::line(frame, x + step_w * 1.9, y, x + step_w * 1.9, y - step_h, '|', MID_INK);
            if step % 2 == 0 {
                Self::line(frame, x + 1.0, y - 1.0, x + step_w, y - 1.0, '-', SOFT_INK);
            }
        }
        Self::line(
            frame,
            start_x + step_w * count as f32,
            start_y - step_h * count as f32,
            start_x + step_w * count as f32 + 4.0,
            start_y - step_h * count as f32 - 2.0,
            '_',
            MID_INK,
        );
    }

    fn draw_cat(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let bob = (self.time * 1.3).sin() * 0.25;
        let body_x = w * 0.485;
        let body_y = h * 0.765 + bob;
        let head_x = w * 0.445;
        let head_y = h * 0.705 + bob;
        let body_rx = (w * 0.073).max(8.0);
        let body_ry = (h * 0.052).max(3.0);
        let head_rx = (w * 0.038).max(4.0);
        let head_ry = (h * 0.061).max(3.0);

        Self::ellipse(frame, body_x, body_y, body_rx, body_ry, true, DARK_INK);
        Self::ellipse(frame, head_x, head_y, head_rx, head_ry, true, DARK_INK);

        // Two slightly uneven ears make it read as a cat, not a featureless blob.
        Self::scribble_line(
            frame,
            head_x - head_rx * 0.83,
            head_y - head_ry * 0.12,
            head_x - head_rx * 0.58,
            head_y - head_ry * 1.30,
            '^',
            DARK_INK,
            1,
            1.1,
        );
        Self::scribble_line(
            frame,
            head_x - head_rx * 0.58,
            head_y - head_ry * 1.30,
            head_x - head_rx * 0.10,
            head_y - head_ry * 0.55,
            '/',
            INK,
            1,
            3.2,
        );
        Self::scribble_line(
            frame,
            head_x + head_rx * 0.05,
            head_y - head_ry * 0.48,
            head_x + head_rx * 0.58,
            head_y - head_ry * 1.24,
            '/',
            DARK_INK,
            1,
            5.2,
        );
        Self::scribble_line(
            frame,
            head_x + head_rx * 0.58,
            head_y - head_ry * 1.24,
            head_x + head_rx * 0.90,
            head_y - head_ry * 0.06,
            '\\',
            DARK_INK,
            1,
            7.1,
        );

        let look = self.cursor.map_or(0.0, |cursor| {
            ((cursor[0] - head_x) / (w * 0.08).max(1.0)).clamp(-1.0, 1.0)
        });
        let blink = self.time.rem_euclid(6.7) < 0.14;
        for eye in [-1.0_f32, 1.0] {
            let eye_x = head_x + eye * head_rx * 0.42;
            let eye_y = head_y + head_ry * 0.08;
            if blink {
                Self::line(frame, eye_x - 1.0, eye_y, eye_x + 1.0, eye_y, '_', [244, 244, 244]);
            } else {
                Self::put(frame, eye_x.round() as i32, eye_y.round() as i32, '•', [250, 250, 250]);
                Self::put(
                    frame,
                    (eye_x + look * 0.7).round() as i32,
                    (eye_y + 1.0).round() as i32,
                    '.',
                    [90, 90, 90],
                );
            }
        }
        Self::line(frame, head_x - 1.0, head_y + head_ry * 0.42, head_x + 1.0, head_y + head_ry * 0.42, 'v', [224, 224, 224]);

        // Tail curls lazily behind the body.
        let tail_phase = self.time * 0.82;
        let tail_start_x = body_x + body_rx * 0.76;
        let tail_start_y = body_y + body_ry * 0.20;
        let tail_end_x = body_x + body_rx * 1.95 + tail_phase.sin() * 1.5;
        let tail_end_y = body_y + body_ry * 1.65;
        for step in 0..14 {
            let t = step as f32 / 13.0;
            let x = tail_start_x + (tail_end_x - tail_start_x) * t;
            let y = tail_start_y + (tail_end_y - tail_start_y) * t
                + (t * std::f32::consts::PI).sin() * body_ry * 1.7;
            Self::put(frame, x as i32, y as i32, if step % 3 == 0 { '~' } else { '_' }, INK);
        }
        Self::line(frame, body_x - body_rx * 0.28, body_y + body_ry * 0.65, body_x + body_rx * 0.48, body_y + body_ry * 0.65, '_', MID_INK);
    }

    fn draw_laptop(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.775;
        let right = w * 0.955;
        let top = h * 0.585;
        let bottom = h * 0.785;

        Self::fill_rect(
            frame,
            left as i32 + 2,
            top as i32 + 2,
            right as i32 - 2,
            bottom as i32 - 2,
            '█',
            DARK_INK,
        );
        Self::outline_rect(frame, left, top, right, bottom, INK);
        Self::line(frame, left + 3.0, top + 3.0, right - 3.0, top + 3.0, '-', SOFT_INK);

        if self.laptop_awake {
            Self::text(frame, left + 6.0, top + 7.0, "NEXUS / 00:00", [245, 245, 245]);
            Self::text(frame, left + 6.0, top + 12.0, "> HELLO, SPACE", [208, 208, 208]);
            Self::text(frame, left + 6.0, top + 17.0, "> WAITING_", [245, 245, 245]);
            let cursor_x = left + 6.0 + (self.time * 4.0).floor().rem_euclid(8.0);
            Self::put(frame, cursor_x as i32, (top + 21.0) as i32, '_', [255, 255, 255]);
        } else {
            // A sleeping little pixel-cat emblem.
            let cx = (left + right) * 0.5;
            let cy = (top + bottom) * 0.5 + 1.0;
            Self::put(frame, (cx - 3.0) as i32, cy as i32, '/', [246, 246, 246]);
            Self::put(frame, (cx - 2.0) as i32, (cy - 1.0) as i32, '•', [246, 246, 246]);
            Self::put(frame, (cx + 2.0) as i32, (cy - 1.0) as i32, '•', [246, 246, 246]);
            Self::put(frame, (cx + 3.0) as i32, cy as i32, '\\', [246, 246, 246]);
            Self::line(frame, cx - 3.0, cy + 2.0, cx + 3.0, cy + 2.0, '_', [246, 246, 246]);
            Self::text(frame, left + 4.0, bottom - 7.0, "Z z z", [177, 177, 177]);
        }

        // Keyboard deck, trackpad and a slightly crooked front lip.
        Self::line(frame, left - 3.0, bottom + 1.0, right + 4.0, bottom + 1.0, '_', INK);
        Self::line(frame, left - 3.0, bottom + 1.0, left + 3.0, bottom + 7.0, '\\', INK);
        Self::line(frame, left + 3.0, bottom + 7.0, right + 5.0, bottom + 7.0, '_', DARK_INK);
        Self::line(frame, right + 4.0, bottom + 1.0, right + 5.0, bottom + 7.0, '/', INK);
        for row in 0..3 {
            for col in 0..11 {
                let x = left + 3.0 + col as f32 * ((right - left - 6.0) / 11.0);
                let y = bottom + 2.0 + row as f32 * 1.2;
                Self::put(frame, x as i32, y as i32, if (row + col) % 4 == 0 { '+' } else { '.' }, SOFT_INK);
            }
        }
        Self::line(frame, left + (right - left) * 0.38, bottom + 3.0, left + (right - left) * 0.60, bottom + 3.0, '_', MID_INK);
    }

    fn draw_memory_photo(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.055;
        let top = h * 0.735;
        let right = w * 0.245;
        let bottom = h * 0.955;

        Self::fill_rect(frame, left as i32 + 1, top as i32 + 1, right as i32 - 1, bottom as i32 - 1, '░', [178, 178, 180]);
        Self::outline_rect(frame, left, top, right, bottom, INK);
        Self::outline_rect(
            frame,
            left + 4.0,
            top + 4.0,
            right - 4.0,
            bottom - 15.0,
            MID_INK,
        );
        let photo_width = right - left;
        let photo_height = bottom - top;
        for person in 0..4 {
            let px = left + photo_width * (0.28 + (person % 2) as f32 * 0.40);
            let py = top + photo_height * (0.38 + (person / 2) as f32 * 0.25);
            Self::ellipse(frame, px, py, 3.0, 3.5, true, DARK_INK);
            Self::line(frame, px - 4.0, py + 4.0, px + 4.0, py + 4.0, '_', INK);
            Self::line(frame, px - 4.0, py + 4.0, px - 3.0, py + 8.0, '/', INK);
            Self::line(frame, px + 4.0, py + 4.0, px + 3.0, py + 8.0, '\\', INK);
        }
        Self::text(frame, left + 5.0, bottom - 9.0, "FRIENDS", MID_INK);
    }

    fn draw_television(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.675;
        let top = h * 0.625;
        let right = w * 0.745;
        let bottom = h * 0.755;
        Self::fill_rect(frame, left as i32 + 1, top as i32 + 1, right as i32 - 1, bottom as i32 - 1, '█', DARK_INK);
        Self::outline_rect(frame, left, top, right, bottom, INK);
        Self::outline_rect(frame, left + 3.0, top + 3.0, right - 3.0, bottom - 3.0, MID_INK);
        for row in 0..5 {
            for col in 0..15 {
                if Self::hash(row, col) % 3 == 0 {
                    let x = left + 5.0 + col as f32 * ((right - left - 10.0) / 15.0);
                    let y = top + 5.0 + row as f32 * ((bottom - top - 10.0) / 5.0);
                    Self::put(frame, x as i32, y as i32, if col % 2 == 0 { '.' } else { ':' }, [174, 174, 174]);
                }
            }
        }
        Self::line(frame, left + 5.0, top - 1.0, left - 1.0, top - 9.0, '/', INK);
        Self::line(frame, right - 5.0, top - 1.0, right + 1.0, top - 9.0, '\\', INK);
        Self::line(frame, left + 5.0, bottom + 1.0, left + 2.0, bottom + 8.0, '\\', INK);
        Self::line(frame, right - 5.0, bottom + 1.0, right - 2.0, bottom + 8.0, '/', INK);
    }

    fn draw_toy_and_flower(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let toy_x = w * 0.885;
        let toy_y = h * 0.895;
        Self::ellipse(frame, toy_x, toy_y, w * 0.035, h * 0.055, false, INK);
        Self::ellipse(frame, toy_x, toy_y - h * 0.035, w * 0.027, h * 0.028, false, MID_INK);
        Self::line(frame, toy_x - w * 0.022, toy_y + 2.0, toy_x - w * 0.055, toy_y + 5.0, '\\', INK);
        Self::line(frame, toy_x + w * 0.022, toy_y + 2.0, toy_x + w * 0.055, toy_y + 5.0, '/', INK);
        Self::put(frame, toy_x as i32, (toy_y - h * 0.035) as i32, '•', INK);

        let flower_x = w * 0.715;
        let flower_y = h * 0.875;
        for petal in 0..6 {
            let angle = petal as f32 * std::f32::consts::TAU / 6.0;
            Self::ellipse(
                frame,
                flower_x + angle.cos() * 3.0,
                flower_y + angle.sin() * 2.0,
                2.0,
                1.4,
                false,
                MID_INK,
            );
        }
        Self::put(frame, flower_x as i32, flower_y as i32, '*', INK);
        Self::line(frame, flower_x, flower_y + 2.0, flower_x - 1.0, flower_y + 7.0, '|', MID_INK);
        Self::line(frame, flower_x - 1.0, flower_y + 5.0, flower_x - 4.0, flower_y + 4.0, '/', SOFT_INK);
    }

    fn draw_clouds_and_doodles(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        Self::draw_cloud(frame, w * 0.79, h * 0.13, (w * 0.035).clamp(7.0, 18.0), self.time * 0.2);
        Self::draw_cloud(frame, w * 0.93, h * 0.43, (w * 0.020).clamp(5.0, 12.0), self.time * 0.3 + 2.0);
        Self::draw_star(frame, w * 0.37, h * 0.12, 3.0, 0.0);
        Self::draw_star(frame, w * 0.64, h * 0.24, 2.0, 0.4);
        Self::draw_star(frame, w * 0.895, h * 0.055, 2.4, 0.1);
        Self::draw_star(frame, w * 0.35, h * 0.50, 1.8, 0.2);
        Self::draw_star(frame, w * 0.73, h * 0.36, 1.5, 0.5);

        for index in 0..(self.width / 9).max(8) {
            let seed = Self::hash(index as i32, 121);
            let x = (seed as f32 / u32::MAX as f32) * w;
            let y = h * (0.20 + ((seed >> 10) as f32 / u32::MAX as f32) * 0.38);
            let drift = (self.time * 0.18 + index as f32).sin() * 0.7;
            if seed % 4 == 0 {
                Self::put(frame, x as i32, (y + drift) as i32, '.', SOFT_INK);
            }
        }

        // A loose floating window / memory fragment near the upper right.
        let left = w * 0.835;
        let top = h * 0.255;
        let right = w * 0.965;
        let bottom = h * 0.425;
        Self::outline_rect(frame, left, top, right, bottom, MID_INK);
        Self::line(frame, left + 2.0, top + 4.0, right - 2.0, top + 4.0, '_', INK);
        Self::line(frame, left + 4.0, top + 7.0, left + 4.0, bottom - 3.0, '|', SOFT_INK);
        Self::line(frame, (left + right) * 0.5, top + 7.0, (left + right) * 0.5, bottom - 3.0, '|', SOFT_INK);
        Self::line(frame, left + 4.0, (top + bottom) * 0.5, right - 4.0, (top + bottom) * 0.5, '_', SOFT_INK);
        Self::text(frame, left + 6.0, bottom - 8.0, "MEMORY", MID_INK);
    }

    fn draw_ground(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let ground_y = h * 0.835;
        Self::line(frame, 0.0, ground_y, w * 0.34, ground_y - 1.0, '_', [195, 195, 197]);
        Self::line(frame, w * 0.40, ground_y - 1.0, w * 0.67, ground_y, '_', [207, 207, 209]);
        Self::line(frame, w * 0.72, ground_y, w, ground_y - 1.0, '_', [196, 196, 198]);

        // Broken graphite strokes and small tufts prevent a sterile horizon.
        for index in 0..(self.width / 3).max(10) {
            let seed = Self::hash(index as i32 * 7, 59);
            let x = (seed as f32 / u32::MAX as f32) * w;
            let y = ground_y + ((seed >> 8) as f32 / u32::MAX as f32) * h * 0.12;
            let length = 1.0 + (seed % 7) as f32;
            let character = match index % 4 {
                0 => '.',
                1 => '\'',
                2 => '-',
                _ => '/',
            };
            Self::line(frame, x, y, x + length, y + (index as f32).sin() * 0.7, character, SOFT_INK);
        }

        for patch in 0..6 {
            let x = w * (0.18 + patch as f32 * 0.135);
            let y = ground_y + h * 0.085 + (patch as f32 * 1.1).sin() * 2.0;
            for stripe in 0..4 {
                Self::line(
                    frame,
                    x + stripe as f32 * 2.0,
                    y + stripe as f32 * 0.8,
                    x + 5.0 + stripe as f32 * 2.0,
                    y - 1.0 + stripe as f32 * 0.8,
                    if stripe % 2 == 0 { '/' } else { '\\' },
                    MID_INK,
                );
            }
        }
    }

    fn text(frame: &mut Frame, x: f32, y: f32, value: &str, color: [u8; 3]) {
        let start_x = x.round() as i32;
        let y = y.round() as i32;
        for (index, character) in value.chars().enumerate() {
            Self::put(frame, start_x + index as i32, y, character, color);
        }
    }

    fn draw_scene(&self, frame: &mut Frame) {
        self.draw_clouds_and_doodles(frame);
        self.draw_tree(frame);
        self.draw_lamp(frame);
        self.draw_door_and_stairs(frame);
        self.draw_ground(frame);
        self.draw_memory_photo(frame);
        self.draw_television(frame);
        self.draw_toy_and_flower(frame);
        self.draw_cat(frame);
        self.draw_laptop(frame);

        // Tiny paper-like flecks around the foreground catch the sketch texture.
        for index in 0..(self.width / 4).max(10) {
            let x = (index * 4) as i32;
            let y = (self.height as f32 * 0.94) as i32
                + (Self::hash(index as i32, 303) % 4) as i32;
            if Self::hash(index as i32, 77) % 3 == 0 {
                Self::put(frame, x, y, '.', [188, 188, 190]);
            }
        }
    }


    fn compact_and_boil(&self, source: &Frame) -> Frame {
        // Keep the stage deliberately narrower than the monitor. The wide
        // white margins are part of the empty-space composition, not unused UI.
        const WIDTH_SCALE: f32 = 0.84;
        let center = (self.width.saturating_sub(1) as f32) * 0.5;
        let mut frame = vec![vec![None; self.width]; self.height];

        for (y, row) in source.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let Some(mut cell) = *cell else { continue; };
                let source_x = x as f32;
                let target_x = (center + (source_x - center) * WIDTH_SCALE)
                    .round()
                    .clamp(0.0, self.width.saturating_sub(1) as f32) as usize;

                let hash = Self::hash(
                    x as i32 + (self.sketch_frame as i32).wrapping_mul(97),
                    y as i32 - (self.sketch_frame as i32).wrapping_mul(53),
                );
                let sketch_mark = matches!(
                    cell.character,
                    '/' | '\\\\' | '_' | '-' | '|' | '!' | ':' | '.' | '\\''
                        | '#' | '%' | '@' | '~' | '+' | 'x' | '='
                );

                if sketch_mark {
                    // Every half second, the same drawing is re-inked with
                    // slightly different pressure and imperfect line placement.
                    if hash % 13 == 0 {
                        cell.character = match cell.character {
                            '/' => if hash & 1 == 0 { '\\\\' } else { '/' },
                            '\\\\' => if hash & 1 == 0 { '/' } else { '\\\\' },
                            '_' | '-' => if hash & 1 == 0 { '_' } else { '-' },
                            '|' | '!' => if hash & 1 == 0 { '|' } else { '!' },
                            ':' | '.' => if hash & 1 == 0 { ':' } else { '.' },
                            '#' | '%' | '@' | 'x' => ['#', '%', '@', 'x'][(hash as usize >> 5) & 3],
                            '~' => if hash & 1 == 0 { '~' } else { '-' },
                            other => other,
                        };
                    }

                    let tone = if hash % 4 == 0 { 14_i16 } else { -9_i16 };
                    cell.color = [
                        (cell.color[0] as i16 + tone).clamp(0, 255) as u8,
                        (cell.color[1] as i16 + tone).clamp(0, 255) as u8,
                        (cell.color[2] as i16 + tone).clamp(0, 255) as u8,
                    ];
                }

                frame[y][target_x] = Some(cell);

                // A few adjacent dry-pencil echoes make the contour "boil"
                // without shaking the actual objects or introducing camera jitter.
                if sketch_mark && hash % 5 == 0 {
                    let dx = match (hash >> 3) % 3 {
                        0 => -1_i32,
                        1 => 0,
                        _ => 1,
                    };
                    let dy = match (hash >> 7) % 3 {
                        0 => -1_i32,
                        1 => 0,
                        _ => 1,
                    };
                    let echo_x = target_x as i32 + dx;
                    let echo_y = y as i32 + dy;
                    if echo_x >= 0
                        && echo_y >= 0
                        && (echo_x as usize) < self.width
                        && (echo_y as usize) < self.height
                    {
                        let slot = &mut frame[echo_y as usize][echo_x as usize];
                        if slot.is_none() {
                            let mut echo = cell;
                            echo.color = [
                                echo.color[0].saturating_add(16),
                                echo.color[1].saturating_add(16),
                                echo.color[2].saturating_add(16),
                            ];
                            *slot = Some(echo);
                        }
                    }
                }
            }
        }

        frame
    }

    fn toggle_at(&mut self, x: f32, y: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let bulb_x = w * 0.505;
        let bulb_y = h * 0.205;
        if (x - bulb_x).abs() < (w * 0.045).max(5.0)
            && (y - bulb_y).abs() < (h * 0.105).max(5.0)
        {
            self.lamp_on = !self.lamp_on;
        } else if x > w * 0.75 && y > h * 0.56 && y < h * 0.88 {
            self.laptop_awake = !self.laptop_awake;
        } else if x > w * 0.51 && x < w * 0.63 && y > h * 0.42 && y < h * 0.80 {
            self.door_open = !self.door_open;
        }
    }
}

impl Default for WhiteSpace {
    fn default() -> Self {
        Self::new(120, 60)
    }
}

impl Animation for WhiteSpace {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.sketch_timer += dt;
        while self.sketch_timer >= 0.5 {
            self.sketch_timer -= 0.5;
            self.sketch_frame = self.sketch_frame.wrapping_add(1);
        }

        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width < 8 || self.height < 8 {
            return frame;
        }
        self.draw_scene(&mut frame);
        self.compact_and_boil(&frame)
    }

    fn cell_size_scale(&self) -> f32 {
        0.72
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.cell_aspect = aspect.max(0.1);
    }

    fn handle_interaction(&mut self, input: Interaction) {
        const WIDTH_SCALE: f32 = 0.84;
        let center = (self.width.saturating_sub(1) as f32) * 0.5;
        self.cursor = input.cursor.map(|[x, y]| {
            [center + (x - center) / WIDTH_SCALE, y]
        });
        if input.primary_pressed {
            if let Some([x, y]) = self.cursor {
                self.toggle_at(x, y);
            }
        }
    }

    fn background_color(&self) -> Option<[u8; 3]> {
        Some([255, 255, 255])
    }
}
