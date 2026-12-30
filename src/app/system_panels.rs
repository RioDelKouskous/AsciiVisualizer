use eframe::egui;

const PANEL_BG: egui::Color32 = egui::Color32::from_rgb(7, 13, 22);
const PANEL_EDGE: egui::Color32 = egui::Color32::from_rgb(39, 72, 91);
const TEXT: egui::Color32 = egui::Color32::from_rgb(222, 234, 243);
const MUTED: egui::Color32 = egui::Color32::from_rgb(104, 128, 147);
const CYAN: egui::Color32 = egui::Color32::from_rgb(91, 205, 231);

/// Opens the read-only diagnostics window only when requested from System Settings.
pub fn show_diagnostics(
    ctx: &egui::Context,
    screen: egui::Rect,
    time: f32,
    environment_count: usize,
    preview_enabled: bool,
    carmine_gpu_enabled: bool,
    audio_available: bool,
    matrix_hack_unlocked: bool,
    archive_records_unlocked: usize,
    nexus_os_unlocked: bool,
) {
    let mut open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_system_diagnostics_open"))
            .unwrap_or(false)
    });

    if open {
        let dt = ctx.input(|input| input.stable_dt).max(0.001);
        let fps = 1.0 / dt;
        let frame_ms = dt * 1000.0;
        let viewport = ctx.content_rect().size();
        let minutes = (time.max(0.0) / 60.0).floor() as u32;
        let seconds = (time.max(0.0) as u32) % 60;
        let session = format!("{minutes:02}:{seconds:02}");

        let frame = egui::Frame::new()
            .fill(PANEL_BG)
            .stroke(egui::Stroke::new(1.0_f32, PANEL_EDGE))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(15));

        egui::Window::new("SYSTEM DIAGNOSTICS  //  LOCAL INSTANCE")
            .id(egui::Id::new("nexus_system_diagnostics_window"))
            .open(&mut open)
            .default_pos(egui::pos2(
                (screen.center().x - 310.0).max(screen.left() + 12.0),
                (screen.center().y - 235.0).max(screen.top() + 12.0),
            ))
            .default_size(egui::vec2(
                620.0_f32.min(screen.width() - 24.0).max(300.0),
                470.0_f32.min(screen.height() - 24.0).max(300.0),
            ))
            .resizable(true)
            .collapsible(false)
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("NEXUS RUNTIME / READ-ONLY SNAPSHOT")
                            .monospace().size(8.0).color(CYAN),
                    );
                    ui.label(
                        egui::RichText::new(format!("SESSION {session}"))
                            .monospace().size(7.0).color(MUTED),
                    );
                });
                ui.add_space(9.0);

                egui::Grid::new("nexus_diagnostics_metrics")
                    .num_columns(2)
                    .spacing(egui::vec2(10.0, 9.0))
                    .show(ui, |ui| {
                        metric(
                            ui,
                            "UI FRAME RATE",
                            &format!("{fps:.0} FPS"),
                            &format!("{frame_ms:.2} ms per frame"),
                            if fps >= 45.0 { CYAN } else { egui::Color32::from_rgb(238, 174, 103) },
                        );
                        metric(
                            ui,
                            "VIEWPORT",
                            &format!("{:.0} × {:.0}", viewport.x, viewport.y),
                            "Logical window points",
                            TEXT,
                        );
                        ui.end_row();

                        metric(
                            ui,
                            "ENVIRONMENT NODES",
                            &format!("{environment_count:02}"),
                            "Accessible in this library session",
                            CYAN,
                        );
                        metric(
                            ui,
                            "AUDIO ENGINE",
                            if audio_available { "AVAILABLE" } else { "UNAVAILABLE" },
                            "Audio initialization state",
                            if audio_available { egui::Color32::from_rgb(124, 204, 157) } else { MUTED },
                        );
                        ui.end_row();

                        metric(
                            ui,
                            "LIVE PREVIEW",
                            if preview_enabled { "ENABLED" } else { "DISABLED" },
                            "Library card animations",
                            if preview_enabled { CYAN } else { MUTED },
                        );
                        metric(
                            ui,
                            "CARMINE GPU PATH",
                            if carmine_gpu_enabled { "ENABLED" } else { "DISABLED" },
                            "Carmine Eye renderer setting",
                            if carmine_gpu_enabled { CYAN } else { MUTED },
                        );
                        ui.end_row();
                    });

                ui.add_space(9.0);
                ui.separator();
                ui.label(
                    egui::RichText::new("ACCESS / CONTENT STATE")
                        .monospace().size(8.0).strong().color(TEXT),
                );
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    state_chip(
                        ui,
                        "MATRIX ARCHIVE",
                        if matrix_hack_unlocked { "UNLOCKED" } else { "LOCKED" },
                        matrix_hack_unlocked,
                    );
                    state_chip(
                        ui,
                        "RECOVERED RECORDS",
                        &format!("{archive_records_unlocked}/5"),
                        archive_records_unlocked > 0,
                    );
                    state_chip(
                        ui,
                        "nexusOS",
                        if nexus_os_unlocked { "AVAILABLE" } else { "NOT UNLOCKED" },
                        nexus_os_unlocked,
                    );
                });

                ui.add_space(9.0);
                ui.label(
                    egui::RichText::new("DIAGNOSTIC NOTE")
                        .monospace().size(7.0).color(MUTED),
                );
                ui.label(
                    egui::RichText::new(
                        "Values are read from the running application. CPU load, network activity, and hardware temperatures are not available here.",
                    )
                    .size(8.0)
                    .color(MUTED),
                );
            });

        ctx.request_repaint();
    }

    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_system_diagnostics_open"), open);
    });
}

fn metric(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    detail: &str,
    accent: egui::Color32,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(12, 21, 32))
        .stroke(egui::Stroke::new(0.65_f32, PANEL_EDGE))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::same(9))
        .show(ui, |ui| {
            ui.set_min_width((ui.available_width() / 2.0).max(170.0));
            ui.label(egui::RichText::new(label).monospace().size(7.0).color(MUTED));
            ui.label(egui::RichText::new(value).monospace().size(15.0).strong().color(accent));
            ui.label(egui::RichText::new(detail).size(7.0).color(MUTED));
        });
}

fn state_chip(ui: &mut egui::Ui, label: &str, value: &str, active: bool) {
    let color = if active { egui::Color32::from_rgb(119, 214, 171) } else { MUTED };
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(12, 20, 30))
        .stroke(egui::Stroke::new(0.6_f32, PANEL_EDGE))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(label).monospace().size(6.5).color(MUTED));
                ui.label(egui::RichText::new(value).monospace().size(8.0).strong().color(color));
            });
        });
}
