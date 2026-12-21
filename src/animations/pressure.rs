//! PRESSURE
//!
//! A red containment field surrounding an original monochrome mechanical sigil.
//! The emblem uses layered orbital geometry and a suspended central shard. Short,
//! irregular digital tearing events periodically interrupt the symbol.

use crate::engine::{Animation, Cell, Frame, Glow};
use std::f32::consts::TAU;

const WHITE: [u8; 3] = [242, 244, 246];
const SOFT_WHITE: [u8; 3] = [184, 191, 198];
const DARK_WHITE: [u8; 3] = [105, 113, 122];
const BLACK: [u8; 3] = [8, 8, 12];

pub struct Pressure {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
    next_glitch_at: f32,
    glitch_started_at: f32,
    glitch_duration: f32,
    glitch_index: u32,
}

impl Pressure {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            glows: Vec::with_capacity(3),
            next_glitch_at: 5.4,
            glitch_started_at: -10.0,
            glitch_duration: 0.42,
            glitch_index: 0,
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

    #[inline]
    fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    #[inline]
    fn hash(mut value: u32) -> u32 {
        value ^= value >> 16;
        value = value.wrapping_mul(0x7feb_352d);
        value ^= value >> 15;
        value = value.wrapping_mul(0x846c_a68b);
        value ^ (value >> 16)
    }

    #[inline]
    fn hash01(value: u32) -> f32 {
        (Self::hash(value) as f64 / u32::MAX as f64) as f32
    }

    fn draw_background(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 1.0 || h < 1.0 {
            return;
        }

        let cx = w * 0.5;
        let cy = h * 0.5;
        let pulse = 0.5 + 0.5 * (self.time * 0.24).sin();

        for y in 0..self.height {
            for x in 0..self.width {
                let nx = (x as f32 - cx) / (w * 0.53).max(1.0);
                let ny = (y as f32 - cy) / (h * 0.72).max(1.0);
                let radius = (nx * nx * 0.82 + ny * ny * 0.58).sqrt();
                let central_glow = (1.0 - radius).clamp(0.0, 1.0).powf(1.75);
                let vertical = y as f32 / h;
                let slow_wave = (nx * 4.2 + ny * 2.3 + self.time * 0.17).sin() * 0.5 + 0.5;
                let glow = (central_glow * 0.78 + pulse * 0.055 + slow_wave * 0.035)
                    .clamp(0.0, 1.0);

                // Deep wine-red at the edges, saturated crimson behind the emblem.
                let color = [
                    (27.0 + glow * 112.0 + vertical * 7.0) as u8,
                    (3.0 + glow * 9.0 + slow_wave * 2.0) as u8,
                    (9.0 + glow * 17.0 + vertical * 3.0) as u8,
                ];
                Self::put(frame, x as i32, y as i32, '█', color);
            }
        }

        // Faint red interference lines keep the field from feeling completely flat.
        for band in 0..5 {
            let y = ((band as f32 * h / 5.0)
                + (self.time * (0.28 + band as f32 * 0.035)).sin() * 1.7)
                .round() as i32;
            if y >= 0 && y < self.height as i32 {
                let x_start = ((self.time * (1.4 + band as f32 * 0.16)
                    + band as f32 * 13.7)
                    .sin()
                    * w
                    * 0.25
                    + w * 0.5) as i32;
                let length = (w * (0.08 + band as f32 * 0.018)) as i32;
                for x in x_start..(x_start + length).min(self.width as i32) {
                    Self::put(frame, x, y, '─', [91, 8, 19]);
                }
            }
        }
    }

    fn line_char(a: (f32, f32), b: (f32, f32)) -> char {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        if dy.abs() < dx.abs() * 0.42 {
            '─'
        } else if dx.abs() < dy.abs() * 0.42 {
            '│'
        } else if dx * dy >= 0.0 {
            '\\'
        } else {
            '/'
        }
    }

    fn draw_line(
        frame: &mut Frame,
        a: (f32, f32),
        b: (f32, f32),
        color: [u8; 3],
        thickness: i32,
    ) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        let ch = Self::line_char(a, b);
        let vertical_normal = if dx.abs() > dy.abs() {
            1
        } else {
            0
        };

        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = a.0 + dx * t;
            let y = a.1 + dy * t;
            for offset in -thickness..=thickness {
                let (px, py) = if vertical_normal == 1 {
                    (x.round() as i32, y.round() as i32 + offset)
                } else {
                    (x.round() as i32 + offset, y.round() as i32)
                };
                Self::put(frame, px, py, ch, color);
            }
        }
    }

    fn draw_path(
        frame: &mut Frame,
        points: &[(f32, f32)],
        color: [u8; 3],
        thickness: i32,
        closed: bool,
    ) {
        if points.len() < 2 {
            return;
        }
        for pair in points.windows(2) {
            Self::draw_line(frame, pair[0], pair[1], color, thickness);
        }
        if closed {
            Self::draw_line(
                frame,
                *points.last().unwrap(),
                points[0],
                color,
                thickness,
            );
        }
    }

    fn ellipse_points(
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        rotation: f32,
        start: f32,
        end: f32,
        steps: usize,
    ) -> Vec<(f32, f32)> {
        let (sin_r, cos_r) = rotation.sin_cos();
        (0..=steps)
            .map(|i| {
                let t = start + (end - start) * i as f32 / steps.max(1) as f32;
                let x = rx * t.cos();
                let y = ry * t.sin();
                (cx + x * cos_r - y * sin_r, cy + x * sin_r + y * cos_r)
            })
            .collect()
    }

    fn draw_ellipse(
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        rotation: f32,
        color: [u8; 3],
        thickness: i32,
    ) {
        let points = Self::ellipse_points(cx, cy, rx, ry, rotation, 0.0, TAU, 150);
        Self::draw_path(frame, &points, color, thickness, false);
    }

    fn draw_sigil(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let cy = h * 0.5;
        let scale = (h / 40.0).clamp(0.65, 1.35);
        let rx = (w * 0.285).min(h * 0.76) * scale;
        let ry = (h * 0.375).min(w * 0.245) * scale;
        if rx < 5.0 || ry < 4.0 {
            return;
        }

        // A faceted 16-lobed perimeter, deliberately asymmetrical rather than
        // copying the exact source mark. The small inner echo gives it depth.
        let mut perimeter = Vec::with_capacity(49);
        for i in 0..48 {
            let angle = i as f32 / 48.0 * TAU - std::f32::consts::FRAC_PI_2;
            let tooth = (angle * 8.0).cos();
            let radius = 1.0 + tooth * 0.035;
            perimeter.push((cx + angle.cos() * rx * radius, cy + angle.sin() * ry * radius));
        }
        Self::draw_path(frame, &perimeter, SOFT_WHITE, 1, true);
        let inner_edge: Vec<(f32, f32)> = perimeter
            .iter()
            .map(|(x, y)| (cx + (x - cx) * 0.955, cy + (y - cy) * 0.955))
            .collect();
        Self::draw_path(frame, &inner_edge, WHITE, 0, true);
        let engraved_edge: Vec<(f32, f32)> = perimeter
            .iter()
            .map(|(x, y)| (cx + (x - cx) * 0.895, cy + (y - cy) * 0.895))
            .collect();
        Self::draw_path(frame, &engraved_edge, DARK_WHITE, 0, true);

        // Fine calibration ticks sit between the perimeter's double rails.
        // Every third mark is longer, like the indexing marks on a mechanism.
        for i in 0..32 {
            let angle = i as f32 / 32.0 * TAU - std::f32::consts::FRAC_PI_2;
            let inner = if i % 4 == 0 { 0.855 } else { 0.875 };
            let outer = if i % 4 == 0 { 0.945 } else { 0.925 };
            let a = (cx + angle.cos() * rx * inner, cy + angle.sin() * ry * inner);
            let b = (cx + angle.cos() * rx * outer, cy + angle.sin() * ry * outer);
            Self::draw_line(frame, a, b, if i % 4 == 0 { WHITE } else { SOFT_WHITE }, 0);
        }

        // Eight dark fasteners punctuate the outside band.
        for i in 0..8 {
            let angle = i as f32 / 8.0 * TAU - std::f32::consts::FRAC_PI_2;
            let x = cx + angle.cos() * rx * 0.965;
            let y = cy + angle.sin() * ry * 0.965;
            Self::put(frame, x.round() as i32, y.round() as i32, '●', BLACK);
        }

        // Three offset orbital tracks form the centre's mechanical motion.
        Self::draw_ellipse(frame, cx - rx * 0.035, cy + ry * 0.005, rx * 0.735, ry * 0.685,
            -0.23, DARK_WHITE, 0);
        Self::draw_ellipse(frame, cx + rx * 0.035, cy - ry * 0.025, rx * 0.675, ry * 0.79,
            0.31, WHITE, 0);
        Self::draw_ellipse(frame, cx - rx * 0.012, cy + ry * 0.018, rx * 0.505, ry * 0.475,
            -0.64, SOFT_WHITE, 0);

        // Small radial braces connect the orbital assembly to the containment cage.
        for i in 0..8 {
            let angle = i as f32 / 8.0 * TAU + 0.18;
            let outer = (cx + angle.cos() * rx * 0.50, cy + angle.sin() * ry * 0.47);
            let inner = (cx + angle.cos() * rx * 0.405, cy + angle.sin() * ry * 0.375);
            Self::draw_line(frame, outer, inner, if i % 2 == 0 { SOFT_WHITE } else { DARK_WHITE }, 0);
        }

        // A broken, bright upper arc provides the emblem's strongest highlight.
        let upper_arc = Self::ellipse_points(cx, cy - ry * 0.015, rx * 0.57, ry * 0.58,
            -0.27, -2.72, 0.23, 90);
        Self::draw_path(frame, &upper_arc, WHITE, 1, false);
        let lower_arc = Self::ellipse_points(cx, cy + ry * 0.03, rx * 0.62, ry * 0.54,
            0.38, 0.35, 3.08, 86);
        Self::draw_path(frame, &lower_arc, SOFT_WHITE, 0, false);

        // The inner containment cage is a skewed six-sided chamber, not a star.
        let cage = [
            (cx - rx * 0.23, cy - ry * 0.23),
            (cx - rx * 0.045, cy - ry * 0.39),
            (cx + rx * 0.235, cy - ry * 0.19),
            (cx + rx * 0.205, cy + ry * 0.24),
            (cx + rx * 0.015, cy + ry * 0.39),
            (cx - rx * 0.235, cy + ry * 0.19),
        ];
        Self::draw_path(frame, &cage, WHITE, 1, true);

        // Thin internal braces and a broken central cross-axis add fine detail.
        Self::draw_line(frame, cage[0], cage[3], SOFT_WHITE, 0);
        Self::draw_line(frame, cage[2], cage[5], SOFT_WHITE, 0);
        Self::draw_line(frame, (cx - rx * 0.43, cy + ry * 0.035),
            (cx - rx * 0.29, cy + ry * 0.035), WHITE, 0);
        Self::draw_line(frame, (cx + rx * 0.29, cy + ry * 0.035),
            (cx + rx * 0.43, cy + ry * 0.035), WHITE, 0);

        // A smaller inset cage gives the centre several layers of depth.
        let inset: Vec<(f32, f32)> = cage
            .iter()
            .map(|(x, y)| (cx + (x - cx) * 0.70, cy + (y - cy) * 0.70))
            .collect();
        Self::draw_path(frame, &inset, DARK_WHITE, 0, true);
        for i in 0..6 {
            let p = cage[i];
            let q = inset[i];
            Self::draw_line(frame, p, q, SOFT_WHITE, 0);
        }

        // Suspended crystal. Its mesh is projected from 3D and rotates around
        // the horizontal X axis, so its silhouette narrows and its facets change.
        self.draw_crystal(frame, cx, cy, rx, ry);

        // Tiny white registration marks at the four diagonal quadrants.
        for angle in [0.78_f32, 2.35, 3.92, 5.48] {
            let x = cx + angle.cos() * rx * 0.79;
            let y = cy + angle.sin() * ry * 0.79;
            Self::put(frame, x.round() as i32, y.round() as i32, '✦', SOFT_WHITE);
        }
    }

    fn point_in_polygon(x: f32, y: f32, points: &[(f32, f32)]) -> bool {
        let mut inside = false;
        if points.len() < 3 {
            return false;
        }
        let mut j = points.len() - 1;
        for i in 0..points.len() {
            let (xi, yi) = points[i];
            let (xj, yj) = points[j];
            let crosses = (yi > y) != (yj > y)
                && x < (xj - xi) * (y - yi) / ((yj - yi).abs().max(0.0001) * (yj - yi).signum()) + xi;
            if crosses {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    fn fill_facet(frame: &mut Frame, points: &[(f32, f32)], color: [u8; 3], seed: i32) {
        if points.len() < 3 {
            return;
        }
        let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min).floor() as i32;
        let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
        let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min).floor() as i32;
        let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if Self::point_in_polygon(x as f32 + 0.5, y as f32 + 0.5, points) {
                    let pattern = (x * 3 + y * 5 + seed).rem_euclid(4);
                    if pattern != 0 {
                        let glyph = if pattern == 1 { '░' } else { '·' };
                        Self::put(frame, x, y, glyph, color);
                    }
                }
            }
        }
    }

    fn draw_crystal(&self, frame: &mut Frame, cx: f32, cy: f32, rx: f32, ry: f32) {
        // Local model coordinates: X is horizontal, Y is the crystal's length,
        // and Z is depth. Rotating around X is a genuine 3D rotation, not a
        // 2D turn of the glyphs.
        let angle = self.time * 0.92;
        let (sin_x, cos_x) = angle.sin_cos();

        let mut vertices: Vec<[f32; 3]> = Vec::with_capacity(14);
        vertices.push([0.0, -1.0, 0.0]); // top tip
        let ring = [
            [0.48, -0.48, 0.42],
            [0.78, -0.48, 0.0],
            [0.48, -0.48, -0.42],
            [-0.48, -0.48, -0.42],
            [-0.78, -0.48, 0.0],
            [-0.48, -0.48, 0.42],
        ];
        vertices.extend(ring);
        let lower_ring = [
            [0.43, 0.40, 0.36],
            [0.68, 0.40, 0.0],
            [0.43, 0.40, -0.36],
            [-0.43, 0.40, -0.36],
            [-0.68, 0.40, 0.0],
            [-0.43, 0.40, 0.36],
        ];
        vertices.extend(lower_ring);
        vertices.push([0.0, 1.0, 0.0]); // bottom tip

        let gem_width = rx * 0.19;
        let gem_height = ry * 0.285;
        let mut projected = Vec::with_capacity(vertices.len());
        let mut depths = Vec::with_capacity(vertices.len());

        for [x, y, z] in vertices {
            // Rotate the crystal around the screen-horizontal X axis.
            // X remains fixed; the vertical Y and depth Z coordinates orbit
            // each other. A Y-axis rotation would leave its vertical silhouette
            // unchanged and turn the shard around its own upright length.
            let rotated_y = y * cos_x - z * sin_x;
            let rotated_z = y * sin_x + z * cos_x;

            // Perspective uses the transformed Z depth, not the original axis.
            let perspective = 1.0 / (1.0 + rotated_z * 0.075);
            projected.push((
                cx + x * gem_width * perspective,
                cy + rotated_y * gem_height * perspective,
            ));
            depths.push(rotated_z);
        }

        // Faces are painter-sorted back to front so the turning crystal has
        // convincing overlap as its front and rear facets trade places.
        let mut faces: Vec<(Vec<usize>, f32, usize)> = Vec::with_capacity(18);
        for i in 0..6 {
            let next = (i + 1) % 6;
            faces.push((vec![0, 1 + i, 1 + next],
                (depths[0] + depths[1 + i] + depths[1 + next]) / 3.0, i));
            faces.push((vec![1 + i, 1 + next, 7 + next, 7 + i],
                (depths[1 + i] + depths[1 + next] + depths[7 + next] + depths[7 + i]) / 4.0, i + 6));
            faces.push((vec![13, 7 + next, 7 + i],
                (depths[13] + depths[7 + next] + depths[7 + i]) / 3.0, i + 12));
        }
        faces.sort_by(|a, b| a.1.total_cmp(&b.1));

        for (indices, depth, face_index) in faces {
            let polygon: Vec<(f32, f32)> = indices.iter().map(|&i| projected[i]).collect();
            let light = (0.50 + depth * 0.22 + ((face_index as f32 * 1.7 + angle).cos() * 0.13))
                .clamp(0.22, 0.95);
            let shade = (92.0 + light * 145.0) as u8;
            let fill_color = [shade, shade.saturating_add(2).min(255), shade.saturating_add(5).min(255)];
            Self::fill_facet(frame, &polygon, fill_color, face_index as i32);

            let edge_color = if depth > 0.08 { WHITE } else { SOFT_WHITE };
            Self::draw_path(frame, &polygon, edge_color, 0, true);
        }

        // A bright moving glint follows the most forward-facing facet.
        let glint_x = cx + (sin_x * 0.55) * gem_width * 0.30;
        let glint_y = cy - gem_height * (0.50 + 0.12 * cos_x);
        Self::put(frame, glint_x.round() as i32, glint_y.round() as i32, '✧', WHITE);
        Self::put(frame, cx.round() as i32, cy.round() as i32, '◆', WHITE);
    }

    fn glitch_strength(&self) -> f32 {
        let progress = (self.time - self.glitch_started_at) / self.glitch_duration.max(0.01);
        if !(0.0..1.0).contains(&progress) {
            return 0.0;
        }
        let envelope = (std::f32::consts::PI * progress).sin().max(0.0).powf(0.55);
        let chop = (progress * 5.5 * TAU).sin().abs();
        if chop < 0.24 { 0.0 } else { envelope * (0.56 + chop * 0.44) }
    }

    fn draw_glitch(&self, frame: &mut Frame, logo: &Frame, strength: f32) {
        if strength <= 0.015 {
            return;
        }
        let w = self.width as i32;
        let h = self.height as i32;
        let cx = w / 2;
        let cy = h / 2;
        let max_shift = (2.0 + strength * 7.0).round() as i32;
        let seed = self.glitch_index.wrapping_mul(977);

        // Horizontal slices are displaced independently, leaving the original
        // symbol visible underneath like a frame that has torn out of alignment.
        for band in 0..4 {
            let y = cy - 9 + ((Self::hash(seed + band * 31) % 19) as i32);
            let band_height = 1 + (Self::hash(seed + band * 73) % 3) as i32;
            let direction = if Self::hash(seed + band * 97) & 1 == 0 { -1 } else { 1 };
            let shift = direction * (1 + (Self::hash(seed + band * 131) % max_shift.max(1) as u32) as i32);
            for row in y..(y + band_height).min(h) {
                if row < 0 || row >= h { continue; }
                for x in 0..w {
                    if let Some(Some(cell)) = logo.get(row as usize).and_then(|r| r.get(x as usize)) {
                        if (cell.character as u32) != ('█' as u32) {
                            let tx = x + shift;
                            let color = if (x + row + band as i32) % 5 == 0 { SOFT_WHITE } else { WHITE };
                            Self::put(frame, tx, row, cell.character, color);
                        }
                    }
                }
            }
        }

        // Short hard-edged data bars cut across the emblem at different lengths.
        for bar in 0..3 {
            let y = cy - 8 + (Self::hash(seed + bar * 211) % 17) as i32;
            let width = (w as f32 * (0.10 + Self::hash01(seed + bar * 313) * 0.28)) as i32;
            let start = (cx - width / 2)
                + ((Self::hash(seed + bar * 419) % 13) as i32 - 6);
            let color = if bar == 1 { WHITE } else { [117, 8, 22] };
            let glyph = if bar == 1 { '█' } else { '▓' };
            for x in start..(start + width).min(w) {
                Self::put(frame, x, y, glyph, color);
            }
        }

        // A brief, bright scanline snaps through the centre during the strongest pulse.
        if strength > 0.72 {
            let y = cy + ((self.time * 37.0).sin() * 4.0).round() as i32;
            for x in (cx - (w / 3)).max(0)..(cx + (w / 3)).min(w) {
                if (x + self.glitch_index as i32) % 3 != 0 {
                    Self::put(frame, x, y, '─', [255, 255, 255]);
                }
            }
        }
    }

    fn update_glows(&mut self, strength: f32) {
        self.glows.clear();
        let cx = self.width as f32 * 0.5;
        let cy = self.height as f32 * 0.5;
        let base = (self.height as f32 * 0.30).max(5.0);
        let pulse = 0.5 + 0.5 * (self.time * 0.55).sin();
        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: base * (1.0 + pulse * 0.08),
            color: [186, 8, 29],
            intensity: 0.23 + strength * 0.25,
        });
        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: (self.height as f32 * 0.065).max(2.0),
            color: [255, 245, 245],
            intensity: 0.10 + strength * 0.34,
        });
    }
}

impl Animation for Pressure {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.1);

        if self.time >= self.next_glitch_at {
            self.glitch_index = self.glitch_index.wrapping_add(1);
            self.glitch_started_at = self.time;
            self.glitch_duration = 0.30 + Self::hash01(self.glitch_index.wrapping_mul(41)) * 0.34;
            let interval = 6.5 + Self::hash01(self.glitch_index.wrapping_mul(137)) * 7.0;
            self.next_glitch_at = self.time + interval;
        }

        let strength = self.glitch_strength();
        self.update_glows(strength);

        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        self.draw_background(&mut frame);

        let mut logo_layer = vec![vec![None; self.width]; self.height];
        self.draw_sigil(&mut logo_layer);
        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(cell) = logo_layer[y][x] {
                    Self::put(&mut frame, x as i32, y as i32, cell.character, cell.color);
                }
            }
        }

        self.draw_glitch(&mut frame, &logo_layer, strength);
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
