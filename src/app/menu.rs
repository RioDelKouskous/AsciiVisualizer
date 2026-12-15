use crate::animations::AnimationKind;
use crate::audio::AudioEngine;
use eframe::egui;

const BG: egui::Color32 = egui::Color32::from_rgb(7, 10, 15);
const CYAN: egui::Color32 = egui::Color32::from_rgb(65, 220, 255);
const TEXT: egui::Color32 = egui::Color32::from_rgb(225, 238, 245);
const MUTED: egui::Color32 = egui::Color32::from_rgb(105, 130, 145);

const PAGE_SIZE: usize = 10;
const CARD_HEIGHT: f32 = 140.0;
const CARD_GAP: f32 = 18.0;
const PAGE_TRANSITION_DURATION: f32 = 0.42;
const PAGE_TRANSITION_DISTANCE: f32 = 42.0;

// (start_time, direction, target_page, page_switched)
type PageTransition = (f32, f32, usize, bool);

pub fn show(
    ui: &mut egui::Ui,
    mut audio: Option<&mut AudioEngine>,
) -> Option<AnimationKind> {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|i| i.time) as f32;

    let mut current_page = ctx.data(|data| {
        data.get_temp::<usize>(egui::Id::new("nexus_library_page"))
            .unwrap_or(0)
    });

    // Keep the transition state in egui memory so it survives between frames.
    let mut transition_state = ctx.data(|data| {
        data.get_temp::<Option<PageTransition>>(egui::Id::new(
            "nexus_page_transition",
        ))
        .unwrap_or(None)
    });

    // A requested page change is committed after this frame has finished drawing.
    let mut requested_page: Option<(usize, f32)> = None;

    let screen = ui.max_rect();
    let painter = ui.painter_at(screen);

    // Background
    painter.rect_filled(screen, 0.0, BG);

    // Moving grid
    let grid_spacing = 42.0;
    let grid_offset = (time * 9.0) % grid_spacing;

    let mut x = screen.left() - grid_spacing + grid_offset;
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

    let mut y = screen.top() - grid_spacing + grid_offset;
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

        let pulse = ((time * 1.5 + seed).sin() * 0.5 + 0.5) * 0.6 + 0.4;

        painter.circle_filled(
            egui::pos2(px, py),
            1.0 + pulse,
            egui::Color32::from_rgba_unmultiplied(
                70,
                205,
                255,
                (pulse * 100.0) as u8,
            ),
        );
    }

    // Scanning line
    let scan_y = screen.top() + (time * 65.0) % screen.height().max(1.0);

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
                AnimationKind::Singularity,
                AnimationKind::Solstice,
                AnimationKind::Abyss,
                AnimationKind::Metropolis,
                AnimationKind::Tempest,
                AnimationKind::Reach,
                AnimationKind::Bloom,
                AnimationKind::Yokai,
                AnimationKind::Rooftops,
                AnimationKind::Amethyst,
            ];

            let page_count = kinds.len().div_ceil(PAGE_SIZE).max(1);
            current_page = current_page.min(page_count - 1);

            // Work out which half of the transition is being displayed.
            let mut card_opacity = 1.0;
            let mut card_offset = 0.0;
            let mut page_is_animating = false;

            if let Some((start_time, direction, target_page, mut page_switched)) =
                transition_state
            {
                let progress = ((time - start_time) / PAGE_TRANSITION_DURATION)
                    .clamp(0.0, 1.0);

                if progress >= 1.0 {
                    current_page = target_page.min(page_count - 1);
                    transition_state = None;
                } else {
                    page_is_animating = true;

                    if progress < 0.5 {
                        // First half: slide and fade the current page out.
                        let phase = (progress * 2.0).clamp(0.0, 1.0);
                        let eased = phase * phase * (3.0 - 2.0 * phase);

                        card_opacity = 1.0 - eased;
                        card_offset = -direction * eased * PAGE_TRANSITION_DISTANCE;
                    } else {
                        // Midpoint: switch to the destination page once.
                        if !page_switched {
                            current_page = target_page.min(page_count - 1);
                            page_switched = true;
                        }

                        // Second half: slide and fade the destination page in.
                        let phase = ((progress - 0.5) * 2.0).clamp(0.0, 1.0);
                        let eased = phase * phase * (3.0 - 2.0 * phase);

                        card_opacity = eased;
                        card_offset = direction
                            * (1.0 - eased)
                            * PAGE_TRANSITION_DISTANCE;
                    }

                    transition_state = Some((
                        start_time,
                        direction,
                        target_page,
                        page_switched,
                    ));

                    ui.ctx().request_repaint();
                }
            }

            let start = current_page * PAGE_SIZE;
            let end = (start + PAGE_SIZE).min(kinds.len());
            let visible_kinds = &kinds[start..end];

            // Responsive columns.
            let columns = if ui.available_width() >= 650.0 {
                2
            } else {
                1
            };

            // Always reserve space for a FULL page of cards.
            let rows = PAGE_SIZE.div_ceil(columns);

            let cards_height =
                rows as f32 * CARD_HEIGHT + (rows - 1) as f32 * CARD_GAP;

            // Fixed content height prevents page jumping.
            let content_height = 230.0 + cards_height + 150.0;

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

            // Responsive card grid.
            let available_width = ui.available_width();

            let card_width = ((available_width.min(760.0)
                - (columns - 1) as f32 * CARD_GAP)
                / columns as f32)
                .clamp(240.0, 350.0);

            let grid_width =
                columns as f32 * card_width + (columns - 1) as f32 * CARD_GAP;

            ui.horizontal(|ui| {
                ui.add_space(((available_width - grid_width) / 2.0).max(0.0));

                egui::Grid::new("nexus_library_grid")
                    .num_columns(columns)
                    .spacing(egui::vec2(CARD_GAP, CARD_GAP))
                    .show(ui, |ui| {
                        // Always draw PAGE_SIZE slots.
                        for slot in 0..PAGE_SIZE {
                            if let Some(kind) = visible_kinds.get(slot) {
                                let index = start + slot;

                                if let Some(result) = animation_card(
                                    ui,
                                    *kind,
                                    index,
                                    card_width,
                                    time,
                                    card_opacity,
                                    card_offset,
                                    !page_is_animating,
                                    audio.as_deref_mut(),
                                ) {
                                    selected = Some(result);
                                }
                            } else {
                                // Empty placeholder keeps the grid dimensions fixed.
                                ui.allocate_exact_size(
                                    egui::vec2(card_width, CARD_HEIGHT),
                                    egui::Sense::hover(),
                                );
                            }

                            if (slot + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });

            // LIBRARY PAGE SWITCHER
            ui.add_space(8.0);

            let navigation_width = ui.available_width();
            const NAV_GROUP_WIDTH: f32 = 176.0;

            ui.allocate_ui_with_layout(
                egui::vec2(navigation_width, 42.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(navigation_width);

                    ui.horizontal(|ui| {
                        ui.add_space(
                            ((navigation_width - NAV_GROUP_WIDTH) * 0.5).max(0.0),
                        );

                        let has_previous = current_page > 0 && !page_is_animating;
                        let has_next =
                            current_page + 1 < page_count && !page_is_animating;

                        if page_arrow(ui, true, has_previous) {
                            requested_page = Some((current_page - 1, -1.0));
                        }

                        ui.add_space(12.0);

                        // Fixed-width indicator keeps the page number centered.
                        let (indicator_rect, _) = ui.allocate_exact_size(
                            egui::vec2(76.0, 34.0),
                            egui::Sense::hover(),
                        );

                        ui.painter().text(
                            indicator_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{:02}  /  {:02}", current_page + 1, page_count),
                            egui::FontId::monospace(13.0),
                            TEXT,
                        );

                        ui.add_space(12.0);

                        if page_arrow(ui, false, has_next) {
                            requested_page = Some((current_page + 1, 1.0));
                        }
                    });
                },
            );

            ui.add_space(28.0);

            // NEXUS AUDIO CONTROL PANEL
            ui.add_space(20.0);

            if let Some(audio) = audio.as_deref_mut() {
                let available_width = ui.available_width();
                let panel_width = available_width.min(420.0).max(0.0);
                let inner_width = (panel_width - 32.0).max(0.0);

                ui.allocate_ui_with_layout(
                    egui::vec2(available_width, 174.0),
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

                                // Audio panel header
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

                                ui.add_space(11.0);

                                // Master volume
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("MASTER VOLUME")
                                            .size(10.0)
                                            .strong()
                                            .color(CYAN),
                                    );

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{:.0}%",
                                                    audio.volume() * 100.0
                                                ))
                                                .size(16.0)
                                                .strong()
                                                .color(TEXT),
                                            );
                                        },
                                    );
                                });

                                let mut volume = audio.volume();
                                let slider = egui::Slider::new(&mut volume, 0.0..=1.0)
                                    .show_value(false);
                                if ui
                                    .add_sized([ui.available_width(), 22.0], slider)
                                    .changed()
                                {
                                    audio.set_volume(volume);
                                }

                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(5.0);

                                // Global sound-effects switch. Per-environment
                                // music filtering is now controlled on each card.
                                let sfx_enabled = audio.sfx_enabled();
                                if sound_effects_control(ui, sfx_enabled) {
                                    audio.set_sfx_enabled(!sfx_enabled);
                                }
                            });
                    },
                );
            }

            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("NEXUS // ASCII VISUALIZATION ENGINE")
                    .size(9.0)
                    .color(egui::Color32::from_rgb(65, 85, 100)),
            );
        },
    );

    // Start a requested page transition after this frame's content has been drawn.
    if let Some((target_page, direction)) = requested_page {
        transition_state = Some((time, direction, target_page, false));
    }

    // Save page selection and transition state for the next frame.
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_library_page"), current_page);
        data.insert_temp(
            egui::Id::new("nexus_page_transition"),
            transition_state,
        );
    });

    selected
}

fn page_arrow(ui: &mut egui::Ui, left: bool, enabled: bool) -> bool {
    let size = egui::vec2(38.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let ctx = ui.ctx();

    let hover = ctx.animate_value_with_time(
        egui::Id::new(if left {
            "nexus_previous_hover"
        } else {
            "nexus_next_hover"
        }),
        if enabled && response.hovered() { 1.0 } else { 0.0 },
        0.16,
    );

    let painter = ui.painter();

    let background = if enabled {
        egui::Color32::from_rgb(
            12 + (hover * 8.0) as u8,
            24 + (hover * 18.0) as u8,
            35 + (hover * 22.0) as u8,
        )
    } else {
        egui::Color32::from_rgb(9, 14, 20)
    };

    painter.rect_filled(rect, 7.0, background);

    let border_alpha = if enabled {
        (55.0 + hover * 160.0) as u8
    } else {
        25
    };

    painter.rect_stroke(
        rect,
        7.0,
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(
                CYAN.r(),
                CYAN.g(),
                CYAN.b(),
                border_alpha,
            ),
        ),
        egui::StrokeKind::Outside,
    );

    let arrow_color = if enabled {
        egui::Color32::from_rgb(
            120 + (hover * 100.0) as u8,
            205 + (hover * 40.0) as u8,
            225 + (hover * 30.0) as u8,
        )
    } else {
        egui::Color32::from_rgb(55, 70, 80)
    };

    painter.text(
        rect.center() + egui::vec2(0.0, -2.0),
        egui::Align2::CENTER_CENTER,
        if left { "‹" } else { "›" },
        egui::FontId::proportional(30.0),
        arrow_color,
    );

    if response.hovered() && enabled {
        ctx.request_repaint();
    }

    enabled && response.clicked()
}

fn fade_color(color: egui::Color32, opacity: f32) -> egui::Color32 {
    let alpha = (color.a() as f32 * opacity.clamp(0.0, 1.0)) as u8;

    egui::Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        alpha,
    )
}

fn environment_key(kind: AnimationKind) -> &'static str {
    match kind {
        AnimationKind::Matrix => "matrix",
        AnimationKind::Fire => "fire",
        AnimationKind::Waves => "waves",
        AnimationKind::Plasma => "plasma",
        AnimationKind::Christmas => "christmas",
        AnimationKind::Aurora => "aurora",
        AnimationKind::Nebula => "nebula",
        AnimationKind::Starfall => "starfall",
        AnimationKind::Hollow => "hollow",
        AnimationKind::Singularity => "singularity",
        AnimationKind::Solstice => "solstice",
        AnimationKind::Abyss => "abyss",
        AnimationKind::Metropolis => "metropolis",
        AnimationKind::Tempest => "tempest",
        AnimationKind::Reach => "reach",
        AnimationKind::Bloom => "bloom",
        AnimationKind::Yokai => "yokai",
        AnimationKind::Rooftops => "rooftops",
        AnimationKind::Amethyst => "amethyst",
    }
}

/// Global SFX checkbox with a compact animated hover treatment.
fn sound_effects_control(ui: &mut egui::Ui, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 34.0),
        egui::Sense::click(),
    );
    let ctx = ui.ctx();
    let hover = ctx.animate_value_with_time(
        egui::Id::new("nexus_sfx_toggle_hover"),
        if response.hovered() { 1.0 } else { 0.0 },
        0.16,
    );
    let painter = ui.painter();

    let background = egui::Color32::from_rgb(
        13 + (hover * 5.0) as u8,
        25 + (hover * 8.0) as u8,
        36 + (hover * 10.0) as u8,
    );
    painter.rect_filled(rect.shrink(1.0), 7.0, background);

    painter.text(
        rect.left_center() + egui::vec2(9.0, -5.0),
        egui::Align2::LEFT_CENTER,
        "SOUND EFFECTS",
        egui::FontId::proportional(10.0),
        TEXT,
    );
    painter.text(
        rect.left_center() + egui::vec2(9.0, 8.0),
        egui::Align2::LEFT_CENTER,
        "THUNDER + FUTURE ENVIRONMENT AUDIO",
        egui::FontId::monospace(7.5),
        MUTED,
    );

    let box_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 19.0, rect.center().y),
        egui::vec2(16.0, 16.0),
    );
    paint_checkmark(painter, box_rect, enabled, CYAN, 1.0, hover);

    if response.hovered() {
        ctx.request_repaint();
    }
    response.clicked()
}

fn paint_checkmark(
    painter: &egui::Painter,
    rect: egui::Rect,
    checked: bool,
    accent: egui::Color32,
    opacity: f32,
    hover: f32,
) {
    let fill = if checked {
        egui::Color32::from_rgba_unmultiplied(
            accent.r(), accent.g(), accent.b(), (95.0 * opacity) as u8,
        )
    } else {
        egui::Color32::from_rgba_unmultiplied(5, 11, 18, (220.0 * opacity) as u8)
    };
    painter.rect_filled(rect, 4.0, fill);
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(),
                ((90.0 + hover * 130.0) * opacity) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );

    if checked {
        let a = rect.left_top() + egui::vec2(3.5, 8.0);
        let b = rect.left_top() + egui::vec2(6.5, 11.0);
        let c = rect.left_top() + egui::vec2(12.5, 4.5);
        painter.line_segment(
            [a, b],
            egui::Stroke::new(1.8, fade_color(accent, opacity)),
        );
        painter.line_segment(
            [b, c],
            egui::Stroke::new(1.8, fade_color(accent, opacity)),
        );
    }
}

fn animation_card(
    ui: &mut egui::Ui,
    kind: AnimationKind,
    index: usize,
    width: f32,
    time: f32,
    opacity: f32,
    horizontal_offset: f32,
    interactive: bool,
    mut audio: Option<&mut AudioEngine>,
) -> Option<AnimationKind> {
    let size = egui::vec2(width, CARD_HEIGHT);
    let (rect, card_response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let ctx = ui.ctx();
    let opacity = opacity.clamp(0.0, 1.0);

    let hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_hover", index)),
        if interactive && card_response.hovered() { 1.0 } else { 0.0 },
        0.18,
    );

    let accent = match kind {
        AnimationKind::Matrix => egui::Color32::from_rgb(65, 255, 145),
        AnimationKind::Fire => egui::Color32::from_rgb(255, 145, 65),
        AnimationKind::Waves => egui::Color32::from_rgb(65, 190, 255),
        AnimationKind::Plasma => egui::Color32::from_rgb(190, 105, 255),
        AnimationKind::Christmas => egui::Color32::from_rgb(100, 220, 180),
        AnimationKind::Aurora => egui::Color32::from_rgb(90, 235, 190),
        AnimationKind::Starfall => egui::Color32::from_rgb(105, 155, 255),
        AnimationKind::Nebula => egui::Color32::from_rgb(185, 95, 255),
        AnimationKind::Hollow => egui::Color32::from_rgb(117, 117, 139),
        AnimationKind::Singularity => egui::Color32::from_rgb(245, 139, 5),
        AnimationKind::Solstice => egui::Color32::from_rgb(255, 215, 0),
        AnimationKind::Abyss => egui::Color32::from_rgb(88, 60, 247),
        AnimationKind::Metropolis => egui::Color32::from_rgb(166, 166, 188),
        AnimationKind::Tempest => egui::Color32::from_rgb(214, 180, 128),
        AnimationKind::Reach => egui::Color32::from_rgb(255, 65, 65),
        AnimationKind::Bloom => egui::Color32::from_rgb(210, 125, 225),
        AnimationKind::Yokai => egui::Color32::from_rgb(181, 78, 120),
        AnimationKind::Rooftops => egui::Color32::from_rgb(173, 151, 118),
        AnimationKind::Amethyst => egui::Color32::from_rgb(240, 125, 225),
    };

    let visual_rect = rect.translate(egui::vec2(horizontal_offset, 0.0));
    let painter = ui.painter();

    // Soft accent halo grows with hover; the border and top rail respond too.
    if hover > 0.01 {
        let glow = egui::Color32::from_rgba_unmultiplied(
            accent.r(), accent.g(), accent.b(), (hover * 32.0) as u8,
        );
        painter.rect_filled(
            visual_rect.expand(3.0 + hover * 4.0),
            10.0,
            fade_color(glow, opacity),
        );
    }

    let background = egui::Color32::from_rgb(
        13 + (hover * 6.0) as u8,
        20 + (hover * 7.0) as u8,
        29 + (hover * 10.0) as u8,
    );
    painter.rect_filled(visual_rect, 8.0, fade_color(background, opacity));
    painter.rect_stroke(
        visual_rect,
        8.0,
        egui::Stroke::new(
            1.0 + hover * 0.8,
            fade_color(
                egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), (65.0 + hover * 155.0) as u8,
                ),
                opacity,
            ),
        ),
        egui::StrokeKind::Outside,
    );

    let line_width = visual_rect.width() * (0.25 + hover * 0.75);
    let line_x = visual_rect.left() + (visual_rect.width() - line_width) * 0.5;
    painter.line_segment(
        [
            egui::pos2(line_x, visual_rect.top()),
            egui::pos2(line_x + line_width, visual_rect.top()),
        ],
        egui::Stroke::new(2.0 + hover * 0.7, fade_color(accent, opacity)),
    );

    let indicator = (time * 2.0 + index as f32).sin() * 0.5 + 0.5;
    painter.circle_filled(
        visual_rect.right_top() + egui::vec2(-20.0, 20.0),
        3.0 + indicator * 1.5 + hover,
        fade_color(accent, opacity),
    );

    painter.text(
        visual_rect.left_top() + egui::vec2(19.0, 30.0),
        egui::Align2::LEFT_CENTER,
        format!("{:02} // MODULE", index + 1),
        egui::FontId::monospace(9.0),
        fade_color(MUTED, opacity),
    );
    painter.text(
        visual_rect.left_top() + egui::vec2(19.0, 59.0),
        egui::Align2::LEFT_CENTER,
        kind.name(),
        egui::FontId::proportional(20.0),
        fade_color(TEXT, opacity),
    );
    painter.text(
        visual_rect.left_bottom() + egui::vec2(19.0, -42.0),
        egui::Align2::LEFT_CENTER,
        kind.description(),
        egui::FontId::proportional(11.0),
        fade_color(MUTED, opacity),
    );

    // Per-environment muffled checkbox. The hit rectangle is separate from
    // the card's launch regions, so changing a filter never launches a module.
    let key = environment_key(kind);
    let muffled = audio
        .as_deref()
        .map(|engine| engine.environment_muffled(key))
        .unwrap_or(true);
    let control_rect = egui::Rect::from_min_size(
        egui::pos2(visual_rect.right() - 111.0, visual_rect.bottom() - 30.0),
        egui::vec2(102.0, 22.0),
    );
    let control_enabled = interactive && audio.is_some();
    let control_response = ui.interact(
        control_rect,
        egui::Id::new(("nexus_environment_muffled", index)),
        if control_enabled { egui::Sense::click() } else { egui::Sense::hover() },
    );
    let control_hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_environment_muffled_hover", index)),
        if control_response.hovered() && control_enabled { 1.0 } else { 0.0 },
        0.14,
    );

    if control_response.hovered() && control_enabled {
        painter.rect_filled(
            control_rect.expand(2.0),
            6.0,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), (18.0 * opacity) as u8,
            ),
        );
        ctx.request_repaint();
    }

    let checkbox_rect = egui::Rect::from_center_size(
        egui::pos2(control_rect.left() + 10.0, control_rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    paint_checkmark(
        painter,
        checkbox_rect,
        muffled,
        accent,
        opacity,
        control_hover,
    );
    painter.text(
        egui::pos2(checkbox_rect.right() + 6.0, control_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "MUFFLED",
        egui::FontId::monospace(8.0),
        fade_color(if muffled { accent } else { MUTED }, opacity),
    );

    if control_enabled && control_response.clicked() {
        if let Some(engine) = audio.as_deref_mut() {
            engine.set_environment_muffled(key, !muffled);
        }
    }

    // Two non-overlapping launch zones leave the filter checkbox independent.
    let top_launch_rect = egui::Rect::from_min_max(
        visual_rect.min,
        egui::pos2(visual_rect.right(), control_rect.top() - 3.0),
    );
    let lower_left_launch_rect = egui::Rect::from_min_max(
        egui::pos2(visual_rect.left(), control_rect.top() - 3.0),
        egui::pos2(control_rect.left() - 3.0, visual_rect.bottom()),
    );
    let launch_sense = if interactive { egui::Sense::click() } else { egui::Sense::hover() };
    let top_response = ui.interact(
        top_launch_rect,
        egui::Id::new(("nexus_card_launch_top", index)),
        launch_sense,
    );
    let lower_response = ui.interact(
        lower_left_launch_rect,
        egui::Id::new(("nexus_card_launch_lower", index)),
        launch_sense,
    );

    if (card_response.hovered() || opacity < 1.0) && interactive {
        ctx.request_repaint();
    }

    if interactive && (top_response.clicked() || lower_response.clicked()) {
        Some(kind)
    } else {
        None
    }
}

