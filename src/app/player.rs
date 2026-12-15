
use crate::engine::{Animation, Frame};
use crate::engine::renderer;
use eframe::egui;

pub fn show(
    ui: &mut egui::Ui,
    animation: &mut Option<Box<dyn Animation>>,
    frame: &mut Frame,
    accumulator: &mut f32,
) {
    let Some(animation) = animation.as_mut() else {
        return;
    };

    let rect = ui.max_rect();

    let font = egui::FontId::monospace(14.0);

    let (cw, ch) = ui.ctx().fonts_mut(|fonts| {
        (
            fonts.glyph_width(&font, 'W'),
            fonts.row_height(&font),
        )
    });

    let width = (rect.width() / cw).floor() as usize;
    let height = (rect.height() / ch).floor() as usize;

    if width == 0 || height == 0 {
        return;
    }

    if width != frame.first().map_or(0, |row| row.len())
        || height != frame.len()
    {
        animation.resize(width, height);
        *frame = animation.update(0.0);
    }

    const FRAME_TIME: f32 = 1.0 / 60.0;

    while *accumulator >= FRAME_TIME {
        *frame = animation.update(FRAME_TIME);
        *accumulator -= FRAME_TIME;
    }

    let offset = animation.viewport_offset();

    let shaken_rect = rect.translate(egui::vec2(
        offset[0],
        offset[1],
    ));
    
    let mut render_ui = ui.new_child(
        egui::UiBuilder::new().max_rect(shaken_rect),
    );
    
    renderer::draw(
        &mut render_ui,
        frame,
        width,
        height,
        animation.glows(),
    );
}
