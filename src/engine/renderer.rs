use std::collections::HashMap;
use std::sync::Arc;

use super::{Frame, Glow};
use eframe::egui;

/// Per-world presentation: what sits behind the characters and how much
/// their darkest tones are raised.
#[derive(Clone, Copy)]
pub struct Look {
    /// Vertical backdrop gradient as (top, bottom) colours.
    pub backdrop: Option<([u8; 3], [u8; 3])>,
    /// Gamma applied to glyph brightness. 1.0 is untouched; lower lifts dim art.
    pub lift: f32,
}

impl Look {
    pub const PLAIN: Self = Self { backdrop: None, lift: 1.0 };
}

pub fn draw_backdrop(ui: &egui::Ui, rect: egui::Rect, top: [u8; 3], bottom: [u8; 3]) {
    let mut mesh = egui::Mesh::default();
    let top = egui::Color32::from_rgb(top[0], top[1], top[2]);
    let bottom = egui::Color32::from_rgb(bottom[0], bottom[1], bottom[2]);
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    ui.painter_at(rect).add(mesh);
}

/// Brightness multiplier for each possible strongest channel value. Scaling all
/// three channels by the same factor keeps the hue.
fn lift_table(gamma: f32, color_scale: f32) -> [f32; 256] {
    std::array::from_fn(|peak| {
        let value = peak.max(1) as f32 / 255.0;
        color_scale * value.powf(gamma) / value
    })
}

pub fn draw(
    ui: &mut egui::Ui,
    frame: &Frame,
    width: usize,
    height: usize,
    glows: &[Glow],
    glow_layers: usize,
    glow_scale: f32,
    cell_size: f32,
    color_scale: f32,
) {
    draw_glows(ui, glows, glow_layers, glow_scale, cell_size);
    draw_cells(ui, frame, width, height, cell_size, color_scale, 1.0);
}

pub fn draw_glows(
    ui: &mut egui::Ui,
    glows: &[Glow],
    glow_layers: usize,
    glow_scale: f32,
    cell_size: f32,
) {
    let rect = ui.max_rect();
    let painter = ui.painter_at(rect);
    let font = egui::FontId::monospace(cell_size.clamp(9.0, 24.0));
    let (cw, ch) = ui.ctx().fonts_mut(|fonts| {
        (fonts.glyph_width(&font, 'W'), fonts.row_height(&font))
    });

    for glow in glows {
        let center = egui::pos2(
            rect.min.x + (glow.x + 0.5) * cw,
            rect.min.y + (glow.y + 0.5) * ch,
        );
        let intensity = (glow.intensity * glow_scale).clamp(0.0, 1.0);
        let base_radius = glow.radius * ch;
        if intensity <= 0.001 || glow_layers == 0 {
            continue;
        }

        for layer in (0..glow_layers).rev() {
            let t = if glow_layers <= 1 {
                0.0
            } else {
                layer as f32 / (glow_layers - 1) as f32
            };
            let radius = base_radius * (0.25 + t * 1.2);
            let alpha = (intensity * (1.0 - t) * 0.10 * 255.0) as u8;
            let color = egui::Color32::from_rgba_unmultiplied(
                glow.color[0],
                glow.color[1],
                glow.color[2],
                alpha,
            );
            painter.circle_filled(center, radius, color);
        }
    }
}

pub fn draw_cells(
    ui: &mut egui::Ui,
    frame: &Frame,
    width: usize,
    height: usize,
    cell_size: f32,
    color_scale: f32,
    lift: f32,
) {
    let rect = ui.max_rect();
    let painter = ui.painter_at(rect);
    let font = egui::FontId::monospace(cell_size.clamp(7.5, 24.0));
    let (cw, ch) = ui.ctx().fonts_mut(|fonts| {
        (fonts.glyph_width(&font, 'W'), fonts.row_height(&font))
    });
    let visible_width = width.min((rect.width() / cw).floor() as usize);
    let visible_height = height.min((rect.height() / ch).floor() as usize);
    let scale = lift_table(lift.clamp(0.5, 1.0), color_scale.clamp(0.65, 1.35));

    // Lay each distinct character out once, then reuse it with a colour per
    // cell. Laying out every cell separately was the dominant frame cost.
    let mut glyphs: HashMap<char, Arc<egui::Galley>> = HashMap::new();
    let mut shapes = Vec::with_capacity(visible_width * visible_height);

    for (y, row) in frame.iter().take(visible_height).enumerate() {
        for (x, cell) in row.iter().take(visible_width).enumerate() {
            let Some(cell) = cell else { continue };
            if cell.character == ' ' {
                continue;
            }
            let galley = glyphs.entry(cell.character).or_insert_with(|| {
                painter.layout_no_wrap(
                    cell.character.to_string(),
                    font.clone(),
                    egui::Color32::PLACEHOLDER,
                )
            });
            let [red, green, blue] = cell.color;
            let factor = scale[red.max(green).max(blue) as usize];
            let shade = |channel: u8| (channel as f32 * factor).min(255.0) as u8;
            shapes.push(egui::Shape::galley(
                egui::pos2(rect.min.x + x as f32 * cw, rect.min.y + y as f32 * ch),
                galley.clone(),
                egui::Color32::from_rgb(shade(red), shade(green), shade(blue)),
            ));
        }
    }
    painter.extend(shapes);
}
