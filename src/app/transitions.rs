use eframe::egui;

/// A scene-to-scene dissolve made from a field of animated ASCII glyphs.
/// The field builds over the outgoing view, peaks at the hand-off, then
/// thins out to reveal the incoming environment.
pub fn paint_glyph_dissolution(
    painter: &egui::Painter,
    screen: egui::Rect,
    progress: f32,
    phase: f32,
    accent: egui::Color32,
    time: f32,
) {
    let density = phase.clamp(0.0, 1.0);
    let eased_density = density * density * (3.0 - 2.0 * density);
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgba_unmultiplied(2, 5, 11, (eased_density * 188.0) as u8),
    );

    let cell_width = 26.0_f32;
    let cell_height = 23.0_f32;
    let columns = (screen.width() / cell_width).ceil().max(1.0) as usize;
    let rows = (screen.height() / cell_height).ceil().max(1.0) as usize;
    let glyphs = [
        '0', '1', '/', '\\', '<', '>', '{', '}', '[', ']', '=', ';', ':',
        '+', '*', '#', '%', '~',
    ];
    let frame_phase = (time * 8.0) as usize;

    for row in 0..rows {
        for column in 0..columns {
            let mut seed = (column as u32).wrapping_mul(374_761_393)
                ^ (row as u32).wrapping_mul(668_265_263);
            seed = (seed ^ (seed >> 13)).wrapping_mul(1_274_126_177);
            let noise = (seed & 0x00ff_ffff) as f32 / 16_777_215.0;
            let appearance_delay = 0.08 + noise * 0.72;
            let visibility = ((density - appearance_delay) / 0.25).clamp(0.0, 1.0);
            if visibility <= 0.012 {
                continue;
            }

            let flicker = 0.62
                + (time * 17.0 + noise * 29.0).sin().abs() * 0.38;
            let alpha = (visibility * flicker * (94.0 + density * 146.0))
                .clamp(0.0, 255.0) as u8;
            let glyph_index = ((seed as usize / 7) + frame_phase
                + (noise * 13.0) as usize) % glyphs.len();
            let glyph = glyphs[glyph_index];
            let drift_x = (time * 1.35 + noise * 23.0).cos() * (1.0 + density * 1.5);
            let drift_y = (time * 2.2 + noise * 19.0).sin() * (1.5 + density * 3.0);
            let position = egui::pos2(
                screen.left() + (column as f32 + 0.5) * cell_width + drift_x,
                screen.top() + (row as f32 + 0.5) * cell_height + drift_y,
            );

            let color = if seed % 9 == 0 {
                egui::Color32::from_rgba_unmultiplied(231, 244, 255, alpha)
            } else {
                egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha,
                )
            };
            painter.text(
                position,
                egui::Align2::CENTER_CENTER,
                glyph.to_string(),
                egui::FontId::monospace(11.5 + (noise * 1.5)),
                color,
            );
        }
    }

    // A slim moving scanline and the bright hand-off seam keep the motion
    // cinematic without returning to the old solid-black shutter.
    let scan_y = screen.top() + (time * 390.0).rem_euclid(screen.height().max(1.0));
    painter.line_segment(
        [egui::pos2(screen.left(), scan_y), egui::pos2(screen.right(), scan_y)],
        egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), (26.0 * density) as u8,
            ),
        ),
    );

    let seam_strength = (1.0 - ((progress - 0.5).abs() / 0.5)).clamp(0.0, 1.0);
    let center_y = screen.center().y;
    for (thickness, strength) in [
        (30.0_f32, 0.035_f32),
        (18.0_f32, 0.08_f32),
        (8.0_f32, 0.20_f32),
        (2.2_f32, 0.72_f32),
    ] {
        painter.line_segment(
            [
                egui::pos2(screen.left(), center_y),
                egui::pos2(screen.right(), center_y),
            ],
            egui::Stroke::new(
                thickness,
                egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(),
                    (seam_strength * strength * 255.0) as u8,
                ),
            ),
        );
    }

    for index in 0..36 {
        let seed = index as f32;
        let x = screen.left()
            + (seed * 91.0 + progress * screen.width() * 1.55)
                .rem_euclid(screen.width().max(1.0));
        let y = center_y
            + (seed * 2.17 + time * 8.0).sin() * (8.0 + seam_strength * 30.0);
        let sparkle = (seam_strength
            * (0.2 + (seed * 1.43 + time * 19.0).sin().abs() * 0.8)
            * 190.0) as u8;
        if sparkle > 5 {
            painter.circle_filled(
                egui::pos2(x, y),
                if index % 6 == 0 { 1.45 } else { 0.75 },
                egui::Color32::from_rgba_unmultiplied(222, 241, 255, sparkle),
            );
        }
    }

    if density > 0.72 {
        let label_alpha = ((density - 0.72) / 0.28 * 195.0) as u8;
        painter.text(
            egui::pos2(screen.center().x, screen.bottom() - 31.0),
            egui::Align2::CENTER_CENTER,
            "NEXUS  //  SCENE RECONSTRUCTION",
            egui::FontId::monospace(8.0),
            egui::Color32::from_rgba_unmultiplied(
                207, 231, 244, label_alpha,
            ),
        );
        let bar = egui::Rect::from_center_size(
            egui::pos2(screen.center().x, screen.bottom() - 15.0),
            egui::vec2(196.0, 2.0),
        );
        painter.rect_filled(
            bar,
            1.0,
            egui::Color32::from_rgba_unmultiplied(115, 145, 164, (66.0 * density) as u8),
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                bar.min,
                egui::vec2(bar.width() * progress.clamp(0.0, 1.0), bar.height()),
            ),
            1.0,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), (215.0 * density) as u8,
            ),
        );
    }
}
