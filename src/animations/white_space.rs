use crate::engine::{Animation, Cell, Frame, Interaction};

const BLACK: [u8; 3] = [22, 22, 23];
const DARK: [u8; 3] = [39, 39, 40];
const GRAPHITE: [u8; 3] = [71, 71, 73];
const MID: [u8; 3] = [112, 112, 114];
const SOFT: [u8; 3] = [164, 164, 166];
const PALE: [u8; 3] = [218, 218, 218];

/// A monochrome room drawn like a page from a well-used sketchbook.
///
/// The geometry is deliberately redrawn from a new deterministic drawing seed
/// every half second. It is not a camera shake: the composition stays put while
/// each contour is re-inked with slightly different pressure and placement.
pub struct WhiteSpace {
    width: usize,
    height: usize,
    time: f32,
    boil_timer: f32,
    drawing: u32,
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
            boil_timer: 0.0,
            drawing: 0,
            cell_aspect: 0.56,
            cursor: None,
            lamp_on: true,
            laptop_awake: false,
            door_open: false,
        }
    }

    fn hash(x: i32, y: i32, seed: u32) -> u32 {
        let mut value = (x as u32).wrapping_mul(0x9E37_79B9)
            ^ (y as u32).wrapping_mul(0x85EB_CA6B)
            ^ seed.wrapping_mul(0xC2B2_AE35);
        value ^= value >> 16;
        value = value.wrapping_mul(0x7FEB_352D);
        value ^= value >> 15;
        value = value.wrapping_mul(0x846C_A68B);
        value ^ (value >> 16)
    }

    fn noise(seed: u32, index: u32) -> f32 {
        let value = Self::hash(index as i32, (seed >> 7) as i32, seed);
        (value as f32 / u32::MAX as f32) * 2.0 - 1.0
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

    fn lighten(color: [u8; 3], amount: u8) -> [u8; 3] {
        [
            color[0].saturating_add(amount),
            color[1].saturating_add(amount),
            color[2].saturating_add(amount),
        ]
    }

    fn ink_core(color: [u8; 3]) -> [u8; 3] {
        [color[0].min(92), color[1].min(92), color[2].min(92)]
    }

    fn ink_edge(color: [u8; 3]) -> [u8; 3] {
        [color[0].min(142), color[1].min(142), color[2].min(142)]
    }

    /// The main pencil mark is deliberately wider than one character cell.
    /// A solid core plus two graphite shoulders makes contours read as joined
    /// drawing strokes, while a few broken outer marks retain a hand-inked edge.
    fn brush_stamp(
        frame: &mut Frame,
        x: i32,
        y: i32,
        normal: (f32, f32),
        core: [u8; 3],
        edge: [u8; 3],
        seed: u32,
        loose: bool,
    ) {
        Self::put(frame, x, y, if loose { '▓' } else { '█' }, if loose { edge } else { core });

        let nx = if normal.0.abs() > 0.30 { normal.0.signum() as i32 } else { 0 };
        let ny = if normal.1.abs() > 0.30 { normal.1.signum() as i32 } else { 0 };
        if nx == 0 && ny == 0 {
            return;
        }

        if loose {
            let side = if seed & 1 == 0 { 1 } else { -1 };
            Self::put(
                frame,
                x + nx * side,
                y + ny * side,
                '▒',
                Self::lighten(edge, 18),
            );
        } else {
            // Fill both sides of the centreline. Adjacent samples overlap, so
            // corners and joins become continuous strokes instead of dotted lines.
            Self::put(frame, x + nx, y + ny, '▓', edge);
            Self::put(frame, x - nx, y - ny, '▓', edge);
        }
    }

    /// A thick, connected pencil stroke with two deliberately imperfect passes.
    /// The first pass establishes a dark three-cell-wide contour. The second
    /// adds a slightly displaced graphite echo so it still feels hand-drawn.
    fn stroke_segment(
        &self,
        frame: &mut Frame,
        a: (f32, f32),
        b: (f32, f32),
        color: [u8; 3],
        seed: u32,
        roughness: f32,
    ) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let length = dx.abs().max(dy.abs()).max(1.0);
        let steps = (length * 1.55).ceil().max(1.0) as usize;
        let normal_length = (dx * dx + dy * dy).sqrt().max(1.0);
        let normal = (-dy / normal_length, dx / normal_length);
        let core = Self::ink_core(color);
        let edge = Self::ink_edge(color);

        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let base_x = a.0 + dx * t;
            let base_y = a.1 + dy * t;
            let noise_index = (step as u32 / 3).wrapping_add(seed.rotate_left(5));
            let random = Self::noise(
                seed.wrapping_add(self.drawing.wrapping_mul(7919)),
                noise_index,
            );
            let wave = (t * std::f32::consts::TAU * 1.35
                + (seed % 97) as f32 * 0.071)
                .sin()
                * 0.22;

            // Main line: keep the jitter small enough that neighbouring brush
            // stamps overlap and the silhouette never breaks apart.
            let main_offset = random * roughness * 0.34 + wave;
            let main_x = (base_x + normal.0 * main_offset).round() as i32;
            let main_y = (base_y + normal.1 * main_offset).round() as i32;
            let glyph_seed = Self::hash(step as i32, main_y, seed);
            Self::brush_stamp(
                frame,
                main_x,
                main_y,
                normal,
                core,
                edge,
                glyph_seed,
                false,
            );

            // Loose second pass: a nearby, lighter graphite trace that varies
            // across held drawings, never a disconnected substitute for the core.
            let echo_offset = random * roughness * 0.72 + wave + 0.62;
            let echo_x = (base_x + normal.0 * echo_offset).round() as i32;
            let echo_y = (base_y + normal.1 * echo_offset).round() as i32;
            if glyph_seed % 5 != 0 {
                Self::brush_stamp(
                    frame,
                    echo_x,
                    echo_y,
                    normal,
                    edge,
                    Self::lighten(edge, 10),
                    glyph_seed.rotate_left(9),
                    true,
                );
            }
        }
    }

    fn path(
        &self,
        frame: &mut Frame,
        points: &[(f32, f32)],
        color: [u8; 3],
        seed: u32,
        roughness: f32,
    ) {
        for (index, pair) in points.windows(2).enumerate() {
            self.stroke_segment(
                frame,
                pair[0],
                pair[1],
                color,
                seed.wrapping_add(index as u32 * 113),
                roughness,
            );
        }
    }

    fn closed_path(
        &self,
        frame: &mut Frame,
        points: &[(f32, f32)],
        color: [u8; 3],
        seed: u32,
        roughness: f32,
    ) {
        if points.len() < 2 {
            return;
        }
        self.path(frame, points, color, seed, roughness);
        let first = points[0];
        let last = *points.last().unwrap_or(&first);
        self.stroke_segment(frame, last, first, color, seed.wrapping_add(997), roughness);
    }

    fn ellipse(
        &self,
        frame: &mut Frame,
        center: (f32, f32),
        radius: (f32, f32),
        color: [u8; 3],
        seed: u32,
    ) {
        let segments = ((radius.0.abs() + radius.1.abs()) * 1.7)
            .clamp(18.0, 64.0) as usize;
        let mut points = Vec::with_capacity(segments + 1);
        for index in 0..segments {
            let angle = index as f32 / segments as f32 * std::f32::consts::TAU;
            let radial_noise = Self::noise(seed, index as u32 / 2) * 0.48;
            let rx = radius.0 + radial_noise;
            let ry = radius.1 + radial_noise * 0.65;
            points.push((
                center.0 + angle.cos() * rx,
                center.1 + angle.sin() * ry,
            ));
        }
        self.closed_path(frame, &points, color, seed, 0.38);
    }

    /// Pencil hatching inside an ellipse, used instead of a solid black fill.
    fn shade_ellipse(
        &self,
        frame: &mut Frame,
        center: (f32, f32),
        radius: (f32, f32),
        seed: u32,
        density: u32,
    ) {
        let ry = radius.1.max(1.0);
        let rx = radius.0.max(1.0);
        let mut row = -ry as i32;
        while row <= ry as i32 {
            let ny = row as f32 / ry;
            let half = rx * (1.0 - ny * ny).max(0.0).sqrt();
            if half > 1.0 {
                let start = (center.0 - half + (row as f32 * 0.15)) as i32;
                let end = (center.0 + half) as i32;
                let y = center.1 + row as f32;
                let mut x = start;
                while x <= end {
                    let h = Self::hash(x, row, seed.wrapping_add(self.drawing));
                    if h % density.max(1) == 0 {
                        let glyph = match h % 5 {
                            0 => '/',
                            1 => 'x',
                            2 => '#',
                            3 => '.',
                            _ => '\\',
                        };
                        Self::put(frame, x, y as i32, glyph, if h % 7 == 0 { GRAPHITE } else { DARK });
                    }
                    x += 1;
                }
            }
            row += 1;
        }
        // A few diagonal hatch passes show the direction of the pencil.
        let mut offset = -(ry as i32);
        while offset <= ry as i32 {
            let ny = offset as f32 / ry;
            let half = rx * (1.0 - ny * ny).max(0.0).sqrt();
            if half > 3.0 {
                let y = center.1 + offset as f32;
                let left = center.0 - half;
                let right = (center.0 + half).min(left + rx * 1.3);
                let points = [
                    (left, y + 1.0),
                    ((left + right) * 0.5, y - 1.0),
                    (right, y - 2.0),
                ];
                self.path(frame, &points, DARK, seed.wrapping_add(offset as u32), 0.45);
            }
            offset += 3;
        }
    }

    fn paper_texture(&self, frame: &mut Frame) {
        for y in (0..self.height).step_by(2) {
            for x in (0..self.width).step_by(3) {
                let hash = Self::hash(x as i32, y as i32, 0x51A7);
                if hash % 71 == 0 {
                    Self::put(
                        frame,
                        x as i32,
                        y as i32,
                        if hash & 1 == 0 { '.' } else { ',' },
                        [224, 224, 222],
                    );
                }
            }
        }
    }

    /// The page is not a clean rectangular card. Small graphite marks touch
    /// every edge, with denser, hand-built corner strokes to stop the scene
    /// looking like a white panel floating inside another white panel.
    fn edge_ink(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        for x in (0..self.width).step_by(2) {
            let hash = Self::hash(x as i32, 2, self.drawing.wrapping_add(31));
            if hash % 5 == 0 {
                let y = (hash % 6) as i32;
                Self::put(frame, x as i32, y, if hash & 1 == 0 { '.' } else { '_' }, SOFT);
            }
            if hash % 4 == 0 {
                let y = self.height as i32 - 1 - (hash % 7) as i32;
                Self::put(frame, x as i32, y, if hash & 2 == 0 { '.' } else { '-' }, MID);
            }
        }

        for y in (0..self.height).step_by(2) {
            let hash = Self::hash(3, y as i32, self.drawing.wrapping_add(73));
            if hash % 3 == 0 {
                Self::put(frame, (hash % 5) as i32, y as i32, '/', SOFT);
            }
            if hash % 3 == 1 {
                Self::put(
                    frame,
                    self.width as i32 - 1 - (hash % 5) as i32,
                    y as i32,
                    '\\',
                    SOFT,
                );
            }
        }

        // Cropped corner gestures, drawn from beyond the viewport.
        let corner = (w.min(h) * 0.12).max(6.0);
        self.path(
            frame,
            &[(-2.0, corner), (2.0, corner * 0.52), (corner * 0.58, 2.0), (corner, -2.0)],
            GRAPHITE,
            0xC011,
            0.65,
        );
        self.path(
            frame,
            &[(w - corner, -2.0), (w - corner * 0.55, 2.0), (w - 2.0, corner * 0.48), (w + 2.0, corner)],
            GRAPHITE,
            0xC012,
            0.65,
        );
        self.path(
            frame,
            &[(-2.0, h - corner), (2.0, h - corner * 0.52), (corner * 0.55, h - 2.0), (corner, h + 2.0)],
            GRAPHITE,
            0xC013,
            0.65,
        );
        self.path(
            frame,
            &[(w - corner, h + 2.0), (w - corner * 0.54, h - 2.0), (w - 2.0, h - corner * 0.5), (w + 2.0, h - corner)],
            GRAPHITE,
            0xC014,
            0.65,
        );

        // Uneven hatching along the side margins; the marks are intentionally
        // open and broken rather than a hard rectangular frame.
        for index in 0..(h as usize / 5).max(3) {
            let y = index as f32 * 5.0 + 2.0;
            let left = (index as f32 * 0.77).sin().abs() * 5.0;
            let right = w - (index as f32 * 0.61).cos().abs() * 5.0;
            if index % 2 == 0 {
                self.path(frame, &[(-1.0, y + 2.0), (left, y), (left + 3.0, y - 3.0)], SOFT, index as u32 + 401, 0.6);
            }
            if index % 3 == 0 {
                self.path(frame, &[(right - 3.0, y + 2.0), (right, y), (w + 1.0, y - 3.0)], SOFT, index as u32 + 601, 0.6);
            }
        }
    }

    fn draw_floor_and_blanket(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let horizon = h * 0.79;

        self.path(
            frame,
            &[(-3.0, horizon + 1.0), (w * 0.18, horizon - 1.0), (w * 0.40, horizon + 0.6),
              (w * 0.69, horizon - 0.5), (w * 0.86, horizon + 1.2), (w + 3.0, horizon - 0.4)],
            MID,
            0xF100,
            0.85,
        );
        self.path(
            frame,
            &[(-2.0, horizon + 3.0), (w * 0.22, horizon + 2.0), (w * 0.45, horizon + 3.1),
              (w * 0.72, horizon + 1.8), (w + 2.0, horizon + 3.0)],
            SOFT,
            0xF101,
            0.75,
        );

        // A blanket / paper plane runs past the lower and side edges. It is
        // only suggested by its imperfect contour and folds, never a white
        // rectangle that cuts the rest of the scene off.
        self.path(
            frame,
            &[(-4.0, h * 0.70), (w * 0.12, h * 0.65), (w * 0.37, h * 0.665),
              (w * 0.68, h * 0.655), (w * 0.92, h * 0.72), (w + 4.0, h * 0.70)],
            GRAPHITE,
            0xF200,
            0.9,
        );
        self.path(
            frame,
            &[(-4.0, h * 0.72), (w * 0.16, h * 0.675), (w * 0.41, h * 0.688),
              (w * 0.72, h * 0.676), (w + 4.0, h * 0.73)],
            SOFT,
            0xF201,
            0.75,
        );
        self.path(
            frame,
            &[(w * 0.08, h * 0.98), (w * 0.29, h * 0.945), (w * 0.51, h * 0.962),
              (w * 0.75, h * 0.94), (w * 0.96, h * 0.985)],
            SOFT,
            0xF202,
            0.8,
        );

        // Long, intermittent paper folds give the lower half direction.
        for index in 0..5 {
            let x = w * (0.14 + index as f32 * 0.17);
            let bend = (index as f32 * 1.7).sin() * 3.0;
            self.path(
                frame,
                &[(x, h * 0.72), (x + 3.0, h * 0.80 + bend), (x + 1.0, h * 0.91 + bend)],
                SOFT,
                0xF300 + index,
                0.6,
            );
        }

        // Ground pencil scuffs are deliberately distributed right to the
        // screen edges, not confined to a central stage.
        for index in 0..(self.width / 3).max(12) {
            let seed = Self::hash(index as i32, 59, self.drawing.wrapping_add(0xF400));
            let x = (seed as f32 / u32::MAX as f32) * w;
            let y = horizon + 4.0 + ((seed >> 8) as f32 / u32::MAX as f32) * h * 0.18;
            let length = 1.5 + (seed % 9) as f32;
            self.path(
                frame,
                &[(x, y), (x + length * 0.5, y - 0.9), (x + length, y + 0.3)],
                if seed % 4 == 0 { MID } else { SOFT },
                seed,
                0.45,
            );
        }

        for patch in 0..10 {
            let x = w * (patch as f32 / 9.0);
            let y = h * 0.91 + (patch as f32 * 1.31).sin() * 2.0;
            for stripe in 0..4 {
                let start_x = x + stripe as f32 * 1.4;
                self.path(
                    frame,
                    &[(start_x, y + 2.0), (start_x + 3.0, y - 1.0), (start_x + 6.0, y - 2.0)],
                    GRAPHITE,
                    0xF500 + (patch * 7 + stripe) as u32,
                    0.55,
                );
            }
        }
    }

    fn draw_door(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.105;
        let right = w * 0.255;
        let top = h * 0.29;
        let bottom = h * 0.705;

        self.path(
            frame,
            &[(left - 4.0, bottom + 3.0), (left - 2.0, top + 2.0), (left + 1.0, top - 2.0),
              (right + 2.0, top - 1.0), (right + 4.0, bottom + 2.0), (left - 4.0, bottom + 3.0)],
            BLACK,
            0xD001,
            0.9,
        );
        self.path(
            frame,
            &[(left + 3.0, bottom - 4.0), (left + 4.0, top + 5.0), (right - 4.0, top + 4.0),
              (right - 3.0, bottom - 3.0)],
            GRAPHITE,
            0xD002,
            0.55,
        );

        if self.door_open {
            self.path(
                frame,
                &[(left + 3.0, top + 5.0), (left - 7.0, top + 9.0), (left - 7.0, bottom - 5.0),
                  (left + 3.0, bottom - 2.0)],
                DARK,
                0xD003,
                0.65,
            );
            self.path(
                frame,
                &[(left - 7.0, top + 9.0), (left - 11.0, top + 4.0), (left - 11.0, bottom - 8.0)],
                SOFT,
                0xD004,
                0.5,
            );
        } else {
            // Door panels are asymmetrical and slightly overdrawn.
            self.path(
                frame,
                &[(left + 8.0, top + 12.0), (right - 10.0, top + 10.0),
                  (right - 9.0, (top + bottom) * 0.47), (left + 8.0, (top + bottom) * 0.48)],
                GRAPHITE,
                0xD005,
                0.5,
            );
            self.path(
                frame,
                &[(left + 8.0, (top + bottom) * 0.54), (right - 9.0, (top + bottom) * 0.55),
                  (right - 7.0, bottom - 10.0), (left + 8.0, bottom - 9.0)],
                GRAPHITE,
                0xD006,
                0.55,
            );
            self.ellipse(frame, (right - 11.0, (top + bottom) * 0.55), (1.6, 2.0), BLACK, 0xD007);
        }

        // The frame has little construction marks and a faint floor shadow.
        self.path(
            frame,
            &[(left - 7.0, bottom + 5.0), (left + 2.0, bottom + 7.0), (right + 8.0, bottom + 5.0)],
            SOFT,
            0xD008,
            0.7,
        );
        self.path(
            frame,
            &[(left - 2.0, top - 7.0), (left + 1.0, top - 10.0), (right + 4.0, top - 8.0)],
            SOFT,
            0xD009,
            0.6,
        );
    }

    fn draw_lamp(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let bulb_x = w * 0.535 + (self.drawing as f32 * 0.11).sin() * 0.25;
        let bulb_y = h * 0.185;

        self.path(
            frame,
            &[(bulb_x + 0.5, -3.0), (bulb_x - 0.2, h * 0.08), (bulb_x + 0.35, bulb_y - 6.0)],
            BLACK,
            0xB001,
            0.45,
        );
        self.path(
            frame,
            &[(bulb_x - 2.3, bulb_y - 6.0), (bulb_x + 2.4, bulb_y - 6.0),
              (bulb_x + 2.2, bulb_y - 3.0), (bulb_x - 2.0, bulb_y - 3.0)],
            DARK,
            0xB002,
            0.35,
        );
        self.ellipse(frame, (bulb_x, bulb_y), (3.0, 5.0), BLACK, 0xB003);
        self.path(
            frame,
            &[(bulb_x - 1.6, bulb_y + 2.2), (bulb_x, bulb_y + 4.6), (bulb_x + 1.6, bulb_y + 2.2)],
            GRAPHITE,
            0xB004,
            0.35,
        );
        self.path(
            frame,
            &[(bulb_x - 1.0, bulb_y + 6.0), (bulb_x + 1.0, bulb_y + 6.0)],
            GRAPHITE,
            0xB005,
            0.25,
        );

        if self.lamp_on {
            for ray in 0..10 {
                let angle = ray as f32 * std::f32::consts::TAU / 10.0;
                let inner = 8.0;
                let outer = if ray % 2 == 0 { 14.0 } else { 11.0 };
                self.path(
                    frame,
                    &[
                        (bulb_x + angle.cos() * inner, bulb_y + angle.sin() * inner),
                        (bulb_x + angle.cos() * outer, bulb_y + angle.sin() * outer),
                    ],
                    if ray % 2 == 0 { GRAPHITE } else { SOFT },
                    0xB100 + ray,
                    0.5,
                );
            }

            // A soft cone is suggested with sparse graphite dust rather than
            // a filled triangular overlay.
            for index in 0..(h as usize / 2).max(8) {
                let y = bulb_y as usize + index;
                if y >= self.height {
                    break;
                }
                let t = index as f32 / (h * 0.55).max(1.0);
                let half = 3.0 + t * w * 0.16;
                let center = bulb_x + (self.drawing as f32 * 0.09).sin() * t;
                let left = (center - half).max(0.0) as i32;
                let right = (center + half).min(w - 1.0) as i32;
                for x in (left..=right).step_by(2) {
                    let hash = Self::hash(x, y as i32, 0xB200);
                    if hash % 31 == 0 {
                        Self::put(frame, x, y as i32, if hash & 1 == 0 { '.' } else { ':' }, [226, 226, 226]);
                    }
                }
            }
        } else {
            Self::put(frame, bulb_x as i32, bulb_y as i32, 'x', DARK);
        }

        // A little pull cord hangs below the socket.
        self.path(
            frame,
            &[(bulb_x + 2.0, bulb_y + 5.0), (bulb_x + 4.0, bulb_y + 10.0), (bulb_x + 3.0, bulb_y + 14.0)],
            SOFT,
            0xB300,
            0.4,
        );
    }

    fn draw_cat(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let bob = (self.drawing as f32 * 0.31).sin() * 0.35;
        let body = (w * 0.465, h * 0.765 + bob);
        let head = (w * 0.405, h * 0.725 + bob);
        let body_radius = ((w * 0.062).max(7.0), (h * 0.050).max(3.0));
        let head_radius = ((w * 0.030).max(4.0), (h * 0.050).max(3.0));

        self.ellipse(frame, body, body_radius, BLACK, 0xCA01);
        self.shade_ellipse(frame, body, body_radius, 0xCA02, 3);
        self.ellipse(frame, head, head_radius, BLACK, 0xCA03);
        self.shade_ellipse(frame, head, head_radius, 0xCA04, 2);

        // Uneven pointed ears and a small shoulder contour.
        self.path(
            frame,
            &[(head.0 - head_radius.0 * 0.82, head.1 - 1.0),
              (head.0 - head_radius.0 * 0.66, head.1 - head_radius.1 * 1.42),
              (head.0 - head_radius.0 * 0.08, head.1 - head_radius.1 * 0.58)],
            BLACK,
            0xCA05,
            0.65,
        );
        self.path(
            frame,
            &[(head.0 + head_radius.0 * 0.05, head.1 - head_radius.1 * 0.54),
              (head.0 + head_radius.0 * 0.58, head.1 - head_radius.1 * 1.34),
              (head.0 + head_radius.0 * 0.91, head.1 - 0.5)],
            BLACK,
            0xCA06,
            0.65,
        );
        self.path(
            frame,
            &[(head.0 + 1.0, head.1 + head_radius.1 * 0.30),
              (body.0 - body_radius.0 * 0.22, body.1 - body_radius.1 * 0.66),
              (body.0 + body_radius.0 * 0.42, body.1 - body_radius.1 * 0.42)],
            GRAPHITE,
            0xCA07,
            0.6,
        );

        let look = self.cursor.map_or(0.0, |cursor| {
            ((cursor[0] - head.0) / (w * 0.06).max(1.0)).clamp(-1.0, 1.0)
        });
        let blink = self.drawing % 13 == 4;
        for side in [-1.0_f32, 1.0] {
            let eye_x = head.0 + side * head_radius.0 * 0.40 + look * 0.55;
            let eye_y = head.1 + head_radius.1 * 0.08;
            if blink {
                self.path(
                    frame,
                    &[(eye_x - 1.0, eye_y), (eye_x, eye_y + 0.5), (eye_x + 1.1, eye_y - 0.1)],
                    PALE,
                    0xCA10 + (side > 0.0) as u32,
                    0.2,
                );
            } else {
                Self::put(frame, eye_x.round() as i32, eye_y.round() as i32, '•', [250, 250, 250]);
            }
        }
        self.path(
            frame,
            &[(head.0 - 1.0, head.1 + head_radius.1 * 0.42),
              (head.0, head.1 + head_radius.1 * 0.50),
              (head.0 + 1.0, head.1 + head_radius.1 * 0.42)],
            PALE,
            0xCA12,
            0.25,
        );

        // Tail changes pose only on the held drawing, not at monitor refresh rate.
        let sway = (self.drawing as f32 * 0.55).sin() * 2.0;
        self.path(
            frame,
            &[(body.0 + body_radius.0 * 0.78, body.1 + 1.0),
              (body.0 + body_radius.0 * 1.25, body.1 + body_radius.1 * 0.62),
              (body.0 + body_radius.0 * 1.78 + sway, body.1 + body_radius.1 * 0.20),
              (body.0 + body_radius.0 * 1.90 + sway, body.1 - body_radius.1 * 0.40)],
            BLACK,
            0xCA13,
            0.8,
        );
        self.path(
            frame,
            &[(body.0 - body_radius.0 * 0.40, body.1 + body_radius.1 * 0.58),
              (body.0 - body_radius.0 * 0.15, body.1 + body_radius.1 * 1.03),
              (body.0 + body_radius.0 * 0.24, body.1 + body_radius.1 * 1.00)],
            GRAPHITE,
            0xCA14,
            0.45,
        );
    }

    fn draw_laptop(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.705;
        let right = w * 0.865;
        let top = h * 0.565;
        let bottom = h * 0.735;

        self.path(
            frame,
            &[(left - 2.0, bottom + 3.0), (left - 1.0, top + 1.0),
              (left + 2.0, top - 2.0), (right + 2.0, top - 1.0),
              (right + 4.0, bottom + 2.0), (left - 2.0, bottom + 3.0)],
            BLACK,
            0x1A01,
            0.75,
        );
        self.path(
            frame,
            &[(left + 2.0, top + 3.0), (right - 2.0, top + 2.0),
              (right - 1.0, bottom - 3.0), (left + 2.0, bottom - 3.0)],
            GRAPHITE,
            0x1A02,
            0.35,
        );

        if self.laptop_awake {
            for row in 0..5 {
                for col in 0..17 {
                    let x = left + 5.0 + col as f32 * ((right - left - 10.0) / 17.0);
                    let y = top + 5.0 + row as f32 * ((bottom - top - 10.0) / 5.0);
                    if Self::hash(row, col, self.drawing) % 4 == 0 {
                        Self::put(frame, x as i32, y as i32, if col % 2 == 0 { ':' } else { '.' }, [214, 214, 214]);
                    }
                }
            }
            Self::put(frame, (left + 7.0) as i32, (top + 8.0) as i32, '>', PALE);
            Self::put(frame, (left + 10.0) as i32, (top + 8.0) as i32, '_', PALE);
        } else {
            let cx = (left + right) * 0.5;
            let cy = (top + bottom) * 0.5;
            self.path(
                frame,
                &[(cx - 4.0, cy), (cx - 2.0, cy - 3.0), (cx, cy - 1.0),
                  (cx + 2.0, cy - 3.0), (cx + 4.0, cy)],
                PALE,
                0x1A03,
                0.3,
            );
            Self::put(frame, (cx - 2.0) as i32, (cy + 1.0) as i32, 'z', SOFT);
            Self::put(frame, (cx + 2.0) as i32, (cy + 1.0) as i32, 'z', SOFT);
        }

        // Keyboard deck is slightly skewed, with individually pencilled keys.
        self.path(
            frame,
            &[(left - 5.0, bottom + 2.0), (left + 4.0, bottom + 8.0),
              (right + 7.0, bottom + 6.0), (right + 3.0, bottom + 1.0)],
            BLACK,
            0x1A04,
            0.65,
        );
        for row in 0..3 {
            for col in 0..13 {
                let x = left + 3.0 + col as f32 * ((right - left - 5.0) / 13.0);
                let y = bottom + 2.5 + row as f32 * 1.15;
                if (row + col) % 3 != 0 {
                    Self::put(frame, x as i32, y as i32, if row == 1 { '.' } else { '+' }, SOFT);
                }
            }
        }
        self.path(
            frame,
            &[(left + (right - left) * 0.39, bottom + 4.2),
              (left + (right - left) * 0.61, bottom + 4.0)],
            MID,
            0x1A05,
            0.25,
        );
    }

    fn draw_sketchbook(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.085;
        let top = h * 0.745;
        let right = w * 0.235;
        let bottom = h * 0.885;

        self.path(
            frame,
            &[(left, top + 4.0), (left + 5.0, top - 1.0), (right + 3.0, top + 3.0),
              (right, bottom + 2.0), (left - 2.0, bottom - 1.0), (left, top + 4.0)],
            BLACK,
            0x5B01,
            0.65,
        );
        self.path(
            frame,
            &[(left + 3.0, top + 5.0), ((left + right) * 0.5, top + 7.0),
              ((left + right) * 0.5 - 2.0, bottom - 3.0), (left + 1.0, bottom - 4.0)],
            GRAPHITE,
            0x5B02,
            0.5,
        );
        self.path(
            frame,
            &[((left + right) * 0.5, top + 7.0), (right, top + 6.0),
              (right - 2.0, bottom - 2.0), ((left + right) * 0.5 - 2.0, bottom - 3.0)],
            SOFT,
            0x5B03,
            0.5,
        );

        // A tiny flower study replaces the old "FRIENDS" photo.
        let cx = left + (right - left) * 0.28;
        let cy = top + (bottom - top) * 0.44;
        for petal in 0..5 {
            let angle = petal as f32 * std::f32::consts::TAU / 5.0;
            self.ellipse(
                frame,
                (cx + angle.cos() * 2.1, cy + angle.sin() * 1.7),
                (1.8, 1.4),
                MID,
                0x5B10 + petal,
            );
        }
        self.ellipse(frame, (cx, cy), (1.2, 1.0), GRAPHITE, 0x5B16);
        self.path(
            frame,
            &[(cx, cy + 2.0), (cx - 1.0, cy + 7.0), (cx + 3.0, cy + 10.0)],
            MID,
            0x5B17,
            0.35,
        );
        self.path(
            frame,
            &[(cx, cy + 6.0), (cx - 3.0, cy + 5.0)],
            SOFT,
            0x5B18,
            0.3,
        );
        self.path(
            frame,
            &[(right - 8.0, top + 16.0), (right - 4.0, top + 20.0), (right - 8.0, top + 25.0)],
            SOFT,
            0x5B19,
            0.4,
        );
    }

    fn draw_tissue_box(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let left = w * 0.895;
        let top = h * 0.815;
        let right = w * 0.975;
        let bottom = h * 0.885;

        self.path(
            frame,
            &[(left, top + 5.0), (left + 4.0, top), (right + 1.0, top + 2.0),
              (right, bottom), (left - 2.0, bottom - 1.0), (left, top + 5.0)],
            GRAPHITE,
            0x7B01,
            0.5,
        );
        self.path(
            frame,
            &[(left + 5.0, top + 4.0), (left + 10.0, top + 2.0), (left + 14.0, top + 5.0),
              (left + 10.0, top + 8.0), (left + 5.0, top + 4.0)],
            SOFT,
            0x7B02,
            0.45,
        );
        self.path(
            frame,
            &[(left + 9.0, top + 4.0), (left + 7.0, top - 5.0), (left + 11.0, top - 8.0),
              (left + 14.0, top - 3.0)],
            MID,
            0x7B03,
            0.7,
        );
        self.path(
            frame,
            &[(left + 17.0, top + 4.0), (left + 19.0, top - 3.0), (left + 22.0, top - 5.0)],
            SOFT,
            0x7B04,
            0.45,
        );
    }

    fn margin_studies(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        // Small, unfinished marks deliberately run into the left and right
        // edges, like notes and test strokes left on the same sheet of paper.
        self.path(
            frame,
            &[(-2.0, h * 0.43), (w * 0.025, h * 0.40), (w * 0.055, h * 0.435),
              (w * 0.085, h * 0.41)],
            SOFT,
            0xE001,
            0.7,
        );
        self.path(
            frame,
            &[(w * 0.94, h * 0.31), (w * 0.985, h * 0.34), (w + 3.0, h * 0.30)],
            GRAPHITE,
            0xE002,
            0.7,
        );
        self.path(
            frame,
            &[(-2.0, h * 0.58), (w * 0.03, h * 0.56), (w * 0.06, h * 0.59)],
            SOFT,
            0xE003,
            0.6,
        );
        self.path(
            frame,
            &[(w * 0.95, h * 0.56), (w * 0.98, h * 0.53), (w + 2.0, h * 0.55)],
            SOFT,
            0xE004,
            0.6,
        );

        // Loose graphite hatch clusters in all four corners.
        for corner in 0..4 {
            for index in 0..8 {
                let t = index as f32 * 1.7;
                let (x, y, dx, dy) = match corner {
                    0 => (2.0 + t, 3.0 + t * 0.3, 5.0, -3.0),
                    1 => (w - 2.0 - t, 3.0 + t * 0.3, -5.0, -3.0),
                    2 => (2.0 + t, h - 3.0 - t * 0.3, 5.0, 3.0),
                    _ => (w - 2.0 - t, h - 3.0 - t * 0.3, -5.0, 3.0),
                };
                self.path(
                    frame,
                    &[(x, y), (x + dx * 0.5, y + dy * 0.5), (x + dx, y + dy)],
                    if index % 3 == 0 { GRAPHITE } else { SOFT },
                    0xE100 + corner * 31 + index,
                    0.6,
                );
            }
        }
    }

    fn draw_scene(&self, frame: &mut Frame) {
        self.paper_texture(frame);
        self.edge_ink(frame);
        self.draw_floor_and_blanket(frame);
        self.margin_studies(frame);
        self.draw_door(frame);
        self.draw_lamp(frame);
        self.draw_sketchbook(frame);
        self.draw_cat(frame);
        self.draw_laptop(frame);
        self.draw_tissue_box(frame);
    }

    fn toggle_at(&mut self, x: f32, y: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let bulb = (w * 0.535, h * 0.185);
        if (x - bulb.0).abs() < (w * 0.055).max(5.0)
            && (y - bulb.1).abs() < (h * 0.12).max(6.0)
        {
            self.lamp_on = !self.lamp_on;
        } else if x > w * 0.67 && y > h * 0.52 && y < h * 0.88 {
            self.laptop_awake = !self.laptop_awake;
        } else if x > w * 0.075 && x < w * 0.29 && y > h * 0.26 && y < h * 0.74 {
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
        self.boil_timer += dt;
        while self.boil_timer >= 0.5 {
            self.boil_timer -= 0.5;
            self.drawing = self.drawing.wrapping_add(1);
        }

        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width < 8 || self.height < 8 {
            return frame;
        }
        self.draw_scene(&mut frame);
        frame
    }

    fn cell_size_scale(&self) -> f32 {
        0.64
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.cell_aspect = aspect.max(0.1);
    }

    fn handle_interaction(&mut self, input: Interaction) {
        self.cursor = input.cursor;
        if input.primary_pressed {
            if let Some([x, y]) = self.cursor {
                self.toggle_at(x, y);
            }
        }
    }

    fn background_color(&self) -> Option<[u8; 3]> {
        Some([250, 250, 248])
    }
}