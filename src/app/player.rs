use crate::engine::{Animation, Frame, Interaction};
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
    look: renderer::Look,
    gpu_compute_enabled: bool,
    #[cfg(not(target_os = "android"))]
    render_state: Option<&eframe::egui_wgpu::RenderState>,
) {
    let Some(animation) = animation.as_mut() else {
        return;
    };

    let cell_size = (cell_size * animation.cell_size_scale()).clamp(7.5, 24.0);
    let rect = ui.max_rect();
    let font = egui::FontId::monospace(cell_size);
    let (cw, ch) = ui.ctx().fonts_mut(|fonts| {
        (fonts.glyph_width(&font, 'W'), fonts.row_height(&font))
    });
    let width = (rect.width() / cw).floor() as usize;
    let height = (rect.height() / ch).floor() as usize;

    animation.set_cell_aspect(cw / ch);
    if width == 0 || height == 0 {
        return;
    }

    if width != frame.first().map_or(0, |row| row.len()) || height != frame.len() {
        animation.resize(width, height);

        #[cfg(not(target_os = "android"))]
        let gpu_initialized = gpu_compute_enabled
            && render_state.is_some_and(|state| animation.update_with_gpu(0.0, frame, state));
        #[cfg(target_os = "android")]
        let gpu_initialized = false;

        if !gpu_initialized {
            animation.update_into(0.0, frame);
        }
    }

    // Capture input over the animation viewport without drawing a cursor or
    // stealing keyboard shortcuts. Coordinates are converted to character cells.
    let response = ui.interact(
        rect,
        egui::Id::new("nexus_animation_interaction_surface"),
        egui::Sense::click_and_drag(),
    );
    let (pointer_pos, pointer_delta, primary_down, primary_pressed, secondary_down) =
        ui.ctx().input(|input| {
            (
                input.pointer.hover_pos(),
                input.pointer.delta(),
                input.pointer.button_down(egui::PointerButton::Primary),
                input.pointer.button_pressed(egui::PointerButton::Primary),
                input.pointer.button_down(egui::PointerButton::Secondary),
            )
        });

    let cursor = pointer_pos
        .filter(|position| rect.contains(*position) && response.hovered())
        .map(|position| {
            [
                ((position.x - rect.left()) / cw).clamp(0.0, width.saturating_sub(1) as f32),
                ((position.y - rect.top()) / ch).clamp(0.0, height.saturating_sub(1) as f32),
            ]
        });

    let interaction = Interaction {
        cursor,
        cursor_delta: if cursor.is_some() {
            [pointer_delta.x / cw, pointer_delta.y / ch]
        } else {
            [0.0, 0.0]
        },
        primary_down: cursor.is_some() && primary_down,
        primary_pressed: cursor.is_some() && primary_pressed,
        secondary_pressed: cursor.is_some() && response.clicked_by(egui::PointerButton::Secondary),
        secondary_down: cursor.is_some() && secondary_down,
    };
    animation.handle_interaction(interaction);

    let target_fps = fps_limit.clamp(15, 240) as f32;
    let simulation_fps = (target_fps * animation_quality.clamp(0.25, 1.0)).max(15.0);
    let frame_time = 1.0 / simulation_fps;
    if animation.discard_catch_up_updates() {
        if *accumulator >= frame_time {
            let update_delta = (*accumulator).min(0.05);
            #[cfg(not(target_os = "android"))]
            let gpu_updated = gpu_compute_enabled
                && render_state.is_some_and(|state| animation.update_with_gpu(update_delta, frame, state));
            #[cfg(target_os = "android")]
            let gpu_updated = false;
            if !gpu_updated {
                animation.update_into(update_delta, frame);
            }
            *accumulator = 0.0;
        }
    } else {
        let mut steps = 0;
        while *accumulator >= frame_time && steps < 8 {
            #[cfg(not(target_os = "android"))]
            let gpu_updated = gpu_compute_enabled
                && render_state.is_some_and(|state| animation.update_with_gpu(frame_time, frame, state));
            #[cfg(target_os = "android")]
            let gpu_updated = false;
            if !gpu_updated {
                animation.update_into(frame_time, frame);
            }
            *accumulator -= frame_time;
            steps += 1;
        }
    }

    let offset = animation.viewport_offset();
    let shaken_rect = rect.translate(egui::vec2(offset[0], offset[1]));
    let mut render_ui = ui.new_child(egui::UiBuilder::new().max_rect(shaken_rect));

    if let Some(sketch) = animation.sketch() {
        sketch.paint(render_ui.painter(), shaken_rect);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(40));
        return;
    }

    if let Some(background) = animation.background_color() {
        render_ui.painter().rect_filled(
            shaken_rect,
            0.0,
            egui::Color32::from_rgb(background[0], background[1], background[2]),
        );
    } else if let Some((top, bottom)) = look.backdrop {
        renderer::draw_backdrop(&render_ui, rect, top, bottom);
    }

    if let Some(paint) = animation.underpaint() {
        paint.paint(render_ui.painter(), shaken_rect.min, egui::vec2(cw, ch));
    }

    renderer::draw_glows(
        &mut render_ui,
        animation.glows(),
        glow_layers,
        glow_scale,
        cell_size,
    );

    #[cfg(not(target_os = "android"))]
    let gpu_painted = gpu_compute_enabled
        && render_state.is_some_and(|state| animation.paint_with_gpu(&mut render_ui, state, cw, ch, color_scale));
    #[cfg(target_os = "android")]
    let gpu_painted = false;

    if !gpu_painted {
        renderer::draw_cells(
            &mut render_ui,
            frame,
            width,
            height,
            cell_size,
            color_scale,
            look.lift,
        );
    }
}
