use eframe::egui;

/// A low-overhead ASCII scene dissolve. Glyphs are batched into one draw call
/// per row instead of thousands of individual painter calls. The text grid is
/// intentionally coarse: at 2560x1600 this stays around a few dozen draw calls.
pub fn paint_glyph_dissolution(
    painter: &egui::Painter,
    screen: egui::Rect,
    progress: f32,
    phase: f32,
    accent: egui::Color32,
    time: f32,
) {
    let density = phase.clamp(0.0, 1.0);
    let eased = density * density * (3.0 - 2.0 * density);

    // Fully mask the outgoing/incoming view at the midpoint without drawing
    // an opaque black shutter over the entire 0.8-second transition.
    let veil_alpha = (eased * 238.0) as u8;
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgba_unmultiplied(2, 5, 11, veil_alpha),
    );

    let cell_width = 40.0_f32;
    let cell_height = 39.0_f32;
    let columns = (screen.width() / cell_width).ceil().max(1.0) as usize;
    let rows = (screen.height() / cell_height).ceil().max(1.0) as usize;
    let glyphs = [
        '0', '1', '/', '\\', '<', '>', '{', '}', '[', ']',
        '=', ';', ':', '+', '*', '#', '%', '~',
    ];
    let frame_phase = (time * 6.0) as usize;
    let font = egui::FontId::monospace(9.5);

    for row in 0..rows {
        let mut line = String::with_capacity(columns * 7);
        let mut visible_count = 0usize;

        for column in 0..columns {
            // Stable integer hash: no per-cell trigonometry, allocation or
            // painter calls. A diagonal bias gives the reveal a clear sweep.
            let mut seed = (column as u32).wrapping_mul(374_761_393)
                ^ (row as u32).wrapping_mul(668_265_263);
            seed = (seed ^ (seed >> 13)).wrapping_mul(1_274_126_177);
            seed ^= seed >> 16;
            let noise = (seed & 0xffff) as f32 / 65_535.0;
            let diagonal = (column as f32 / columns as f32) * 0.72
                + (row as f32 / rows as f32) * 0.28;
            let threshold = 0.035 + noise * 0.52 + diagonal * 0.18;
            let active = density >= threshold;

            if active {
                let glyph_index = ((seed as usize / 11) + frame_phase) % glyphs.len();
                line.push(glyphs[glyph_index]);
                visible_count += 1;
            } else {
                line.push(' ');
            }
            // One glyph every seven monospace cells creates a readable,
            // evenly spaced field rather than a wall of dense characters.
            line.push_str("      ");
        }

        if visible_count == 0 {
            continue;
        }

        let stagger = if row % 2 == 0 { 0.0 } else { 13.0 };
        let drift = (time * 13.0 + row as f32 * 5.7).rem_euclid(12.0) - 6.0;
        let y = screen.top() + (row as f32 + 0.5) * cell_height;
        let alpha = (125.0 + eased * 118.0).clamp(0.0, 243.0) as u8;
        let color = if row % 7 == 0 {
            egui::Color32::from_rgba_unmultiplied(218, 241, 255, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), alpha,
            )
        };
        painter.text(
            egui::pos2(screen.left() + stagger + drift, y),
            egui::Align2::LEFT_CENTER,
            line,
            font.clone(),
            color,
        );
    }

    // One luminous scan curtain and a few fine data rails provide motion
    // without adding a second field of per-glyph effects.
    let scan_x = screen.left() + (time * 285.0).rem_euclid(screen.width().max(1.0));
    painter.line_segment(
        [egui::pos2(scan_x, screen.top()), egui::pos2(scan_x, screen.bottom())],
        egui::Stroke::new(
            14.0_f32,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), (13.0 * eased) as u8,
            ),
        ),
    );
    painter.line_segment(
        [egui::pos2(scan_x, screen.top()), egui::pos2(scan_x, screen.bottom())],
        egui::Stroke::new(
            1.1_f32,
            egui::Color32::from_rgba_unmultiplied(
                222, 243, 255, (115.0 * eased) as u8,
            ),
        ),
    );

    let seam_strength = (1.0 - ((progress - 0.5).abs() / 0.5)).clamp(0.0, 1.0);
    let center_y = screen.center().y;
    painter.line_segment(
        [
            egui::pos2(screen.left(), center_y),
            egui::pos2(screen.right(), center_y),
        ],
        egui::Stroke::new(
            22.0_f32,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), (32.0 * seam_strength) as u8,
            ),
        ),
    );
    painter.line_segment(
        [
            egui::pos2(screen.left(), center_y),
            egui::pos2(screen.right(), center_y),
        ],
        egui::Stroke::new(
            1.4_f32,
            egui::Color32::from_rgba_unmultiplied(
                229, 246, 255, (220.0 * seam_strength) as u8,
            ),
        ),
    );

    if density > 0.72 {
        let label_alpha = ((density - 0.72) / 0.28 * 195.0) as u8;
        painter.text(
            egui::pos2(screen.center().x, screen.bottom() - 31.0),
            egui::Align2::CENTER_CENTER,
            "NEXUS  //  SCENE RECONSTRUCTION",
            egui::FontId::monospace(8.0),
            egui::Color32::from_rgba_unmultiplied(207, 231, 244, label_alpha),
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


/// Redacted data rails collapse into a sealed lock aperture when the restricted
/// archive is opened or closed. This is separate from the standard environment wipe.
pub fn paint_archive_transfer(
    painter: &egui::Painter,
    screen: egui::Rect,
    progress: f32,
    phase: f32,
    time: f32,
) {
    let cover = (1.0 - (progress.clamp(0.0, 1.0) - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    let eased = phase.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * phase.clamp(0.0, 1.0));
    let alpha = (cover * 242.0) as u8;
    painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(5, 2, 8, alpha));

    let center = screen.center();
    let radius = 20.0 + eased * screen.height().min(screen.width()) * 0.34;
    for ring in 0..5 {
        let r = radius * (0.58 + ring as f32 * 0.12);
        painter.circle_stroke(
            center,
            r,
            egui::Stroke::new(
                if ring == 4 { 1.8_f32 } else { 0.8_f32 },
                egui::Color32::from_rgba_unmultiplied(241, 53, 73, (cover * (65.0 + ring as f32 * 30.0)) as u8),
            ),
        );
    }

    for index in 0..18 {
        let lane = index as f32 / 18.0;
        let y = screen.top() + lane * screen.height();
        let travel = (time * (82.0 + index as f32 * 1.7) + index as f32 * 47.0)
            .rem_euclid(screen.width().max(1.0));
        let x = if index % 2 == 0 { screen.left() + travel } else { screen.right() - travel };
        let length = 22.0 + (index % 5) as f32 * 19.0;
        painter.line_segment(
            [egui::pos2(x, y), egui::pos2((x + length).min(screen.right()), y)],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 70, 87, (cover * 165.0) as u8)),
        );
    }

    let lock_size = 34.0 + eased * 22.0;
    let lock_color = egui::Color32::from_rgba_unmultiplied(255, 93, 104, (cover * 235.0) as u8);
    painter.circle_stroke(
        center + egui::vec2(0.0, -lock_size * 0.16),
        lock_size * 0.27,
        egui::Stroke::new(2.0_f32, lock_color),
    );
    let body = egui::Rect::from_center_size(
        center + egui::vec2(0.0, lock_size * 0.20),
        egui::vec2(lock_size * 0.68, lock_size * 0.54),
    );
    painter.rect_filled(body, 3.0, egui::Color32::from_rgba_unmultiplied(28, 8, 16, (cover * 225.0) as u8));
    painter.rect_stroke(body, 3.0, egui::Stroke::new(1.6_f32, lock_color), egui::StrokeKind::Inside);
    painter.circle_filled(center + egui::vec2(0.0, lock_size * 0.16), 2.0, lock_color);
    painter.text(
        egui::pos2(center.x, screen.bottom() - 42.0),
        egui::Align2::CENTER_CENTER,
        "NEXUS  //  RESTRICTED ARCHIVE",
        egui::FontId::monospace(8.0),
        egui::Color32::from_rgba_unmultiplied(255, 126, 135, (cover * 225.0) as u8),
    );
    painter.text(
        egui::pos2(center.x, screen.bottom() - 27.0),
        egui::Align2::CENTER_CENTER,
        "AUTHENTICATING DATA SIGNATURE",
        egui::FontId::monospace(6.5),
        egui::Color32::from_rgba_unmultiplied(164, 83, 96, (cover * 190.0) as u8),
    );
}
