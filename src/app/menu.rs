use crate::animations::AnimationKind;
use crate::audio::AudioEngine;
use eframe::egui;

const BG: egui::Color32 = egui::Color32::from_rgb(7, 10, 15);
const CYAN: egui::Color32 = egui::Color32::from_rgb(65, 220, 255);
const TEXT: egui::Color32 = egui::Color32::from_rgb(225, 238, 245);
const MUTED: egui::Color32 = egui::Color32::from_rgb(105, 130, 145);

pub fn show(
    ui: &mut egui::Ui,
    audio: Option<&mut AudioEngine>,
) -> Option<AnimationKind> {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|i| i.time) as f32;

    ctx.request_repaint();

    let screen = ui.max_rect();
    let painter = ui.painter_at(screen);

    // Background
    painter.rect_filled(screen, 0.0, BG);

    // Moving grid
    let grid_spacing = 42.0;
    let offset = (time * 9.0) % grid_spacing;

    let mut x = screen.left() - grid_spacing + offset;
    while x < screen.right() {
        painter.line_segment(
            [
                egui::pos2(x, screen.top()),
                egui::pos2(x, screen.bottom()),
            ],
            egui::Stroke::new(
                0.5_f32,
                egui::Color32::from_rgba_unmultiplied(35, 115, 145, 22),
            ),
        );
        x += grid_spacing;
    }

    let mut y = screen.top() - grid_spacing + offset;
    while y < screen.bottom() {
        painter.line_segment(
            [
                egui::pos2(screen.left(), y),
                egui::pos2(screen.right(), y),
            ],
            egui::Stroke::new(
                0.5_f32,
                egui::Color32::from_rgba_unmultiplied(35, 115, 145, 22),
            ),
        );
        y += grid_spacing;
    }

    // Floating particles
    for i in 0..32 {
        let seed = i as f32;

        let px = screen.left()
            + ((seed * 83.7 + time * (8.0 + seed % 5.0))
                % screen.width().max(1.0));

        let py = screen.top()
            + ((seed * 47.3 + time * (5.0 + seed % 4.0))
                % screen.height().max(1.0));

        let pulse =
            ((time * 1.5 + seed).sin() * 0.5 + 0.5) * 0.6 + 0.4;

        painter.circle_filled(
            egui::pos2(px, py),
            1.0 + pulse,
            egui::Color32::from_rgba_unmultiplied(
                70, 205, 255, (pulse * 100.0) as u8,
            ),
        );
    }

    // Scanning line
    let scan_y =
        screen.top() + (time * 65.0) % screen.height().max(1.0);

    painter.line_segment(
        [
            egui::pos2(screen.left(), scan_y),
            egui::pos2(screen.right(), scan_y),
        ],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(55, 190, 255, 30),
        ),
    );

    let mut selected = None;

    // Library content
    ui.allocate_ui_with_layout(
        screen.size(),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            let kinds = [
                AnimationKind::Matrix,
                AnimationKind::Fire,
                AnimationKind::Waves,
                AnimationKind::Plasma,
                AnimationKind::Christmas,
                AnimationKind::Aurora,
                AnimationKind::Nebula,
                AnimationKind::Starfall,
                AnimationKind::Hollow,
            ];

            // Calculate total content height for vertical centering
            let columns = if ui.available_width() >= 650.0 {
                2
            } else {
                1
            };

            let rows = kinds.len().div_ceil(columns);
            let card_height = 126.0;
            let row_gap = 18.0;
            let cards_height =
                rows as f32 * card_height + (rows - 1) as f32 * row_gap;

            let content_height = 230.0 + cards_height + 80.0;
            let top_space =
                ((ui.available_height() - content_height) / 2.0).max(20.0);

            ui.add_space(top_space);

            // Header
            ui.label(
                egui::RichText::new("N E X U S")
                    .size(15.0)
                    .color(CYAN)
                    .strong(),
            );

            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("ANIMATION LIBRARY")
                    .size(30.0)
                    .color(TEXT)
                    .strong(),
            );

            ui.add_space(9.0);

            ui.label(
                egui::RichText::new(
                    "S E L E C T  A N  E N V I R O N M E N T  T O  I N I T I A L I Z E",
                )
                .size(11.0)
                .color(MUTED),
            );

            ui.add_space(24.0);

            // Responsive card grid
            let available_width = ui.available_width();
            let columns = if available_width >= 650.0 { 2 } else { 1 };

            let card_width = (
                (available_width.min(760.0) - (columns - 1) as f32 * 18.0)
                    / columns as f32
            )
                .clamp(240.0, 350.0);

            let grid_width =
                columns as f32 * card_width + (columns - 1) as f32 * 18.0;

            ui.horizontal(|ui| {
                ui.add_space(
                    ((available_width - grid_width) / 2.0).max(0.0),
                );

                egui::Grid::new("nexus_library_grid")
                    .num_columns(columns)
                    .spacing(egui::vec2(18.0, 18.0))
                    .show(ui, |ui| {
                        for (index, kind) in kinds.iter().enumerate() {
                            if let Some(result) = animation_card(
                                ui,
                                *kind,
                                index,
                                card_width,
                                time,
                            ) {
                                selected = Some(result);
                            }

                            if (index + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });

            ui.add_space(28.0);
            
            // NEXUS AUDIO CONTROL PANEL
            ui.add_space(20.0);

            if let Some(audio) = audio {
                let available_width = ui.available_width();
                let panel_width = available_width.min(420.0).max(0.0);
                let inner_width = (panel_width - 32.0).max(0.0);
            
                // A full-width layout area keeps the panel centered
                // without manually calculating horizontal spacer sizes.
                ui.allocate_ui_with_layout(
                    egui::vec2(available_width, 175.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgb(10, 19, 29))
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                egui::Color32::from_rgb(35, 105, 130),
                            ))
                            .corner_radius(12)
                            .inner_margin(16.0)
                            .show(ui, |ui| {
                                ui.set_width(inner_width);
                            
                                // Header
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("◈")
                                            .size(20.0)
                                            .color(CYAN),
                                    );
                                
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("AUDIO CONTROL")
                                                .size(12.0)
                                                .strong()
                                                .color(TEXT),
                                        );
                                    
                                        ui.label(
                                            egui::RichText::new("OUTPUT CONFIGURATION")
                                                .size(8.0)
                                                .color(MUTED),
                                        );
                                    });
                                });
                            
                                ui.add_space(13.0);
                            
                                // Volume heading
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("MASTER VOLUME")
                                            .size(10.0)
                                            .strong()
                                            .color(CYAN),
                                    );
                                
                                    ui.with_layout(
                                        egui::Layout::right_to_left(
                                            egui::Align::Center,
                                        ),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(
                                                    format!("{:.0}%", audio.volume() * 100.0)
                                                )
                                                .size(16.0)
                                                .strong()
                                                .color(TEXT),
                                            );
                                        },
                                    );
                                });
                            
                                // Volume slider
                                let mut volume = audio.volume();
                            
                                let slider = egui::Slider::new(
                                    &mut volume,
                                    0.0..=1.0,
                                )
                                .show_value(false);
                            
                                if ui.add_sized(
                                    [ui.available_width(), 22.0],
                                    slider,
                                ).changed() {
                                    audio.set_volume(volume);
                                }
                            
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(5.0);
                            
                                // Muffled audio toggle
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("MUFFLED AUDIO")
                                                .size(10.0)
                                                .strong()
                                                .color(TEXT),
                                        );
                                    
                                        ui.label(
                                            egui::RichText::new("Low-pass filter")
                                                .size(8.0)
                                                .color(MUTED),
                                        );
                                    });
                                
                                    ui.with_layout(
                                        egui::Layout::right_to_left(
                                            egui::Align::Center,
                                        ),
                                        |ui| {
                                            let mut muffled = audio.muffled();
                                        
                                            if ui.checkbox(&mut muffled, "").changed() {
                                                audio.set_muffled(muffled);
                                            }
                                        },
                                    );
                                });
                            });
                    },
                );
            }

            ui.add_space(12.0);


            ui.label(
                egui::RichText::new(
                    "NEXUS // ASCII VISUALIZATION ENGINE",
                )
                .size(9.0)
                .color(egui::Color32::from_rgb(65, 85, 100)),
            );
        },
    );

    selected
}

fn animation_card(
    ui: &mut egui::Ui,
    kind: AnimationKind,
    index: usize,
    width: f32,
    time: f32,
) -> Option<AnimationKind> {
    let size = egui::vec2(width, 126.0);

    let (rect, response) =
        ui.allocate_exact_size(size, egui::Sense::click());

    let ctx = ui.ctx();

    let hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_hover", index)),
        if response.hovered() { 1.0 } else { 0.0 },
        0.18,
    );

    let accent = match kind {
        AnimationKind::Matrix =>
            egui::Color32::from_rgb(65, 255, 145),
        AnimationKind::Fire =>
            egui::Color32::from_rgb(255, 145, 65),
        AnimationKind::Waves =>
            egui::Color32::from_rgb(65, 190, 255),
        AnimationKind::Plasma =>
            egui::Color32::from_rgb(190, 105, 255),
        AnimationKind::Christmas =>
            egui::Color32::from_rgb(100, 220, 180),
        AnimationKind::Aurora =>
            egui::Color32::from_rgb(90, 235, 190),
        AnimationKind::Starfall =>
            egui::Color32::from_rgb(105, 155, 255),
        AnimationKind::Nebula =>
            egui::Color32::from_rgb(185, 95, 255),
        AnimationKind::Hollow =>
            egui::Color32::from_rgb(117, 117, 139),
    };

    let painter = ui.painter();

    // Card glow
    if hover > 0.01 {
        painter.rect_filled(
            rect.expand(2.0 + hover * 3.0),
            9.0,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(),
                accent.g(),
                accent.b(),
                (hover * 28.0) as u8,
            ),
        );
    }

    // Card background
    painter.rect_filled(
        rect,
        8.0,
        egui::Color32::from_rgb(
            13 + (hover * 5.0) as u8,
            20 + (hover * 6.0) as u8,
            29 + (hover * 8.0) as u8,
        ),
    );

    // Border
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(
            1.0 + hover,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(),
                accent.g(),
                accent.b(),
                (65.0 + hover * 150.0) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );

    // Animated accent line
    let line_width = rect.width() * (0.25 + hover * 0.75);
    let line_x = rect.left() + (rect.width() - line_width) * 0.5;

    painter.line_segment(
        [
            egui::pos2(line_x, rect.top()),
            egui::pos2(line_x + line_width, rect.top()),
        ],
        egui::Stroke::new(2.0_f32, accent),
    );

    // Pulsing indicator
    let indicator =
        (time * 2.0 + index as f32).sin() * 0.5 + 0.5;

    painter.circle_filled(
        rect.right_top() + egui::vec2(-20.0, 20.0),
        3.0 + indicator * 1.5,
        accent,
    );

    // Card text
    painter.text(
        rect.left_top() + egui::vec2(19.0, 32.0),
        egui::Align2::LEFT_CENTER,
        format!("{:02} // MODULE", index + 1),
        egui::FontId::monospace(9.0),
        MUTED,
    );

    painter.text(
        rect.left_top() + egui::vec2(19.0, 61.0),
        egui::Align2::LEFT_CENTER,
        kind.name(),
        egui::FontId::proportional(20.0),
        TEXT,
    );

    painter.text(
        rect.left_bottom() + egui::vec2(19.0, -22.0),
        egui::Align2::LEFT_CENTER,
        kind.description(),
        egui::FontId::proportional(11.0),
        MUTED,
    );

    if response.hovered() {
        ctx.request_repaint();
    }

    if response.clicked() {
        Some(kind)
    } else {
        None
    }
}
