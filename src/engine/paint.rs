//! Solid, smoothly shaded shapes drawn underneath a scene's characters.
//!
//! Coordinates are in character cells, so a scene can line shapes up with its
//! glyphs and hit areas.

use eframe::egui::{self, Color32, Mesh};

pub type Rgba = [u8; 4];

#[derive(Default)]
pub struct Paint {
    vertices: Vec<([f32; 2], Rgba)>,
    indices: Vec<u32>,
}

pub fn rgb(c: [u8; 3]) -> Rgba {
    [c[0], c[1], c[2], 255]
}

pub fn alpha(c: [u8; 3], a: f32) -> Rgba {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]
}

impl Paint {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }

    fn vertex(&mut self, at: [f32; 2], color: Rgba) -> u32 {
        self.vertices.push((at, color));
        self.vertices.len() as u32 - 1
    }

    pub fn triangle(&mut self, a: ([f32; 2], Rgba), b: ([f32; 2], Rgba), c: ([f32; 2], Rgba)) {
        let i = self.vertex(a.0, a.1);
        let j = self.vertex(b.0, b.1);
        let k = self.vertex(c.0, c.1);
        self.indices.extend([i, j, k]);
    }

    /// Corners in order around the shape.
    pub fn quad(&mut self, corners: [[f32; 2]; 4], colors: [Rgba; 4]) {
        let base = self.vertices.len() as u32;
        for (at, color) in corners.into_iter().zip(colors) {
            self.vertex(at, color);
        }
        self.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Axis-aligned rectangle shaded from top to bottom.
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, top: Rgba, bottom: Rgba) {
        self.quad(
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            [top, top, bottom, bottom],
        );
    }

    /// An ellipse ring blending from the inner colour to the outer. A zero
    /// inner radius gives a soft disc.
    pub fn ring(&mut self, c: [f32; 2], inner: [f32; 2], outer: [f32; 2], from: Rgba, to: Rgba) {
        const STEPS: u32 = 72;
        let base = self.vertices.len() as u32;
        for i in 0..=STEPS {
            let a = i as f32 / STEPS as f32 * std::f32::consts::TAU;
            let (sin, cos) = a.sin_cos();
            self.vertex([c[0] + cos * inner[0], c[1] + sin * inner[1]], from);
            self.vertex([c[0] + cos * outer[0], c[1] + sin * outer[1]], to);
        }
        for i in 0..STEPS {
            let k = base + i * 2;
            self.indices.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
        }
    }

    /// A stroke whose width changes along its length, for limbs and flames.
    /// `aspect` is the width of a cell relative to its height.
    pub fn limb(&mut self, points: &[[f32; 2]], widths: &[f32], aspect: f32, from: Rgba, to: Rgba) {
        let n = points.len().min(widths.len());
        if n < 2 {
            return;
        }
        let base = self.vertices.len() as u32;
        for i in 0..n {
            let prev = points[i.saturating_sub(1)];
            let next = points[(i + 1).min(n - 1)];
            // Perpendicular in screen proportions, converted back to cells.
            let (dx, dy) = ((next[0] - prev[0]) * aspect, next[1] - prev[1]);
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let (nx, ny) = (-dy / len / aspect, dx / len);
            let half = widths[i] * 0.5;
            let t = i as f32 / (n - 1) as f32;
            let color = std::array::from_fn(|k| (from[k] as f32 + (to[k] as f32 - from[k] as f32) * t) as u8);
            let p = points[i];
            self.vertex([p[0] + nx * half, p[1] + ny * half], color);
            self.vertex([p[0] - nx * half, p[1] - ny * half], color);
        }
        for i in 0..n as u32 - 1 {
            let k = base + i * 2;
            self.indices.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
        }
    }

    /// Blend every shape toward a colour, for flashes.
    pub fn tint(&mut self, toward: [u8; 3], amount: f32) {
        let t = amount.clamp(0.0, 1.0);
        for (_, color) in &mut self.vertices {
            for k in 0..3 {
                color[k] = (color[k] as f32 + (toward[k] as f32 - color[k] as f32) * t) as u8;
            }
        }
    }

    pub fn paint(&self, painter: &egui::Painter, origin: egui::Pos2, cell: egui::Vec2) {
        let mut mesh = Mesh::default();
        for (at, c) in &self.vertices {
            mesh.colored_vertex(
                origin + egui::vec2(at[0] * cell.x, at[1] * cell.y),
                Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]),
            );
        }
        mesh.indices.extend_from_slice(&self.indices);
        painter.add(mesh);
    }
}
