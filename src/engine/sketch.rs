//! Hand-drawn vector art: pencil strokes on paper, for scenes that cannot be
//! expressed with character cells.
//!
//! A [`Sketch`] is a display list in page units. The page is always
//! [`PAGE_HEIGHT`] tall and as wide as the viewport's shape requires.

use eframe::egui::{self, Color32, Pos2, Shape, Stroke};

pub const PAGE_HEIGHT: f32 = 900.0;

pub enum Mark {
    /// A flat convex shape in paper or ink, used to hide what is behind it.
    Fill { points: Vec<[f32; 2]>, color: [u8; 3] },
    /// One pencil line, already jittered for this drawing.
    Line { points: Vec<[f32; 2]>, width: f32, color: [u8; 3], alpha: u8 },
    Dot { at: [f32; 2], radius: f32, color: [u8; 3], alpha: u8 },
}

pub struct Sketch {
    pub paper: [u8; 3],
    pub width: f32,
    pub marks: Vec<Mark>,
}

impl Sketch {
    /// Draw the page so that it covers `rect`.
    pub fn paint(&self, painter: &egui::Painter, rect: egui::Rect) {
        let painter = painter.with_clip_rect(rect);
        let [r, g, b] = self.paper;
        painter.rect_filled(rect, 0.0, Color32::from_rgb(r, g, b));

        let scale = (rect.height() / PAGE_HEIGHT).min(rect.width() / self.width.max(1.0));
        let origin = rect.center() - egui::vec2(self.width, PAGE_HEIGHT) * scale * 0.5;
        let map = |p: &[f32; 2]| -> Pos2 { origin + egui::vec2(p[0], p[1]) * scale };
        let tint = |c: [u8; 3], a: u8| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a);

        for mark in &self.marks {
            match mark {
                Mark::Fill { points, color } => {
                    painter.add(Shape::convex_polygon(
                        points.iter().map(map).collect(),
                        tint(*color, 255),
                        Stroke::NONE,
                    ));
                }
                Mark::Line { points, width, color, alpha } => {
                    painter.add(Shape::line(
                        points.iter().map(map).collect(),
                        Stroke::new((width * scale).max(0.6), tint(*color, *alpha)),
                    ));
                }
                Mark::Dot { at, radius, color, alpha } => {
                    painter.circle_filled(map(at), (radius * scale).max(0.5), tint(*color, *alpha));
                }
            }
        }
    }
}
