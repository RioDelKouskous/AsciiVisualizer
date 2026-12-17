use crate::animations::AnimationKind;
use crate::audio::AudioEngine;
use crate::settings::{self, AtmospherePreset, PerformancePreset, Settings};
use eframe::egui;
use super::tag::{self, Tag};

#[derive(Clone, Copy)]
pub enum MenuAction {
    Launch(AnimationKind),
    StartGallery,
}

const BG: egui::Color32 = egui::Color32::from_rgb(5, 8, 14);
const PANEL: egui::Color32 = egui::Color32::from_rgb(10, 15, 24);
const TEXT: egui::Color32 = egui::Color32::from_rgb(229, 239, 247);
const MUTED: egui::Color32 = egui::Color32::from_rgb(112, 132, 151);
const CYAN: egui::Color32 = egui::Color32::from_rgb(91, 220, 245);

const PAGE_SIZE: usize = 10;
const CARD_HEIGHT: f32 = 154.0;
const CARD_GAP: f32 = 14.0;
const PAGE_TRANSITION_DURATION: f32 = 0.42;
const PAGE_TRANSITION_DISTANCE: f32 = 38.0;

// (start_time, direction, target_page, page_switched)
type PageTransition = (f32, f32, usize, bool);

#[derive(Clone, Copy)]
struct CardPalette {
    start: [u8; 3],
    middle: [u8; 3],
    end: [u8; 3],
}

pub fn show(
    ui: &mut egui::Ui,
    mut audio: Option<&mut AudioEngine>,
    settings: &mut Settings,
) -> Option<MenuAction> {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|i| i.time) as f32;

    let mut current_page = ctx.data(|data| {
        data.get_temp::<usize>(egui::Id::new("nexus_library_page"))
            .unwrap_or(0)
    });
    let mut transition_state = ctx.data(|data| {
        data.get_temp::<Option<PageTransition>>(egui::Id::new(
            "nexus_page_transition",
        ))
        .unwrap_or(None)
    });
    let mut search_query = ctx.data(|data| {
        data.get_temp::<String>(egui::Id::new("nexus_library_search"))
            .unwrap_or_default()
    });
    let mut selected_tags = ctx.data(|data| {
        data.get_temp::<Vec<Tag>>(egui::Id::new("nexus_library_selected_tags"))
            .unwrap_or_default()
    });
    let mut filter_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_library_filter_open"))
            .unwrap_or(false)
    });
    let mut filter_search = ctx.data(|data| {
        data.get_temp::<String>(egui::Id::new("nexus_library_filter_search"))
            .unwrap_or_default()
    });
    let mut favorite_only = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_favorites_only"))
            .unwrap_or(false)
    });
    let mut settings_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_settings_open"))
            .unwrap_or(false)
    });
    let mut filter_anchor: Option<egui::Rect> = None;

    let mut requested_page: Option<(usize, f32)> = None;
    let mut query_changed = false;
    let mut selected: Option<MenuAction> = None;
    let mut hovered_kind: Option<AnimationKind> = None;

    let screen = ui.max_rect();
    paint_background(ui, screen, time, settings.background_effects);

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
                AnimationKind::TrainStation,
                AnimationKind::Balatro,
            ];

            let query = search_query.trim().to_ascii_lowercase();
            let filtered_kinds: Vec<AnimationKind> = kinds
                .iter()
                .copied()
                .filter(|kind| {
                    let matches_query = query.is_empty()
                        || kind.name().to_ascii_lowercase().contains(&query)
                        || kind.description().to_ascii_lowercase().contains(&query);
                    let environment_tags = tag::tags_for(*kind);
                    let matches_tags = selected_tags.is_empty()
                        || selected_tags.iter().any(|selected| environment_tags.contains(selected));
                    let matches_favorites = !favorite_only
                        || settings.is_favorite(environment_key(*kind));
                    matches_query && matches_tags && matches_favorites
                })
                .collect();

            let page_count = filtered_kinds.len().div_ceil(PAGE_SIZE).max(1);
            current_page = current_page.min(page_count - 1);

            let columns = if ui.available_width() >= 650.0 { 2 } else { 1 };
            let rows = PAGE_SIZE.div_ceil(columns);
            let cards_height = rows as f32 * CARD_HEIGHT
                + (rows.saturating_sub(1)) as f32 * CARD_GAP;
            let content_height = 126.0 + 58.0 + cards_height + 78.0 + 154.0 + 28.0;
            let top_space = ((ui.available_height() - content_height) * 0.5).max(14.0);
            ui.add_space(top_space);

            // Clean, centered title. The old cyan NEXUS wordmark and rails
            // have been removed to give the library more breathing room.
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new("ENVIRONMENT LIBRARY")
                    .size(29.0)
                    .strong()
                    .color(TEXT),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("SELECT A WORLD. STEP INTO ITS ATMOSPHERE.")
                    .size(9.5)
                    .color(MUTED),
            );

            ui.add_space(17.0);

            // Search field and tag-filter button share one centered control row.
            let search_width = 340.0_f32.min(ui.available_width() - 78.0).max(170.0);
            let filter_button_width = 42.0;
            let search_row_width = search_width + 8.0 + filter_button_width;

            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - search_row_width) * 0.5).max(0.0));

                let (search_rect, _) = ui.allocate_exact_size(
                    egui::vec2(search_width, 38.0),
                    egui::Sense::hover(),
                );
                let search_frame = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(9, 16, 25))
                     .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(39, 72, 91)))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::symmetric(11, 6));
                let mut search_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("nexus_library_search_ui_v3")
                        .max_rect(search_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                search_frame.show(&mut search_ui, |ui| {
                    ui.label(egui::RichText::new("⌕").size(21.0).color(CYAN));
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut search_query)
                            .hint_text("SEARCH ENVIRONMENTS...")
                            .desired_width(search_width - 76.0)
                            .font(egui::FontId::monospace(10.0))
                            .frame(false),
                    );
                    query_changed = response.changed();
                    if response.has_focus() {
                        ui.ctx().request_repaint();
                    }
                });

                ui.add_space(8.0);
                let (filter_rect, filter_response) = ui.allocate_exact_size(
                    egui::vec2(filter_button_width, 38.0),
                    egui::Sense::click(),
                );
                filter_anchor = Some(filter_rect);
                let filter_hover = ctx.animate_value_with_time(
                    egui::Id::new("nexus_tag_filter_button_hover_v2"),
                    if filter_response.hovered() { 1.0 } else { 0.0 },
                    0.12,
                );
                let filter_pressed = ctx.animate_value_with_time(
                    egui::Id::new("nexus_tag_filter_button_pressed_v2"),
                    if filter_response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
                    0.055,
                );
                let filter_visual = filter_rect.translate(egui::vec2(0.0, filter_pressed * 1.5));
                let filter_painter = ui.painter();
                let filter_fill = if filter_open {
                    egui::Color32::from_rgb(19, 51, 65)
                } else {
                    egui::Color32::from_rgb(
                        9 + (filter_hover * 9.0) as u8,
                        16 + (filter_hover * 14.0) as u8,
                        26 + (filter_hover * 18.0) as u8,
                    )
                };
                filter_painter.rect_filled(filter_visual, 10.0, filter_fill);
                filter_painter.rect_stroke(
                    filter_visual,
                    10.0,
                    egui::Stroke::new(
                        1.0 + filter_hover * 0.7,
                        egui::Color32::from_rgba_unmultiplied(
                            89, 205, 231, (65.0 + filter_hover * 155.0) as u8,
                        ),
                    ),
                    egui::StrokeKind::Outside,
                );

                // Draw a real three-slider/filter glyph instead of relying on
                // a font-dependent symbol that may render as a blank square.
                let icon_center = filter_visual.center();
                let icon_color = if filter_open || filter_hover > 0.2 {
                    egui::Color32::from_rgb(139, 232, 249)
                } else {
                    egui::Color32::from_rgb(177, 207, 220)
                };
                let slider_rows = [
                    (-6.5_f32, -2.0_f32 + filter_hover * 3.0),
                    (0.0_f32, 3.0_f32 - filter_hover * 4.0),
                    (6.5_f32, -3.0_f32 + filter_hover * 4.0),
                ];
                for (y, knob_x) in slider_rows {
                    filter_painter.line_segment(
                        [
                            icon_center + egui::vec2(-8.5, y),
                            icon_center + egui::vec2(8.5, y),
                        ],
                        egui::Stroke::new(1.35, icon_color),
                    );
                    filter_painter.circle_filled(
                        icon_center + egui::vec2(knob_x, y),
                        2.15 + filter_hover * 0.25,
                        filter_fill,
                    );
                    filter_painter.circle_stroke(
                        icon_center + egui::vec2(knob_x, y),
                        2.15 + filter_hover * 0.25,
                        egui::Stroke::new(1.25, icon_color),
                    );
                }
                if !selected_tags.is_empty() {
                    filter_painter.circle_filled(
                        filter_visual.right_top() + egui::vec2(-5.0, 5.0),
                        3.2,
                        egui::Color32::from_rgb(112, 231, 210),
                    );
                }
                if filter_response.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    ctx.request_repaint();
                }
                if filter_response.clicked() {
                    filter_open = !filter_open;
                    current_page = 0;
                    transition_state = None;
                }
            });

            if query_changed {
                current_page = 0;
                transition_state = None;
            }

            if query_changed {
                current_page = 0;
                transition_state = None;
                ctx.request_repaint();
            }

            // Quick library actions: favourites, Gallery shuffle and settings.
            ui.add_space(9.0);
            let action_width = 470.0_f32.min(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - action_width) * 0.5).max(0.0));
                if ui.selectable_label(favorite_only, "★ FAVOURITES").clicked() {
                    favorite_only = !favorite_only;
                    current_page = 0;
                    transition_state = None;
                }
                if ui.button("↝ GALLERY SHUFFLE").clicked() {
                    selected = Some(MenuAction::StartGallery);
                }
                if ui.button("⚙ SETTINGS").clicked() {
                    settings_open = true;
                }
            });

            // Count and instruction share a fixed centered rail, so neither
            // drifts to the extreme edge of a wide desktop window.
            ui.add_space(9.0);
            let status_width = ui.available_width().min(760.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - status_width) * 0.5).max(0.0));
                ui.allocate_ui_with_layout(
                    egui::vec2(status_width, 17.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_width(status_width);
                        let count_text = if query.is_empty() && selected_tags.is_empty() {
                            format!("{:02} ENVIRONMENTS", filtered_kinds.len())
                        } else {
                            format!("{:02} / {:02} ENVIRONMENTS", filtered_kinds.len(), kinds.len())
                        };
                        ui.label(
                            egui::RichText::new(count_text)
                                .size(8.0)
                                .strong()
                                .color(MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("CLICK A MODULE TO ENTER")
                                    .size(7.5)
                                    .color(egui::Color32::from_rgb(71, 94, 111)),
                            );
                        });
                    },
                );
            });

            ui.add_space(10.0);

            // ── Page transition ───────────────────────────────────────────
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
                        let phase = progress * 2.0;
                        let eased = phase * phase * (3.0 - 2.0 * phase);
                        card_opacity = 1.0 - eased;
                        card_offset = -direction * eased * PAGE_TRANSITION_DISTANCE;
                    } else {
                        if !page_switched {
                            current_page = target_page.min(page_count - 1);
                            page_switched = true;
                        }
                        let phase = (progress - 0.5) * 2.0;
                        let eased = phase * phase * (3.0 - 2.0 * phase);
                        card_opacity = eased;
                        card_offset = direction * (1.0 - eased) * PAGE_TRANSITION_DISTANCE;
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
            let end = (start + PAGE_SIZE).min(filtered_kinds.len());
            let visible_kinds = &filtered_kinds[start..end];

            // ── Gradient environment cards ────────────────────────────────
            let available_width = ui.available_width();
            let card_width = ((available_width.min(770.0)
                - (columns - 1) as f32 * CARD_GAP)
                / columns as f32)
                .clamp(240.0, 360.0);
            let grid_width = columns as f32 * card_width
                + (columns - 1) as f32 * CARD_GAP;

            ui.horizontal(|ui| {
                ui.add_space(((available_width - grid_width) * 0.5).max(0.0));
                egui::Grid::new("nexus_library_grid_v2")
                    .num_columns(columns)
                    .spacing(egui::vec2(CARD_GAP, CARD_GAP))
                    .show(ui, |ui| {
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
                                    settings,
                                    &mut hovered_kind,
                                ) {
                                    selected = Some(MenuAction::Launch(result));
                                }
                            } else {
                                let (empty_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(card_width, CARD_HEIGHT),
                                    egui::Sense::hover(),
                                );
                                if filtered_kinds.is_empty() && slot == 0 {
                                    let painter = ui.painter();
                                    painter.rect_filled(
                                        empty_rect,
                                        11.0,
                                        egui::Color32::from_rgb(10, 16, 24),
                                    );
                                    painter.rect_stroke(
                                        empty_rect,
                                        11.0,
                                        egui::Stroke::new(
                                            1.0,
                                            egui::Color32::from_rgb(47, 74, 91),
                                        ),
                                        egui::StrokeKind::Outside,
                                    );
                                    painter.text(
                                        empty_rect.center() - egui::vec2(0.0, 8.0),
                                        egui::Align2::CENTER_CENTER,
                                        "NO ENVIRONMENTS FOUND",
                                        egui::FontId::proportional(12.0),
                                        TEXT,
                                    );
                                    painter.text(
                                        empty_rect.center() + egui::vec2(0.0, 12.0),
                                        egui::Align2::CENTER_CENTER,
                                        "Try another name or clear the search.",
                                        egui::FontId::proportional(9.0),
                                        MUTED,
                                    );
                                }
                            }

                            if (slot + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });


            // ── Pagination ────────────────────────────────────────────────
            ui.add_space(10.0);
            let navigation_width = ui.available_width();
            const NAV_GROUP_WIDTH: f32 = 220.0;
            ui.allocate_ui_with_layout(
                egui::vec2(navigation_width, 42.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(navigation_width);
                    ui.horizontal(|ui| {
                        ui.add_space(((navigation_width - NAV_GROUP_WIDTH) * 0.5).max(0.0));
                        let has_previous = current_page > 0 && !page_is_animating;
                        let has_next = current_page + 1 < page_count && !page_is_animating;

                        if page_arrow(ui, true, has_previous, time) {
                            requested_page = Some((current_page - 1, -1.0));
                        }

                        ui.add_space(10.0);
                        let (indicator_rect, _) = ui.allocate_exact_size(
                            egui::vec2(100.0, 34.0),
                            egui::Sense::hover(),
                        );
                        let painter = ui.painter();
                        painter.text(
                            indicator_rect.center() + egui::vec2(0.0, -4.0),
                            egui::Align2::CENTER_CENTER,
                            format!("{:02}  /  {:02}", current_page + 1, page_count),
                            egui::FontId::monospace(12.0),
                            TEXT,
                        );
                        painter.text(
                            indicator_rect.center() + egui::vec2(0.0, 10.0),
                            egui::Align2::CENTER_CENTER,
                            "LIBRARY PAGE",
                            egui::FontId::monospace(6.5),
                            MUTED,
                        );
                        ui.add_space(10.0);

                        if page_arrow(ui, false, has_next, time) {
                            requested_page = Some((current_page + 1, 1.0));
                        }
                    });
                },
            );

            // Page progress ticks.
            let tick_width = 18.0_f32;
            let tick_gap = 5.0_f32;
            let total_ticks = page_count as f32 * tick_width
                + page_count.saturating_sub(1) as f32 * tick_gap;
            let (ticks_rect, _) = ui.allocate_exact_size(
                egui::vec2(total_ticks.min(ui.available_width()), 4.0),
                egui::Sense::hover(),
            );
            let tick_start = ticks_rect.center().x - total_ticks * 0.5;
            for page in 0..page_count {
                let x = tick_start + page as f32 * (tick_width + tick_gap);
                let color = if page == current_page {
                    CYAN
                } else {
                    egui::Color32::from_rgb(39, 58, 72)
                };
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(x, ticks_rect.top()),
                        egui::vec2(tick_width, 3.0),
                    ),
                    2.0,
                    color,
                );
            }

            ui.add_space(14.0);

            // ── Audio control panel ────────────────────────────────────────
            if let Some(engine) = audio.as_deref_mut() {
                audio_panel(ui, engine);
            } else {
                ui.label(
                    egui::RichText::new("AUDIO ENGINE OFFLINE")
                        .size(8.0)
                        .color(egui::Color32::from_rgb(120, 83, 91)),
                );
            }

            ui.add_space(12.0);
            let footer_width = ui.available_width().min(760.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - footer_width) * 0.5).max(0.0));
                ui.allocate_ui_with_layout(
                    egui::vec2(footer_width, 16.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_width(footer_width);
                        ui.label(
                            egui::RichText::new("NEXUS  /  ENVIRONMENT ENGINE")
                                .size(7.0)
                                .color(egui::Color32::from_rgb(65, 83, 101)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("F11 FULLSCREEN   ·   ESC BACK")
                                    .size(7.0)
                                    .color(egui::Color32::from_rgb(75, 96, 111)),
                            );
                        });
                    },
                );
            });
        },
    );

    // Animate the tag picker as a compact foreground popover. Because this
    // Area is drawn after the library, it floats over the cards below instead
    // of taking space in the page layout.
    let filter_progress = ctx.animate_value_with_time(
        egui::Id::new("nexus_tag_filter_popup_progress"),
        if filter_open { 1.0 } else { 0.0 },
        0.18,
    );
    if filter_open || filter_progress > 0.005 {
        if let Some(anchor) = filter_anchor {
            let popup_width = screen.width().min(358.0).max(248.0);
            let popup_x = (anchor.right() - popup_width)
                .clamp(screen.left() + 8.0, (screen.right() - popup_width - 8.0).max(screen.left() + 8.0));
            let popup_y = anchor.bottom() + 7.0 - (1.0 - filter_progress) * 9.0;
            let popup_alpha = filter_progress.clamp(0.0, 1.0);
            let mut popup_changed = false;
            let mut popup_close_requested = false;

            let popup = egui::Area::new(egui::Id::new("nexus_tag_filter_popup_v2"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(popup_x, popup_y))
                .show(&ctx, |ui| {
                    ui.set_min_width(popup_width);
                    ui.set_max_width(popup_width);
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(
                            8, 15, 25, (248.0 * popup_alpha) as u8,
                        ))
                        .stroke(egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(
                                65, 158, 190, (125.0 * popup_alpha) as u8,
                            ),
                        ))
                        .corner_radius(12)
                        .inner_margin(egui::Margin::same(11))
                        .show(ui, |ui| {
                            ui.set_width(popup_width - 22.0);

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("FILTER BY TAG")
                                        .size(9.0)
                                        .strong()
                                        .color(fade_color(TEXT, popup_alpha)),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let clear = ui.add_enabled(
                                            !selected_tags.is_empty(),
                                            egui::Button::new(
                                                egui::RichText::new("CLEAR ALL")
                                                    .size(7.5)
                                                    .color(if selected_tags.is_empty() {
                                                        fade_color(MUTED, popup_alpha)
                                                    } else {
                                                        fade_color(CYAN, popup_alpha)
                                                    }),
                                            )
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE),
                                        );
                                        if clear.clicked() {
                                            selected_tags.clear();
                                            popup_changed = true;
                                        }
                                    },
                                );
                            });

                            ui.add_space(7.0);
                            let search_frame = egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(
                                    4, 9, 16, (245.0 * popup_alpha) as u8,
                                ))
                                .stroke(egui::Stroke::new(
                                    0.8,
                                    egui::Color32::from_rgba_unmultiplied(
                                        49, 91, 112, (155.0 * popup_alpha) as u8,
                                    ),
                                ))
                                .corner_radius(7)
                                .inner_margin(egui::Margin::symmetric(8, 5));
                            search_frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("⌕")
                                            .size(16.0)
                                            .color(fade_color(CYAN, popup_alpha)),
                                    );
                                    let response = ui.add(
                                        egui::TextEdit::singleline(&mut filter_search)
                                            .hint_text("SEARCH TAGS...")
                                            .desired_width(popup_width - 76.0)
                                            .font(egui::FontId::monospace(9.0))
                                            .frame(false),
                                    );
                                    if response.has_focus() {
                                        ctx.request_repaint();
                                    }
                                });
                            });

                            let tag_query = filter_search.trim().to_ascii_lowercase();
                            let matching_tags: Vec<Tag> = Tag::ALL
                                .iter()
                                .copied()
                                .filter(|tag| {
                                    tag_query.is_empty()
                                        || tag.label().to_ascii_lowercase().contains(&tag_query)
                                })
                                .collect();

                            ui.add_space(7.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} TAGS",
                                        matching_tags.len()
                                    ))
                                    .size(7.0)
                                    .color(fade_color(MUTED, popup_alpha)),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(if selected_tags.is_empty() {
                                                "SHOW ALL".to_owned()
                                            } else {
                                                format!("{} SELECTED", selected_tags.len())
                                            })
                                            .size(7.0)
                                            .color(fade_color(
                                                if selected_tags.is_empty() { MUTED } else { CYAN },
                                                popup_alpha,
                                            )),
                                        );
                                    },
                                );
                            });

                            ui.add_space(5.0);
                            egui::ScrollArea::vertical()
                                .id_salt("nexus_tag_filter_scroll")
                                .max_height(238.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                                    ui.horizontal_wrapped(|ui| {
                                        if matching_tags.is_empty() {
                                            ui.label(
                                                egui::RichText::new("NO MATCHING TAGS")
                                                    .size(8.0)
                                                    .color(fade_color(MUTED, popup_alpha)),
                                            );
                                        }
                                        for tag in matching_tags {
                                            let active = selected_tags.contains(&tag);
                                            if tag_filter_chip(ui, tag, active, popup_alpha) {
                                                if active {
                                                    selected_tags.retain(|entry| *entry != tag);
                                                } else {
                                                    selected_tags.push(tag);
                                                }
                                                popup_changed = true;
                                            }
                                        }
                                    });
                                });

                            ui.add_space(5.0);
                            ui.label(
                                egui::RichText::new("SELECT ANY TAG TO MATCH ITS ENVIRONMENTS")
                                    .size(6.5)
                                    .color(fade_color(
                                        egui::Color32::from_rgb(76, 101, 119),
                                        popup_alpha,
                                    )),
                            );
                        });
                });

            // Clicking outside the anchor or popup dismisses the picker.
            let popup_rect = popup.response.rect;
            if ctx.input(|input| input.pointer.any_pressed()) {
                if let Some(pointer_pos) = ctx.input(|input| input.pointer.interact_pos()) {
                    if !anchor.contains(pointer_pos) && !popup_rect.contains(pointer_pos) {
                        popup_close_requested = true;
                    }
                }
            }
            if popup_changed {
                current_page = 0;
                transition_state = None;
            }
            if popup_close_requested {
                filter_open = false;
            }
            if filter_open || filter_progress > 0.005 {
                ctx.request_repaint();
            }
        }
    }

    if let Some((target_page, direction)) = requested_page {
        transition_state = Some((time, direction, target_page, false));
    }

    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_library_page"), current_page);
        data.insert_temp(egui::Id::new("nexus_page_transition"), transition_state);
        data.insert_temp(egui::Id::new("nexus_library_search"), search_query);
        data.insert_temp(egui::Id::new("nexus_library_selected_tags"), selected_tags);
        data.insert_temp(egui::Id::new("nexus_library_filter_open"), filter_open);
        data.insert_temp(egui::Id::new("nexus_library_filter_search"), filter_search);
        data.insert_temp(egui::Id::new("nexus_favorites_only"), favorite_only);
        data.insert_temp(egui::Id::new("nexus_settings_open"), settings_open);
    });

    // A compact hover dossier, positioned beside the cursor and clamped to
    // the window. It is paint-only so it never steals the card's hover target.
    if let Some(kind) = hovered_kind {
        if let Some(pointer) = ctx.input(|input| input.pointer.hover_pos()) {
            let width = 294.0;
            let height = 146.0;
            let left = (pointer.x + 18.0).clamp(screen.left() + 8.0, screen.right() - width - 8.0);
            let top = (pointer.y + 16.0).clamp(screen.top() + 8.0, screen.bottom() - height - 8.0);
            let rect = egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(width, height));
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("nexus_environment_preview")));
            let accent = palette_for(kind).middle;
            painter.rect_filled(rect, 10.0, egui::Color32::from_rgba_unmultiplied(7, 13, 22, 246));
            painter.rect_stroke(rect, 10.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(accent[0], accent[1], accent[2])), egui::StrokeKind::Outside);
            painter.text(rect.left_top() + egui::vec2(13.0, 15.0), egui::Align2::LEFT_CENTER, "ENVIRONMENT DOSSIER", egui::FontId::monospace(7.0), MUTED);
            painter.text(rect.left_top() + egui::vec2(13.0, 38.0), egui::Align2::LEFT_CENTER, kind.name(), egui::FontId::proportional(17.0), TEXT);
            painter.text(rect.left_top() + egui::vec2(13.0, 61.0), egui::Align2::LEFT_CENTER, kind.description(), egui::FontId::proportional(8.5), egui::Color32::from_rgb(170, 187, 200));
            painter.text(rect.left_top() + egui::vec2(13.0, 88.0), egui::Align2::LEFT_CENTER, format!("SOUNDTRACK  /  {}", soundtrack_for(kind)), egui::FontId::monospace(7.0), CYAN);
            painter.text(rect.left_top() + egui::vec2(13.0, 109.0), egui::Align2::LEFT_CENTER, format!("VISUALS  /  {}", visual_style_for(kind)), egui::FontId::monospace(7.0), egui::Color32::from_rgb(173, 193, 205));
            let tag_labels = tag::tags_for(kind).iter().map(|tag| tag.label()).collect::<Vec<_>>().join(" / ");
            painter.text(rect.left_top() + egui::vec2(13.0, 124.0), egui::Align2::LEFT_CENTER, format!("TAGS  /  {}", tag_labels), egui::FontId::monospace(6.2), egui::Color32::from_rgb(146, 174, 191));
            painter.text(rect.left_bottom() + egui::vec2(13.0, -7.0), egui::Align2::LEFT_CENTER, format!("EVENT  /  {}", special_event_for(kind)), egui::FontId::monospace(6.8), egui::Color32::from_rgb(210, 178, 126));
        }
    }

    // Central settings window. Every edit is saved immediately, so settings
    // survive a restart and are shared with the player/audio systems.
    if settings_open {
        egui::Window::new("NEXUS SETTINGS")
            .id(egui::Id::new("nexus_settings_window"))
            .collapsible(false)
            .resizable(true)
            .default_width(430.0)
            .open(&mut settings_open)
            .show(&ctx, |ui| {
                ui.label(egui::RichText::new("PERFORMANCE").strong().color(CYAN));
                ui.horizontal(|ui| {
                    for preset in [PerformancePreset::Low, PerformancePreset::Balanced, PerformancePreset::High] {
                        if ui.selectable_label(settings.performance == preset, preset.label()).clicked() {
                            settings.apply_performance_preset(preset);
                        }
                    }
                });
                if settings.performance == PerformancePreset::Custom {
                    ui.label(egui::RichText::new("CUSTOM CONFIGURATION").small().color(MUTED));
                }
                ui.add_space(5.0);
                ui.label(format!("Frame limit  /  {} FPS", settings.fps_limit));
                if ui.add(egui::Slider::new(&mut settings.fps_limit, 15..=240).suffix(" FPS")).changed() {
                    settings.performance = PerformancePreset::Custom;
                    settings::save_visual(settings.clone());
                }
                ui.label(format!("Cell size  /  {:.0}px  (larger cells reduce scene density)", settings.cell_size));
                if ui.add(egui::Slider::new(&mut settings.cell_size, 10.0..=24.0).suffix(" px")).changed() {
                    settings.performance = PerformancePreset::Custom;
                    settings::save_visual(settings.clone());
                }
                let mut animation_quality_percent = settings.animation_quality * 100.0;
                ui.label(format!("Animation update quality  /  {:.0}%", animation_quality_percent));
                if ui.add(egui::Slider::new(&mut animation_quality_percent, 25.0..=100.0).suffix("%")).changed() {
                    settings.animation_quality = (animation_quality_percent / 100.0).clamp(0.25, 1.0);
                    settings.performance = PerformancePreset::Custom;
                    settings::save_visual(settings.clone());
                }
                ui.label(format!("Glow quality  /  {} layers", settings.glow_layers));
                if ui.add(egui::Slider::new(&mut settings.glow_layers, 0..=10)).changed() {
                    settings.performance = PerformancePreset::Custom;
                    settings::save_visual(settings.clone());
                }
                if ui.checkbox(&mut settings.background_effects, "Animated menu background").changed() {
                    settings.performance = PerformancePreset::Custom;
                    settings::save_visual(settings.clone());
                }

                ui.separator();
                ui.label(egui::RichText::new("GLOBAL ATMOSPHERE").strong().color(CYAN));
                ui.horizontal(|ui| {
                    for preset in [AtmospherePreset::Calm, AtmospherePreset::Standard, AtmospherePreset::Vivid] {
                        if ui.selectable_label(settings.atmosphere == preset, preset.label()).clicked() {
                            settings.atmosphere = preset;
                            settings::save_visual(settings.clone());
                        }
                    }
                });

                ui.separator();
                ui.label(egui::RichText::new("GALLERY").strong().color(CYAN));
                ui.label(format!("Time in each environment  /  {} sec", settings.gallery_interval_seconds));
                if ui.add(egui::Slider::new(&mut settings.gallery_interval_seconds, 30..=3600).suffix(" sec")).changed() {
                    settings::save_visual(settings.clone());
                }
                ui.label(format!("Transition duration  /  {} ms", settings.gallery_transition_ms));
                if ui.add(egui::Slider::new(&mut settings.gallery_transition_ms, 500..=5000).suffix(" ms")).changed() {
                    settings::save_visual(settings.clone());
                }
                if ui.checkbox(&mut settings.gallery_favorites_only, "Shuffle favourites only").changed() {
                    settings::save_visual(settings.clone());
                }
                if ui.checkbox(&mut settings.gallery_audio_crossfade, "Crossfade soundtrack during Gallery transitions").changed() {
                    settings::save_visual(settings.clone());
                }
                ui.label(egui::RichText::new("Use the star on any environment card to save it to Favourites.").small().color(MUTED));

                ui.separator();
                ui.label(egui::RichText::new("PER-ENVIRONMENT OVERRIDES").strong().color(CYAN));
                let mut environment_key = ctx.data(|data| {
                    data.get_temp::<String>(egui::Id::new("nexus_settings_environment"))
                        .unwrap_or_else(|| "matrix".to_owned())
                });
                egui::ComboBox::from_id_salt("nexus_settings_environment_picker")
                    .selected_text(environment_key.replace('_', " ").to_ascii_uppercase())
                    .show_ui(ui, |ui| {
                        for (key, label) in [
                            ("matrix", "Matrix Rain"), ("fire", "Fire"), ("waves", "Waves"),
                            ("plasma", "Plasma"), ("christmas", "Winter Wonderland"),
                            ("aurora", "Aurora Borealis"), ("nebula", "Nebula"),
                            ("starfall", "Starfall"), ("hollow", "The Hollow"),
                            ("singularity", "Singularity"), ("solstice", "Solstice"),
                            ("abyss", "Abyss"), ("metropolis", "Metropolis"),
                            ("tempest", "Tempest"), ("reach", "Reach"), ("bloom", "Bloom"),
                            ("yokai", "Yokai"), ("rooftops", "Rooftops"),
                            ("amethyst", "Amethyst"), ("train_station", "Train Station"),
                            ("balatro", "Balatro"),
                        ] {
                            ui.selectable_value(&mut environment_key, key.to_owned(), label);
                        }
                    });
                ctx.data_mut(|data| data.insert_temp(egui::Id::new("nexus_settings_environment"), environment_key.clone()));
                let mut environment_cell_size = settings.cell_size_for(&environment_key);
                ui.label(format!("Scene density  /  {:.0}px cells", environment_cell_size));
                if ui.add(egui::Slider::new(&mut environment_cell_size, 10.0..=24.0).suffix(" px")).changed() {
                    settings.set_environment_cell_size(&environment_key, environment_cell_size);
                }
            });
    }
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("nexus_settings_open"), settings_open));

    selected
}

fn soundtrack_for(kind: AnimationKind) -> &'static str {
    match kind {
        AnimationKind::Matrix => "Matrix / ambient digital",
        AnimationKind::Fire => "Fire",
        AnimationKind::Waves => "Waves",
        AnimationKind::Plasma => "Plasma",
        AnimationKind::Christmas => "Christmas",
        AnimationKind::Aurora => "Aurora",
        AnimationKind::Nebula => "Nebula",
        AnimationKind::Starfall => "Starfall",
        AnimationKind::Hollow => "Hollow",
        AnimationKind::Singularity => "Singularity",
        AnimationKind::Solstice => "Solstice",
        AnimationKind::Abyss => "Abyss",
        AnimationKind::Metropolis => "Metropolis",
        AnimationKind::Tempest => "Tempest",
        AnimationKind::Reach => "Reach",
        AnimationKind::Bloom => "Bloom",
        AnimationKind::Yokai => "Yokai",
        AnimationKind::Rooftops => "Rooftops (Moyai variant possible)",
        AnimationKind::Amethyst => "Amethyst",
        AnimationKind::TrainStation => "Train Station",
        AnimationKind::Balatro => "Balatro",
    }
}

fn visual_style_for(kind: AnimationKind) -> &'static str {
    match kind {
        AnimationKind::Matrix | AnimationKind::Plasma | AnimationKind::Balatro => "abstract / digital",
        AnimationKind::Fire | AnimationKind::Tempest => "dynamic / high contrast",
        AnimationKind::Waves | AnimationKind::Abyss => "fluid / underwater",
        AnimationKind::Christmas | AnimationKind::Solstice => "warm / scenic",
        AnimationKind::Aurora | AnimationKind::Nebula | AnimationKind::Starfall | AnimationKind::Singularity => "cosmic / luminous",
        AnimationKind::Hollow | AnimationKind::Yokai => "dark / atmospheric",
        AnimationKind::Metropolis | AnimationKind::Rooftops | AnimationKind::TrainStation => "urban / architectural",
        AnimationKind::Reach | AnimationKind::Bloom => "artistic / botanical",
        AnimationKind::Amethyst => "crystalline / cavernous",
    }
}

fn special_event_for(kind: AnimationKind) -> &'static str {
    match kind {
        AnimationKind::Rooftops => "rare Moyai appearance",
        AnimationKind::TrainStation => "occasional Lag Train rollback",
        AnimationKind::Tempest => "lightning and thunder",
        AnimationKind::Yokai => "fading apparition",
        _ => "no recorded special event",
    }
}

fn paint_background(ui: &egui::Ui, screen: egui::Rect, time: f32, effects_enabled: bool) {
    let painter = ui.painter_at(screen);
    painter.rect_filled(screen, 0.0, BG);
    if !effects_enabled {
        return;
    }

    // Broad, low-opacity ambient pools add depth without turning the menu into
    // a particle-heavy screensaver.
    let orb_1 = egui::pos2(
        screen.left() + screen.width() * (0.18 + (time * 0.035).sin() * 0.025),
        screen.top() + screen.height() * 0.22,
    );
    let orb_2 = egui::pos2(
        screen.left() + screen.width() * (0.82 + (time * 0.028).cos() * 0.025),
        screen.top() + screen.height() * 0.52,
    );
    for (center, base_radius, color) in [
        (orb_1, screen.width() * 0.31, [18, 104, 151]),
        (orb_2, screen.width() * 0.27, [81, 49, 143]),
    ] {
        for layer in (0..5).rev() {
            let t = layer as f32 / 5.0;
            painter.circle_filled(
                center,
                base_radius * (0.38 + t * 0.62),
                egui::Color32::from_rgba_unmultiplied(
                    color[0],
                    color[1],
                    color[2],
                    (2.0 + (1.0 - t) * 2.0) as u8,
                ),
            );
        }
    }

    // A restrained perspective grid, converging toward a low horizon.
    let horizon = screen.top() + screen.height() * 0.37;
    let center_x = screen.center().x;
    let bottom = screen.bottom();
    for i in -16..=16 {
        let t = i as f32 / 16.0;
        let bottom_x = center_x + t * screen.width() * 0.62;
        let horizon_x = center_x + t * screen.width() * 0.055;
        let alpha = if i % 4 == 0 { 19 } else { 10 };
        painter.line_segment(
            [
                egui::pos2(horizon_x, horizon),
                egui::pos2(bottom_x, bottom),
            ],
            egui::Stroke::new(
                if i % 4 == 0 { 0.8_f32 } else { 0.55_f32 },
                egui::Color32::from_rgba_unmultiplied(55, 145, 174, alpha),
            ),
        );
    }
    for i in 0..15 {
        let p = (i as f32 + 1.0) / 15.0;
        let eased = p * p * 0.92;
        let y = horizon + eased * (bottom - horizon);
        let alpha = (7.0 + p * 13.0) as u8;
        painter.line_segment(
            [egui::pos2(screen.left(), y), egui::pos2(screen.right(), y)],
            egui::Stroke::new(0.55_f32, egui::Color32::from_rgba_unmultiplied(55, 145, 174, alpha)),
        );
    }

    // Faint orbital rings sit behind the library content.
    let ring_center = egui::pos2(
        screen.left() + screen.width() * 0.50,
        screen.top() + screen.height() * 0.45,
    );
    for (radius, alpha) in [
        (screen.height() * 0.25, 8),
        (screen.height() * 0.34, 6),
        (screen.height() * 0.43, 4),
    ] {
        painter.circle_stroke(
            ring_center,
            radius,
            egui::Stroke::new(0.7_f32, egui::Color32::from_rgba_unmultiplied(83, 137, 166, alpha)),
        );
    }

    // A few deliberate points of light; no dense drifting particle field.
    for i in 0..13 {
        let seed = i as f32;
        let x = screen.left() + (seed * 173.0 + time * (2.0 + seed % 3.0))
            .rem_euclid(screen.width().max(1.0));
        let y = screen.top() + (seed * 97.0 + (time * 1.8 + seed).sin() * 13.0)
            .rem_euclid(screen.height().max(1.0));
        let pulse = (time * 0.7 + seed * 1.7).sin() * 0.5 + 0.5;
        let alpha = (17.0 + pulse * 25.0) as u8;
        painter.circle_filled(
            egui::pos2(x, y),
            0.65 + pulse * 0.55,
            egui::Color32::from_rgba_unmultiplied(116, 206, 232, alpha),
        );
    }

    // Cursor proximity softly wakes the background around the pointer.
    if let Some(pointer) = ui.ctx().input(|input| input.pointer.hover_pos()) {
        if screen.contains(pointer) {
            painter.circle_filled(
                pointer,
                112.0,
                egui::Color32::from_rgba_unmultiplied(64, 174, 206, 5),
            );
            painter.circle_filled(
                pointer,
                62.0,
                egui::Color32::from_rgba_unmultiplied(83, 194, 224, 5),
            );
        }
    }
}

fn page_arrow(ui: &mut egui::Ui, left: bool, enabled: bool, time: f32) -> bool {
    let size = egui::vec2(38.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let ctx = ui.ctx();
    let hover = ctx.animate_value_with_time(
        egui::Id::new(if left { "nexus_previous_hover_v2" } else { "nexus_next_hover_v2" }),
        if enabled && response.hovered() { 1.0 } else { 0.0 },
        0.15,
    );
    let pressed = ctx.animate_value_with_time(
        egui::Id::new(if left { "nexus_previous_pressed" } else { "nexus_next_pressed" }),
        if enabled && response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        0.07,
    );
    let visual_rect = rect.translate(egui::vec2(0.0, hover * -1.0 + pressed * 1.0));
    let painter = ui.painter();
    let fill = if enabled {
        egui::Color32::from_rgb(
            12 + (hover * 8.0) as u8,
            20 + (hover * 13.0) as u8,
            31 + (hover * 16.0) as u8,
        )
    } else {
        egui::Color32::from_rgb(8, 12, 18)
    };
    painter.rect_filled(visual_rect, 8.0, fill);
    painter.rect_stroke(
        visual_rect,
        8.0,
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(91, 203, 224, if enabled { (55.0 + hover * 135.0) as u8 } else { 23 }),
        ),
        egui::StrokeKind::Outside,
    );
    if enabled {
        painter.line_segment(
            [visual_rect.left_bottom() + egui::vec2(8.0, -2.0), visual_rect.right_bottom() + egui::vec2(-8.0, -2.0)],
            egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(72, 196, 220, (85.0 + hover * 130.0) as u8)),
        );
    }
    painter.text(
        visual_rect.center() + egui::vec2(0.0, -1.0),
        egui::Align2::CENTER_CENTER,
        if left { "‹" } else { "›" },
        egui::FontId::proportional(29.0),
        if enabled { egui::Color32::from_rgb(174, 222, 237) } else { egui::Color32::from_rgb(55, 70, 83) },
    );
    if response.hovered() && enabled {
        ctx.request_repaint();
    }
    let _ = time;
    enabled && response.clicked()
}

fn audio_panel(ui: &mut egui::Ui, audio: &mut AudioEngine) {
    let available_width = ui.available_width();
    let panel_width = available_width.min(460.0).max(0.0);
    let panel_height = 140.0;

    ui.allocate_ui_with_layout(
        egui::vec2(available_width, panel_height),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(panel_width, panel_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(9, 15, 24))
                        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(37, 73, 91)))
                        .corner_radius(12)
                        .inner_margin(egui::Margin::symmetric(16, 11))
                        .show(ui, |ui| {
                            ui.set_width((panel_width - 32.0).max(0.0));
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("◈")
                                        .size(19.0)
                                        .color(CYAN),
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new("AUDIO CONTROL")
                                            .size(10.5)
                                            .strong()
                                            .color(TEXT),
                                    );
                                    ui.label(
                                        egui::RichText::new("OUTPUT / MASTER MIX")
                                            .size(7.5)
                                            .color(MUTED),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new(if audio.sfx_enabled() { "SFX ENABLED" } else { "SFX MUTED" })
                                            .size(7.5)
                                            .color(if audio.sfx_enabled() { CYAN } else { MUTED }),
                                    );
                                });
                            });

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("MASTER VOLUME")
                                        .size(8.5)
                                        .strong()
                                        .color(egui::Color32::from_rgb(139, 173, 190)),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{:02.0}%", audio.volume() * 100.0))
                                            .size(11.0)
                                            .strong()
                                            .color(TEXT),
                                    );
                                });
                            });

                            let mut volume = audio.volume();
                            ui.scope(|ui| {
                                let visuals = &mut ui.style_mut().visuals;
                                visuals.selection.bg_fill = egui::Color32::from_rgb(58, 171, 198);
                                visuals.widgets.active.bg_fill = egui::Color32::from_rgb(88, 207, 226);
                                visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(57, 119, 143);
                                let slider = egui::Slider::new(&mut volume, 0.0..=1.0)
                                    .show_value(false);
                                if ui.add_sized([ui.available_width(), 18.0], slider).changed() {
                                    audio.set_volume(volume);
                                }
                            });

                            ui.add_space(4.0);
                            let enabled = audio.sfx_enabled();
                            if sound_effects_control(ui, enabled) {
                                audio.set_sfx_enabled(!enabled);
                            }
                        });
                },
            );
        },
    );
}

fn sound_effects_control(ui: &mut egui::Ui, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 30.0),
        egui::Sense::click(),
    );
    let ctx = ui.ctx();
    let hover = ctx.animate_value_with_time(
        egui::Id::new("nexus_sfx_toggle_hover_v2"),
        if response.hovered() { 1.0 } else { 0.0 },
        0.14,
    );
    let pressed = ctx.animate_value_with_time(
        egui::Id::new("nexus_sfx_toggle_pressed"),
        if response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        0.07,
    );
    let painter = ui.painter();
    let visual_rect = rect.translate(egui::vec2(0.0, pressed * 1.0));
    painter.rect_filled(
        visual_rect,
        7.0,
        egui::Color32::from_rgb(
            12 + (hover * 4.0) as u8,
            22 + (hover * 7.0) as u8,
            33 + (hover * 9.0) as u8,
        ),
    );
    painter.rect_stroke(
        visual_rect,
        7.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(65, 180, 203, (35.0 + hover * 95.0) as u8)),
        egui::StrokeKind::Outside,
    );
    painter.text(
        visual_rect.left_center() + egui::vec2(10.0, -4.0),
        egui::Align2::LEFT_CENTER,
        "SOUND EFFECTS",
        egui::FontId::proportional(9.0),
        TEXT,
    );
    painter.text(
        visual_rect.left_center() + egui::vec2(10.0, 8.0),
        egui::Align2::LEFT_CENTER,
        "GLOBAL ENVIRONMENT SFX",
        egui::FontId::monospace(6.5),
        MUTED,
    );
    let box_rect = egui::Rect::from_center_size(
        egui::pos2(visual_rect.right() - 19.0, visual_rect.center().y),
        egui::vec2(15.0, 15.0),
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
            accent.r(), accent.g(), accent.b(), (85.0 * opacity) as u8,
        )
    } else {
        egui::Color32::from_rgba_unmultiplied(5, 10, 17, (220.0 * opacity) as u8)
    };
    painter.rect_filled(rect, 4.0, fill);
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(), ((90.0 + hover * 120.0) * opacity) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );
    if checked {
        let a = rect.left_top() + egui::vec2(3.0, 7.5);
        let b = rect.left_top() + egui::vec2(6.0, 10.5);
        let c = rect.left_top() + egui::vec2(12.0, 4.0);
        painter.line_segment([a, b], egui::Stroke::new(1.8_f32, fade_color(accent, opacity)));
        painter.line_segment([b, c], egui::Stroke::new(1.8_f32, fade_color(accent, opacity)));
    }
}

fn fade_color(color: egui::Color32, opacity: f32) -> egui::Color32 {
    let alpha = (color.a() as f32 * opacity.clamp(0.0, 1.0)) as u8;
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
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
        AnimationKind::TrainStation => "train_station",
        AnimationKind::Balatro => "balatro",
    }
}

fn palette_for(kind: AnimationKind) -> CardPalette {
    match kind {
        AnimationKind::Matrix => CardPalette { start: [20, 112, 75], middle: [42, 205, 132], end: [157, 244, 177] },
        AnimationKind::Fire => CardPalette { start: [148, 42, 29], middle: [238, 103, 40], end: [255, 202, 105] },
        AnimationKind::Waves => CardPalette { start: [17, 83, 144], middle: [38, 172, 216], end: [151, 235, 239] },
        AnimationKind::Plasma => CardPalette { start: [87, 43, 152], middle: [173, 83, 220], end: [247, 139, 198] },
        AnimationKind::Christmas => CardPalette { start: [18, 91, 79], middle: [49, 173, 129], end: [221, 193, 128] },
        AnimationKind::Aurora => CardPalette { start: [20, 90, 103], middle: [69, 197, 165], end: [177, 245, 211] },
        AnimationKind::Nebula => CardPalette { start: [55, 42, 142], middle: [132, 84, 214], end: [228, 143, 217] },
        AnimationKind::Starfall => CardPalette { start: [33, 62, 139], middle: [91, 143, 226], end: [207, 225, 255] },
        AnimationKind::Hollow => CardPalette { start: [42, 47, 69], middle: [101, 105, 145], end: [189, 184, 209] },
        AnimationKind::Singularity => CardPalette { start: [119, 46, 18], middle: [217, 115, 34], end: [255, 214, 116] },
        AnimationKind::Solstice => CardPalette { start: [129, 64, 29], middle: [226, 145, 69], end: [255, 222, 143] },
        AnimationKind::Abyss => CardPalette { start: [13, 43, 105], middle: [39, 111, 190], end: [97, 213, 203] },
        AnimationKind::Metropolis => CardPalette { start: [39, 59, 83], middle: [103, 135, 165], end: [193, 211, 227] },
        AnimationKind::Tempest => CardPalette { start: [52, 59, 77], middle: [120, 139, 166], end: [207, 219, 231] },
        AnimationKind::Reach => CardPalette { start: [109, 21, 33], middle: [205, 48, 57], end: [255, 151, 131] },
        AnimationKind::Bloom => CardPalette { start: [74, 42, 139], middle: [160, 94, 202], end: [245, 166, 203] },
        AnimationKind::Yokai => CardPalette { start: [76, 25, 53], middle: [166, 65, 105], end: [245, 170, 143] },
        AnimationKind::Rooftops => CardPalette { start: [71, 84, 103], middle: [158, 143, 118], end: [246, 209, 157] },
        AnimationKind::Amethyst => CardPalette { start: [54, 35, 129], middle: [133, 83, 204], end: [221, 184, 255] },
        AnimationKind::TrainStation => CardPalette { start: [59, 70, 88], middle: [139, 155, 175], end: [225, 233, 241] },
        AnimationKind::Balatro => CardPalette { start: [141, 27, 55], middle: [117, 48, 139], end: [43, 86, 174] },
    }
}

fn glyph_for(kind: AnimationKind) -> &'static str {
    match kind {
        AnimationKind::Matrix => "▥",
        AnimationKind::Fire => "♨",
        AnimationKind::Waves => "≈",
        AnimationKind::Plasma => "✧",
        AnimationKind::Christmas => "❄",
        AnimationKind::Aurora => "≋",
        AnimationKind::Nebula => "✦",
        AnimationKind::Starfall => "☄",
        AnimationKind::Hollow => "☾",
        AnimationKind::Singularity => "◉",
        AnimationKind::Solstice => "☼",
        AnimationKind::Abyss => "∿",
        AnimationKind::Metropolis => "▦",
        AnimationKind::Tempest => "ϟ",
        AnimationKind::Reach => "♡",
        AnimationKind::Bloom => "✿",
        AnimationKind::Yokai => "⛩",
        AnimationKind::Rooftops => "⌂",
        AnimationKind::Amethyst => "◆",
        AnimationKind::TrainStation => "↠",
        AnimationKind::Balatro => "◌",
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
    settings: &mut Settings,
    hovered_kind: &mut Option<AnimationKind>,
) -> Option<AnimationKind> {
    let size = egui::vec2(width, CARD_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let ctx = ui.ctx().clone();
    let opacity = opacity.clamp(0.0, 1.0);
    let palette = palette_for(kind);

    let key = environment_key(kind);
    // Keep the favourite star and per-environment audio switch separate from
    // the launch hit areas, so toggling either never opens the environment.
    let favorite_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 25.0, rect.top() + 10.0),
        egui::vec2(20.0, 20.0),
    );
    let favorite_response = ui.interact(
        favorite_rect,
        egui::Id::new(("nexus_environment_favorite", index)),
        if interactive { egui::Sense::click() } else { egui::Sense::hover() },
    );
    let top_launch_rect = egui::Rect::from_min_max(
        rect.min,
        egui::pos2(favorite_rect.left() - 2.0, rect.bottom() - 31.0),
    );
    let control_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 111.0, rect.bottom() - 28.0),
        egui::vec2(101.0, 20.0),
    );
    let lower_left_launch_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left(), control_rect.top() - 3.0),
        egui::pos2(control_rect.left() - 3.0, rect.bottom()),
    );

    let launch_sense = if interactive { egui::Sense::click() } else { egui::Sense::hover() };
    let top_response = ui.interact(
        top_launch_rect,
        egui::Id::new(("nexus_card_launch_top_v4", index)),
        launch_sense,
    );
    let lower_response = ui.interact(
        lower_left_launch_rect,
        egui::Id::new(("nexus_card_launch_lower_v4", index)),
        launch_sense,
    );

    let muffled = audio
        .as_deref()
        .map(|engine| engine.environment_muffled(key))
        .unwrap_or(true);
    let control_enabled = interactive && audio.is_some();
    let control_response = ui.interact(
        control_rect,
        egui::Id::new(("nexus_environment_muffled_v4", index)),
        if control_enabled { egui::Sense::click() } else { egui::Sense::hover() },
    );

    // Hover follows the actual interactive regions (not the passive card
    // allocation), avoiding the overlapping-hit-test issue in the previous UI.
    let hovered = interactive
        && (top_response.hovered() || lower_response.hovered() || control_response.hovered() || favorite_response.hovered());
    if hovered {
        *hovered_kind = Some(kind);
    }
    let hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_card_hover_v4", index)),
        if hovered { 1.0 } else { 0.0 },
        0.15,
    );
    let pressed = ctx.animate_value_with_time(
        egui::Id::new(("nexus_card_pressed_v4", index)),
        if top_response.is_pointer_button_down_on() || lower_response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        0.055,
    );
    if hovered {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let visual_rect = rect.translate(egui::vec2(horizontal_offset, 0.0));
    let visual_control_rect = control_rect.translate(egui::vec2(horizontal_offset, 0.0));
    let painter = ui.painter();
    let clipped = painter.with_clip_rect(visual_rect);

    // Lift, deepen and brighten the panel as the pointer approaches it.
    painter.rect_filled(
        visual_rect.expand(2.0 + hover * 3.0),
        13.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.middle[0], palette.middle[1], palette.middle[2], (5.0 + hover * 20.0) as u8,
        ),
    );
    painter.rect_filled(
        visual_rect,
        11.0,
        egui::Color32::from_rgb(
            9 + (hover * 6.0) as u8,
            15 + (hover * 7.0) as u8,
            24 + (hover * 9.0) as u8,
        ),
    );

    clipped.circle_filled(
        visual_rect.left_top() + egui::vec2(25.0, 3.0),
        94.0 + hover * 24.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.start[0], palette.start[1], palette.start[2], (5.0 + hover * 22.0) as u8,
        ),
    );
    clipped.circle_filled(
        visual_rect.right_bottom() - egui::vec2(8.0, 8.0),
        86.0 + hover * 20.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.end[0], palette.end[1], palette.end[2], (4.0 + hover * 21.0) as u8,
        ),
    );

    // Gradient identity strip with a more noticeable, smoothly sweeping highlight.
    let gradient_rect = egui::Rect::from_min_max(
        visual_rect.left_top() + egui::vec2(1.0, 1.0),
        egui::pos2(visual_rect.right() - 1.0, visual_rect.top() + 8.0),
    );
    paint_gradient_bar(painter, gradient_rect, palette, opacity);
    let sweep_speed = 38.0 + hover * 70.0;
    let sweep_x = gradient_rect.left()
        + ((time * sweep_speed + index as f32 * 23.0).rem_euclid(gradient_rect.width().max(1.0)));
    painter.line_segment(
        [
            egui::pos2(sweep_x, gradient_rect.top() + 1.0),
            egui::pos2(sweep_x, gradient_rect.bottom() - 1.0),
        ],
        egui::Stroke::new(1.3 + hover * 0.8, fade_color(egui::Color32::WHITE, (0.25 + hover * 0.38) * opacity)),
    );

    // A brighter two-layer border and a small active rail make hover obvious.
    painter.rect_stroke(
        visual_rect,
        11.0,
        egui::Stroke::new(
            1.0 + hover * 1.25,
            egui::Color32::from_rgba_unmultiplied(
                palette.middle[0], palette.middle[1], palette.middle[2], ((58.0 + hover * 155.0) * opacity) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );
    if hover > 0.02 {
        painter.rect_stroke(
            visual_rect.expand(2.0 + hover * 2.0),
            13.0,
            egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgba_unmultiplied(
                    palette.end[0], palette.end[1], palette.end[2], (20.0 + hover * 55.0) as u8,
                ),
            ),
            egui::StrokeKind::Outside,
        );
    }

    // Favourite star (independent of the launch action).
    let favorite = settings.is_favorite(key);
    let star_color = if favorite {
        egui::Color32::from_rgb(255, 207, 112)
    } else {
        egui::Color32::from_rgb(131, 151, 166)
    };
    painter.text(
        favorite_rect.center() + egui::vec2(horizontal_offset, 0.0),
        egui::Align2::CENTER_CENTER,
        if favorite { "★" } else { "☆" },
        egui::FontId::proportional(16.0 + hover * 1.2),
        star_color,
    );
    if favorite_response.hovered() && interactive {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if favorite_response.clicked() && interactive {
        settings.toggle_favorite(key);
    }

    // Top metadata and animated module glyph.
    painter.text(
        visual_rect.left_top() + egui::vec2(16.0, 22.0),
        egui::Align2::LEFT_CENTER,
        format!("MODULE  {:02}", index + 1),
        egui::FontId::monospace(8.0),
        fade_color(MUTED, opacity),
    );
    let icon_center = visual_rect.right_top() + egui::vec2(-43.0, 35.0);
    painter.circle_filled(
        icon_center,
        17.0 + hover * 4.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.middle[0], palette.middle[1], palette.middle[2], (15.0 + hover * 32.0) as u8,
        ),
    );
    painter.circle_stroke(
        icon_center,
        17.0 + hover * 4.0,
        egui::Stroke::new(
            1.0 + hover * 0.8,
            egui::Color32::from_rgba_unmultiplied(
                palette.end[0], palette.end[1], palette.end[2], (65.0 + hover * 150.0) as u8,
            ),
        ),
    );
    painter.text(
        icon_center,
        egui::Align2::CENTER_CENTER,
        glyph_for(kind),
        egui::FontId::proportional(19.0 + hover * 3.0),
        fade_color(egui::Color32::from_rgb(palette.end[0], palette.end[1], palette.end[2]), opacity),
    );

    painter.text(
        visual_rect.left_top() + egui::vec2(16.0, 54.0),
        egui::Align2::LEFT_CENTER,
        kind.name(),
        egui::FontId::proportional(19.0 + hover * 1.0),
        fade_color(TEXT, opacity),
    );
    painter.text(
        visual_rect.left_top() + egui::vec2(16.0, 78.0),
        egui::Align2::LEFT_CENTER,
        kind.description(),
        egui::FontId::proportional(9.5),
        fade_color(egui::Color32::from_rgb(151, 169, 183), opacity),
    );

    // Tags appear directly on each environment card.
    let mut tag_x = visual_rect.left() + 16.0;
    let tag_y = visual_rect.top() + 101.0;
    for tag in tag::tags_for(kind) {
        let label = tag.label();
        let chip_width = 15.0 + label.chars().count() as f32 * 4.5;
        let chip_rect = egui::Rect::from_min_size(
            egui::pos2(tag_x, tag_y),
            egui::vec2(chip_width, 16.0),
        );
        let color = tag.color();
        clipped.rect_filled(
            chip_rect,
            5.0,
            egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], (20.0 * opacity) as u8),
        );
        clipped.rect_stroke(
            chip_rect,
            5.0,
            egui::Stroke::new(
                0.7_f32,
                egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], (72.0 * opacity) as u8),
            ),
            egui::StrokeKind::Inside,
        );
        clipped.text(
            chip_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::monospace(6.6),
            fade_color(egui::Color32::from_rgb(198, 211, 222), opacity),
        );
        tag_x += chip_width + 5.0;
    }

    // Breathing module-status indicator along the lower edge.
    let pulse = (time * 1.25 + index as f32 * 0.73).sin() * 0.5 + 0.5;
    let live_color = egui::Color32::from_rgb(palette.middle[0], palette.middle[1], palette.middle[2]);
    painter.circle_filled(
        visual_rect.left_bottom() + egui::vec2(19.0, -16.0),
        2.0 + pulse * 0.65 + hover * 0.6,
        fade_color(live_color, (0.60 + pulse * 0.35) * opacity),
    );
    painter.text(
        visual_rect.left_bottom() + egui::vec2(28.0, -16.0),
        egui::Align2::LEFT_CENTER,
        if hover > 0.35 { "READY  /  CLICK TO ENTER  ↗" } else { "MODULE READY" },
        egui::FontId::monospace(7.0),
        fade_color(
            if hover > 0.35 {
                egui::Color32::from_rgb(palette.end[0], palette.end[1], palette.end[2])
            } else {
                MUTED
            },
            opacity,
        ),
    );

    // Independent MUFFLED switch.
    let control_hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_environment_muffled_hover_v4", index)),
        if control_response.hovered() && control_enabled { 1.0 } else { 0.0 },
        0.12,
    );
    painter.rect_filled(
        visual_control_rect,
        6.0,
        egui::Color32::from_rgba_unmultiplied(5, 10, 17, (220.0 * opacity) as u8),
    );
    painter.rect_stroke(
        visual_control_rect,
        6.0,
        egui::Stroke::new(
            0.8 + control_hover * 0.5,
            egui::Color32::from_rgba_unmultiplied(
                palette.middle[0], palette.middle[1], palette.middle[2], (34.0 + control_hover * 110.0) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );
    let checkbox_rect = egui::Rect::from_center_size(
        egui::pos2(visual_control_rect.left() + 10.0, visual_control_rect.center().y),
        egui::vec2(13.0, 13.0),
    );
    let accent = egui::Color32::from_rgb(palette.middle[0], palette.middle[1], palette.middle[2]);
    paint_checkmark(painter, checkbox_rect, muffled, accent, opacity, control_hover);
    painter.text(
        egui::pos2(checkbox_rect.right() + 6.0, visual_control_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "MUFFLED",
        egui::FontId::monospace(7.0),
        fade_color(if muffled { egui::Color32::from_rgb(palette.end[0], palette.end[1], palette.end[2]) } else { MUTED }, opacity),
    );

    if control_enabled && control_response.clicked() {
        if let Some(engine) = audio.as_deref_mut() {
            engine.set_environment_muffled(key, !muffled);
        }
    }

    if hovered || (hover > 0.001 && hover < 0.999) || pressed > 0.001 || (control_hover > 0.001 && control_hover < 0.999) {
        ctx.request_repaint();
    }

    if interactive && (top_response.clicked() || lower_response.clicked()) {
        Some(kind)
    } else {
        None
    }
}

fn tag_filter_chip(ui: &mut egui::Ui, tag: Tag, selected: bool, opacity: f32) -> bool {
    let label = tag.label();
    let width = 17.0 + label.chars().count() as f32 * 5.2;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, 24.0),
        egui::Sense::click(),
    );
    let ctx = ui.ctx();
    let hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_tag_chip_hover", tag)),
        if response.hovered() { 1.0 } else { 0.0 },
        0.11,
    );
    let pressed = ctx.animate_value_with_time(
        egui::Id::new(("nexus_tag_chip_pressed", tag)),
        if response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        0.055,
    );
    let color = tag.color();
    let visual_rect = rect.translate(egui::vec2(0.0, pressed));
    let painter = ui.painter();
    let alpha = (if selected { 58.0 } else { 12.0 + hover * 26.0 }) * opacity;
    painter.rect_filled(
        visual_rect,
        7.0,
        egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], alpha as u8),
    );
    painter.rect_stroke(
        visual_rect,
        7.0,
        egui::Stroke::new(
            if selected { 1.15 } else { 0.75 + hover * 0.45 },
            egui::Color32::from_rgba_unmultiplied(
                color[0], color[1], color[2],
                if selected { (210.0 * opacity) as u8 } else { ((55.0 + hover * 125.0) * opacity) as u8 },
            ),
        ),
        egui::StrokeKind::Outside,
    );
    painter.text(
        visual_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(7.2),
        fade_color(
            if selected { egui::Color32::from_rgb(235, 244, 250) } else { egui::Color32::from_rgb(151, 174, 190) },
            opacity,
        ),
    );
    if response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        ctx.request_repaint();
    }
    if (hover > 0.001 && hover < 0.999) || pressed > 0.001 {
        ctx.request_repaint();
    }
    response.clicked()
}

fn paint_gradient_bar(
    painter: &egui::Painter,
    rect: egui::Rect,
    palette: CardPalette,
    opacity: f32,
) {
    const SEGMENTS: usize = 28;
    let clipped = painter.with_clip_rect(rect);
    for i in 0..SEGMENTS {
        let t0 = i as f32 / SEGMENTS as f32;
        let t1 = (i + 1) as f32 / SEGMENTS as f32;
        let color = gradient_color(palette, (t0 + t1) * 0.5);
        let x0 = rect.left() + rect.width() * t0;
        let x1 = rect.left() + rect.width() * t1 + 0.6;
        clipped.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(x0, rect.top()),
                egui::pos2(x1, rect.bottom()),
            ),
            0.0,
            egui::Color32::from_rgba_unmultiplied(
                color[0], color[1], color[2], (188.0 * opacity) as u8,
            ),
        );
    }
}

fn gradient_color(palette: CardPalette, t: f32) -> [u8; 3] {
    if t < 0.5 {
        mix_rgb(palette.start, palette.middle, t * 2.0)
    } else {
        mix_rgb(palette.middle, palette.end, (t - 0.5) * 2.0)
    }
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}
