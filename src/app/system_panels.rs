use crate::animations::AnimationKind;
use eframe::egui;

const PANEL_BG: egui::Color32 = egui::Color32::from_rgb(7, 13, 22);
const PANEL_EDGE: egui::Color32 = egui::Color32::from_rgb(39, 72, 91);
const TEXT: egui::Color32 = egui::Color32::from_rgb(222, 234, 243);
const MUTED: egui::Color32 = egui::Color32::from_rgb(104, 128, 147);
const CYAN: egui::Color32 = egui::Color32::from_rgb(91, 205, 231);

pub fn show_library_hud(
    ctx: &egui::Context,
    screen: egui::Rect,
    time: f32,
    environments: &[AnimationKind],
    preview_enabled: bool,
    carmine_gpu_enabled: bool,
    audio_available: bool,
    matrix_hack_unlocked: bool,
    archive_records_unlocked: usize,
    nexus_os_unlocked: bool,
) -> Option<AnimationKind> {
    let dt = ctx.input(|input| input.stable_dt).max(0.001);
    let fps = 1.0 / dt;
    let frame_ms = dt * 1000.0;

    let mut index_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_environment_index_open")).unwrap_or(false)
    });
    let mut diagnostics_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_system_diagnostics_open")).unwrap_or(false)
    });
    let mut index_query = ctx.data(|data| {
        data.get_temp::<String>(egui::Id::new("nexus_environment_index_query")).unwrap_or_default()
    });
    let mut index_filter = ctx.data(|data| {
        data.get_temp::<String>(egui::Id::new("nexus_environment_index_filter")).unwrap_or_else(|| "ALL".to_owned())
    });

    egui::Area::new(egui::Id::new("nexus_signal_monitor"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-18.0, 16.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(PANEL_BG)
                .stroke(egui::Stroke::new(0.85_f32, PANEL_EDGE))
                .corner_radius(egui::CornerRadius::same(9))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_min_width(208.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("SIGNAL MONITOR").monospace().size(8.0).strong().color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let pulse = 0.55 + 0.45 * (time * 2.6).sin().abs();
                            ui.colored_label(
                                egui::Color32::from_rgba_unmultiplied(101, 218, 164, (pulse * 255.0) as u8),
                                "● LIVE",
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{fps:>5.0} FPS")).monospace().size(11.0).strong().color(CYAN));
                        ui.label(egui::RichText::new(format!("{frame_ms:>4.1} ms")).monospace().size(8.0).color(MUTED));
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(if preview_enabled { "PREVIEW ON" } else { "PREVIEW OFF" }).monospace().size(6.7).color(if preview_enabled { CYAN } else { MUTED }));
                        ui.label(egui::RichText::new(if audio_available { "AUDIO READY" } else { "AUDIO OFFLINE" }).monospace().size(6.7).color(if audio_available { egui::Color32::from_rgb(124, 204, 157) } else { MUTED }));
                    });
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        if ui.small_button(egui::RichText::new("INDEX").monospace().size(8.0).color(CYAN)).clicked() {
                            index_open = !index_open;
                            if index_open { diagnostics_open = false; }
                        }
                        if ui.small_button(egui::RichText::new("DIAG").monospace().size(8.0).color(egui::Color32::from_rgb(176, 190, 213))).clicked() {
                            diagnostics_open = !diagnostics_open;
                            if diagnostics_open { index_open = false; }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(format!("{:02} NODES", environments.len())).monospace().size(6.7).color(MUTED));
                        });
                    });
                });
        });

    let mut launch = None;
    let mut index_selection = None;
    if index_open {
        let frame = egui::Frame::new()
            .fill(PANEL_BG)
            .stroke(egui::Stroke::new(1.0_f32, PANEL_EDGE))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(13));
        egui::Window::new("ENVIRONMENT INDEX  //  DIRECTORY")
            .id(egui::Id::new("nexus_environment_index_window"))
            .open(&mut index_open)
            .default_pos(egui::pos2((screen.right() - 548.0).max(screen.left() + 16.0), screen.top() + 142.0))
            .default_size(egui::vec2(520.0_f32.min(screen.width() - 32.0).max(310.0), 590.0_f32.min(screen.height() - 170.0).max(300.0)))
            .resizable(true)
            .collapsible(false)
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{:02} ENVIRONMENT NODES", environments.len())).monospace().size(8.0).color(CYAN));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new("SELECT A NODE TO ENTER").monospace().size(7.0).color(MUTED));
                    });
                });
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut index_query)
                        .hint_text("SEARCH NAME OR DESCRIPTION...")
                        .font(egui::FontId::monospace(9.0))
                        .desired_width(ui.available_width()),
                );
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    for filter in ["ALL", "STABLE", "UNSTABLE", "RESTRICTED"] {
                        let selected = index_filter == filter;
                        let color = if selected { CYAN } else { MUTED };
                        if ui.selectable_label(selected, egui::RichText::new(filter).monospace().size(7.0).color(color)).clicked() {
                            index_filter = filter.to_owned();
                        }
                    }
                });
                ui.separator();

                let query = index_query.trim().to_ascii_lowercase();
                let visible: Vec<AnimationKind> = environments.iter().copied().filter(|kind| {
                    let (status, _) = classification(*kind);
                    let class_match = index_filter == "ALL" || index_filter == status;
                    let text_match = query.is_empty()
                        || kind.name().to_ascii_lowercase().contains(&query)
                        || kind.description().to_ascii_lowercase().contains(&query);
                    class_match && text_match
                }).collect();
                let visible_count = visible.len();

                ui.label(egui::RichText::new(format!("{:02} / {:02} MATCHING", visible_count, environments.len())).monospace().size(7.0).color(MUTED));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for kind in visible {
                        let (status, color) = classification(kind);
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgba_unmultiplied(17, 26, 38, 185))
                            .stroke(egui::Stroke::new(0.55_f32, egui::Color32::from_rgb(31, 49, 65)))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let button_width = (ui.available_width() - 105.0).max(120.0);
                                    if ui.add_sized(
                                        egui::vec2(button_width, 23.0),
                                        egui::Button::new(egui::RichText::new(kind.name()).monospace().size(9.0).strong().color(TEXT))
                                            .fill(egui::Color32::from_rgb(11, 19, 29))
                                            .stroke(egui::Stroke::new(0.5_f32, PANEL_EDGE)),
                                    ).clicked() {
                                        index_selection = Some(kind);
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new(status).monospace().size(6.5).strong().color(color));
                                    });
                                });
                                ui.label(egui::RichText::new(kind.description()).size(7.5).color(MUTED));
                            });
                        ui.add_space(4.0);
                    }
                    if visible_count == 0 {
                        ui.add_space(18.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("NO MATCHING NODES").monospace().size(10.0).color(MUTED));
                        });
                    }
                });
            });
    }
    if let Some(kind) = index_selection {
        index_open = false;
        launch = Some(kind);
    }

    if diagnostics_open {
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
            .open(&mut diagnostics_open)
            .default_pos(egui::pos2((screen.center().x - 310.0).max(screen.left() + 12.0), (screen.center().y - 235.0).max(screen.top() + 12.0)))
            .default_size(egui::vec2(620.0_f32.min(screen.width() - 24.0).max(300.0), 470.0_f32.min(screen.height() - 24.0).max(300.0)))
            .resizable(true)
            .collapsible(false)
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("NEXUS RUNTIME / READ-ONLY SNAPSHOT").monospace().size(8.0).color(CYAN));
                    ui.label(egui::RichText::new(format!("UPTIME {session}")).monospace().size(7.0).color(MUTED));
                });
                ui.add_space(9.0);
                egui::Grid::new("nexus_diagnostics_metrics")
                    .num_columns(2)
                    .spacing(egui::vec2(10.0, 9.0))
                    .show(ui, |ui| {
                        metric(ui, "UI FRAME RATE", &format!("{fps:.0} FPS"), &format!("{frame_ms:.2} ms per frame"), if fps >= 45.0 { CYAN } else { egui::Color32::from_rgb(238, 174, 103) });
                        metric(ui, "VIEWPORT", &format!("{:.0} × {:.0}", viewport.x, viewport.y), "Logical window points", TEXT);
                        ui.end_row();
                        metric(ui, "ENVIRONMENT NODES", &format!("{:02}", environments.len()), "Accessible in this library session", CYAN);
                        metric(ui, "AUDIO ENGINE", if audio_available { "AVAILABLE" } else { "UNAVAILABLE" }, "Audio initialization state", if audio_available { egui::Color32::from_rgb(124, 204, 157) } else { MUTED });
                        ui.end_row();
                        metric(ui, "LIVE PREVIEW", if preview_enabled { "ENABLED" } else { "DISABLED" }, "Library card animations", if preview_enabled { CYAN } else { MUTED });
                        metric(ui, "CARMINE GPU PATH", if carmine_gpu_enabled { "ENABLED" } else { "DISABLED" }, "Carmine Eye renderer setting", if carmine_gpu_enabled { CYAN } else { MUTED });
                        ui.end_row();
                    });
                ui.add_space(9.0);
                ui.separator();
                ui.label(egui::RichText::new("ACCESS / CONTENT STATE").monospace().size(8.0).strong().color(TEXT));
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    state_chip(ui, "MATRIX ARCHIVE", if matrix_hack_unlocked { "UNLOCKED" } else { "LOCKED" }, matrix_hack_unlocked);
                    state_chip(ui, "RECOVERED RECORDS", &format!("{archive_records_unlocked}/5"), archive_records_unlocked > 0);
                    state_chip(ui, "nexusOS", if nexus_os_unlocked { "AVAILABLE" } else { "NOT UNLOCKED" }, nexus_os_unlocked);
                });
                ui.add_space(9.0);
                ui.label(egui::RichText::new("DIAGNOSTIC NOTE").monospace().size(7.0).color(MUTED));
                ui.label(egui::RichText::new("Values are read from the running application. CPU load, network activity, and hardware temperatures are not available here.").size(8.0).color(MUTED));
            });
    }

    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_environment_index_open"), index_open);
        data.insert_temp(egui::Id::new("nexus_system_diagnostics_open"), diagnostics_open);
        data.insert_temp(egui::Id::new("nexus_environment_index_query"), index_query);
        data.insert_temp(egui::Id::new("nexus_environment_index_filter"), index_filter);
    });

    launch
}

fn classification(kind: AnimationKind) -> (&'static str, egui::Color32) {
    use AnimationKind::*;
    match kind {
        Cityfall | DeadChannel | Flood | LiminalArchive | TrainStation | TheLongHour =>
            ("UNSTABLE", egui::Color32::from_rgb(238, 177, 105)),
        Origin | CarmineEye | Ton618 | FairyFountain | SunkenCathedral =>
            ("RESTRICTED", egui::Color32::from_rgb(239, 107, 121)),
        _ => ("STABLE", CYAN),
    }
}

fn metric(ui: &mut egui::Ui, label: &str, value: &str, detail: &str, accent: egui::Color32) {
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
