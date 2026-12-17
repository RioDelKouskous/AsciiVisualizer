
use super::{Frame, Glow};
use eframe::egui;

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
    let rect = ui.max_rect();
    let painter = ui.painter_at(rect);

    let font = egui::FontId::monospace(cell_size.clamp(10.0, 24.0));

    let (cw, ch) = ui.ctx().fonts_mut(|fonts| {
        (
            fonts.glyph_width(&font, 'W'),
            fonts.row_height(&font),
        )
    });

    let visible_width = width.min((rect.width() / cw).floor() as usize);
    let visible_height = height.min((rect.height() / ch).floor() as usize);

    // PASS 1: Draw graphical bloom behind the ASCII.
    for glow in glows {
        let center = egui::pos2(
            rect.min.x + (glow.x + 0.5) * cw,
            rect.min.y + (glow.y + 0.5) * ch,
        );

        let intensity = (glow.intensity * glow_scale).clamp(0.0, 1.0);
        let base_radius = glow.radius * ch;

        if intensity <= 0.001 {
            continue;
        }

        // Multiple translucent circles create a soft bloom approximation.
        if glow_layers == 0 { continue; }
        for layer in (0..glow_layers).rev() {
            let t = if glow_layers <= 1 { 0.0 } else { layer as f32 / (glow_layers - 1) as f32 };
            let radius = base_radius * (0.25 + t * 1.2);

            let alpha = (
                intensity * (1.0 - t) * 0.10 * 255.0
            ) as u8;

            let color = egui::Color32::from_rgba_unmultiplied(
                glow.color[0],
                glow.color[1],
                glow.color[2],
                alpha,
            );

            painter.circle_filled(center, radius, color);
        }
    }

    // PASS 2: Draw the sharp ASCII characters on top.
    for y in 0..visible_height {
        for x in 0..visible_width {
            if let Some(Some(cell)) = frame.get(y).and_then(|row| row.get(x)) {
                let position = egui::pos2(
                    rect.min.x + x as f32 * cw,
                    rect.min.y + y as f32 * ch,
                );

                painter.text(
                    position,
                    egui::Align2::LEFT_TOP,
                    cell.character,
                    font.clone(),
                    egui::Color32::from_rgb(
                        (cell.color[0] as f32 * color_scale.clamp(0.65, 1.35)).clamp(0.0, 255.0) as u8,
                        (cell.color[1] as f32 * color_scale.clamp(0.65, 1.35)).clamp(0.0, 255.0) as u8,
                        (cell.color[2] as f32 * color_scale.clamp(0.65, 1.35)).clamp(0.0, 255.0) as u8,
                    ),
                );
            }
        }
    }
}
