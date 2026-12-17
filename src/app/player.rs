use crate::engine::{Animation, Frame};
use crate::engine::renderer;
use eframe::egui;

pub fn show(
    ui: &mut egui::Ui,
    animation: &mut Option<Box<dyn Animation>>,
    frame: &mut Frame,
    accumulator: &mut f32,
    fps_limit: u32,
    animation_quality: f32,
    cell_size: f32,
    glow_layers: usize,
    glow_scale: f32,
    color_scale: f32,
) {
    let Some(animation) = animation.as_mut() else {
        return;
    };

    let rect = ui.max_rect();
    let font = egui::FontId::monospace(cell_size.clamp(10.0, 24.0));

    let (cw, ch) = ui.ctx().fonts_mut(|fonts| {
        (fonts.glyph_width(&font, 'W'), fonts.row_height(&font))
    });

    let width = (rect.width() / cw).floor() as usize;
    let height = (rect.height() / ch).floor() as usize;

    if width == 0 || height == 0 {
        return;
    }

    if width != frame.first().map_or(0, |row| row.len()) || height != frame.len() {
        animation.resize(width, height);
        *frame = animation.update(0.0);
    }

    let target_fps = fps_limit.clamp(15, 240) as f32;
    // Lower update quality runs the simulation less often while keeping the
    // app's repaint rate intact, reducing CPU work on weaker machines.
    let simulation_fps = (target_fps * animation_quality.clamp(0.25, 1.0)).max(15.0);
    let frame_time = 1.0 / simulation_fps;
    let mut steps = 0;
    while *accumulator >= frame_time && steps < 8 {
        *frame = animation.update(frame_time);
        *accumulator -= frame_time;
        steps += 1;
    }

    let offset = animation.viewport_offset();
    let shaken_rect = rect.translate(egui::vec2(offset[0], offset[1]));
    let mut render_ui = ui.new_child(egui::UiBuilder::new().max_rect(shaken_rect));

    renderer::draw(
        &mut render_ui,
        frame,
        width,
        height,
        animation.glows(),
        glow_layers,
        glow_scale,
        cell_size,
        color_scale,
    );
}