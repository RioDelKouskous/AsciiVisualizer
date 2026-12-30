use crate::animations::AnimationKind;
use crate::audio::AudioEngine;
use crate::engine::{Animation, Frame};
use eframe::egui;
use super::tag::{self, Tag};
use super::system_panels;

const BG: egui::Color32 = egui::Color32::from_rgb(5, 8, 14);
const PANEL: egui::Color32 = egui::Color32::from_rgb(10, 15, 24);
const TEXT: egui::Color32 = egui::Color32::from_rgb(229, 239, 247);
const MUTED: egui::Color32 = egui::Color32::from_rgb(112, 132, 151);
const CYAN: egui::Color32 = egui::Color32::from_rgb(91, 220, 245);

const DESKTOP_PAGE_SIZE: usize = 10;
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

pub struct LivePreview {
    active_kind: Option<AnimationKind>,
    animation: Option<Box<dyn Animation>>,
    frame: Frame,
    last_time: f32,
}
impl Default for LivePreview {
    fn default() -> Self {
        Self { active_kind: None, animation: None, frame: Vec::new(), last_time: 0.0 }
    }
}
impl LivePreview {
    fn update_for(&mut self, kind: AnimationKind, time: f32) {
        if self.active_kind != Some(kind) {
            let mut animation = kind.create();
            animation.set_cell_aspect(0.66);
            animation.resize(18, 9);
            self.frame = animation.update(0.0);
            self.animation = Some(animation);
            self.active_kind = Some(kind);
            self.last_time = time;
        }
        let delta = (time - self.last_time).clamp(0.0, 0.05);
        self.last_time = time;
        if delta > 0.0 {
            if let Some(animation) = self.animation.as_mut() {
                self.frame = animation.update(delta);
            }
        }
    }
    fn clear(&mut self) {
        self.active_kind = None;
        self.animation = None;
        self.frame.clear();
        self.last_time = 0.0;
    }

    fn paint(&self, painter: &egui::Painter, rect: egui::Rect, opacity: f32) {
        if self.frame.is_empty() { return; }
        let opacity = opacity.clamp(0.0, 1.0);
        let clipped = painter.with_clip_rect(rect);
        clipped.rect_filled(rect, 5.0,
            egui::Color32::from_rgba_unmultiplied(3, 7, 13, (220.0 * opacity) as u8));
        clipped.rect_stroke(rect, 5.0,
            egui::Stroke::new(0.8_f32, egui::Color32::from_rgba_unmultiplied(104, 151, 174, (125.0 * opacity) as u8)),
            egui::StrokeKind::Inside);
        let rows = self.frame.len().max(1);
        let columns = self.frame.first().map_or(1, |row| row.len()).max(1);
        let cell_w = rect.width() / columns as f32;
        let cell_h = rect.height() / rows as f32;
        let font_size = (cell_h * 1.12).clamp(4.0, 7.0);
        for (y, row) in self.frame.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let Some(cell) = cell else { continue; };
                if cell.character == ' ' { continue; }
                let color = egui::Color32::from_rgba_unmultiplied(
                    cell.color[0], cell.color[1], cell.color[2], (255.0 * opacity) as u8,
                );
                clipped.text(
                    egui::pos2(rect.left() + (x as f32 + 0.5) * cell_w,
                               rect.top() + (y as f32 + 0.5) * cell_h),
                    egui::Align2::CENTER_CENTER,
                    cell.character.to_string(),
                    egui::FontId::monospace(font_size),
                    color,
                );
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum MenuAction {
    Launch(AnimationKind),
    Open2048,
    OpenRng,
    OpenHackArchive,
    StartEndSequence,
}

#[derive(Clone, Copy)]
enum AnimationCardAction {
    Launch(AnimationKind),
    OpenEndPrompt,
    CancelEndPrompt,
    ConfirmEndSequence,
}

pub fn show(
    ui: &mut egui::Ui,
    mut audio: Option<&mut AudioEngine>,
    live_preview: &mut LivePreview,
    live_preview_enabled: &mut bool,
    _ui_scale: &mut f32,
    always_on_top: &mut bool,
    borderless: &mut bool,
    discord_rpc_enabled: &mut bool,
    carmine_eye_gpu_enabled: &mut bool,
    matrix_hack_unlocked: bool,
    matrix_hack_unseen: bool,
    interaction_locked: bool,
    nexus_os_unlocked: bool,
    archive_records_unlocked: usize,
) -> Option<MenuAction> {
    let audio_available = audio.is_some();
    let ctx = ui.ctx().clone();
    let time = ctx.input(|i| i.time) as f32;
    if !*live_preview_enabled {
        live_preview.clear();
    }

    let environment_kinds = {
        let mut kinds = vec![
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
            AnimationKind::Cloudspire,
            AnimationKind::Pressure,
            AnimationKind::Paleoreef,
            AnimationKind::Tempest,
            AnimationKind::Reach,
            AnimationKind::Bloom,
            AnimationKind::Yokai,
            AnimationKind::Rooftops,
            AnimationKind::Amethyst,
            AnimationKind::TrainStation,
            AnimationKind::Balatro,
            AnimationKind::Eclipse,
            AnimationKind::Cityfall,
            AnimationKind::Fallout,
            AnimationKind::DeadChannel,
            AnimationKind::Flood,
            AnimationKind::Rainline,
            AnimationKind::SunkenCathedral,
            AnimationKind::Emberfall,
            AnimationKind::TheLongHour,
        ];
        if super::game_2048::origin_is_unlocked() {
            kinds.push(AnimationKind::Origin);
        }
        kinds
    };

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
    let mut settings_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_system_settings_open"))
            .unwrap_or(false)
    });
    let mut environment_plus_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_environment_plus_open"))
            .unwrap_or(false)
    });
    let mut environment_plus_transition = ctx.data(|data| {
        data.get_temp::<Option<(f64, bool)>>(egui::Id::new("nexus_environment_plus_transition"))
            .unwrap_or(None)
    });
    let mut environment_plus_transition_active = false;
    if let Some((started_at, target_open)) = environment_plus_transition {
        let elapsed = (time as f64 - started_at).max(0.0) as f32;
        // The curtain fully covers the old page at the midpoint. Only then do
        // we swap the page underneath, so both directions feel like one move.
        if elapsed >= 0.44 && environment_plus_open != target_open {
            environment_plus_open = target_open;
            if !target_open {
                current_page = 0;
                transition_state = None;
            }
        }
        if elapsed >= 0.88 {
            environment_plus_transition = None;
        } else {
            environment_plus_transition_active = true;
        }
    }
    let mut vault_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_vault_open"))
            .unwrap_or(false)
    });
    let mut vault_transition = ctx.data(|data| {
        data.get_temp::<Option<(f64, bool)>>(egui::Id::new("nexus_vault_transition"))
            .unwrap_or(None)
    });
    let mut vault_transition_active = false;
    if let Some((started_at, target_open)) = vault_transition {
        let elapsed = (time as f64 - started_at).max(0.0) as f32;
        if elapsed >= 0.35 && vault_open != target_open {
            vault_open = target_open;
        }
        if elapsed >= 0.70 {
            vault_transition = None;
        } else {
            vault_transition_active = true;
        }
    }
    let interaction_locked = interaction_locked || environment_plus_transition_active || vault_transition_active;
    let mut end_prompt_open = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_end_prompt_open"))
            .unwrap_or(false)
    });
    let mut end_prompt_closing_at = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_end_prompt_closing_at"))
            .unwrap_or(-10.0)
    });
    let mut end_prompt_confirmed_at = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_end_prompt_confirmed_at"))
            .unwrap_or(-10.0)
    });
    let end_button_unlocked = ctx
        .data(|data| data.get_temp::<bool>(egui::Id::new("nexus_end_button_unlocked")))
        .unwrap_or_else(|| crate::settings::load().end_button_available());
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_end_button_unlocked"), end_button_unlocked);
    });
    let mut filter_anchor: Option<egui::Rect> = None;

    let mut requested_page: Option<(usize, f32)> = None;
    let mut query_changed = false;
    let mut selected = None;

    let closing_elapsed = (time as f64 - end_prompt_closing_at).max(0.0) as f32;
    let confirmed_elapsed = (time as f64 - end_prompt_confirmed_at).max(0.0) as f32;
    if end_prompt_open && end_prompt_closing_at >= 0.0 && closing_elapsed >= 0.26 {
        end_prompt_open = false;
        end_prompt_closing_at = -10.0;
    }
    let end_prompt_opacity = if end_prompt_closing_at >= 0.0 {
        (1.0 - closing_elapsed / 0.26).clamp(0.0, 1.0)
    } else if end_prompt_confirmed_at >= 0.0 {
        (1.0 - confirmed_elapsed / 0.30).clamp(0.0, 1.0)
    } else {
        1.0
    };
    if end_prompt_open && end_prompt_confirmed_at >= 0.0 && confirmed_elapsed >= 0.30 {
        selected = Some(MenuAction::StartEndSequence);
        end_prompt_open = false;
        end_prompt_confirmed_at = -10.0;
        end_prompt_closing_at = -10.0;
    }

    let screen = ui.max_rect();
    #[cfg(target_os = "android")]
    let swipe_direction = if interaction_locked { None } else { detect_library_swipe(&ctx, screen) };
    #[cfg(not(target_os = "android"))]
    let swipe_direction: Option<f32> = None;
    paint_background(ui, screen, time, environment_plus_open);

    // The Vault is a full-page destination inside the library experience.
    // Keeping it here avoids changing the app's primary screen routing.
    if vault_open {
        let back_requested = show_vault_page(&ctx, screen, time);
        let escape_requested = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        if !interaction_locked && (back_requested || escape_requested) && vault_transition.is_none() {
            vault_transition = Some((time as f64, false));
        }
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new("nexus_vault_open"), vault_open);
            data.insert_temp(egui::Id::new("nexus_vault_transition"), vault_transition);
            data.insert_temp(egui::Id::new("nexus_system_settings_open"), false);
        });
        if let Some((started_at, target_open)) = vault_transition {
            let elapsed = (time as f64 - started_at).max(0.0) as f32;
            paint_vault_transition(&ctx, screen, elapsed, target_open);
        }
        ctx.request_repaint();
        return None;
    }

    // The library is responsive to the actual logical window size. The
    // ScrollArea is a safety net for short windows, unusual DPI scaling, and
    // users who resize NEXUS to a compact floating panel.
    egui::ScrollArea::vertical()
        .id_salt("nexus_library_vertical_failsafe")
        .auto_shrink([false, false])
        .show(ui, |scroll_ui| {
            scroll_ui.set_min_height(screen.height());
            scroll_ui.with_layout(
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
            if environment_plus_open {
                let (back_requested, launch_requested) = show_environment_plus_page(ui, time);
                let escape_requested = !interaction_locked
                    && ctx.input(|input| input.key_pressed(egui::Key::Escape));
                if (back_requested || escape_requested)
                    && environment_plus_transition.is_none()
                {
                    environment_plus_transition = Some((time as f64, false));
                    environment_plus_transition_active = true;
                }
                if let Some(kind) = launch_requested {
                    if !escape_requested && !environment_plus_transition_active {
                        selected = Some(MenuAction::Launch(kind));
                    }
                }
                return;
            }

            let kinds = environment_kinds.clone();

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
                    matches_query && matches_tags
                })
                .collect();

            let columns = if ui.available_width() >= 650.0 { 2 } else { 1 };
            let viewport_height = screen.height();
            let is_android = cfg!(target_os = "android");
            let compact_layout = is_android || viewport_height < 1120.0;
            let very_compact_layout = is_android || viewport_height < 780.0;

            // At 1080p with 120% Windows scaling the logical height is usually
            // around 900 points. Show fewer cards per page and use shorter cards
            // so pagination remains visible without scrolling in the common case.
            let page_size = if very_compact_layout {
                if columns == 2 { 4 } else { 3 }
            } else if compact_layout {
                if columns == 2 { 6 } else { 4 }
            } else {
                DESKTOP_PAGE_SIZE
            };
            let card_height = if very_compact_layout {
                if is_android { 104.0_f32 } else { 112.0_f32 }
            } else if compact_layout {
                124.0_f32
            } else {
                CARD_HEIGHT
            };
            let card_gap = if is_android { 8.0_f32 } else if compact_layout { 10.0_f32 } else { CARD_GAP };

            let page_count = filtered_kinds.len().div_ceil(page_size).max(1);
            current_page = current_page.min(page_count - 1);

            let rows = page_size.div_ceil(columns);
            let cards_height = rows as f32 * card_height
                + (rows.saturating_sub(1)) as f32 * card_gap;
            let content_height = 126.0 + 58.0 + cards_height + 78.0 + 140.0 + 34.0;
            let top_space = ((viewport_height - content_height) * 0.5)
                .max(if compact_layout { 8.0 } else { 14.0 });
            ui.add_space(top_space);
            if compact_layout {
                ui.label(
                    egui::RichText::new("COMPACT VIEW  ·  SCROLL IF THE FOOTER IS OUT OF VIEW")
                        .size(7.0)
                        .color(egui::Color32::from_rgb(70, 99, 116)),
                );
                ui.add_space(3.0);
            }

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

            ui.add_space(13.0);

            // Search, tag filter and Deluxe now live in one compact toolbar.
            // The search field is nudged left so the gold entry has room beside it.
            let filter_button_width = 42.0;
            let deluxe_button_width = 154.0;
            let search_width = (ui.available_width() - 228.0).clamp(120.0, 340.0);
            let search_row_width = search_width + 8.0 + filter_button_width + 8.0 + deluxe_button_width;

            ui.horizontal(|ui| {
                let left_offset = ((ui.available_width() - search_row_width) * 0.5 - 18.0).max(0.0);
                ui.add_space(left_offset);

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
                    let (icon_rect, _) = ui.allocate_exact_size(
                        egui::vec2(23.0, 24.0),
                        egui::Sense::hover(),
                    );
                    let icon_center = icon_rect.center() + egui::vec2(-1.0, -1.0);
                    let icon_color = egui::Color32::from_rgb(116, 218, 241);
                    ui.painter().circle_stroke(
                        icon_center,
                        5.6,
                        egui::Stroke::new(1.7_f32, icon_color),
                    );
                    ui.painter().line_segment(
                        [
                            icon_center + egui::vec2(4.0, 4.0),
                            icon_center + egui::vec2(8.0, 8.0),
                        ],
                        egui::Stroke::new(1.8_f32, icon_color),
                    );
                    ui.add_space(3.0);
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
                        1.0_f32 + filter_hover * 0.7,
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
                        egui::Stroke::new(1.35_f32, icon_color),
                    );
                    filter_painter.circle_filled(
                        icon_center + egui::vec2(knob_x, y),
                        2.15 + filter_hover * 0.25,
                        filter_fill,
                    );
                    filter_painter.circle_stroke(
                        icon_center + egui::vec2(knob_x, y),
                        2.15 + filter_hover * 0.25,
                        egui::Stroke::new(1.25_f32, icon_color),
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

                ui.add_space(8.0);
                if environment_plus_entry(ui, time)
                    && environment_plus_transition.is_none()
                {
                    environment_plus_transition = Some((time as f64, true));
                    ctx.request_repaint();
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

            // Horizontal touch swipes mirror the arrow controls. A left swipe
            // advances; a right swipe goes back. Arrows remain available.
            if !page_is_animating {
                if let Some(direction) = swipe_direction.filter(|_| page_count > 1) {
                    let target = if direction > 0.0 {
                        if current_page + 1 >= page_count { 0 } else { current_page + 1 }
                    } else if current_page == 0 {
                        page_count - 1
                    } else {
                        current_page - 1
                    };
                    requested_page = Some((target, direction));
                    selected = None; // A swipe must never activate the card underneath it.
                }
            }

            let start = current_page * page_size;
            let end = (start + page_size).min(filtered_kinds.len());
            let visible_kinds = &filtered_kinds[start..end];

            // ── Gradient environment cards ────────────────────────────────
            let available_width = ui.available_width();
            let card_width = if is_android {
                ((available_width.min(900.0)
                    - (columns - 1) as f32 * card_gap)
                    / columns as f32)
                    .clamp(180.0, 440.0)
            } else {
                ((available_width.min(770.0)
                    - (columns - 1) as f32 * card_gap)
                    / columns as f32)
                    .clamp(240.0, 360.0)
            };
            let grid_width = columns as f32 * card_width
                + (columns - 1) as f32 * card_gap;

            ui.horizontal(|ui| {
                ui.add_space(((available_width - grid_width) * 0.5).max(0.0));
                egui::Grid::new("nexus_library_grid_v2")
                    .num_columns(columns)
                    .spacing(egui::vec2(card_gap, card_gap))
                    .show(ui, |ui| {
                        for slot in 0..page_size {
                            if let Some(kind) = visible_kinds.get(slot) {
                                let index = start + slot;
                                if let Some(action) = animation_card(
                                    ui,
                                    *kind,
                                    index,
                                    card_width,
                                    card_height,
                                    time,
                                    card_opacity,
                                    card_offset,
                                    !page_is_animating,
                                    audio.as_deref_mut(),
                                    live_preview,
                                    *live_preview_enabled,
                                    end_button_unlocked,
                                    end_prompt_open,
                                    end_prompt_opacity,
                                    end_prompt_closing_at < 0.0 && end_prompt_confirmed_at < 0.0,
                                ) {
                                    match action {
                                        AnimationCardAction::Launch(result) => {
                                            selected = Some(MenuAction::Launch(result));
                                        }
                                        AnimationCardAction::OpenEndPrompt => {
                                            end_prompt_open = true;
                                            end_prompt_closing_at = -10.0;
                                            end_prompt_confirmed_at = -10.0;
                                        }
                                        AnimationCardAction::CancelEndPrompt => {
                                            end_prompt_closing_at = time as f64;
                                        }
                                        AnimationCardAction::ConfirmEndSequence => {
                                            end_prompt_confirmed_at = time as f64;
                                        }
                                    }
                                }
                            } else {
                                let (empty_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(card_width, card_height),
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
                                            1.0_f32,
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
                        // Pagination wraps at both ends: the left arrow on
                        // page 1 jumps to the final page instead of disabling.
                        let can_change_page = page_count > 1 && !page_is_animating;
                        let has_previous = can_change_page;
                        let has_next = can_change_page;

                        if page_arrow(ui, true, has_previous, time) {
                            let target = if current_page == 0 {
                                page_count - 1
                            } else {
                                current_page - 1
                            };
                            requested_page = Some((target, -1.0));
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
                            let target = if current_page + 1 >= page_count {
                                0
                            } else {
                                current_page + 1
                            };
                            requested_page = Some((target, 1.0));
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
                    egui::vec2(footer_width, 22.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_width(footer_width);

                        // Always-on-top pin: drawn with vectors so it never
                        // depends on a font glyph being available.
                        let (pin_rect, pin_response) = ui.allocate_exact_size(
                            egui::vec2(24.0, 20.0),
                            egui::Sense::click(),
                        );
                        let pin_color = if *always_on_top {
                            egui::Color32::from_rgb(116, 225, 245)
                        } else {
                            egui::Color32::from_rgb(92, 119, 137)
                        };
                        let pin_center = pin_rect.center();
                        let pin_painter = ui.painter();
                        pin_painter.line_segment(
                            [pin_center + egui::vec2(-4.5, -6.0), pin_center + egui::vec2(4.5, -6.0)],
                            egui::Stroke::new(1.35_f32, pin_color),
                        );
                        pin_painter.line_segment(
                            [pin_center + egui::vec2(-3.5, -6.0), pin_center + egui::vec2(-2.0, 1.0)],
                            egui::Stroke::new(1.35_f32, pin_color),
                        );
                        pin_painter.line_segment(
                            [pin_center + egui::vec2(3.5, -6.0), pin_center + egui::vec2(2.0, 1.0)],
                            egui::Stroke::new(1.35_f32, pin_color),
                        );
                        pin_painter.line_segment(
                            [pin_center + egui::vec2(-2.0, 1.0), pin_center + egui::vec2(2.0, 1.0)],
                            egui::Stroke::new(1.35_f32, pin_color),
                        );
                        pin_painter.line_segment(
                            [pin_center + egui::vec2(0.0, 1.0), pin_center + egui::vec2(0.0, 7.0)],
                            egui::Stroke::new(1.5_f32, pin_color),
                        );
                        let _pin_tooltip = pin_response.clone().on_hover_text(if *always_on_top {
                            "Release NEXUS from always on top"
                        } else {
                            "Keep NEXUS always on top"
                        });
                        if pin_response.clicked() {
                            *always_on_top = !*always_on_top;
                        }

                        ui.add_space(5.0);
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

                            // Aura RNG launcher: a compact violet control beside the 2048 shortcut.
                            let (rng_rect, rng_response) = ui.allocate_exact_size(
                                egui::vec2(39.0, 20.0),
                                egui::Sense::click(),
                            );
                            let rng_hover = rng_response.hovered();
                            let rng_color = if rng_hover {
                                egui::Color32::from_rgb(211, 170, 255)
                            } else {
                                egui::Color32::from_rgb(143, 111, 190)
                            };
                            ui.painter().rect_filled(
                                rng_rect.shrink2(egui::vec2(1.0, 2.0)),
                                4.0,
                                egui::Color32::from_rgba_unmultiplied(75, 43, 112, if rng_hover { 115 } else { 58 }),
                            );
                            ui.painter().rect_stroke(
                                rng_rect.shrink2(egui::vec2(1.0, 2.0)),
                                4.0,
                                egui::Stroke::new(if rng_hover { 1.25 } else { 0.8 }, rng_color),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                rng_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "AURA",
                                egui::FontId::monospace(8.0),
                                rng_color,
                            );
                            rng_response.clone().on_hover_text("Aura RNG / discover cosmetic auras");
                            if rng_response.clicked() {
                                selected = Some(MenuAction::OpenRng);
                            }

                            // Secret 2048 launcher: a tiny custom 3x3 grid.
                            let (game_rect, game_response) = ui.allocate_exact_size(
                                egui::vec2(23.0, 20.0),
                                egui::Sense::click(),
                            );
                            let game_color = if game_response.hovered() {
                                egui::Color32::from_rgb(123, 225, 245)
                            } else {
                                egui::Color32::from_rgb(77, 111, 130)
                            };
                            let cell = 4.0_f32;
                            let gap = 1.5_f32;
                            let grid_w = cell * 3.0 + gap * 2.0;
                            let grid_h = grid_w;
                            let start = game_rect.center() - egui::vec2(grid_w, grid_h) * 0.5;
                            for row in 0..3 {
                                for column in 0..3 {
                                    let cell_rect = egui::Rect::from_min_size(
                                        start + egui::vec2(column as f32 * (cell + gap), row as f32 * (cell + gap)),
                                        egui::vec2(cell, cell),
                                    );
                                    ui.painter().rect_filled(cell_rect, 1.0, game_color);
                                }
                            }
                            let _game_tooltip = game_response
                                .clone()
                                .on_hover_text("There is something hidden here");
                            if game_response.clicked() {
                                selected = Some(MenuAction::Open2048);
                            }

                            // The archive node is always visible. Before the Matrix
                            // anomaly is found it remains locked and answers with a hint.
                            let (hack_rect, hack_response) = ui.allocate_exact_size(
                                egui::vec2(31.0, 20.0),
                                egui::Sense::click(),
                            );
                            let pulse = if matrix_hack_unlocked && matrix_hack_unseen {
                                ctx.request_repaint();
                                (time * 5.4).sin().abs()
                            } else if hack_response.hovered() {
                                0.85
                            } else if matrix_hack_unlocked {
                                0.18
                            } else {
                                0.07
                            };
                            let hack_color = if matrix_hack_unlocked {
                                egui::Color32::from_rgb(255, 65, 78)
                            } else if hack_response.hovered() {
                                egui::Color32::from_rgb(190, 75, 88)
                            } else {
                                egui::Color32::from_rgb(103, 65, 76)
                            };
                            let hack_painter = ui.painter();
                            hack_painter.circle_filled(
                                hack_rect.center(),
                                11.0 + pulse * 4.0,
                                egui::Color32::from_rgba_unmultiplied(
                                    255, 35, 54,
                                    if matrix_hack_unlocked { (10.0 + pulse * if matrix_hack_unseen { 45.0 } else { 18.0 }) as u8 }
                                    else { (5.0 + pulse * 17.0) as u8 },
                                ),
                            );
                            let icon_rect = hack_rect.shrink2(egui::vec2(2.0, 3.0));
                            hack_painter.rect_filled(
                                icon_rect,
                                3.0,
                                egui::Color32::from_rgba_unmultiplied(12, 12, 20, if matrix_hack_unlocked { 220 } else { 180 }),
                            );
                            hack_painter.rect_stroke(
                                icon_rect,
                                3.0,
                                egui::Stroke::new(
                                    0.8_f32 + pulse * 0.9,
                                    egui::Color32::from_rgba_unmultiplied(
                                        hack_color.r(), hack_color.g(), hack_color.b(),
                                        if matrix_hack_unlocked {
                                            (105.0 + pulse * if matrix_hack_unseen { 150.0 } else { 70.0 }) as u8
                                        } else {
                                            (65.0 + pulse * 95.0) as u8
                                        },
                                    ),
                                ),
                                egui::StrokeKind::Outside,
                            );
                            hack_painter.text(
                                hack_rect.center() + egui::vec2(-1.0, 0.0),
                                egui::Align2::CENTER_CENTER,
                                "01",
                                egui::FontId::monospace(9.0),
                                egui::Color32::from_rgba_unmultiplied(
                                    255, 105, 113,
                                    if matrix_hack_unlocked { (150.0 + pulse * 105.0) as u8 } else { (65.0 + pulse * 90.0) as u8 },
                                ),
                            );
                            // Tiny padlock indicator while the node is inaccessible.
                            if !matrix_hack_unlocked {
                                let lock_center = hack_rect.right_top() + egui::vec2(-6.0, 13.0);
                                hack_painter.circle_stroke(
                                    lock_center + egui::vec2(0.0, -1.7),
                                    2.2,
                                    egui::Stroke::new(0.8_f32, hack_color),
                                );
                                hack_painter.rect_filled(
                                    egui::Rect::from_center_size(lock_center + egui::vec2(0.0, 1.7), egui::vec2(5.3, 4.2)),
                                    0.7,
                                    hack_color,
                                );
                            }
                            hack_painter.line_segment(
                                [hack_rect.left_center() + egui::vec2(2.0, 0.0), hack_rect.left_center() + egui::vec2(5.0, 0.0)],
                                egui::Stroke::new(1.0_f32, hack_color),
                            );
                            let _hack_tooltip = hack_response.clone().on_hover_text(if matrix_hack_unlocked {
                                "Restricted archive / binary node"
                            } else {
                                "Access denied / find the anomaly in the MATRIX"
                            });
                            if hack_response.clicked() {
                                if matrix_hack_unlocked {
                                    selected = Some(MenuAction::OpenHackArchive);
                                } else {
                                    ctx.data_mut(|data| {
                                        data.insert_temp(
                                            egui::Id::new("nexus_matrix_access_denied_until"),
                                            (time as f64) + 2.9,
                                        );
                                    });
                                }
                            }

                            // Vault launcher: a small vector-drawn lock beside settings.
                            let (vault_rect, vault_response) = ui.allocate_exact_size(
                                egui::vec2(23.0, 20.0),
                                egui::Sense::click(),
                            );
                            let vault_color = if vault_response.hovered() {
                                egui::Color32::from_rgb(225, 190, 112)
                            } else {
                                egui::Color32::from_rgb(105, 127, 145)
                            };
                            let vault_center = vault_rect.center();
                            let vault_painter = ui.painter();
                            vault_painter.circle_stroke(
                                vault_center + egui::vec2(0.0, -2.0),
                                4.0,
                                egui::Stroke::new(1.35_f32, vault_color),
                            );
                            vault_painter.rect_filled(
                                egui::Rect::from_center_size(
                                    vault_center + egui::vec2(0.0, 3.0),
                                    egui::vec2(11.0, 8.0),
                                ),
                                2.0,
                                egui::Color32::from_rgba_unmultiplied(15, 25, 34, 210),
                            );
                            vault_painter.rect_stroke(
                                egui::Rect::from_center_size(
                                    vault_center + egui::vec2(0.0, 3.0),
                                    egui::vec2(11.0, 8.0),
                                ),
                                2.0,
                                egui::Stroke::new(1.2_f32, vault_color),
                                egui::StrokeKind::Outside,
                            );
                            vault_painter.circle_filled(
                                vault_center + egui::vec2(0.0, 2.0),
                                1.0,
                                vault_color,
                            );
                            vault_painter.line_segment(
                                [vault_center + egui::vec2(0.0, 3.0), vault_center + egui::vec2(0.0, 5.2)],
                                egui::Stroke::new(1.0_f32, vault_color),
                            );
                            let _vault_tooltip = vault_response
                                .clone()
                                .on_hover_text("Vault of secrets");
                            if vault_response.clicked() && vault_transition.is_none() {
                                vault_transition = Some((time as f64, true));
                                settings_open = false;
                            }

                            // Settings launcher: vector-drawn gear, not a font glyph.
                            let (settings_rect, settings_response) = ui.allocate_exact_size(
                                egui::vec2(23.0, 20.0),
                                egui::Sense::click(),
                            );
                            let settings_color = if settings_response.hovered() || settings_open {
                                egui::Color32::from_rgb(123, 225, 245)
                            } else {
                                egui::Color32::from_rgb(77, 111, 130)
                            };
                            let settings_center = settings_rect.center();
                            let settings_painter = ui.painter();
                            settings_painter.circle_stroke(
                                settings_center,
                                5.2,
                                egui::Stroke::new(1.35_f32, settings_color),
                            );
                            settings_painter.circle_filled(
                                settings_center,
                                1.8,
                                settings_color,
                            );
                            for spoke in 0..8 {
                                let angle = spoke as f32 * std::f32::consts::TAU / 8.0;
                                let inner = settings_center + egui::vec2(angle.cos(), angle.sin()) * 6.0;
                                let outer = settings_center + egui::vec2(angle.cos(), angle.sin()) * 8.2;
                                settings_painter.line_segment(
                                    [inner, outer],
                                    egui::Stroke::new(1.45_f32, settings_color),
                                );
                            }
                            let _settings_tooltip = settings_response
                                .clone()
                                .on_hover_text("System settings");
                            if settings_response.clicked() {
                                settings_open = !settings_open;
                            }
                        });
                        if cfg!(target_os = "android") {
                            ui.add_space(26.0);
                        }
                    },
                );
            });
                },
            );
        });

    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_system_settings_open"), settings_open);
    });
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_environment_plus_open"), environment_plus_open);
        data.insert_temp(
            egui::Id::new("nexus_environment_plus_transition"),
            environment_plus_transition,
        );
    });

    // Compact system-settings panel, opened from the gear in the library footer.
    // It floats above the library instead of shifting the environment cards.
    if settings_open {
        let popup_width = if cfg!(target_os = "android") {
            (screen.width() - 24.0).clamp(220.0, 360.0)
        } else {
            318.0_f32
        };
        let settings_snapshot = crate::settings::load();
        let has_key_reward = settings_snapshot.has_redeemed_code("8192KEY");
        let secret_event_count = [
            settings_snapshot.matrix_hack_unlocked,
            settings_snapshot.archive_singularity_record_unlocked,
            settings_snapshot.archive_interruption_record_unlocked,
        ]
        .into_iter()
        .filter(|unlocked| *unlocked)
        .count();
        let secret_event_height = if secret_event_count > 0 {
            18.0_f32 + secret_event_count as f32 * 57.0
        } else {
            0.0_f32
        };
        let base_popup_height = if cfg!(target_os = "android") {
            if has_key_reward { 500.0_f32 } else { 322.0_f32 }
        } else if has_key_reward {
            540.0_f32
        } else {
            432.0_f32
        };
        let desired_popup_height = base_popup_height + secret_event_height;
        let popup_height = desired_popup_height.min((screen.height() - 24.0).max(160.0));
        let popup_x = (screen.right() - popup_width - 12.0).max(screen.left() + 12.0);
        let popup_y = (screen.bottom() - popup_height - 12.0).max(screen.top() + 12.0);
        egui::Area::new(egui::Id::new("nexus_system_settings_panel"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(popup_x, popup_y))
            .show(&ctx, |ui| {
                ui.set_width(popup_width);
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(8, 15, 25))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 125, 151)))
                    .corner_radius(13)
                    .inner_margin(egui::Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(popup_width - 28.0);
                        egui::ScrollArea::vertical()
                            .id_salt("nexus_system_settings_scroll")
                            .max_height((popup_height - 28.0).max(132.0))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(popup_width - 28.0);
                                ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("SYSTEM SETTINGS")
                                        .size(10.0)
                                        .strong()
                                        .color(TEXT),
                                );
                                ui.label(
                                    egui::RichText::new("WINDOW / DISCORD")
                                        .size(7.0)
                                        .color(MUTED),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button(
                                        egui::RichText::new("DIAGNOSTICS")
                                            .monospace()
                                            .size(7.0)
                                            .color(CYAN),
                                    ).clicked() {
                                        ctx.data_mut(|data| {
                                            data.insert_temp(
                                                egui::Id::new("nexus_system_diagnostics_open"),
                                                true,
                                            );
                                        });
                                        settings_open = false;
                                    }
                                    let close = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("X")
                                                .size(9.0)
                                                .strong()
                                                .color(MUTED),
                                        )
                                        .fill(egui::Color32::TRANSPARENT)
                                        .stroke(egui::Stroke::NONE),
                                    );
                                    if close.clicked() {
                                        settings_open = false;
                                    }
                                },
                            );
                        });

                        #[allow(unused_mut)]
                        let mut saved_settings = settings_snapshot.clone();

                        #[cfg(target_os = "android")]
                        {
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new("INTERFACE SCALE")
                                    .size(7.5)
                                    .strong()
                                    .color(MUTED),
                            );
                            let mut scale_reset = false;
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{:.0}%", *_ui_scale * 100.0))
                                        .size(9.0)
                                        .strong()
                                        .color(TEXT),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("RESET").clicked() {
                                        *_ui_scale = 0.82;
                                        scale_reset = true;
                                    }
                                });
                            });
                            let scale_response = ui.add(
                                egui::Slider::new(_ui_scale, 0.70..=1.15)
                                    .step_by(0.05)
                                    .show_value(false),
                            );
                            if scale_response.changed() || scale_reset {
                                *_ui_scale = (*_ui_scale).clamp(0.70, 1.15);
                                saved_settings.ui_scale = *_ui_scale;
                                crate::settings::save(saved_settings.clone());
                                ctx.set_zoom_factor(*_ui_scale);
                            }
                            ui.label(
                                egui::RichText::new("Changes apply immediately.")
                                    .size(6.5)
                                    .color(MUTED),
                            );
                        }

                        ui.add_space(10.0);
                        if borderless_toggle_row(ui, *borderless) {
                            *borderless = !*borderless;
                        }

                        ui.add_space(7.0);
                        if always_on_top_toggle_row(ui, *always_on_top) {
                            *always_on_top = !*always_on_top;
                        }

                        ui.add_space(7.0);
                        if discord_rpc_toggle_row(ui, *discord_rpc_enabled) {
                            *discord_rpc_enabled = !*discord_rpc_enabled;
                        }

                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new("LIBRARY / PREVIEW")
                                .size(7.0)
                                .strong()
                                .color(egui::Color32::from_rgb(116, 190, 213)),
                        );
                        ui.add_space(4.0);
                        if setting_toggle_row(
                            ui,
                            "nexus_live_environment_preview_toggle",
                            "LIVE ENVIRONMENT PREVIEWS",
                            "ANIMATE A SMALL SCENE WHEN HOVERING OVER ENVIRONMENT CARDS",
                            *live_preview_enabled,
                        ) {
                            *live_preview_enabled = !*live_preview_enabled;
                            crate::settings::set_live_preview_enabled(*live_preview_enabled);
                        }

                        #[cfg(not(target_os = "android"))]
                        {
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new("GRAPHICS / GPU ACCELERATION")
                                    .size(7.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(116, 190, 213)),
                            );
                            ui.add_space(4.0);
                            if setting_toggle_row(
                                ui,
                                "nexus_carmine_eye_gpu_compute_toggle",
                                "GPU COMPUTE",
                                "USE THE GRAPHICS PROCESSOR FOR SUPPORTED ENVIRONMENTS",
                                *carmine_eye_gpu_enabled,
                            ) {
                                *carmine_eye_gpu_enabled = !*carmine_eye_gpu_enabled;
                                crate::settings::set_carmine_eye_gpu_enabled(*carmine_eye_gpu_enabled);
                            }
                        }

                        if saved_settings.has_redeemed_code("8192KEY") {
                            ui.add_space(9.0);
                            ui.label(
                                egui::RichText::new("VAULT REWARD / 8192KEY ACCESS")
                                    .size(7.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(225, 190, 112)),
                            );
                            ui.add_space(4.0);
                            if setting_toggle_row(
                                ui,
                                "nexus_8192_key_mode_toggle_hover",
                                "ENHANCED SPAWNS",
                                "SPAWN 64 / 128 INSTEAD OF 2 / 4",
                                saved_settings.key_mode_enabled(),
                            ) {
                                crate::settings::set_boosted_spawns_enabled(!saved_settings.key_mode_enabled());
                            }

                            ui.add_space(8.0);
                            if setting_toggle_row(
                                ui,
                                "nexus_starfall_secret_message_toggle_hover",
                                "SHOW SECRET MESSAGE IN STARFALL",
                                "ALLOW THE 8192KEY CONSTELLATION TO APPEAR",
                                saved_settings.starfall_secret_message_enabled,
                            ) {
                                crate::settings::set_starfall_secret_message_enabled(
                                    !saved_settings.starfall_secret_message_enabled,
                                );
                            }
                        }

                        let has_discovered_secret_event = saved_settings.matrix_hack_unlocked
                            || saved_settings.archive_singularity_record_unlocked
                            || saved_settings.archive_interruption_record_unlocked;
                        if has_discovered_secret_event {
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new("SECRET EVENT CONTROLS")
                                    .size(7.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(116, 190, 213)),
                            );
                            ui.add_space(4.0);

                            if saved_settings.matrix_hack_unlocked {
                                if setting_toggle_row(
                                    ui,
                                    "nexus_matrix_red_digit_toggle_hover",
                                    "SHOW RED DIGIT IN MATRIX",
                                    "ALLOW THE RED SIGNAL TO REAPPEAR",
                                    saved_settings.matrix_red_digit_enabled,
                                ) {
                                    crate::settings::set_matrix_red_digit_enabled(
                                        !saved_settings.matrix_red_digit_enabled,
                                    );
                                }
                            }

                            if saved_settings.archive_singularity_record_unlocked {
                                ui.add_space(6.0);
                                if setting_toggle_row(
                                    ui,
                                    "nexus_singularity_black_hole_toggle_hover",
                                    "INTERACTIVE BLACK HOLE",
                                    "ALLOW THE EVENT HORIZON TO RESPOND TO A HOLD",
                                    saved_settings.singularity_black_hole_enabled,
                                ) {
                                    crate::settings::set_singularity_black_hole_enabled(
                                        !saved_settings.singularity_black_hole_enabled,
                                    );
                                }
                            }

                            if saved_settings.archive_interruption_record_unlocked {
                                ui.add_space(6.0);
                                if setting_toggle_row(
                                    ui,
                                    "nexus_train_station_midnight_glitch_toggle_hover",
                                    "TRAIN STATION MIDNIGHT GLITCH",
                                    "ALLOW PLATFORM 3 TO START THE INTERRUPTION",
                                    saved_settings.train_station_midnight_glitch_enabled,
                                ) {
                                    crate::settings::set_train_station_midnight_glitch_enabled(
                                        !saved_settings.train_station_midnight_glitch_enabled,
                                    );
                                }
                            }
                        }

                        ui.add_space(7.0);
                        ui.label(
                            egui::RichText::new(if super::discord_rpc::is_configured() {
                                "DISCORD DESKTOP MUST BE RUNNING · AUTO-RECONNECT ENABLED"
                            } else {
                                "SET YOUR DISCORD APPLICATION ID IN discord_rpc.rs"
                            })
                            .size(6.2)
                            .color(MUTED),
                        );
                            });
                    });
            });
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new("nexus_system_settings_open"), settings_open);
        });
    }

    system_panels::show_diagnostics(
        &ctx,
        screen,
        time,
        environment_kinds.len(),
        *live_preview_enabled,
        *carmine_eye_gpu_enabled,
        audio_available,
        matrix_hack_unlocked,
        archive_records_unlocked,
        nexus_os_unlocked,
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
                            1.0_f32,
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
                                    0.8_f32,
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
            if !interaction_locked && ctx.input(|input| input.pointer.any_pressed()) {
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

    // A horizontal swipe can finish on top of a card; don't also launch it.
    if swipe_direction.is_some() {
        selected = None;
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
        data.insert_temp(egui::Id::new("nexus_vault_open"), vault_open);
        data.insert_temp(egui::Id::new("nexus_vault_transition"), vault_transition);
        data.insert_temp(egui::Id::new("nexus_end_prompt_open"), end_prompt_open);
        data.insert_temp(egui::Id::new("nexus_end_prompt_closing_at"), end_prompt_closing_at);
        data.insert_temp(egui::Id::new("nexus_end_prompt_confirmed_at"), end_prompt_confirmed_at);
    });

    if let Some((started_at, to_deluxe)) = environment_plus_transition {
        let elapsed = (time as f64 - started_at).max(0.0) as f32;
        paint_environment_plus_transition(&ctx, screen, elapsed, to_deluxe);
    }

    if let Some((started_at, target_open)) = vault_transition {
        let elapsed = (time as f64 - started_at).max(0.0) as f32;
        paint_vault_transition(&ctx, screen, elapsed, target_open);
    }

    show_matrix_access_denied_popup(&ctx, screen, time);
    selected
}

#[cfg(target_os = "android")]
fn detect_library_swipe(ctx: &egui::Context, screen: egui::Rect) -> Option<f32> {
    let state_id = egui::Id::new("nexus_library_swipe_origin");
    let mut origin = ctx
        .data(|data| data.get_temp::<Option<egui::Pos2>>(state_id))
        .unwrap_or(None);
    let mut direction = None;

    ctx.input(|input| {
        for event in &input.events {
            match event {
                egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    pos,
                    ..
                } => {
                    let swipe_top = screen.top() + screen.height() * 0.22;
                    let swipe_bottom = screen.bottom() - screen.height() * 0.14;
                    let swipe_area = egui::Rect::from_min_max(
                        egui::pos2(screen.left(), swipe_top),
                        egui::pos2(screen.right(), swipe_bottom.max(swipe_top)),
                    );
                    origin = swipe_area.contains(*pos).then_some(*pos);
                }
                egui::Event::Touch {
                    phase: egui::TouchPhase::End,
                    pos,
                    ..
                } => {
                    if let Some(start) = origin.take() {
                        let delta = *pos - start;
                        if delta.x.abs() >= 64.0 && delta.x.abs() >= delta.y.abs() * 1.25 {
                            // Direction matches the existing page-transition convention:
                            // +1 advances to the next page, -1 returns to the previous.
                            direction = Some(if delta.x < 0.0 { 1.0 } else { -1.0 });
                        }
                    }
                }
                egui::Event::Touch {
                    phase: egui::TouchPhase::Cancel,
                    ..
                } => origin = None,
                _ => {}
            }
        }
    });

    ctx.data_mut(|data| data.insert_temp(state_id, origin));
    direction
}

fn show_matrix_access_denied_popup(ctx: &egui::Context, screen: egui::Rect, time: f32) {
    let until = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_matrix_access_denied_until"))
            .unwrap_or(0.0) as f32
    });
    let remaining = until - time;
    if remaining <= 0.0 {
        return;
    }

    let elapsed = 2.9 - remaining;
    let fade_in = (elapsed / 0.18).clamp(0.0, 1.0);
    let fade_out = (remaining / 0.42).clamp(0.0, 1.0);
    let opacity = fade_in.min(fade_out);
    let pulse = 0.82 + 0.18 * (time * 6.0).sin().abs();
    let width = (screen.width() - 36.0).clamp(292.0, 418.0);
    let rect = egui::Rect::from_center_size(
        screen.center() + egui::vec2(0.0, screen.height() * 0.075),
        egui::vec2(width, 124.0),
    );
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("nexus_matrix_access_denied_layer"),
    ));
    let alpha = |value: f32| (value * opacity).clamp(0.0, 255.0) as u8;

    painter.rect_filled(
        rect.expand(9.0),
        9.0,
        egui::Color32::from_rgba_unmultiplied(220, 22, 43, alpha(22.0 * pulse)),
    );
    painter.rect_filled(
        rect,
        7.0,
        egui::Color32::from_rgba_unmultiplied(5, 7, 13, alpha(242.0)),
    );
    painter.rect_stroke(
        rect,
        7.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(245, 57, 72, alpha(190.0))),
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, rect.height())),
        0.0,
        egui::Color32::from_rgba_unmultiplied(255, 51, 68, alpha(230.0)),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 25.0),
        egui::Align2::CENTER_CENTER,
        "ACCESS DENIED",
        egui::FontId::monospace(12.0),
        egui::Color32::from_rgba_unmultiplied(255, 75, 89, alpha(255.0)),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 59.0),
        egui::Align2::CENTER_CENTER,
        "Maybe you could find your way in the",
        egui::FontId::proportional(11.0),
        egui::Color32::from_rgba_unmultiplied(180, 190, 204, alpha(230.0)),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 85.0),
        egui::Align2::CENTER_CENTER,
        "MATRIX",
        egui::FontId::monospace(15.0),
        egui::Color32::from_rgba_unmultiplied(255, 62, 79, alpha(255.0)),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() - 12.0),
        egui::Align2::CENTER_CENTER,
        "NODE SEALED  /  TRACE REQUIRED",
        egui::FontId::monospace(6.5),
        egui::Color32::from_rgba_unmultiplied(123, 66, 78, alpha(220.0)),
    );

    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

fn show_vault_page(ctx: &egui::Context, screen: egui::Rect, _time: f32) -> bool {
    let now = ctx.input(|input| input.time);
    let mut back_requested = false;

    let mut code = ctx.data(|data| {
        data.get_temp::<String>(egui::Id::new("nexus_vault_code_input"))
            .unwrap_or_default()
    });
    let mut feedback = ctx.data(|data| {
        data.get_temp::<String>(egui::Id::new("nexus_vault_feedback"))
            .unwrap_or_default()
    });
    let mut feedback_success = ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("nexus_vault_feedback_success"))
            .unwrap_or(false)
    });
    let mut feedback_until = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_vault_feedback_until"))
            .unwrap_or(0.0)
    });
    let mut success_started_at = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_vault_success_started"))
            .unwrap_or(-10.0)
    });
    let mut failure_started_at = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_vault_failure_started"))
            .unwrap_or(-10.0)
    });
    let mut end_alarm_started_at = ctx.data(|data| {
        data.get_temp::<f64>(egui::Id::new("nexus_vault_end_alarm_started"))
            .unwrap_or(-10.0)
    });

    let success_elapsed = (now - success_started_at).max(0.0) as f32;
    let failure_elapsed = (now - failure_started_at).max(0.0) as f32;
    let success_active = success_elapsed < 2.8;
    let failure_active = failure_elapsed < 0.78;
    let success_progress = if success_active {
        (success_elapsed / 2.8).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let failure_progress = if failure_active {
        (1.0 - failure_elapsed / 0.78).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let width = (screen.width() - 34.0).clamp(320.0, 650.0);
    let estimated_height = 535.0_f32.min((screen.height() - 24.0).max(380.0));
    let shake = if failure_progress > 0.0 {
        (failure_elapsed * 58.0).sin() * 10.0 * failure_progress
    } else {
        0.0
    };
    let position = egui::pos2(
        screen.center().x - width * 0.5 + shake,
        (screen.center().y - estimated_height * 0.5).max(screen.top() + 10.0),
    );

    // Ambient vault rings and drifting signal points.
    let backdrop = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("nexus_vault_backdrop"),
    ));
    let center = screen.center();
    for ring in 0..6 {
        let phase = now as f32 * (0.18 + ring as f32 * 0.012) + ring as f32 * 0.72;
        let radius = 105.0 + ring as f32 * 36.0 + phase.sin() * 5.0;
        let color = egui::Color32::from_rgba_unmultiplied(190, 160, 105, 10 + ring as u8 * 2);
        backdrop.circle_stroke(center, radius, egui::Stroke::new(0.8_f32, color));
    }
    for index in 0..28 {
        let phase = index as f32 * std::f32::consts::TAU / 28.0 + now as f32 * (0.07 + (index % 4) as f32 * 0.012);
        let radius = 175.0 + (index % 5) as f32 * 26.0;
        let point = center + egui::vec2(phase.cos() * radius, phase.sin() * radius * 0.58);
        let alpha = (22.0 + 20.0 * (now as f32 * 0.9 + index as f32).sin().abs()) as u8;
        backdrop.circle_filled(point, if index % 7 == 0 { 2.0 } else { 1.1 }, egui::Color32::from_rgba_unmultiplied(217, 189, 135, alpha));
    }

    if success_active {
        paint_vault_success_burst(ctx, screen, now, success_elapsed);
    }
    if failure_active {
        paint_vault_failure_glitch(ctx, screen, failure_elapsed, failure_progress);
    }

    egui::Area::new(egui::Id::new("nexus_vault_page"))
        .order(egui::Order::Foreground)
        .fixed_pos(position)
        .show(ctx, |ui| {
            ui.set_width(width);
            let border_color = if failure_active {
                egui::Color32::from_rgb(240, 77, 91)
            } else if success_active {
                egui::Color32::from_rgb(
                    egui_lerp_u8(115, 218, 1.0 - success_progress),
                    egui_lerp_u8(105, 190, 1.0 - success_progress),
                    egui_lerp_u8(82, 154, 1.0 - success_progress),
                )
            } else {
                egui::Color32::from_rgb(116, 105, 82)
            };
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(7, 12, 21))
                .stroke(egui::Stroke::new(1.15_f32 + failure_progress * 1.3, border_color))
                .corner_radius(egui::CornerRadius::same(19))
                .inner_margin(egui::Margin::same(25))
                .show(ui, |ui| {
                    ui.set_width(width - 50.0);

                    // Header rail.
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("N X  /  SECURITY DIVISION")
                                .monospace().size(8.0).strong()
                                .color(egui::Color32::from_rgb(168, 151, 117)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let back = ui.add(
                                egui::Button::new(egui::RichText::new("←  LIBRARY").monospace().size(8.0)
                                    .color(egui::Color32::from_rgb(151, 171, 188)))
                                    .fill(egui::Color32::from_rgb(13, 23, 35))
                                    .stroke(egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(48, 69, 84))),
                            );
                            if back.clicked() { back_requested = true; }
                        });
                    });

                    ui.add_space(19.0);
                    ui.vertical_centered(|ui| {
                        let (emblem_rect, _) = ui.allocate_exact_size(
                            egui::vec2(82.0, 82.0), egui::Sense::hover(),
                        );
                        paint_vault_emblem(ui.painter(), emblem_rect, now as f32, success_active, success_progress, failure_progress);

                        ui.add_space(5.0);
                        ui.label(
                            egui::RichText::new("THE VAULT")
                                .monospace().size(27.0).strong()
                                .color(egui::Color32::from_rgb(241, 231, 211)),
                        );
                        ui.add_space(5.0);
                        ui.label(
                            egui::RichText::new("A KEY OPENS WHAT THE LIBRARY HIDES")
                                .monospace().size(8.0)
                                .color(egui::Color32::from_rgb(126, 151, 169)),
                        );
                        ui.add_space(12.0);

                        let status_color = if success_active {
                            egui::Color32::from_rgb(128, 232, 190)
                        } else if failure_active {
                            egui::Color32::from_rgb(255, 104, 115)
                        } else {
                            egui::Color32::from_rgb(202, 177, 123)
                        };
                        let status_text = if success_active {
                            "SIGNAL ACCEPTED  /  ACCESS GRANTED"
                        } else if failure_active {
                            "SIGNAL REJECTED  /  ACCESS DENIED"
                        } else {
                            "LOCAL ARCHIVE  ·  ENCRYPTED"
                        };
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgba_unmultiplied(status_color.r(), status_color.g(), status_color.b(), 15))
                            .stroke(egui::Stroke::new(0.8_f32, egui::Color32::from_rgba_unmultiplied(status_color.r(), status_color.g(), status_color.b(), 70)))
                            .corner_radius(egui::CornerRadius::same(20))
                            .inner_margin(egui::Margin::symmetric(13, 6))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new(status_text).monospace().size(7.0).strong().color(status_color));
                            });
                    });

                    ui.add_space(21.0);
                    ui.separator();
                    ui.add_space(17.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("ENTER RECOVERED ACCESS KEY")
                                .monospace().size(9.0).strong()
                                .color(egui::Color32::from_rgb(186, 197, 205)),
                        );
                        ui.add_space(10.0);

                        let input_width = (ui.available_width() - 34.0).clamp(230.0, 470.0);
                        let input_stroke = if failure_active {
                            egui::Color32::from_rgb(239, 76, 91)
                        } else if success_active {
                            egui::Color32::from_rgb(102, 220, 178)
                        } else {
                            egui::Color32::from_rgb(76, 105, 123)
                        };
                        let input_frame = egui::Frame::new()
                            .fill(egui::Color32::from_rgb(5, 10, 17))
                            .stroke(egui::Stroke::new(if failure_active { 1.6_f32 } else { 1.0_f32 }, input_stroke))
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(12, 9));
                        let input_response = input_frame.show(ui, |ui| {
                            ui.add_sized(
                                [input_width, 32.0],
                                egui::TextEdit::singleline(&mut code)
                                    .font(egui::FontId::monospace(13.0))
                                    .horizontal_align(egui::Align::Center)
                                    .hint_text("TYPE THE RECOVERED KEY")
                                    .char_limit(160)
                                    .frame(false),
                            )
                        }).inner;
                        let enter_pressed = input_response.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter));

                        ui.add_space(13.0);
                        let button_width = input_width;
                        let button_text = if success_active { "KEY ACCEPTED  ✓" } else { "DECRYPT & AUTHORIZE" };
                        let button_fill = if failure_active {
                            egui::Color32::from_rgb(91, 24, 39)
                        } else if success_active {
                            egui::Color32::from_rgb(19, 83, 72)
                        } else {
                            egui::Color32::from_rgb(72, 58, 34)
                        };
                        let button_stroke = if failure_active {
                            egui::Color32::from_rgb(255, 91, 103)
                        } else if success_active {
                            egui::Color32::from_rgb(123, 241, 197)
                        } else {
                            egui::Color32::from_rgb(193, 157, 94)
                        };
                        let submit_response = ui.add_sized(
                            [button_width, 46.0],
                            egui::Button::new(
                                egui::RichText::new(button_text).monospace().size(10.0).strong()
                                    .color(egui::Color32::from_rgb(248, 237, 215)),
                            )
                            .fill(button_fill)
                            .stroke(egui::Stroke::new(1.0_f32 + failure_progress, button_stroke)),
                        );
                        let submit = submit_response.clicked() || enter_pressed;

                        if submit {
                            match crate::settings::redeem_vault_code(&code) {
                                crate::settings::VaultRedeemResult::Redeemed => {
                                    feedback = "KEY ACCEPTED  —  STARFALL TRANSMISSION AND ENHANCED SPAWNS ARE NOW IN SYSTEM SETTINGS.".to_owned();
                                    feedback_success = true;
                                    success_started_at = now;
                                    failure_started_at = -10.0;
                                    code.clear();
                                }
                                crate::settings::VaultRedeemResult::AlreadyRedeemed => {
                                    feedback = "THIS KEY IS ALREADY IN YOUR ARCHIVE. ITS REWARD IS READY.".to_owned();
                                    feedback_success = true;
                                    success_started_at = now;
                                    failure_started_at = -10.0;
                                    code.clear();
                                }
                                crate::settings::VaultRedeemResult::EndSequenceUnlocked => {
                                    feedback = "THE BUTTON HAS APPEARED IN CITYFALL.".to_owned();
                                    feedback_success = true;
                                    success_started_at = now;
                                    failure_started_at = -10.0;
                                    end_alarm_started_at = now;
                                    ctx.data_mut(|data| {
                                        data.insert_temp(egui::Id::new("nexus_end_button_unlocked"), true);
                                    });
                                    code.clear();
                                }
                                crate::settings::VaultRedeemResult::EndSequenceAlreadyUnlocked => {
                                    feedback = "THE BUTTON IS STILL WAITING IN CITYFALL.".to_owned();
                                    feedback_success = true;
                                    success_started_at = now;
                                    failure_started_at = -10.0;
                                    end_alarm_started_at = now;
                                    let button_available = crate::settings::load().end_button_available();
                                    ctx.data_mut(|data| {
                                        data.insert_temp(egui::Id::new("nexus_end_button_unlocked"), button_available);
                                    });
                                    code.clear();
                                }
                                crate::settings::VaultRedeemResult::Invalid => {
                                    feedback = "ACCESS DENIED  —  NO MATCHING SIGNAL FOUND.".to_owned();
                                    feedback_success = false;
                                    failure_started_at = now;
                                    success_started_at = -10.0;
                                }
                            }
                            feedback_until = now + 5.2;
                            ctx.request_repaint();
                        }
                    });

                    ui.add_space(13.0);
                    if now < feedback_until && !feedback.is_empty() {
                        ui.vertical_centered(|ui| {
                            let color = if feedback_success {
                                egui::Color32::from_rgb(133, 232, 192)
                            } else {
                                egui::Color32::from_rgb(255, 112, 124)
                            };
                            ui.label(
                                egui::RichText::new(&feedback)
                                    .monospace().size(7.3).strong().color(color),
                            );
                        });
                    } else {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("KEYS ARE HIDDEN THROUGHOUT THE ENVIRONMENTS")
                                    .monospace().size(7.0)
                                    .color(egui::Color32::from_rgb(89, 111, 128)),
                            );
                        });
                    }

                    ui.add_space(18.0);
                    // Reward preview panel.
                    let saved = crate::settings::load();
                    let has_reward = saved.has_redeemed_code("8192KEY");
                    let reward_frame = if has_reward {
                        egui::Color32::from_rgb(35, 91, 78)
                    } else {
                        egui::Color32::from_rgb(53, 65, 77)
                    };
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(10, 19, 29))
                        .stroke(egui::Stroke::new(0.9_f32, reward_frame))
                        .corner_radius(egui::CornerRadius::same(11))
                        .inner_margin(egui::Margin::symmetric(14, 11))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new("SEALED REWARD  /  KEY 01")
                                            .monospace().size(7.0).strong()
                                            .color(egui::Color32::from_rgb(179, 157, 116)),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new("STARFALL SIGNAL / ENHANCED SPAWNS")
                                            .monospace().size(8.0).strong()
                                            .color(egui::Color32::from_rgb(218, 229, 233)),
                                    );
                                    ui.label(
                                        egui::RichText::new("64 / 128 TILES  ·  8192KEY CONSTELLATION")
                                            .monospace().size(7.0)
                                            .color(egui::Color32::from_rgb(111, 139, 154)),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new(if has_reward { "UNSEALED  ✓" } else { "SEALED  ◈" })
                                            .monospace().size(7.0).strong()
                                            .color(if has_reward { egui::Color32::from_rgb(123, 225, 180) } else { egui::Color32::from_rgb(174, 151, 111) }),
                                    );
                                });
                            });
                        });

                    ui.add_space(15.0);
                    ui.separator();
                    ui.add_space(9.0);
                    let recovered = crate::settings::load().redeemed_codes.len();
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("RECOVERED KEYS  {recovered:02}") )
                                .monospace().size(7.0)
                                .color(egui::Color32::from_rgb(154, 139, 109)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("LOCAL ARCHIVE  ·  THIS DEVICE ONLY")
                                    .monospace().size(6.5)
                                    .color(egui::Color32::from_rgb(82, 105, 121)),
                            );
                        });
                    });
                });
        });

    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("nexus_vault_code_input"), code);
        data.insert_temp(egui::Id::new("nexus_vault_feedback"), feedback);
        data.insert_temp(egui::Id::new("nexus_vault_feedback_success"), feedback_success);
        data.insert_temp(egui::Id::new("nexus_vault_feedback_until"), feedback_until);
        data.insert_temp(egui::Id::new("nexus_vault_success_started"), success_started_at);
        data.insert_temp(egui::Id::new("nexus_vault_failure_started"), failure_started_at);
        data.insert_temp(egui::Id::new("nexus_vault_end_alarm_started"), end_alarm_started_at);
    });

    let alarm_elapsed = (now - end_alarm_started_at).max(0.0) as f32;
    if alarm_elapsed < 3.25 {
        let pulse = (alarm_elapsed * 8.2).sin().abs();
        let alarm = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("nexus_vault_end_alarm_overlay"),
        ));
        alarm.rect_filled(
            screen,
            0.0,
            egui::Color32::from_rgba_unmultiplied(150, 8, 24, (18.0 + pulse * 34.0) as u8),
        );
        if pulse > 0.56 {
            alarm.rect_filled(
                screen,
                0.0,
                egui::Color32::from_rgba_unmultiplied(225, 15, 35, (pulse * 38.0) as u8),
            );
        }
        let title_alpha = ((1.0 - (alarm_elapsed / 3.25)).clamp(0.0, 1.0) * 230.0) as u8;
        alarm.text(
            screen.center(),
            egui::Align2::CENTER_CENTER,
            "THE BUTTON HAS APPEARED",
            egui::FontId::monospace(if screen.width() < 500.0 { 11.0 } else { 15.0 }),
            egui::Color32::from_rgba_unmultiplied(255, 207, 211, title_alpha),
        );
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    if success_active || failure_active || now < feedback_until {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    back_requested
}


fn paint_vault_transition(ctx: &egui::Context, screen: egui::Rect, elapsed: f32, entering: bool) {
    const DURATION: f32 = 0.70;
    let progress = (elapsed / DURATION).clamp(0.0, 1.0);
    if progress >= 1.0 { return; }
    ctx.request_repaint();

    let cover = if progress < 0.5 { progress * 2.0 } else { (1.0 - progress) * 2.0 };
    let eased = cover * cover * (3.0 - 2.0 * cover);
    let alpha = (eased * 238.0) as u8;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("nexus_vault_iris_transition"),
    ));
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgba_unmultiplied(3, 5, 10, alpha),
    );

    let center = screen.center();
    let max_radius = screen.width().max(screen.height()) * 0.61;
    let radius = max_radius * (1.0 - eased) + 15.0;
    let direction = if entering { 1.0 } else { -1.0 };
    for ring in 0..4 {
        let ring_radius = radius * (0.62 + ring as f32 * 0.13);
        let ring_alpha = (eased * (82.0 + ring as f32 * 27.0)).clamp(0.0, 220.0) as u8;
        painter.circle_stroke(
            center,
            ring_radius,
            egui::Stroke::new(
                0.9 + ring as f32 * 0.25,
                egui::Color32::from_rgba_unmultiplied(211, 176, 113, ring_alpha),
            ),
        );
    }
    for index in 0..36 {
        let angle = index as f32 * std::f32::consts::TAU / 36.0 + progress * direction * 1.25;
        let inner = radius * 0.78;
        let outer = inner + 8.0 + (index % 4) as f32 * 3.0;
        let point_a = center + egui::vec2(angle.cos() * inner, angle.sin() * inner);
        let point_b = center + egui::vec2(angle.cos() * outer, angle.sin() * outer);
        painter.line_segment(
            [point_a, point_b],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(222, 193, 139, (eased * 175.0) as u8)),
        );
    }
    painter.circle_filled(
        center,
        20.0 + (1.0 - eased) * 27.0,
        egui::Color32::from_rgba_unmultiplied(178, 135, 76, (eased * 55.0) as u8),
    );
    painter.circle_stroke(
        center,
        20.0 + (1.0 - eased) * 27.0,
        egui::Stroke::new(1.4_f32, egui::Color32::from_rgba_unmultiplied(244, 216, 159, (eased * 230.0) as u8)),
    );
    painter.text(
        egui::pos2(center.x, screen.bottom() - 46.0),
        egui::Align2::CENTER_CENTER,
        "N X  /  SECURE TRANSFER",
        egui::FontId::monospace(8.0),
        egui::Color32::from_rgba_unmultiplied(225, 203, 158, (eased * 220.0) as u8),
    );
}

fn egui_lerp_u8(start: u8, end: u8, t: f32) -> u8 {
    (start as f32 + (end as f32 - start as f32) * t.clamp(0.0, 1.0)) as u8
}

fn paint_vault_emblem(
    painter: &egui::Painter,
    rect: egui::Rect,
    time: f32,
    success_active: bool,
    success_progress: f32,
    failure_progress: f32,
) {
    let center = rect.center();
    let base = if failure_progress > 0.0 {
        egui::Color32::from_rgb(255, 94, 105)
    } else if success_active {
        egui::Color32::from_rgb(135, 238, 193)
    } else {
        egui::Color32::from_rgb(224, 190, 128)
    };
    let pulse = 0.5 + 0.5 * (time * 1.25).sin();
    for ring in 0..3 {
        let radius = 23.0 + ring as f32 * 7.0 + (time * (0.7 + ring as f32 * 0.12)).sin() * 1.4;
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new(0.8_f32, egui::Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 46 + ring as u8 * 13)),
        );
    }
    let angle = time * 0.34;
    for index in 0..8 {
        let a = angle + index as f32 * std::f32::consts::TAU / 8.0;
        let inner = center + egui::vec2(a.cos(), a.sin()) * 30.0;
        let outer = center + egui::vec2(a.cos(), a.sin()) * 36.0;
        painter.line_segment([inner, outer], egui::Stroke::new(1.1_f32, base));
    }
    painter.circle_filled(center, 20.0, egui::Color32::from_rgb(13, 23, 32));
    painter.circle_stroke(center, 20.0, egui::Stroke::new(1.0_f32 + pulse * 0.6, base));

    // Custom lock glyph, drawn as vector geometry rather than a font symbol.
    let lock_body = egui::Rect::from_center_size(center + egui::vec2(0.0, 5.0), egui::vec2(19.0, 15.0));
    painter.rect_filled(lock_body, 3.0, egui::Color32::from_rgb(190, 164, 116));
    painter.rect_stroke(lock_body, 3.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 231, 185)), egui::StrokeKind::Outside);
    let shackle_points: Vec<egui::Pos2> = (0..=18)
        .map(|step| {
            let angle = std::f32::consts::PI
                + step as f32 / 18.0 * std::f32::consts::PI;
            center + egui::vec2(angle.cos() * 6.0, -3.0 + angle.sin() * 7.5)
        })
        .collect();
    painter.add(egui::Shape::line(
        shackle_points,
        egui::Stroke::new(3.0_f32, egui::Color32::from_rgb(218, 194, 151)),
    ));
    painter.circle_filled(center + egui::vec2(0.0, 4.0), 1.7, egui::Color32::from_rgb(28, 38, 43));
    painter.line_segment([center + egui::vec2(0.0, 5.0), center + egui::vec2(0.0, 9.0)], egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(28, 38, 43)));

    if success_active {
        let glow = (1.0 - success_progress) * 90.0;
        painter.circle_stroke(center, 43.0 + success_progress * 18.0, egui::Stroke::new(2.0_f32, egui::Color32::from_rgba_unmultiplied(121, 255, 204, glow as u8)));
    }
}

fn paint_vault_success_burst(ctx: &egui::Context, screen: egui::Rect, now: f64, elapsed: f32) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("nexus_vault_success_effect"),
    ));
    let center = egui::pos2(screen.center().x, screen.center().y - 128.0);
    for ring in 0..4 {
        let delay = ring as f32 * 0.13;
        let p = ((elapsed - delay) / 1.9).clamp(0.0, 1.0);
        if elapsed >= delay {
            let radius = 28.0 + p * (210.0 + ring as f32 * 28.0);
            let alpha = ((1.0 - p) * 115.0) as u8;
            painter.circle_stroke(center, radius, egui::Stroke::new(1.0_f32 + (1.0 - p) * 2.0, egui::Color32::from_rgba_unmultiplied(119, 245, 196, alpha)));
        }
    }
    for index in 0..52 {
        let seed = index as f32 * 12.9898;
        let angle = seed.sin() * 3.0 + elapsed * (0.55 + (index % 5) as f32 * 0.12);
        let speed = 42.0 + (index % 9) as f32 * 13.0;
        let radius = 18.0 + elapsed * speed;
        let point = center + egui::vec2(angle.cos() * radius, angle.sin() * radius * 0.72);
        let alpha = ((1.0 - (elapsed / 2.8).clamp(0.0, 1.0)) * (90.0 + (index % 4) as f32 * 35.0)) as u8;
        let color = if index % 3 == 0 {
            egui::Color32::from_rgba_unmultiplied(255, 226, 161, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(126, 247, 205, alpha)
        };
        painter.circle_filled(point, if index % 7 == 0 { 2.4 } else { 1.25 }, color);
    }
    let flash = ((1.0 - elapsed / 0.48).clamp(0.0, 1.0) * 28.0) as u8;
    if flash > 0 {
        painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(155, 255, 220, flash));
    }
    let _ = now;
}

fn paint_vault_failure_glitch(ctx: &egui::Context, screen: egui::Rect, elapsed: f32, strength: f32) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("nexus_vault_failure_effect"),
    ));
    let alpha = (strength * 90.0) as u8;
    for index in 0..7 {
        let phase = elapsed * 42.0 + index as f32 * 2.3;
        let y = screen.center().y - 128.0 + (phase.sin() * 100.0);
        let offset = phase.cos() * 18.0;
        let width = screen.width() * (0.12 + (index % 4) as f32 * 0.045);
        let rect = egui::Rect::from_center_size(
            egui::pos2(screen.center().x + offset, y),
            egui::vec2(width, 1.0 + (index % 3) as f32),
        );
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgba_unmultiplied(255, 58, 76, alpha));
    }
    let vignette_alpha = (strength * 18.0) as u8;
    painter.rect_stroke(
        screen.shrink(5.0),
        0.0,
        egui::Stroke::new(10.0_f32, egui::Color32::from_rgba_unmultiplied(255, 56, 70, vignette_alpha)),
        egui::StrokeKind::Outside,
    );
}




fn environment_plus_entry(ui: &mut egui::Ui, time: f32) -> bool {
    let width = ui.available_width().min(154.0).max(118.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 38.0), egui::Sense::click());
    let ctx = ui.ctx();
    let hover = ctx.animate_value_with_time(
        egui::Id::new("nexus_environment_plus_entry_hover"),
        if response.hovered() { 1.0 } else { 0.0 },
        0.16,
    );
    let pressed = ctx.animate_value_with_time(
        egui::Id::new("nexus_environment_plus_entry_pressed"),
        if response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        0.06,
    );
    let visual = rect.translate(egui::vec2(0.0, pressed * 1.0 - hover * 0.6));
    let painter = ui.painter();
    painter.rect_filled(
        visual.expand(2.0 + hover * 2.0),
        9.0,
        egui::Color32::from_rgba_unmultiplied(236, 166, 68, (8.0 + hover * 18.0) as u8),
    );
    painter.rect_filled(
        visual,
        8.0,
        egui::Color32::from_rgb(27 + (hover * 13.0) as u8, 19 + (hover * 8.0) as u8, 12),
    );
    painter.rect_stroke(
        visual,
        8.0,
        egui::Stroke::new(
            1.0_f32 + hover * 0.6,
            egui::Color32::from_rgb(
                153 + (hover * 65.0) as u8,
                111 + (hover * 62.0) as u8,
                48 + (hover * 15.0) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );

    let icon_center = visual.left_center() + egui::vec2(18.0, 0.0);
    let gold = egui::Color32::from_rgb(255, 215, 132);
    painter.circle_filled(
        icon_center,
        9.5,
        egui::Color32::from_rgba_unmultiplied(255, 190, 83, (16.0 + hover * 32.0) as u8),
    );
    for angle_index in 0..8 {
        let angle = angle_index as f32 * std::f32::consts::FRAC_PI_4 + time * 0.18;
        let outer = icon_center + egui::vec2(angle.cos(), angle.sin()) * (7.5 + hover * 1.2);
        let inner = icon_center + egui::vec2(angle.cos(), angle.sin()) * 2.8;
        painter.line_segment(
            [inner, outer],
            egui::Stroke::new(1.0_f32 + hover * 0.35, gold),
        );
    }
    painter.circle_filled(icon_center, 2.2, egui::Color32::from_rgb(255, 239, 190));
    painter.text(
        visual.left_center() + egui::vec2(34.0, -5.0),
        egui::Align2::LEFT_CENTER,
        "DELUXE",
        egui::FontId::monospace(9.5),
        egui::Color32::from_rgb(255, 225, 169),
    );
    painter.text(
        visual.left_center() + egui::vec2(34.0, 9.0),
        egui::Align2::LEFT_CENTER,
        "GOLD COLLECTION",
        egui::FontId::monospace(6.2),
        egui::Color32::from_rgb(183, 145, 91),
    );

    if response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        ctx.request_repaint();
    }
    response.clicked()
}

fn paint_environment_plus_transition(
    ctx: &egui::Context,
    screen: egui::Rect,
    elapsed: f32,
    to_deluxe: bool,
) {
    const DURATION: f32 = 0.88;
    let progress = (elapsed / DURATION).clamp(0.0, 1.0);
    if progress >= 1.0 {
        return;
    }
    ctx.request_repaint();

    let raw = if progress < 0.5 {
        progress * 2.0
    } else {
        (1.0 - progress) * 2.0
    };
    let phase = raw * raw * (3.0 - 2.0 * raw);
    let (boundary_x, covered) = if to_deluxe {
        if progress < 0.5 {
            let x = screen.left() + screen.width() * phase;
            (x, egui::Rect::from_min_max(screen.min, egui::pos2(x, screen.bottom())))
        } else {
            let x = screen.right() - screen.width() * phase;
            (x, egui::Rect::from_min_max(egui::pos2(x, screen.top()), screen.max))
        }
    } else if progress < 0.5 {
        let x = screen.right() - screen.width() * phase;
        (x, egui::Rect::from_min_max(egui::pos2(x, screen.top()), screen.max))
    } else {
        let x = screen.left() + screen.width() * phase;
        (x, egui::Rect::from_min_max(screen.min, egui::pos2(x, screen.bottom())))
    };

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("nexus_deluxe_vip_gate"),
    ));
    painter.rect_filled(covered, 0.0, egui::Color32::from_rgb(7, 6, 8));

    // The curtain now remains fully closed at the page swap, then reveals
    // the destination from the opposite edge without a one-frame flash.
    let x = boundary_x.clamp(screen.left(), screen.right());
    let strength = (0.24 + phase * 0.76).clamp(0.0, 1.0);
    let glow_alpha = (strength * 92.0) as u8;
    let core_alpha = (strength * 235.0) as u8;
    for (spread, alpha) in [(15.0, glow_alpha / 3), (7.0, glow_alpha), (2.0, core_alpha)] {
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(x - spread, screen.top()),
                egui::pos2(x + spread, screen.bottom()),
            ),
            0.0,
            egui::Color32::from_rgba_unmultiplied(220, 163, 91, alpha),
        );
    }
    painter.line_segment(
        [egui::pos2(x, screen.top()), egui::pos2(x, screen.bottom())],
        egui::Stroke::new(
            1.5_f32,
            egui::Color32::from_rgba_unmultiplied(255, 239, 195, core_alpha),
        ),
    );

    let seal = egui::pos2(x, screen.center().y);
    let seal_radius = screen.height() * (0.17 + phase * 0.15);
    painter.circle_stroke(
        seal,
        seal_radius,
        egui::Stroke::new(
            1.0_f32 + phase * 1.3,
            egui::Color32::from_rgba_unmultiplied(
                245, 194, 119, (strength * 115.0) as u8,
            ),
        ),
    );
    painter.circle_stroke(
        seal,
        seal_radius * 0.82,
        egui::Stroke::new(
            0.65_f32,
            egui::Color32::from_rgba_unmultiplied(
                255, 226, 173, (strength * 70.0) as u8,
            ),
        ),
    );
    for index in 0..22 {
        let t = index as f32 / 22.0;
        let y = screen.top() + t * screen.height();
        let phase_seed = t * 31.7 + elapsed * 8.0;
        let drift = phase_seed.sin() * (4.0 + phase * 11.0);
        let half = if index % 4 == 0 { 10.0 } else { 4.0 };
        painter.line_segment(
            [egui::pos2(x + drift - half, y), egui::pos2(x + drift + half, y)],
            egui::Stroke::new(
                0.8_f32,
                egui::Color32::from_rgba_unmultiplied(
                    255, 218, 158, (strength * 88.0) as u8,
                ),
            ),
        );
    }
    for index in 0..34 {
        let seed = index as f32;
        let y_mix = (seed * 12.9898 + elapsed * 6.7).sin() * 0.5 + 0.5;
        let y = screen.top() + y_mix * screen.height();
        let side = if index % 2 == 0 { -1.0 } else { 1.0 };
        let offset = side * (4.0 + (seed * 4.71 + elapsed * 9.0).sin().abs() * 22.0);
        let size = if index % 5 == 0 { 2.0 } else { 1.1 };
        painter.circle_filled(
            egui::pos2(x + offset, y),
            size,
            egui::Color32::from_rgba_unmultiplied(
                255, 225, 175, (strength * 155.0) as u8,
            ),
        );
    }

    if phase > 0.72 {
        let alpha = (((phase - 0.72) / 0.28) * 170.0).clamp(0.0, 170.0) as u8;
        painter.text(
            egui::pos2(screen.center().x, screen.top() + screen.height() * 0.16),
            egui::Align2::CENTER_CENTER,
            if to_deluxe {
                "N E X U S   /   D E L U X E   A C C E S S"
            } else {
                "R E T U R N I N G   T O   T H E   L I B R A R Y"
            },
            egui::FontId::monospace(9.0),
            egui::Color32::from_rgba_unmultiplied(255, 221, 170, alpha),
        );
    }
}

fn show_environment_plus_page(ui: &mut egui::Ui, time: f32) -> (bool, Option<AnimationKind>) {
    // A quieter, more deliberate entrance: the collection should feel curated,
    // with generous negative space instead of another dense environment grid.
    ui.add_space(18.0);

    let back_width = 194.0_f32.min(ui.available_width());
    let (back_rect, back_response) = ui.allocate_exact_size(
        egui::vec2(back_width, 38.0),
        egui::Sense::click(),
    );
    let back_hover = ui.ctx().animate_value_with_time(
        egui::Id::new("nexus_deluxe_back_hover"),
        if back_response.hovered() { 1.0 } else { 0.0 },
        0.18,
    );
    let back_painter = ui.painter();
    back_painter.rect_filled(
        back_rect.expand(back_hover * 1.5),
        10.0,
        egui::Color32::from_rgba_unmultiplied(205, 151, 81, (12.0 + back_hover * 22.0) as u8),
    );
    back_painter.rect_filled(
        back_rect,
        9.0,
        egui::Color32::from_rgb(18, 15, 13),
    );
    back_painter.rect_stroke(
        back_rect,
        9.0,
        egui::Stroke::new(
            1.0_f32 + back_hover * 0.7,
            egui::Color32::from_rgb(
                (145.0 + back_hover * 85.0) as u8,
                (105.0 + back_hover * 72.0) as u8,
                (58.0 + back_hover * 26.0) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );
    back_painter.text(
        back_rect.center(),
        egui::Align2::CENTER_CENTER,
        "‹   RETURN TO LIBRARY",
        egui::FontId::monospace(8.5),
        egui::Color32::from_rgb(235, 203, 151),
    );
    if back_response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.ctx().request_repaint();
    }

    ui.add_space(29.0);
    ui.label(
        egui::RichText::new("N E X U S   /   S I G N A T U R E   S E R I E S")
            .size(9.0)
            .strong()
            .color(egui::Color32::from_rgb(208, 166, 105)),
    );
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Worlds beyond the ordinary.")
            .size(31.0)
            .strong()
            .color(egui::Color32::from_rgb(247, 235, 215)),
    );
    ui.add_space(7.0);
    ui.label(
        egui::RichText::new(
            "SIX CURATED EXPERIENCES     /     LIVE ATMOSPHERIC PREVIEWS     /     BUILT FOR NEXUS",
        )
        .size(8.0)
        .color(egui::Color32::from_rgb(160, 139, 111)),
    );

    // A restrained gold rule gives the header a visual endpoint and a little
    // breathing room before the worlds begin.
    ui.add_space(20.0);
    let rule_width = ui.available_width().min(1450.0);
    let (rule_rect, _) = ui.allocate_exact_size(
        egui::vec2(rule_width, 1.0),
        egui::Sense::hover(),
    );
    ui.painter().line_segment(
        [rule_rect.left_center(), rule_rect.right_center()],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(177, 133, 74, 105),
        ),
    );
    ui.add_space(23.0);

    let worlds = [
        AnimationKind::CarmineEye,
        AnimationKind::LiminalArchive,
        AnimationKind::MilkyWay,
        AnimationKind::Ton618,
        AnimationKind::FairyFountain,
        AnimationKind::WhiteSpace,
    ];

    // Two spacious columns on desktop make each world feel like a showcase
    // rather than a tile in a wall. Compact windows gracefully become a list.
    let available = ui.available_width();
    let content_width = available.min(1500.0);
    let columns = if content_width >= 1000.0 { 2 } else { 1 };
    let gap = if columns == 2 { 28.0_f32 } else { 0.0_f32 };
    let card_width = if columns == 2 {
        ((content_width - gap) / 2.0).clamp(460.0, 700.0)
    } else {
        content_width.min(920.0)
    };
    let card_height = if card_width >= 560.0 {
        278.0
    } else if card_width >= 420.0 {
        262.0
    } else {
        246.0
    };
    let row_gap = if columns == 2 { 25.0 } else { 20.0 };
    let mut launch = None;

    for start in (0..worlds.len()).step_by(columns) {
        let row_end = (start + columns).min(worlds.len());
        let row_count = row_end - start;
        let row_width = row_count as f32 * card_width
            + row_count.saturating_sub(1) as f32 * gap;
        let left_pad = ((available - row_width) * 0.5).max(0.0);

        ui.horizontal(|row_ui| {
            row_ui.spacing_mut().item_spacing.x = 0.0;
            row_ui.add_space(left_pad);
            for index in start..row_end {
                if index > start {
                    row_ui.add_space(gap);
                }
                if let Some(kind) = deluxe_environment_card(
                    row_ui,
                    worlds[index],
                    index,
                    card_width,
                    card_height,
                    time,
                ) {
                    launch = Some(kind);
                }
            }
        });
        ui.add_space(row_gap);
    }

    ui.add_space(5.0);
    let footer_width = ui.available_width().min(1450.0);
    let (footer_rect, _) = ui.allocate_exact_size(
        egui::vec2(footer_width, 34.0),
        egui::Sense::hover(),
    );
    let footer_painter = ui.painter();
    footer_painter.line_segment(
        [
            egui::pos2(footer_rect.left(), footer_rect.top() + 1.0),
            egui::pos2(footer_rect.right(), footer_rect.top() + 1.0),
        ],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(177, 133, 74, 75),
        ),
    );
    footer_painter.text(
        footer_rect.center(),
        egui::Align2::CENTER_CENTER,
        "THE DELUXE COLLECTION   ·   FIVE WORLDS, EACH WITH ITS OWN ATMOSPHERE",
        egui::FontId::monospace(7.5),
        egui::Color32::from_rgb(135, 113, 87),
    );

    (back_response.clicked(), launch)
}

fn deluxe_environment_card(
    ui: &mut egui::Ui,
    kind: AnimationKind,
    index: usize,
    width: f32,
    height: f32,
    time: f32,
) -> Option<AnimationKind> {
    let (slot_rect, response) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hover = ui.ctx().animate_value_with_time(
        egui::Id::new(format!("nexus_deluxe_hover_{}", environment_key(kind))),
        if response.hovered() { 1.0 } else { 0.0 },
        0.19,
    );
    let palette = palette_for(kind);
    let painter = ui.painter();

    // The card itself lifts, while its shadow and ambient tint deepen smoothly.
    let lift = hover * 5.0;
    let rect = slot_rect.translate(egui::vec2(0.0, -lift));
    let shadow_rect = rect.translate(egui::vec2(0.0, 7.0 + hover * 2.0));
    painter.rect_filled(
        shadow_rect.expand(2.0 + hover * 3.0),
        18.0,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, (92.0 + hover * 38.0) as u8),
    );
    painter.rect_filled(
        rect.expand(3.0 + hover * 5.0),
        19.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.middle[0],
            palette.middle[1],
            palette.middle[2],
            (8.0 + hover * 30.0) as u8,
        ),
    );
    painter.rect_filled(
        rect,
        17.0,
        egui::Color32::from_rgb(11, 13, 19),
    );
    painter.rect_filled(
        rect.shrink(1.0),
        16.0,
        egui::Color32::from_rgba_unmultiplied(17, 19, 26, 245),
    );
    painter.rect_stroke(
        rect,
        17.0,
        egui::Stroke::new(
            1.0_f32 + hover * 1.0,
            egui::Color32::from_rgba_unmultiplied(
                (palette.end[0] as f32 * (0.50 + hover * 0.35)) as u8,
                (palette.end[1] as f32 * (0.50 + hover * 0.35)) as u8,
                (palette.end[2] as f32 * (0.50 + hover * 0.35)) as u8,
                (125.0 + hover * 100.0) as u8,
            ),
        ),
        egui::StrokeKind::Outside,
    );

    // Fine gold/cyan edgework and a travelling highlight make hover state visible
    // without turning the whole collection into a flashing neon panel.
    painter.line_segment(
        [
            rect.left_top() + egui::vec2(22.0, 1.0),
            rect.right_top() + egui::vec2(-22.0, 1.0),
        ],
        egui::Stroke::new(
            1.2_f32 + hover * 0.8,
            egui::Color32::from_rgba_unmultiplied(
                palette.end[0],
                palette.end[1],
                palette.end[2],
                (100.0 + hover * 130.0) as u8,
            ),
        ),
    );
    if hover > 0.04 {
        let travel = (time * 0.32 + index as f32 * 0.21).rem_euclid(1.0);
        let sweep_x = rect.left() + 24.0 + travel * (rect.width() - 48.0);
        painter.line_segment(
            [
                egui::pos2(sweep_x - 27.0, rect.top() + 2.0),
                egui::pos2(sweep_x + 27.0, rect.top() + 2.0),
            ],
            egui::Stroke::new(
                1.7_f32,
                egui::Color32::from_rgba_unmultiplied(255, 231, 190, (65.0 + hover * 165.0) as u8),
            ),
        );
    }

    // Right-hand preview window: larger, clearly framed, and treated like a
    // live exhibit instead of a small illustration floating on the card.
    let compact = width < 500.0;
    let preview_width = if compact { width * 0.43 } else { width * 0.43 };
    let preview_panel = egui::Rect::from_min_max(
        egui::pos2(rect.right() - preview_width - 20.0, rect.top() + 22.0),
        egui::pos2(rect.right() - 18.0, rect.bottom() - 21.0),
    );
    painter.rect_filled(
        preview_panel.expand(2.0 + hover * 2.0),
        13.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.end[0],
            palette.end[1],
            palette.end[2],
            (8.0 + hover * 23.0) as u8,
        ),
    );
    painter.rect_filled(
        preview_panel,
        12.0,
        egui::Color32::from_rgb(5, 8, 13),
    );
    painter.rect_stroke(
        preview_panel,
        12.0,
        egui::Stroke::new(
            0.9_f32 + hover * 0.65,
            egui::Color32::from_rgba_unmultiplied(
                palette.end[0],
                palette.end[1],
                palette.end[2],
                (80.0 + hover * 100.0) as u8,
            ),
        ),
        egui::StrokeKind::Inside,
    );
    let preview_rect = preview_panel.shrink(6.0).translate(egui::vec2(0.0, -hover * 1.3));
    match kind {
        AnimationKind::CarmineEye => paint_carmine_preview(painter, preview_rect, time),
        AnimationKind::LiminalArchive => paint_liminal_preview(painter, preview_rect, time),
        AnimationKind::MilkyWay => paint_milky_way_preview(painter, preview_rect, time),
        AnimationKind::Ton618 => paint_ton618_preview(painter, preview_rect, time),
        AnimationKind::FairyFountain => paint_fairy_fountain_preview(painter, preview_rect, time),
        AnimationKind::WhiteSpace => paint_white_space_preview(painter, preview_rect, time),
        AnimationKind::TheLongHour => paint_long_hour_preview(painter, preview_rect, time),
        _ => {}
    }
    painter.text(
        preview_panel.left_top() + egui::vec2(9.0, 9.0),
        egui::Align2::LEFT_TOP,
        "LIVE PREVIEW",
        egui::FontId::monospace(6.2),
        egui::Color32::from_rgba_unmultiplied(235, 220, 193, (150.0 + hover * 85.0) as u8),
    );
    painter.circle_filled(
        preview_panel.right_top() + egui::vec2(-10.0, 11.0),
        2.2,
        egui::Color32::from_rgb(113, 218, 164),
    );

    // A subtle separator keeps the text and the artwork from competing.
    let content_right = preview_panel.left() - 18.0;
    painter.line_segment(
        [
            egui::pos2(content_right, rect.top() + 29.0),
            egui::pos2(content_right, rect.bottom() - 28.0),
        ],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(palette.end[0], palette.end[1], palette.end[2], 62),
        ),
    );

    let left = rect.left() + 24.0;
    let title_size = if compact { 16.0 } else { 19.0 };
    let title_color = egui::Color32::from_rgb(248, 238, 219);
    let muted = egui::Color32::from_rgb(175, 164, 146);
    let index_label = match index {
        0 => "01   /   SIGNATURE EXPERIENCE",
        1 => "02   /   LIMINAL HORROR",
        2 => "03   /   DEEP SPACE",
        3 => "04   /   COSMIC PHENOMENON",
        4 => "05   /   FANTASY SANCTUARY",
        5 => "06   /   MONOCHROME DREAM",
        _ => "SIGNATURE EXPERIENCE",
    };
    let (description_a, description_b) = match kind {
        AnimationKind::CarmineEye => (
            "An organic crimson iris reacts to your cursor.",
            "A living eye rendered with shifting detail.",
        ),
        AnimationKind::LiminalArchive => (
            "An endless maze of yellow office rooms,",
            "where the fluorescent lights never feel safe.",
        ),
        AnimationKind::MilkyWay => (
            "A barred spiral galaxy with luminous arms,",
            "dense star fields and intricate dust lanes.",
        ),
        AnimationKind::Ton618 => (
            "An ultramassive black hole bends its disk",
            "into a brilliant gravitational halo.",
        ),
        AnimationKind::FairyFountain => (
            "A sunlit meadow surrounds an ancient shrine,",
            "with drifting fairies and a golden Triforce.",
        ),
        AnimationKind::WhiteSpace => (
            "A blank white world drawn in restless graphite,",
            "where a cat keeps watch over forgotten things.",
        ),
        AnimationKind::TheLongHour => (
            "A colossal clock tower watches over",
            "an endless rust-red desert.",
        ),
        _ => ("A signature world from the NEXUS collection.", "Explore its unique atmosphere."),
    };
    let feature = match kind {
        AnimationKind::CarmineEye => "POINTER-TRACKING IRIS  ·  GPU RENDER",
        AnimationKind::LiminalArchive => "HOLD CLICK TO AIM YOUR FLASHLIGHT",
        AnimationKind::MilkyWay => "CLICK TO PAUSE  /  RESUME ROTATION",
        AnimationKind::Ton618 => "GRAVITATIONAL LENSING  ·  PHOTON RING",
        AnimationKind::FairyFountain => "FAIRY LIGHTS  ·  GILDED SHRINE  ·  TRIFORCE",
        AnimationKind::WhiteSpace => "CLICK THE BULB  ·  WAKE THE LAPTOP  ·  OPEN THE DOOR",
        AnimationKind::TheLongHour => "MOVING HANDS  ·  GEARS  ·  PENDULUM",
        _ => "A DISTINCTIVE NEXUS EXPERIENCE",
    };

    painter.text(
        egui::pos2(left, rect.top() + 31.0),
        egui::Align2::LEFT_CENTER,
        index_label,
        egui::FontId::monospace(7.4),
        muted,
    );
    painter.text(
        egui::pos2(left, rect.top() + 72.0 - hover * 1.0),
        egui::Align2::LEFT_CENTER,
        kind.name().to_ascii_uppercase(),
        egui::FontId::monospace(title_size),
        title_color,
    );
    painter.text(
        egui::pos2(left, rect.top() + 111.0),
        egui::Align2::LEFT_CENTER,
        description_a,
        egui::FontId::proportional(9.8),
        muted,
    );
    painter.text(
        egui::pos2(left, rect.top() + 128.0),
        egui::Align2::LEFT_CENTER,
        description_b,
        egui::FontId::proportional(9.8),
        muted,
    );
    painter.line_segment(
        [
            egui::pos2(left, rect.top() + 157.0),
            egui::pos2(content_right - 12.0, rect.top() + 157.0),
        ],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(194, 164, 119, 54),
        ),
    );
    painter.text(
        egui::pos2(left, rect.top() + 179.0),
        egui::Align2::LEFT_CENTER,
        "SIGNATURE INTERACTION",
        egui::FontId::monospace(6.7),
        egui::Color32::from_rgb(139, 125, 105),
    );
    painter.text(
        egui::pos2(left, rect.top() + 201.0),
        egui::Align2::LEFT_CENTER,
        feature,
        egui::FontId::monospace(if compact { 5.6 } else { 6.5 }),
        egui::Color32::from_rgb(palette.end[0], palette.end[1], palette.end[2]),
    );

    let cta_rect = egui::Rect::from_min_size(
        egui::pos2(left, rect.bottom() - 42.0),
        egui::vec2(if compact { 142.0 } else { 158.0 }, 25.0),
    );
    painter.rect_filled(
        cta_rect,
        7.0,
        egui::Color32::from_rgba_unmultiplied(190, 143, 77, (12.0 + hover * 36.0) as u8),
    );
    painter.rect_stroke(
        cta_rect,
        7.0,
        egui::Stroke::new(
            0.9_f32 + hover * 0.7,
            egui::Color32::from_rgba_unmultiplied(211, 171, 111, (95.0 + hover * 115.0) as u8),
        ),
        egui::StrokeKind::Outside,
    );
    painter.text(
        cta_rect.center(),
        egui::Align2::CENTER_CENTER,
        "OPEN EXPERIENCE   ›",
        egui::FontId::monospace(7.0),
        egui::Color32::from_rgb(240, 216, 177),
    );

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if hover > 0.001 && hover < 0.999 {
        ui.ctx().request_repaint();
    }

    if response.clicked() { Some(kind) } else { None }
}

fn paint_ton618_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    painter.rect_filled(rect, 5.0, egui::Color32::from_rgb(4, 6, 13));
    let center = rect.center();
    let hole = rect.height() * 0.165;
    let horizontal = hole * 1.72;
    let vertical = hole * 1.28;
    let drift = (time * 0.18).sin() * 0.8;

    // Sparse stars behind the lens.
    for i in 0..34 {
        let n = i as f32;
        let x = rect.left() + (n * 37.7 + 11.0).rem_euclid(rect.width());
        let y = rect.top() + (n * 61.3 + 7.0).rem_euclid(rect.height());
        let radius = if i % 9 == 0 { 1.2 } else { 0.55 };
        let alpha = if i % 7 == 0 { 150 } else { 75 };
        painter.circle_filled(
            egui::pos2(x, y),
            radius,
            egui::Color32::from_rgba_unmultiplied(157, 184, 225, alpha),
        );
    }

    // Broad, dim lens halo.
    for band in 0..3 {
        let rx = horizontal * (1.14 + band as f32 * 0.11);
        let ry = vertical * (1.16 + band as f32 * 0.12);
        let mut points = Vec::with_capacity(65);
        for step in 0..=64 {
            let angle = step as f32 / 64.0 * std::f32::consts::TAU;
            points.push(egui::pos2(
                center.x + angle.cos() * rx,
                center.y + angle.sin() * ry,
            ));
        }
        let color = match band {
            0 => egui::Color32::from_rgba_unmultiplied(255, 174, 105, 46),
            1 => egui::Color32::from_rgba_unmultiplied(197, 149, 117, 31),
            _ => egui::Color32::from_rgba_unmultiplied(124, 151, 196, 22),
        };
        painter.add(egui::Shape::line(points, egui::Stroke::new(2.0_f32, color)));
    }

    // The thin equatorial stream extends past the shadow on both sides.
    for band in 0..5 {
        let y_offset = (band as f32 - 2.0) * 2.0 + drift * (band as f32 * 0.15);
        let alpha = (22.0 + (2 - (band as i32 - 2).abs()) as f32 * 14.0) as u8;
        painter.line_segment(
            [
                egui::pos2(rect.left() + 7.0, center.y + y_offset),
                egui::pos2(rect.right() - 7.0, center.y + y_offset),
            ],
            egui::Stroke::new(
                if band == 2 { 2.3 } else { 1.0 },
                egui::Color32::from_rgba_unmultiplied(255, 171, 106, alpha),
            ),
        );
    }

    // Far-side disk light, lensed into an upper and lower arc.
    for side in [-1.0_f32, 1.0_f32] {
        let mut points = Vec::with_capacity(49);
        for step in 0..=48 {
            let t = step as f32 / 48.0;
            let x = (t * 2.0 - 1.0) * horizontal * 0.98;
            let y = (1.0 - (x / horizontal).powi(2)).max(0.0).sqrt()
                * vertical * 1.20 * side;
            points.push(egui::pos2(center.x + x, center.y + y));
        }
        painter.add(egui::Shape::line(
            points,
            egui::Stroke::new(
                2.0_f32,
                egui::Color32::from_rgba_unmultiplied(255, 208, 164, 170),
            ),
        ));
    }

    // Dark event horizon and its thin photon ring sit above the disk.
    painter.circle_filled(center, hole * 1.04, egui::Color32::from_rgb(0, 0, 2));
    painter.circle_stroke(
        center,
        hole * 1.07,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 226, 190, 185)),
    );
    painter.circle_stroke(
        center,
        hole * 1.15,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(225, 160, 114, 75)),
    );
}

fn paint_fairy_fountain_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    let sky = egui::Color32::from_rgb(70, 145, 207);
    let grass = egui::Color32::from_rgb(83, 143, 79);
    painter.rect_filled(rect, 9.0, sky);
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.top() + rect.height() * 0.52),
            rect.max,
        ),
        0.0,
        grass,
    );
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.22, rect.top() + rect.height() * 0.18),
        rect.width() * 0.055,
        egui::Color32::from_rgb(255, 226, 151),
    );
    painter.circle_stroke(
        egui::pos2(rect.left() + rect.width() * 0.22, rect.top() + rect.height() * 0.18),
        rect.width() * 0.082,
        egui::Stroke::new(1.2_f32, egui::Color32::from_rgba_unmultiplied(255, 228, 163, 90)),
    );
    let mountain = [
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.50),
        egui::pos2(rect.left() + rect.width() * 0.13, rect.top() + rect.height() * 0.34),
        egui::pos2(rect.left() + rect.width() * 0.27, rect.top() + rect.height() * 0.43),
        egui::pos2(rect.left() + rect.width() * 0.45, rect.top() + rect.height() * 0.29),
        egui::pos2(rect.left() + rect.width() * 0.62, rect.top() + rect.height() * 0.43),
        egui::pos2(rect.left() + rect.width() * 0.80, rect.top() + rect.height() * 0.33),
        egui::pos2(rect.right(), rect.top() + rect.height() * 0.48),
        egui::pos2(rect.right(), rect.top() + rect.height() * 0.56),
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.56),
    ];
    painter.add(egui::Shape::convex_polygon(
        mountain.to_vec(),
        egui::Color32::from_rgb(84, 126, 158),
        egui::Stroke::new(0.0_f32, egui::Color32::TRANSPARENT),
    ));
    let hill = [
        rect.left_bottom(),
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.61),
        egui::pos2(rect.left() + rect.width() * 0.25, rect.top() + rect.height() * 0.55),
        egui::pos2(rect.left() + rect.width() * 0.48, rect.top() + rect.height() * 0.62),
        egui::pos2(rect.left() + rect.width() * 0.72, rect.top() + rect.height() * 0.56),
        egui::pos2(rect.right(), rect.top() + rect.height() * 0.61),
        rect.right_bottom(),
    ];
    painter.add(egui::Shape::convex_polygon(
        hill.to_vec(),
        egui::Color32::from_rgb(102, 166, 87),
        egui::Stroke::new(0.0_f32, egui::Color32::TRANSPARENT),
    ));

    let cx = rect.left() + rect.width() * 0.55;
    let base_y = rect.top() + rect.height() * 0.77;
    let gold = egui::Color32::from_rgb(238, 189, 92);
    let pink = egui::Color32::from_rgb(220, 121, 152);
    // A few oversized petals around the pool, drawn as compact vector ellipses.
    let ellipse_points = |center: egui::Pos2, radius: egui::Vec2| {
        (0..20)
            .map(|step| {
                let angle = step as f32 * std::f32::consts::TAU / 20.0;
                egui::pos2(
                    center.x + angle.cos() * radius.x,
                    center.y + angle.sin() * radius.y,
                )
            })
            .collect::<Vec<_>>()
    };
    for (dx, dy, rx, ry) in [
        (0.0_f32, -0.16_f32, 0.075_f32, 0.23_f32),
        (-0.12, -0.10, 0.11, 0.17),
        (0.12, -0.10, 0.11, 0.17),
        (-0.20, -0.02, 0.10, 0.12),
        (0.20, -0.02, 0.10, 0.12),
    ] {
        let center = egui::pos2(cx + dx * rect.width(), base_y + dy * rect.height());
        painter.add(egui::Shape::convex_polygon(
            ellipse_points(center, egui::vec2(rx * rect.width(), ry * rect.height())),
            pink,
            egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(247, 185, 194)),
        ));
    }
    painter.circle_stroke(
        egui::pos2(cx, base_y - rect.height() * 0.18),
        rect.width() * 0.19,
        egui::Stroke::new(2.0_f32, gold),
    );
    painter.circle_stroke(
        egui::pos2(cx, base_y - rect.height() * 0.18),
        rect.width() * 0.15,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 224, 155)),
    );
    painter.rect_filled(
        egui::Rect::from_center_size(
            egui::pos2(cx, base_y - rect.height() * 0.07),
            egui::vec2(rect.width() * 0.34, rect.height() * 0.08),
        ),
        5.0,
        egui::Color32::from_rgb(72, 153, 170),
    );
    painter.rect_stroke(
        egui::Rect::from_center_size(
            egui::pos2(cx, base_y - rect.height() * 0.07),
            egui::vec2(rect.width() * 0.34, rect.height() * 0.08),
        ),
        5.0,
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(223, 201, 145)),
        egui::StrokeKind::Outside,
    );
    // A winding stone path and a few moving fairy glints.
    painter.line_segment(
        [
            egui::pos2(rect.left() + rect.width() * 0.48, rect.bottom()),
            egui::pos2(cx - rect.width() * 0.10, base_y),
        ],
        egui::Stroke::new(5.0_f32, egui::Color32::from_rgb(190, 177, 139)),
    );
    painter.line_segment(
        [
            egui::pos2(rect.left() + rect.width() * 0.52, rect.bottom()),
            egui::pos2(cx + rect.width() * 0.10, base_y),
        ],
        egui::Stroke::new(5.0_f32, egui::Color32::from_rgb(190, 177, 139)),
    );
    for index in 0..5 {
        let angle = time * 0.35 + index as f32 * std::f32::consts::TAU / 5.0;
        let point = egui::pos2(
            cx + angle.cos() * rect.width() * 0.20,
            base_y - rect.height() * 0.18 + angle.sin() * rect.height() * 0.20,
        );
        painter.circle_filled(point, 1.5 + (angle.sin() * 0.5 + 0.5), egui::Color32::from_rgb(255, 239, 177));
    }

    // Three small golden triangles sit quietly in the top-right sky.
    let emblem = egui::pos2(rect.right() - rect.width() * 0.12, rect.top() + rect.height() * 0.14);
    let scale = rect.width() * 0.012;
    for points in [
        [
            egui::pos2(emblem.x, emblem.y - scale),
            egui::pos2(emblem.x - scale, emblem.y + scale),
            egui::pos2(emblem.x + scale, emblem.y + scale),
        ],
        [
            egui::pos2(emblem.x - scale, emblem.y + scale),
            egui::pos2(emblem.x - scale * 2.0, emblem.y + scale * 3.0),
            egui::pos2(emblem.x, emblem.y + scale * 3.0),
        ],
        [
            egui::pos2(emblem.x + scale, emblem.y + scale),
            egui::pos2(emblem.x, emblem.y + scale * 3.0),
            egui::pos2(emblem.x + scale * 2.0, emblem.y + scale * 3.0),
        ],
    ] {
        painter.add(egui::Shape::convex_polygon(
            points.to_vec(),
            egui::Color32::from_rgba_unmultiplied(255, 215, 144, 190),
            egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(255, 233, 178)),
        ));
    }
}

fn paint_liminal_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    painter.rect_filled(rect, 5.0, egui::Color32::from_rgb(18, 19, 13));
    let cx = rect.center().x + (time * 0.3).sin() * 2.0;
    let vanishing = egui::pos2(cx, rect.top() + rect.height() * 0.39);
    let floor = vec![
        egui::pos2(rect.left(), rect.bottom()),
        egui::pos2(rect.right(), rect.bottom()),
        egui::pos2(rect.right() - rect.width() * 0.12, vanishing.y),
        egui::pos2(rect.left() + rect.width() * 0.12, vanishing.y),
    ];
    painter.add(egui::Shape::convex_polygon(
        floor,
        egui::Color32::from_rgb(63, 53, 32),
        egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(128, 104, 60)),
    ));
    let ceiling = vec![
        rect.left_top(),
        rect.right_top(),
        egui::pos2(rect.right() - rect.width() * 0.12, vanishing.y),
        egui::pos2(rect.left() + rect.width() * 0.12, vanishing.y),
    ];
    painter.add(egui::Shape::convex_polygon(
        ceiling,
        egui::Color32::from_rgb(60, 55, 33),
        egui::Stroke::new(0.7_f32, egui::Color32::from_rgb(104, 91, 52)),
    ));

    for i in 0..9 {
        let t = i as f32 / 8.0;
        let x = rect.left() + t * rect.width();
        let target_x = cx + (t - 0.5) * rect.width() * 0.24;
        painter.line_segment(
            [egui::pos2(target_x, vanishing.y), egui::pos2(x, rect.bottom())],
            egui::Stroke::new(0.55_f32, egui::Color32::from_rgba_unmultiplied(190, 163, 93, 70)),
        );
    }
    for i in 1..8 {
        let t = (i as f32 / 8.0).powi(2);
        let y = vanishing.y + t * (rect.bottom() - vanishing.y);
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(0.6_f32, egui::Color32::from_rgba_unmultiplied(192, 166, 102, 65)),
        );
    }
    for side in [-1.0_f32, 1.0] {
        let door_center = cx + side * rect.width() * 0.29;
        let door_width = rect.width() * 0.18;
        let door_rect = egui::Rect::from_min_max(
            egui::pos2(door_center - door_width * 0.5, vanishing.y + rect.height() * 0.10),
            egui::pos2(door_center + door_width * 0.5, rect.bottom() - rect.height() * 0.06),
        );
        painter.rect_filled(door_rect, 1.0, egui::Color32::from_rgb(33, 30, 20));
        painter.rect_stroke(
            door_rect,
            1.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(143, 116, 67)),
            egui::StrokeKind::Inside,
        );
        painter.circle_filled(
            egui::pos2(door_rect.right() - 4.0, door_rect.center().y),
            1.0,
            egui::Color32::from_rgb(226, 188, 104),
        );
    }
    let flicker = 0.75 + 0.25 * (time * 13.0).sin().abs();
    let light = egui::Rect::from_center_size(
        egui::pos2(cx, rect.top() + rect.height() * 0.17),
        egui::vec2(rect.width() * 0.33, 5.0),
    );
    painter.rect_filled(light.expand(5.0), 2.0, egui::Color32::from_rgba_unmultiplied(255, 225, 147, (13.0 * flicker) as u8));
    painter.rect_filled(light, 1.0, egui::Color32::from_rgba_unmultiplied(255, 241, 192, (155.0 * flicker) as u8));
    painter.rect_stroke(rect, 5.0, egui::Stroke::new(0.7_f32, egui::Color32::from_rgb(131, 115, 77)), egui::StrokeKind::Inside);
}

fn paint_milky_way_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    painter.rect_filled(rect, 5.0, egui::Color32::from_rgb(3, 5, 15));
    let center = rect.center();
    let scale = rect.width().min(rect.height()) * 0.43;
    let tilt = -0.30 + (time * 0.09).sin() * 0.025;

    for star in 0..92 {
        let seed = star as f32;
        let x = (seed * 47.17 + 3.0).sin() * 0.5 + 0.5;
        let y = (seed * 91.31 + 9.0).cos() * 0.5 + 0.5;
        let pulse = (time * (0.65 + seed.fract()) + seed).sin() * 0.5 + 0.5;
        let point = egui::pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height());
        painter.circle_filled(
            point,
            if star % 17 == 0 { 1.2 } else { 0.55 + pulse * 0.35 },
            egui::Color32::from_rgba_unmultiplied(179, 207, 255, (70.0 + pulse * 150.0) as u8),
        );
    }

    for arm in 0..4 {
        let mut previous = None;
        for step in 0..70 {
            let t = step as f32 / 69.0;
            let radius = 0.045 + t * 0.94;
            let angle = t * std::f32::consts::TAU * 1.18
                + arm as f32 * std::f32::consts::TAU / 4.0
                + time * 0.025;
            let x = angle.cos() * radius * scale;
            let y = angle.sin() * radius * scale * 0.42;
            let px = x * tilt.cos() - y * tilt.sin();
            let py = x * tilt.sin() + y * tilt.cos();
            let point = center + egui::vec2(px, py);
            if let Some(old) = previous {
                let alpha = (116.0 * (1.0 - t * 0.62)) as u8;
                let stroke = if arm % 2 == 0 {
                    egui::Color32::from_rgba_unmultiplied(87, 136, 255, alpha)
                } else {
                    egui::Color32::from_rgba_unmultiplied(196, 101, 225, alpha)
                };
                painter.line_segment([old, point], egui::Stroke::new(1.0_f32 + (1.0 - t) * 1.2, stroke));
            }
            previous = Some(point);
        }
    }
    for layer in (0..7).rev() {
        let t = layer as f32 / 7.0;
        painter.circle_filled(
            center,
            scale * (0.19 - t * 0.015),
            egui::Color32::from_rgba_unmultiplied(255, 171, 91, (5.0 + (1.0 - t) * 7.0) as u8),
        );
    }
    painter.circle_filled(center, scale * 0.065, egui::Color32::from_rgb(255, 227, 177));
    painter.circle_filled(center + egui::vec2(-scale * 0.025, -scale * 0.015), scale * 0.032, egui::Color32::from_rgb(255, 248, 225));
    painter.rect_stroke(rect, 5.0, egui::Stroke::new(0.7_f32, egui::Color32::from_rgb(73, 83, 125)), egui::StrokeKind::Inside);
}

fn paint_carmine_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    let center = rect.center();
    let pulse = 0.5 + 0.5 * (time * 1.2).sin();
    painter.circle_filled(center, rect.height() * 0.48,
        egui::Color32::from_rgba_unmultiplied(174, 8, 23, (16.0 + pulse * 12.0) as u8));

    let mut almond = Vec::with_capacity(66);
    for index in 0..=32 {
        let t = -1.0 + index as f32 / 16.0;
        let arch = (1.0 - t * t).max(0.0).sqrt();
        almond.push(egui::pos2(center.x + t * rect.width() * 0.43,
            center.y - arch * rect.height() * 0.27));
    }
    for index in (0..=32).rev() {
        let t = -1.0 + index as f32 / 16.0;
        let arch = (1.0 - t * t).max(0.0).sqrt();
        almond.push(egui::pos2(center.x + t * rect.width() * 0.43,
            center.y + arch * rect.height() * 0.23));
    }
    painter.add(egui::Shape::convex_polygon(
        almond,
        egui::Color32::from_rgb(103, 9, 17),
        egui::Stroke::new(1.4_f32, egui::Color32::from_rgb(231, 53, 38)),
    ));

    let iris_radius = rect.height() * 0.205;
    painter.circle_filled(center, iris_radius * 1.08, egui::Color32::from_rgb(51, 0, 7));
    painter.circle_filled(center, iris_radius * 0.91, egui::Color32::from_rgb(177, 19, 26));
    for ray in 0..44 {
        let angle = ray as f32 * std::f32::consts::TAU / 44.0;
        let wobble = (angle * 7.0 + time * 0.08).sin() * 0.05;
        let inner = iris_radius * (0.33 + wobble);
        let outer = iris_radius * (0.86 + wobble);
        painter.line_segment(
            [
                center + egui::vec2(angle.cos(), angle.sin()) * inner,
                center + egui::vec2(angle.cos(), angle.sin()) * outer,
            ],
            egui::Stroke::new(0.8_f32, if ray % 3 == 0 {
                egui::Color32::from_rgb(255, 129, 70)
            } else {
                egui::Color32::from_rgb(224, 51, 42)
            }),
        );
    }
    painter.circle_stroke(center, iris_radius * 0.88,
        egui::Stroke::new(1.1_f32, egui::Color32::from_rgb(255, 111, 63)));
    painter.circle_filled(center, iris_radius * 0.42, egui::Color32::from_rgb(5, 0, 2));
    painter.circle_filled(center + egui::vec2(-iris_radius * 0.28, -iris_radius * 0.34),
        iris_radius * 0.12, egui::Color32::from_rgb(255, 221, 186));
    painter.line_segment(
        [center + egui::vec2(-rect.width() * 0.40, -rect.height() * 0.28),
         center + egui::vec2(-rect.width() * 0.25, -rect.height() * 0.13)],
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 96, 63)),
    );
    painter.line_segment(
        [center + egui::vec2(rect.width() * 0.25, rect.height() * 0.13),
         center + egui::vec2(rect.width() * 0.40, rect.height() * 0.22)],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(170, 35, 29)),
    );
}

fn paint_background(ui: &egui::Ui, screen: egui::Rect, time: f32, gold_theme: bool) {
    let painter = ui.painter_at(screen);
    let (base_top, base_bottom, accent, secondary, star) = if gold_theme {
        (
            [6, 6, 9],
            [17, 10, 11],
            [190, 132, 72],
            [111, 53, 47],
            [255, 211, 150],
        )
    } else {
        (
            [3, 6, 13],
            [5, 11, 22],
            [65, 177, 211],
            [111, 83, 190],
            [177, 224, 246],
        )
    };

    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgb(base_top[0], base_top[1], base_top[2]),
    );

    // A restrained vertical falloff gives the library depth without the old
    // "horizon/floor" look. The card grid remains the visual focal point.
    for band in 0..18 {
        let t = band as f32 / 17.0;
        let top = screen.top() + t * screen.height();
        let bottom = screen.top() + (t + 1.0 / 17.0) * screen.height() + 1.0;
        let blend = t * t * 0.82;
        let color = egui::Color32::from_rgb(
            (base_top[0] as f32 + (base_bottom[0] as f32 - base_top[0] as f32) * blend) as u8,
            (base_top[1] as f32 + (base_bottom[1] as f32 - base_top[1] as f32) * blend) as u8,
            (base_top[2] as f32 + (base_bottom[2] as f32 - base_top[2] as f32) * blend) as u8,
        );
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(screen.left(), top),
                egui::pos2(screen.right(), bottom),
            ),
            0.0,
            color,
        );
    }

    // Broad, faint colour pools sit behind the interface like distant light
    // sources. They are simple layered circles, not a per-pixel shader.
    let drift = (time * 0.035).sin() * screen.width() * 0.018;
    let glow_sources = [
        (
            egui::pos2(screen.left() + screen.width() * 0.17 + drift, screen.top() + screen.height() * 0.34),
            screen.width() * 0.28,
            accent,
        ),
        (
            egui::pos2(screen.left() + screen.width() * 0.86 - drift, screen.top() + screen.height() * 0.40),
            screen.width() * 0.27,
            secondary,
        ),
        (
            egui::pos2(screen.center().x, screen.top() + screen.height() * 0.31),
            screen.width() * 0.34,
            accent,
        ),
    ];
    for (center, radius, color) in glow_sources {
        for layer in (0..11).rev() {
            let t = layer as f32 / 10.0;
            let layer_radius = radius * (0.18 + t * 0.82);
            let alpha = (1.0 + (1.0 - t) * 1.8) as u8;
            painter.circle_filled(
                center,
                layer_radius,
                egui::Color32::from_rgba_unmultiplied(
                    color[0], color[1], color[2], alpha,
                ),
            );
        }
    }

    // The central aperture is made from subtle elliptical instrument rings.
    // A little rotation keeps it alive without competing with the cards.
    let center = egui::pos2(
        screen.center().x,
        screen.top() + screen.height() * 0.39,
    );
    let rotation = time * 0.018;
    for (rx, ry, alpha, width, phase) in [
        (screen.width() * 0.35, screen.height() * 0.43, 13, 0.9, 0.0),
        (screen.width() * 0.43, screen.height() * 0.54, 8, 0.75, 0.17),
        (screen.width() * 0.25, screen.height() * 0.31, 8, 0.65, -0.10),
    ] {
        let mut points = Vec::with_capacity(65);
        for step in 0..=64 {
            let angle = std::f32::consts::TAU * step as f32 / 64.0;
            let local_x = rx * angle.cos();
            let local_y = ry * angle.sin();
            let angle = rotation + phase;
            let x = local_x * angle.cos() - local_y * angle.sin();
            let y = local_x * angle.sin() + local_y * angle.cos();
            points.push(center + egui::vec2(x, y));
        }
        painter.add(egui::Shape::line(
            points,
            egui::Stroke::new(
                width,
                egui::Color32::from_rgba_unmultiplied(
                    accent[0], accent[1], accent[2], alpha,
                ),
            ),
        ));
    }

    // Fine orbit ticks and small junctions make the halo read as a designed
    // interface instrument instead of a decorative circle.
    for index in 0..48 {
        let angle = std::f32::consts::TAU * index as f32 / 48.0 + rotation;
        let outer = egui::pos2(
            center.x + angle.cos() * screen.width() * 0.405,
            center.y + angle.sin() * screen.height() * 0.49,
        );
        let inner = egui::pos2(
            center.x + angle.cos() * (screen.width() * 0.405 - if index % 4 == 0 { 8.0 } else { 3.0 }),
            center.y + angle.sin() * (screen.height() * 0.49 - if index % 4 == 0 { 8.0 } else { 3.0 }),
        );
        let alpha = if index % 4 == 0 { 31 } else { 12 };
        painter.line_segment(
            [inner, outer],
            egui::Stroke::new(
                if index % 4 == 0 { 0.85 } else { 0.55 },
                egui::Color32::from_rgba_unmultiplied(
                    star[0], star[1], star[2], alpha,
                ),
            ),
        );
    }

    // Sparse, anchored signal points: they twinkle in place rather than
    // jittering across the screen, keeping the background calm and readable.
    for index in 0..46 {
        let mut seed = (index as u32).wrapping_mul(2_246_822_519);
        seed ^= seed >> 15;
        seed = seed.wrapping_mul(3_266_489_917);
        seed ^= seed >> 16;
        let nx = (seed & 0xffff) as f32 / 65_535.0;
        let ny = ((seed >> 16) & 0xffff) as f32 / 65_535.0;
        let x = screen.left() + nx * screen.width();
        let y = screen.top() + ny * screen.height();
        let pulse = (time * (0.55 + (index % 5) as f32 * 0.11) + index as f32 * 1.73)
            .sin() * 0.5 + 0.5;
        let alpha = (7.0 + pulse * if index % 9 == 0 { 26.0 } else { 11.0 }) as u8;
        let radius = if index % 9 == 0 { 1.25 + pulse * 0.75 } else { 0.65 };
        painter.circle_filled(
            egui::pos2(x, y),
            radius,
            egui::Color32::from_rgba_unmultiplied(
                star[0], star[1], star[2], alpha,
            ),
        );
        if index % 9 == 0 && pulse > 0.72 {
            painter.line_segment(
                [egui::pos2(x - 4.0, y), egui::pos2(x + 4.0, y)],
                egui::Stroke::new(
                    0.55_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        star[0], star[1], star[2], (alpha as f32 * 0.62) as u8,
                    ),
                ),
            );
        }
    }

    // Angular data rails frame the outer edges. These replace the old
    // perspective floor grid and give the library a cleaner control-room feel.
    let rail_alpha = if gold_theme { 24 } else { 22 };
    for side in [0.0_f32, 1.0_f32] {
        let edge_x = if side < 0.5 { screen.left() } else { screen.right() };
        let direction = if side < 0.5 { 1.0 } else { -1.0 };
        let x0 = edge_x + direction * screen.width() * 0.045;
        let x1 = edge_x + direction * screen.width() * 0.105;
        let top_y = screen.top() + screen.height() * 0.16;
        let lower_y = screen.top() + screen.height() * 0.78;
        let rail_color = egui::Color32::from_rgba_unmultiplied(
            accent[0], accent[1], accent[2], rail_alpha,
        );
        painter.line_segment(
            [egui::pos2(x0, top_y), egui::pos2(x0, lower_y)],
            egui::Stroke::new(0.7_f32, rail_color),
        );
        painter.line_segment(
            [egui::pos2(edge_x, top_y + 34.0), egui::pos2(x1, top_y + 34.0)],
            egui::Stroke::new(0.65_f32, rail_color),
        );
        painter.line_segment(
            [egui::pos2(x0, lower_y - 42.0), egui::pos2(edge_x, lower_y - 42.0)],
            egui::Stroke::new(0.65_f32, rail_color),
        );
        for node_y in [top_y + 34.0, screen.center().y, lower_y - 42.0] {
            painter.circle_filled(
                egui::pos2(x0, node_y),
                2.0,
                egui::Color32::from_rgba_unmultiplied(
                    star[0], star[1], star[2], 54,
                ),
            );
        }
    }

    // Tiny corner registration marks finish the frame.
    let corner = egui::Color32::from_rgba_unmultiplied(
        accent[0], accent[1], accent[2], 38,
    );
    let inset = 18.0;
    let length = 28.0;
    for (x, y, sx, sy) in [
        (screen.left() + inset, screen.top() + inset, 1.0, 1.0),
        (screen.right() - inset, screen.top() + inset, -1.0, 1.0),
        (screen.left() + inset, screen.bottom() - inset, 1.0, -1.0),
        (screen.right() - inset, screen.bottom() - inset, -1.0, -1.0),
    ] {
        let origin = egui::pos2(x, y);
        painter.line_segment(
            [origin, origin + egui::vec2(length * sx, 0.0)],
            egui::Stroke::new(0.8_f32, corner),
        );
        painter.line_segment(
            [origin, origin + egui::vec2(0.0, length * sy)],
            egui::Stroke::new(0.8_f32, corner),
        );
    }

    // A single, low-opacity scanner glides over the background at a slow pace.
    let scan_x = screen.left() + (time * 8.0).rem_euclid(screen.width().max(1.0));
    painter.line_segment(
        [egui::pos2(scan_x, screen.top()), egui::pos2(scan_x, screen.bottom())],
        egui::Stroke::new(
            10.0_f32,
            egui::Color32::from_rgba_unmultiplied(
                accent[0], accent[1], accent[2], 3,
            ),
        ),
    );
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

fn borderless_toggle_row(ui: &mut egui::Ui, enabled: bool) -> bool {
    setting_toggle_row(
        ui,
        "nexus_borderless_toggle_hover",
        "BORDERLESS WINDOW",
        "HIDE THE WINDOWS TITLE BAR",
        enabled,
    )
}

fn always_on_top_toggle_row(ui: &mut egui::Ui, enabled: bool) -> bool {
    setting_toggle_row(
        ui,
        "nexus_always_on_top_toggle_hover",
        "STAY ON TOP",
        "KEEP NEXUS ABOVE OTHER WINDOWS",
        enabled,
    )
}

fn discord_rpc_toggle_row(ui: &mut egui::Ui, enabled: bool) -> bool {
    setting_toggle_row(
        ui,
        "nexus_discord_rpc_toggle_hover",
        "DISCORD RICH PRESENCE",
        "SHOW THE ENVIRONMENT YOU ARE EXPLORING",
        enabled,
    )
}

fn setting_toggle_row(
    ui: &mut egui::Ui,
    id: &'static str,
    title: &str,
    subtitle: &str,
    enabled: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, 50.0),
        egui::Sense::click(),
    );
    let ctx = ui.ctx();
    let hover = ctx.animate_value_with_time(
        egui::Id::new(id),
        if response.hovered() { 1.0 } else { 0.0 },
        0.13,
    );
    let painter = ui.painter();
    let fill = egui::Color32::from_rgb(
        11 + (hover * 4.0) as u8,
        20 + (hover * 7.0) as u8,
        30 + (hover * 9.0) as u8,
    );
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(72, 173, 198, (48.0 + hover * 82.0) as u8),
        ),
        egui::StrokeKind::Outside,
    );
    painter.text(
        rect.left_center() + egui::vec2(11.0, -6.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(9.0),
        TEXT,
    );
    painter.text(
        rect.left_center() + egui::vec2(11.0, 10.0),
        egui::Align2::LEFT_CENTER,
        subtitle,
        egui::FontId::monospace(6.0),
        MUTED,
    );

    let switch_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 27.0, rect.center().y),
        egui::vec2(31.0, 17.0),
    );
    let track_color = if enabled {
        egui::Color32::from_rgb(39, 139, 158)
    } else {
        egui::Color32::from_rgb(35, 49, 61)
    };
    painter.rect_filled(switch_rect, 9.0, track_color);
    let knob_x = if enabled { switch_rect.right() - 8.5 } else { switch_rect.left() + 8.5 };
    painter.circle_filled(
        egui::pos2(knob_x, switch_rect.center().y),
        6.2,
        if enabled { egui::Color32::from_rgb(213, 249, 255) } else { egui::Color32::from_rgb(132, 151, 164) },
    );
    if response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        ctx.request_repaint();
    }
    response.clicked()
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
        AnimationKind::Cloudspire => "cloudspire",
        AnimationKind::Pressure => "pressure",
        AnimationKind::Paleoreef => "paleoreef",
        AnimationKind::Tempest => "tempest",
        AnimationKind::Reach => "reach",
        AnimationKind::Bloom => "bloom",
        AnimationKind::Yokai => "yokai",
        AnimationKind::Rooftops => "rooftops",
        AnimationKind::Amethyst => "amethyst",
        AnimationKind::TrainStation => "train_station",
        AnimationKind::Balatro => "balatro",
        AnimationKind::Origin => "origin",
        AnimationKind::Eclipse => "eclipse",
        AnimationKind::Cityfall => "cityfall",
        AnimationKind::Fallout => "fallout",
        AnimationKind::DeadChannel => "dead_channel",
        AnimationKind::Flood => "flood",
        AnimationKind::CarmineEye => "carmine_eye",
        AnimationKind::Rainline => "rainline",
        AnimationKind::SunkenCathedral => "sunken_cathedral",
        AnimationKind::Emberfall => "emberfall",
        AnimationKind::LiminalArchive => "liminal_archive",
        AnimationKind::MilkyWay => "milky_way",
        AnimationKind::Ton618 => "ton618",
        AnimationKind::FairyFountain => "fairy_fountain",
        AnimationKind::TheLongHour => "the_long_hour",
        AnimationKind::WhiteSpace => "white_space",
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
        AnimationKind::Cloudspire => CardPalette { start: [24, 91, 151], middle: [93, 177, 220], end: [255, 213, 126] },
        AnimationKind::Pressure => CardPalette { start: [57, 4, 13], middle: [165, 15, 34], end: [255, 104, 121] },
        AnimationKind::Paleoreef => CardPalette { start: [6, 40, 53], middle: [29, 131, 142], end: [157, 213, 188] },
        AnimationKind::Tempest => CardPalette { start: [52, 59, 77], middle: [120, 139, 166], end: [207, 219, 231] },
        AnimationKind::Reach => CardPalette { start: [109, 21, 33], middle: [205, 48, 57], end: [255, 151, 131] },
        AnimationKind::Bloom => CardPalette { start: [74, 42, 139], middle: [160, 94, 202], end: [245, 166, 203] },
        AnimationKind::Yokai => CardPalette { start: [76, 25, 53], middle: [166, 65, 105], end: [245, 170, 143] },
        AnimationKind::Rooftops => CardPalette { start: [71, 84, 103], middle: [158, 143, 118], end: [246, 209, 157] },
        AnimationKind::Amethyst => CardPalette { start: [54, 35, 129], middle: [133, 83, 204], end: [221, 184, 255] },
        AnimationKind::TrainStation => CardPalette { start: [59, 70, 88], middle: [139, 155, 175], end: [225, 233, 241] },
        AnimationKind::Balatro => CardPalette { start: [141, 27, 55], middle: [117, 48, 139], end: [43, 86, 174] },
        AnimationKind::Origin => CardPalette { start: [76, 80, 112], middle: [190, 166, 112], end: [255, 244, 205] },
        AnimationKind::Eclipse => CardPalette { start: [48, 3, 7], middle: [170, 18, 24], end: [255, 116, 48] },
        AnimationKind::Cityfall => CardPalette { start: [14, 29, 48], middle: [67, 117, 153], end: [255, 190, 122] },
        AnimationKind::Fallout => CardPalette { start: [53, 52, 39], middle: [105, 111, 77], end: [170, 159, 111] },
        AnimationKind::DeadChannel => CardPalette { start: [24, 31, 44], middle: [91, 76, 83], end: [195, 91, 94] },
        AnimationKind::Flood => CardPalette { start: [9, 29, 22], middle: [56, 117, 48], end: [156, 207, 93] },
        AnimationKind::CarmineEye => CardPalette { start: [31, 2, 8], middle: [148, 14, 30], end: [255, 104, 67] },
        AnimationKind::Rainline => CardPalette { start: [8, 24, 43], middle: [28, 102, 143], end: [134, 218, 237] },
        AnimationKind::SunkenCathedral => CardPalette { start: [3, 24, 42], middle: [17, 104, 111], end: [166, 207, 165] },
        AnimationKind::Emberfall => CardPalette { start: [43, 13, 17], middle: [169, 47, 21], end: [255, 187, 83] },
        AnimationKind::LiminalArchive => CardPalette { start: [36, 32, 18], middle: [132, 108, 57], end: [255, 224, 142] },
        AnimationKind::MilkyWay => CardPalette { start: [13, 18, 60], middle: [103, 76, 182], end: [170, 223, 255] },
        AnimationKind::Ton618 => CardPalette { start: [8, 10, 23], middle: [156, 80, 46], end: [255, 224, 172] },
        AnimationKind::FairyFountain => CardPalette { start: [27, 73, 132], middle: [83, 151, 115], end: [255, 215, 144] },
        AnimationKind::TheLongHour => CardPalette { start: [50, 29, 34], middle: [154, 91, 61], end: [231, 183, 118] },
        AnimationKind::WhiteSpace => CardPalette { start: [63, 63, 66], middle: [148, 148, 151], end: [238, 238, 240] },
    }
}

fn icon_point(center: egui::Pos2, x: f32, y: f32, scale: f32) -> egui::Pos2 {
    center + egui::vec2(x * scale, y * scale)
}

fn icon_polyline(
    painter: &egui::Painter,
    center: egui::Pos2,
    points: &[(f32, f32)],
    scale: f32,
    stroke: egui::Stroke,
) {
    for pair in points.windows(2) {
        painter.line_segment(
            [
                icon_point(center, pair[0].0, pair[0].1, scale),
                icon_point(center, pair[1].0, pair[1].1, scale),
            ],
            stroke,
        );
    }
}

fn icon_circle(
    painter: &egui::Painter,
    center: egui::Pos2,
    x: f32,
    y: f32,
    radius: f32,
    scale: f32,
    stroke: egui::Stroke,
) {
    painter.circle_stroke(icon_point(center, x, y, scale), radius * scale, stroke);
}

fn icon_dot(
    painter: &egui::Painter,
    center: egui::Pos2,
    x: f32,
    y: f32,
    radius: f32,
    scale: f32,
    color: egui::Color32,
) {
    painter.circle_filled(icon_point(center, x, y, scale), radius * scale, color);
}

fn icon_rect(
    painter: &egui::Painter,
    center: egui::Pos2,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    scale: f32,
    radius: f32,
    stroke: egui::Stroke,
) {
    let rect = egui::Rect::from_center_size(
        icon_point(center, x, y, scale),
        egui::vec2(width * scale, height * scale),
    );
    painter.rect_stroke(rect, radius * scale, stroke, egui::StrokeKind::Outside);
}

fn icon_rotated_rect(
    painter: &egui::Painter,
    center: egui::Pos2,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    angle: f32,
    scale: f32,
    stroke: egui::Stroke,
) {
    let (sin, cos) = angle.sin_cos();
    let mut points = Vec::with_capacity(5);
    for (px, py) in [
        (-width * 0.5, -height * 0.5),
        (width * 0.5, -height * 0.5),
        (width * 0.5, height * 0.5),
        (-width * 0.5, height * 0.5),
        (-width * 0.5, -height * 0.5),
    ] {
        let rx = px * cos - py * sin;
        let ry = px * sin + py * cos;
        points.push((x + rx, y + ry));
    }
    icon_polyline(painter, center, &points, scale, stroke);
}

fn paint_environment_icon(
    painter: &egui::Painter,
    kind: AnimationKind,
    center: egui::Pos2,
    radius: f32,
    palette: CardPalette,
    time: f32,
    hover: f32,
    opacity: f32,
) {
    let scale = (radius / 14.0).clamp(0.9, 1.2);
    let pulse = (time * 1.7).sin() * 0.5 + 0.5;
    let main = egui::Color32::from_rgba_unmultiplied(
        palette.end[0], palette.end[1], palette.end[2], (235.0 * opacity) as u8,
    );
    let accent = egui::Color32::from_rgba_unmultiplied(
        palette.middle[0], palette.middle[1], palette.middle[2], (220.0 * opacity) as u8,
    );
    let dim = egui::Color32::from_rgba_unmultiplied(
        palette.end[0], palette.end[1], palette.end[2], (115.0 * opacity) as u8,
    );
    let stroke = egui::Stroke::new(1.55_f32 * scale, main);
    let thin = egui::Stroke::new(1.05_f32 * scale, dim);
    let bold = egui::Stroke::new(2.0_f32 * scale, accent);

    // A very restrained animated halo keeps the icons feeling alive without
    // depending on symbol fonts or distracting from the card titles.
    painter.circle_stroke(
        center,
        (radius * 0.88) + pulse * 0.45 + hover * 0.55,
        egui::Stroke::new(0.7_f32 * scale, egui::Color32::from_rgba_unmultiplied(
            palette.end[0], palette.end[1], palette.end[2], (42.0 * opacity) as u8,
        )),
    );

    match kind {
        AnimationKind::Matrix => {
            // Falling code columns with bright data blocks.
            for (x, shift) in [(-8.0_f32, 0.0_f32), (0.0, 4.0), (8.0, 2.0)] {
                icon_polyline(painter, center, &[(x, -10.0 + shift), (x, 10.0)], scale, thin);
                for j in 0..3 {
                    let y = -8.0 + j as f32 * 7.0 + shift * 0.35;
                    painter.line_segment(
                        [icon_point(center, x - 2.0, y, scale), icon_point(center, x + 2.0, y, scale)],
                        if j == 1 { bold } else { stroke },
                    );
                }
            }
        }
        AnimationKind::Fire => {
            let outer = [
                (0.0, 11.0), (-7.0, 8.0), (-10.0, 2.0), (-8.0, -3.0),
                (-5.0, 0.0), (-4.0, -8.0), (0.0, -12.0), (2.0, -5.0),
                (6.0, -8.0), (9.0, -1.0), (9.0, 5.0), (5.0, 10.0), (0.0, 11.0),
            ];
            let inner = [(-3.0, 8.0), (-4.0, 4.0), (-1.0, 0.0), (0.0, -4.0),
                (3.0, 0.0), (4.0, 4.0), (2.0, 8.0), (-3.0, 8.0)];
            icon_polyline(painter, center, &outer, scale, stroke);
            icon_polyline(painter, center, &inner, scale, bold);
        }
        AnimationKind::Waves => {
            for row in 0..3 {
                let mut points = Vec::with_capacity(19);
                for step in 0..19 {
                    let x = -12.0 + step as f32 * 1.35;
                    let y = -6.0 + row as f32 * 6.0
                        + (x * 0.52 + time * 1.25 + row as f32).sin() * 1.65;
                    points.push((x, y));
                }
                icon_polyline(painter, center, &points, scale, if row == 1 { bold } else { stroke });
            }
        }
        AnimationKind::Plasma => {
            // A bright plasma spark with an asymmetric corona.
            let rotation = time * 0.18;
            for i in 0..8 {
                let angle = rotation + i as f32 * std::f32::consts::TAU / 8.0;
                let inner = 3.8;
                let outer = if i % 2 == 0 { 11.0 } else { 8.0 };
                let a = icon_point(center, angle.cos() * inner, angle.sin() * inner, scale);
                let b = icon_point(center, angle.cos() * outer, angle.sin() * outer, scale);
                painter.line_segment([a, b], if i % 2 == 0 { bold } else { thin });
            }
            icon_circle(painter, center, 0.0, 0.0, 4.0, scale, stroke);
            icon_dot(painter, center, 0.0, 0.0, 1.8, scale, main);
        }
        AnimationKind::Christmas => {
            // Six-armed snowflake, fully drawn from vector strokes.
            for i in 0..3 {
                let angle = i as f32 * std::f32::consts::PI / 3.0;
                let (sin, cos) = angle.sin_cos();
                let a = icon_point(center, -11.0 * cos, -11.0 * sin, scale);
                let b = icon_point(center, 11.0 * cos, 11.0 * sin, scale);
                painter.line_segment([a, b], stroke);
                for side in [-1.0_f32, 1.0] {
                    let bx = 7.0 * cos * side;
                    let by = 7.0 * sin * side;
                    let branch_angle = angle + side * 0.62;
                    let p1 = icon_point(center, bx, by, scale);
                    let p2 = icon_point(center, bx - 3.0 * branch_angle.cos(), by - 3.0 * branch_angle.sin(), scale);
                    painter.line_segment([p1, p2], thin);
                }
            }
            icon_dot(painter, center, 0.0, 0.0, 1.5, scale, accent);
        }
        AnimationKind::Aurora => {
            // Three flowing curtains with subtly moving wave crests.
            for band in 0..3 {
                let mut points = Vec::with_capacity(25);
                for step in 0..25 {
                    let t = step as f32 / 24.0;
                    let x = -12.0 + t * 24.0;
                    let y = -5.0 + band as f32 * 4.1
                        + (t * 8.0 + time * 0.65 + band as f32 * 0.8).sin() * (2.0 + band as f32 * 0.25)
                        + (t * 15.0 - time * 0.35).cos() * 0.8;
                    points.push((x, y));
                }
                icon_polyline(painter, center, &points, scale, if band == 1 { bold } else { stroke });
            }
        }
        AnimationKind::Nebula => {
            // Small star inside a drifting elliptical nebula orbit.
            let mut orbit = Vec::with_capacity(49);
            for step in 0..=48 {
                let a = step as f32 / 48.0 * std::f32::consts::TAU + time * 0.12;
                orbit.push((a.cos() * 10.0, a.sin() * 6.0));
            }
            icon_polyline(painter, center, &orbit, scale, thin);
            for i in 0..4 {
                let a = time * 0.18 + i as f32 * std::f32::consts::FRAC_PI_2;
                icon_dot(painter, center, a.cos() * 9.5, a.sin() * 5.8, 1.5, scale, accent);
            }
            icon_polyline(painter, center, &[(0.0, -6.5), (1.4, -1.5), (6.5, 0.0), (1.4, 1.5),
                (0.0, 6.5), (-1.4, 1.5), (-6.5, 0.0), (-1.4, -1.5), (0.0, -6.5)], scale, stroke);
        }
        AnimationKind::Starfall => {
            // Meteor with a sharp head and three tapering trails.
            icon_polyline(painter, center, &[(-11.0, 9.0), (-4.0, 3.0), (2.0, -3.0), (9.0, -10.0)], scale, bold);
            icon_polyline(painter, center, &[(0.0, -4.0), (3.0, -5.0), (4.0, -8.0), (5.0, -5.0), (8.0, -4.0),
                (5.0, -2.0), (4.0, 1.0), (2.0, -2.0), (0.0, -4.0)], scale, stroke);
            icon_polyline(painter, center, &[(-10.0, 2.0), (-5.0, -2.0)], scale, thin);
            icon_polyline(painter, center, &[(-8.0, 7.0), (-3.0, 3.0)], scale, thin);
        }
        AnimationKind::Hollow => {
            // Open crescent silhouette with a small distant star.
            let mut crescent = Vec::with_capacity(31);
            for step in 0..31 {
                let a = (-std::f32::consts::FRAC_PI_2)
                    + step as f32 / 30.0 * std::f32::consts::PI * 1.55;
                crescent.push((a.cos() * 10.0, a.sin() * 10.0));
            }
            icon_polyline(painter, center, &crescent, scale, bold);
            icon_polyline(painter, center, &[(3.0, -8.0), (4.0, -5.0), (7.0, -4.0), (4.0, -3.0),
                (3.0, 0.0), (2.0, -3.0), (-1.0, -4.0), (2.0, -5.0), (3.0, -8.0)], scale, thin);
            icon_dot(painter, center, -6.0, 7.0, 1.0, scale, accent);
        }
        AnimationKind::Singularity => {
            // Event horizon surrounded by two warped accretion rings.
            icon_circle(painter, center, 0.0, 0.0, 4.3, scale, bold);
            icon_circle(painter, center, 0.0, 0.0, 8.0, scale, thin);
            let mut ring = Vec::with_capacity(49);
            for step in 0..=48 {
                let a = step as f32 / 48.0 * std::f32::consts::TAU + time * 0.2;
                ring.push((a.cos() * 11.0, a.sin() * 5.1));
            }
            icon_polyline(painter, center, &ring, scale, stroke);
            icon_dot(painter, center, 0.0, 0.0, 2.4, scale,
                egui::Color32::from_rgba_unmultiplied(5, 8, 14, (230.0 * opacity) as u8));
            icon_dot(painter, center, 8.0, -5.0, 1.2, scale, accent);
        }
        AnimationKind::Solstice => {
            // Sun rising above a clean horizon.
            icon_polyline(painter, center, &[(-12.0, 7.0), (12.0, 7.0)], scale, stroke);
            let mut sun = Vec::with_capacity(25);
            for step in 0..=24 {
                let a = std::f32::consts::PI + step as f32 / 24.0 * std::f32::consts::PI;
                sun.push((a.cos() * 7.0, 7.0 + a.sin() * 7.0));
            }
            icon_polyline(painter, center, &sun, scale, bold);
            for x in [-9.0_f32, -4.5, 0.0, 4.5, 9.0] {
                icon_polyline(painter, center, &[(x, 10.0), (x, 12.0)], scale, thin);
            }
            icon_polyline(painter, center, &[(0.0, -12.0), (0.0, -9.0)], scale, thin);
            icon_polyline(painter, center, &[(-10.0, -7.0), (-8.0, -5.5)], scale, thin);
            icon_polyline(painter, center, &[(10.0, -7.0), (8.0, -5.5)], scale, thin);
        }
        AnimationKind::Abyss => {
            // Jellyfish bell, trailing tentacles, and surrounding bubbles.
            let mut bell = Vec::with_capacity(21);
            for step in 0..=20 {
                let x = -9.0 + step as f32 * 0.9;
                let y = 1.0 - (1.0 - (x / 9.0).powi(2)).max(0.0).sqrt() * 8.0;
                bell.push((x, y));
            }
            icon_polyline(painter, center, &bell, scale, bold);
            icon_polyline(painter, center, &[(-8.0, 1.0), (8.0, 1.0)], scale, stroke);
            for tentacle in 0..4 {
                let x = -6.0 + tentacle as f32 * 4.0;
                icon_polyline(painter, center, &[(x, 1.0), (x - 1.0, 5.0), (x + 1.0, 8.0), (x, 12.0)], scale, thin);
            }
            icon_circle(painter, center, -10.0, -7.0, 1.6, scale, thin);
            icon_dot(painter, center, 10.0, -9.0, 1.3, scale, accent);
        }
        AnimationKind::Metropolis => {
            // Three distinct buildings with lit windows.
            icon_rect(painter, center, -7.5, 1.5, 7.0, 18.0, scale, 0.8, stroke);
            icon_rect(painter, center, 1.5, -1.0, 8.0, 23.0, scale, 0.8, bold);
            icon_rect(painter, center, 8.0, 3.0, 5.0, 15.0, scale, 0.8, thin);
            for (x, y) in [(-9.0_f32, -4.0_f32), (-6.0, -4.0), (-9.0, 1.0), (-6.0, 1.0),
                (0.0, -8.0), (3.0, -8.0), (0.0, -3.0), (3.0, -3.0), (0.0, 2.0),
                (8.0, -1.0), (8.0, 4.0)] {
                icon_dot(painter, center, x, y, 0.75, scale, accent);
            }
            icon_polyline(painter, center, &[(-12.0, 11.0), (12.0, 11.0)], scale, thin);
        }
        AnimationKind::Tempest => {
            // Angular lightning bolt with a secondary electric branch.
            icon_polyline(painter, center, &[ (2.0, -12.0), (-7.0, 1.0), (-1.0, 1.0),
                (-4.0, 12.0), (8.0, -3.0), (2.0, -3.0), (2.0, -12.0) ], scale, bold);
            icon_polyline(painter, center, &[(-9.0, -7.0), (-12.0, -9.0)], scale, thin);
            icon_polyline(painter, center, &[(9.0, 7.0), (12.0, 9.0)], scale, thin);
        }
        AnimationKind::Reach => {
            // Smooth heart outline, drawn procedurally.
            let mut heart = Vec::with_capacity(65);
            for step in 0..=64 {
                let t = step as f32 / 64.0 * std::f32::consts::TAU;
                let x = 16.0 * t.sin().powi(3) / 1.45;
                let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos()
                    - 2.0 * (3.0 * t).cos() - (4.0 * t).cos()) / 1.45;
                heart.push((x, y));
            }
            icon_polyline(painter, center, &heart, scale * 0.88, bold);
        }
        AnimationKind::Bloom => {
            // Six luminous petals around a small center.
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                icon_circle(painter, center, a.cos() * 6.5, a.sin() * 6.5, 4.1, scale * 0.78, stroke);
            }
            icon_dot(painter, center, 0.0, 0.0, 2.4, scale, accent);
        }
        AnimationKind::Yokai => {
            // A torii gate silhouette: swept cap, crossbeam, and two pillars.
            icon_polyline(painter, center, &[(-12.0, -7.0), (-9.0, -9.0), (9.0, -9.0),
                (12.0, -7.0), (9.0, -6.0), (-9.0, -6.0), (-12.0, -7.0)], scale, bold);
            icon_polyline(painter, center, &[(-8.0, -5.0), (-8.0, 11.0)], scale, stroke);
            icon_polyline(painter, center, &[(8.0, -5.0), (8.0, 11.0)], scale, stroke);
            icon_polyline(painter, center, &[(-9.0, 0.0), (9.0, 0.0)], scale, thin);
            icon_polyline(painter, center, &[(-10.0, 11.0), (10.0, 11.0)], scale, bold);
        }
        AnimationKind::Rooftops => {
            // Layered rooflines and a small rooftop antenna.
            icon_polyline(painter, center, &[(-12.0, 7.0), (-7.0, 1.0), (-2.0, 7.0),
                (3.0, 1.0), (8.0, 7.0), (12.0, 3.0)], scale, bold);
            icon_polyline(painter, center, &[(-10.0, 8.0), (-10.0, 12.0), (10.0, 12.0), (10.0, 6.0)], scale, stroke);
            icon_polyline(painter, center, &[(3.0, 1.0), (3.0, -8.0), (3.0, -11.0)], scale, thin);
            icon_circle(painter, center, 3.0, -11.0, 1.5, scale, thin);
            icon_rect(painter, center, -6.0, 9.0, 3.0, 4.0, scale, 0.4, thin);
        }
        AnimationKind::Amethyst => {
            // Faceted amethyst crystal with internal planes.
            icon_polyline(painter, center, &[(-1.0, -12.0), (7.0, -5.0), (9.0, 6.0),
                (1.0, 12.0), (-8.0, 5.0), (-7.0, -5.0), (-1.0, -12.0)], scale, bold);
            icon_polyline(painter, center, &[(-1.0, -12.0), (-2.0, 1.0), (1.0, 12.0)], scale, stroke);
            icon_polyline(painter, center, &[(-7.0, -5.0), (-2.0, 1.0), (9.0, 6.0)], scale, thin);
            icon_polyline(painter, center, &[(7.0, -5.0), (-2.0, 1.0), (-8.0, 5.0)], scale, thin);
        }
        AnimationKind::TrainStation => {
            // Front of a train, with rails converging beneath it.
            icon_rect(painter, center, 0.0, -1.5, 17.0, 15.0, scale, 3.0, bold);
            icon_rect(painter, center, 0.0, -4.0, 11.0, 6.0, scale, 1.2, stroke);
            icon_polyline(painter, center, &[(-5.0, 5.0), (-8.0, 11.0), (-11.0, 13.0)], scale, thin);
            icon_polyline(painter, center, &[(5.0, 5.0), (8.0, 11.0), (11.0, 13.0)], scale, thin);
            icon_dot(painter, center, -5.5, 3.0, 1.0, scale, accent);
            icon_dot(painter, center, 5.5, 3.0, 1.0, scale, accent);
        }
        AnimationKind::Cloudspire => {
            // A tall needle-topped tower rising from cloud layers, with a warm sun behind it.
            icon_circle(painter, center, 8.0, -8.0, 4.2, scale * 0.72, thin);
            icon_circle(painter, center, 8.0, -8.0, 2.4, scale * 0.54, egui::Stroke::new(1.2_f32 * scale, accent));
            icon_polyline(painter, center, &[(-4.0, 11.0), (-4.0, -3.0), (-2.0, -5.0),
                (2.0, -5.0), (4.0, -3.0), (4.0, 11.0)], scale, bold);
            icon_polyline(painter, center, &[(-2.0, -5.0), (-1.0, -9.0), (0.0, -14.0),
                (1.0, -9.0), (2.0, -5.0)], scale, stroke);
            icon_polyline(painter, center, &[(-7.0, 4.0), (-11.0, 2.0), (-13.0, 5.0),
                (-10.0, 8.0), (-5.0, 7.0)], scale, thin);
            icon_polyline(painter, center, &[(5.0, 7.0), (10.0, 7.0), (13.0, 4.0),
                (11.0, 1.0), (7.0, 3.0)], scale, thin);
            for y in [-1.0_f32, 3.0, 7.0] {
                icon_polyline(painter, center, &[(-2.0, y), (2.0, y)], scale, thin);
            }
        }
        AnimationKind::Pressure => {
            // Angular containment frame surrounding the central spinning crystal.
            icon_polyline(
                painter,
                center,
                &[
                    (-8.0, -12.0), (7.0, -12.0), (12.0, -7.0),
                    (12.0, 7.0), (7.0, 12.0), (-8.0, 12.0),
                    (-12.0, 7.0), (-12.0, -7.0), (-8.0, -12.0),
                ],
                scale,
                thin,
            );
            icon_circle(painter, center, 0.0, 0.0, 8.0, scale, stroke);
            icon_polyline(
                painter,
                center,
                &[(-2.0, -8.0), (4.0, -3.0), (5.0, 3.0), (0.0, 8.0), (-5.0, 3.0), (-4.0, -3.0), (-2.0, -8.0)],
                scale,
                bold,
            );
            icon_polyline(painter, center, &[(-2.0, -8.0), (0.0, 0.0), (0.0, 8.0)], scale, thin);
            icon_polyline(painter, center, &[(4.0, -3.0), (0.0, 0.0), (-5.0, 3.0)], scale, thin);
        }
        AnimationKind::Paleoreef => {
            // Fossil skull profile, eye socket, jaw teeth and a sprig of kelp.
            icon_polyline(
                painter,
                center,
                &[
                    (-12.0, -2.0), (-10.0, -7.0), (-4.0, -9.0),
                    (1.0, -6.0), (8.0, -5.0), (13.0, -2.0),
                    (13.0, 3.0), (8.0, 5.0), (1.0, 4.0),
                    (-5.0, 7.0), (-11.0, 4.0), (-12.0, -2.0),
                ],
                scale,
                bold,
            );
            icon_circle(painter, center, -4.0, -1.0, 3.8, scale, stroke);
            icon_circle(painter, center, -4.0, -1.0, 1.8, scale, thin);
            icon_polyline(
                painter,
                center,
                &[(1.0, 3.0), (2.0, 7.0), (3.0, 3.0), (5.0, 3.0), (6.0, 7.0), (7.0, 3.0)],
                scale,
                thin,
            );
            icon_polyline(painter, center, &[(2.0, -6.0), (1.0, -11.0), (4.0, -13.0)], scale, stroke);
            icon_polyline(painter, center, &[(1.0, -9.0), (-2.0, -11.0)], scale, thin);
        }
        AnimationKind::Balatro => {
            // Three overlapping cards with a bright central suit pip.
            icon_rotated_rect(painter, center, -5.0, 1.0, 11.0, 16.0, -0.28, scale, thin);
            icon_rotated_rect(painter, center, 5.0, 1.0, 11.0, 16.0, 0.28, scale, stroke);
            icon_rotated_rect(painter, center, 0.0, -1.0, 11.0, 16.0, 0.0, scale, bold);
            icon_polyline(painter, center, &[(0.0, -6.0), (2.2, -2.0), (0.0, 2.0), (-2.2, -2.0), (0.0, -6.0)], scale, stroke);
            icon_dot(painter, center, 0.0, 6.0, 1.0, scale, accent);
        }
        AnimationKind::Origin => {
            // A celestial gateway: concentric rings, a central star, and orbital sparks.
            icon_circle(painter, center, 0.0, 0.0, 10.5, scale, thin);
            icon_circle(painter, center, 0.0, 0.0, 7.0, scale, stroke);
            icon_circle(painter, center, 0.0, 0.0, 3.2, scale, bold);
            icon_polyline(
                painter,
                center,
                &[(0.0, -13.0), (2.2, -3.0), (11.0, 0.0), (2.2, 3.0),
                  (0.0, 13.0), (-2.2, 3.0), (-11.0, 0.0), (-2.2, -3.0), (0.0, -13.0)],
                scale,
                stroke,
            );
            let orbit = time * 0.48;
            for i in 0..3 {
                let a = orbit + i as f32 * std::f32::consts::TAU / 3.0;
                icon_dot(painter, center, a.cos() * 12.0, a.sin() * 12.0, 1.15, scale, accent);
            }
            icon_dot(painter, center, 0.0, 0.0, 1.5 + pulse * 0.55, scale, main);
        }
        AnimationKind::Eclipse => {
            // Black sun with an irregular fiery corona and short radial flares.
            icon_circle(painter, center, 0.0, 0.0, 10.5, scale, thin);
            icon_circle(painter, center, 0.0, 0.0, 7.2, scale, bold);
            icon_circle(painter, center, 0.0, 0.0, 5.2, scale * 0.9, stroke);
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0 + time * 0.035;
                let inner = 11.0 + (time * 1.8 + i as f32).sin() * 0.8;
                let outer = 13.0 + (time * 1.35 + i as f32 * 1.7).sin().abs() * 2.2;
                icon_polyline(
                    painter,
                    center,
                    &[(a.cos() * inner, a.sin() * inner), (a.cos() * outer, a.sin() * outer)],
                    scale,
                    if i % 3 == 0 { bold } else { thin },
                );
            }
            icon_dot(painter, center, 0.0, 0.0, 5.8, scale, egui::Color32::from_rgb(5, 1, 2));
        }
        AnimationKind::Cityfall => {
            // A compact skyline with a central tower breaking apart.
            icon_polyline(painter, center, &[(-13.0, 11.0), (13.0, 11.0)], scale, thin);
            icon_rect(painter, center, -8.7, 4.0, 6.0, 13.0, scale, 0.8, thin);
            icon_rect(painter, center, 0.0, 1.0, 8.0, 20.0, scale, 1.0, bold);
            icon_rect(painter, center, 9.0, 5.0, 5.0, 11.0, scale, 0.8, stroke);

            // Lit windows give the silhouette a recognisable city rhythm.
            for (x, y) in [(-9.0_f32, 1.0_f32), (-8.0, 5.0), (-8.0, 8.0),
                           (-1.5, -5.0), (1.5, -5.0), (-1.5, -1.0), (1.5, -1.0),
                           (-1.5, 3.0), (1.5, 3.0), (8.0, 2.0), (10.0, 6.0)] {
                icon_dot(painter, center, x, y, 0.65, scale, accent);
            }

            // A small impact burst sits over the central tower.
            let burst = egui::pos2(2.5, -11.0);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + time * 0.08;
                let inner = if i % 2 == 0 { 3.0 } else { 4.0 };
                let outer = if i % 2 == 0 { 8.0 } else { 6.0 };
                icon_polyline(
                    painter,
                    center,
                    &[
                        (burst.x + a.cos() * inner, burst.y + a.sin() * inner),
                        (burst.x + a.cos() * outer, burst.y + a.sin() * outer),
                    ],
                    scale,
                    if i % 2 == 0 { bold } else { thin },
                );
            }
            icon_dot(painter, center, burst.x, burst.y, 1.2 + pulse * 0.45, scale, main);
            icon_polyline(painter, center, &[(5.0, -4.0), (8.0, -1.0), (10.0, -3.0)], scale, bold);
            icon_dot(painter, center, -5.0, -10.0, 0.8, scale, accent);
        }
        AnimationKind::DeadChannel => {
            // A broadcast mast with faint radio arcs and a red beacon.
            icon_polyline(painter, center, &[(-13.0, 12.0), (13.0, 12.0)], scale, thin);
            icon_polyline(painter, center, &[(-5.0, 12.0), (0.0, -13.0), (5.0, 12.0)], scale, stroke);
            icon_polyline(painter, center, &[(-3.0, 2.0), (3.0, 2.0)], scale, thin);
            icon_polyline(painter, center, &[(-4.0, 7.0), (4.0, 7.0)], scale, thin);
            icon_dot(painter, center, 0.0, -14.0, 1.7, scale, egui::Color32::from_rgb(220, 75, 81));
            for side in [-1.0_f32, 1.0_f32] {
                icon_polyline(painter, center, &[(side * 5.0, -10.0), (side * 9.0, -7.0), (side * 11.0, -2.0)], scale, thin);
            }
            icon_polyline(painter, center, &[(-13.0, 9.0), (-9.0, 7.0), (-6.0, 9.0)], scale, thin);
        }
        AnimationKind::Flood => {
            // A pulsing colony node threaded through branching tendrils.
            let toxic = egui::Color32::from_rgb(124, 188, 75);
            icon_circle(painter, center, 0.0, -1.0, 8.5, scale, thin);
            icon_circle(painter, center, 0.0, -1.0, 4.0, scale, bold);
            icon_dot(painter, center, 0.0, -1.0, 1.7, scale, toxic);
            icon_polyline(painter, center, &[(-12.0, 12.0), (-8.0, 6.0), (-5.0, 4.0)], scale, stroke);
            icon_polyline(painter, center, &[(12.0, 12.0), (8.0, 6.0), (5.0, 4.0)], scale, stroke);
            icon_polyline(painter, center, &[(-8.0, -12.0), (-5.0, -7.0), (-4.0, -5.0)], scale, thin);
            icon_polyline(painter, center, &[(8.0, -12.0), (5.0, -7.0), (4.0, -5.0)], scale, thin);
            icon_dot(painter, center, -10.0, -2.0, 1.0, scale, toxic);
            icon_dot(painter, center, 10.0, 5.0, 1.0, scale, toxic);
        }
        AnimationKind::Fallout => {
            // Radioactive warning mark above a muted, dusty horizon.
            icon_polyline(painter, center, &[(-12.0, 9.0), (12.0, 9.0)], scale, thin);
            icon_polyline(painter, center, &[(-12.0, 5.0), (-7.0, 2.0), (-2.0, 5.0), (3.0, 1.0), (8.0, 4.0), (12.0, 1.0)], scale, stroke);
            icon_circle(painter, center, 0.0, -4.0, 8.5, scale, bold);
            icon_circle(painter, center, 0.0, -4.0, 2.0, scale, thin);
            for arm in 0..3 {
                let angle = arm as f32 * std::f32::consts::TAU / 3.0 - std::f32::consts::FRAC_PI_2 + time * 0.035;
                let a = icon_point(center, angle.cos() * 3.0, -4.0 + angle.sin() * 3.0, scale);
                let b = icon_point(center, angle.cos() * 7.0, -4.0 + angle.sin() * 7.0, scale);
                painter.line_segment([a, b], if arm == 0 { bold } else { stroke });
            }
            icon_dot(painter, center, -9.0, -11.0 + pulse * 1.2, 1.0, scale, accent);
            icon_dot(painter, center, 9.0, -12.0 - pulse * 0.8, 1.0, scale, main);
        }
        AnimationKind::Rainline => {
            // A neon broadcast tower over broken, receding water reflections.
            for (x, top, bottom) in [(-10.0_f32, -1.0_f32, 5.0_f32), (-5.0, -6.0, 5.0), (2.0, -3.0, 5.0), (9.0, -10.0, 5.0)] {
                icon_polyline(painter, center, &[(x - 2.0, bottom), (x - 2.0, top), (x + 2.0, top), (x + 2.0, bottom)], scale, thin);
                icon_polyline(painter, center, &[(x - 1.0, top + 4.0), (x + 1.0, top + 4.0)], scale, stroke);
            }
            icon_polyline(painter, center, &[(9.0, -10.0), (9.0, -14.0)], scale, stroke);
            icon_dot(painter, center, 9.0, -15.0 + pulse, 1.4, scale, accent);
            for i in 0..7 {
                let x = -12.0 + i as f32 * 4.0;
                let y = -12.0 + ((i as f32 * 2.7 + time * 2.0).sin() + 1.0) * 2.0;
                icon_polyline(painter, center, &[(x + 1.0, y), (x - 1.5, y + 4.0)], scale, thin);
            }
            for i in 0..5 {
                let x = -9.0 + i as f32 * 4.5;
                let y = 8.0 + (time * 1.2 + i as f32).sin() * 1.0;
                icon_polyline(painter, center, &[(x - 1.5, y), (x + 1.5, y)], scale, if i % 2 == 0 { stroke } else { thin });
            }
        }
        AnimationKind::SunkenCathedral => {
            // A broken arch and snapped pillars, with coral growing around the seabed.
            icon_polyline(painter, center, &[(-13.0, 2.0), (-12.0, -7.0), (-8.0, -11.0), (-5.0, -7.0)], scale, stroke);
            icon_polyline(painter, center, &[(-5.0, -7.0), (-1.0, -12.0), (2.0, -7.0)], scale, bold);
            icon_polyline(painter, center, &[(5.0, -6.0), (8.0, -12.0), (12.0, -7.0), (13.0, 3.0)], scale, stroke);
            icon_polyline(painter, center, &[(-12.0, 2.0), (-12.0, 11.0), (-7.0, 11.0)], scale, bold);
            icon_polyline(painter, center, &[(12.0, 3.0), (12.0, 11.0), (7.0, 11.0)], scale, bold);
            icon_polyline(painter, center, &[(-6.0, 8.0), (-6.0, -1.0), (-4.0, -4.0)], scale, thin);
            icon_polyline(painter, center, &[(5.0, 8.0), (5.0, 0.0)], scale, thin);
            icon_polyline(painter, center, &[(-14.0, 12.0), (-8.0, 9.0), (0.0, 12.0), (8.0, 9.0), (14.0, 12.0)], scale, thin);
            for (x, y) in [(-13.0_f32, 5.0_f32), (-10.0, 8.0), (11.0, 7.0), (14.0, 4.0)] {
                icon_dot(painter, center, x, y + pulse, 1.1, scale, accent);
            }
        }
        AnimationKind::Emberfall => {
            // A proper caldera: broad cone, indented crater, lava falls and eruption plume.
            icon_polyline(painter, center, &[(-13.0, 11.0), (-8.0, 6.0), (-4.0, -1.0), (-2.0, -5.0), (-5.0, -3.0), (0.0, -1.0), (5.0, -3.0), (2.0, -5.0), (4.0, -1.0), (8.0, 6.0), (13.0, 11.0)], scale, bold);
            icon_polyline(painter, center, &[(-4.0, -1.0), (-2.0, 2.0), (-5.0, 7.0)], scale, stroke);
            icon_polyline(painter, center, &[(4.0, -1.0), (2.0, 2.0), (5.0, 7.0)], scale, stroke);
            icon_polyline(painter, center, &[(-1.0, -6.0), (1.0, -10.0), (3.0, -13.0)], scale, thin);
            for i in 0..5 {
                let x = -7.0 + i as f32 * 3.5;
                icon_dot(painter, center, x, -11.0 + (time * 1.8 + i as f32).sin() * 1.8, 0.8, scale, accent);
            }
        }
        AnimationKind::LiminalArchive => {
            // A doorway shrinking toward a far-off vanishing point.
            icon_polyline(painter, center, &[(-13.0, 12.0), (-5.0, -11.0), (5.0, -11.0), (13.0, 12.0)], scale, bold);
            icon_polyline(painter, center, &[(-9.0, 12.0), (-3.0, -7.0), (3.0, -7.0), (9.0, 12.0)], scale, stroke);
            icon_polyline(painter, center, &[(-13.0, 5.0), (13.0, 5.0)], scale, thin);
            icon_polyline(painter, center, &[(-11.0, 9.0), (11.0, 9.0)], scale, thin);
            icon_rect(painter, center, 0.0, -2.0, 4.0, 9.0, scale, 0.5, stroke);
            icon_dot(painter, center, 1.0, -2.0, 1.0, scale, accent);
        }
        AnimationKind::MilkyWay => {
            // Spiral galaxy, tilted in perspective, with a bright central bulge.
            for arm in 0..3 {
                let mut points = Vec::with_capacity(33);
                for step in 0..33 {
                    let t = step as f32 / 32.0;
                    let radius = 1.0 + t * 11.0;
                    let angle = t * std::f32::consts::TAU * 1.05
                        + arm as f32 * std::f32::consts::TAU / 3.0
                        + time * 0.055;
                    points.push((angle.cos() * radius, angle.sin() * radius * 0.46));
                }
                icon_polyline(painter, center, &points, scale, if arm == 0 { bold } else { stroke });
            }
            icon_circle(painter, center, 0.0, 0.0, 3.2, scale, bold);
            icon_dot(painter, center, 0.0, 0.0, 1.8, scale, main);
            for i in 0..5 {
                let a = time * 0.1 + i as f32 * std::f32::consts::TAU / 5.0;
                icon_dot(painter, center, a.cos() * 12.0, a.sin() * 5.0, 0.8, scale, accent);
            }
        }
        AnimationKind::FairyFountain => {
            // A blossom shrine, reflecting pool and the small three-triangle mark.
            icon_circle(painter, center, 0.0, 5.0, 11.0, scale, thin);
            icon_polyline(painter, center, &[(-13.0, 11.0), (-9.0, 8.0), (0.0, 10.0), (9.0, 8.0), (13.0, 11.0)], scale, stroke);
            icon_polyline(painter, center, &[(-9.0, -1.0), (-8.0, -8.0), (0.0, -13.0), (8.0, -8.0), (9.0, -1.0)], scale, bold);
            icon_polyline(painter, center, &[(-7.0, -5.0), (-12.0, -9.0), (-11.0, -2.0)], scale, stroke);
            icon_polyline(painter, center, &[(7.0, -5.0), (12.0, -9.0), (11.0, -2.0)], scale, stroke);
            icon_circle(painter, center, 0.0, 5.0, 6.5, scale, thin);
            icon_polyline(painter, center, &[(-2.0, -14.0), (0.0, -18.0), (2.0, -14.0)], scale, egui::Stroke::new(1.0_f32, accent));
            for (x, y) in [(-8.0_f32, -13.0_f32), (8.0, -12.0), (0.0, -18.0)] {
                icon_dot(painter, center, x, y + pulse, 1.0, scale, accent);
            }
            icon_polyline(painter, center, &[(-13.0, -16.0), (-11.0, -12.0), (-9.0, -16.0)], scale, bold);
            icon_polyline(painter, center, &[(-11.0, -12.0), (-13.0, -8.0), (-9.0, -8.0), (-11.0, -12.0)], scale, bold);
            icon_polyline(painter, center, &[(-9.0, -8.0), (-7.0, -4.0), (-5.0, -8.0)], scale, bold);
        }
        AnimationKind::Ton618 => {
            // Event horizon, photon ring and an edge-on quasar disk.
            icon_circle(painter, center, 0.0, 0.0, 8.0, scale, thin);
            icon_circle(painter, center, 0.0, 0.0, 6.6, scale, bold);
            icon_polyline(painter, center, &[(-14.0, 0.0), (-9.0, -0.5), (-4.0, 0.0), (0.0, 0.0), (4.0, 0.0), (9.0, 0.5), (14.0, 0.0)], scale, bold);
            icon_polyline(painter, center, &[(-8.0, -4.0), (-5.0, -9.0), (0.0, -11.0), (5.0, -9.0), (8.0, -4.0)], scale, stroke);
            icon_polyline(painter, center, &[(-8.0, 4.0), (-5.0, 9.0), (0.0, 11.0), (5.0, 9.0), (8.0, 4.0)], scale, stroke);
            icon_dot(painter, center, 0.0, 0.0, 5.2, scale, egui::Color32::from_rgb(5, 6, 12));
        }
        AnimationKind::TheLongHour => {
            icon_polyline(painter, center, &[(-11.0, 12.0), (-8.0, -6.0), (-5.0, -12.0), (5.0, -12.0), (8.0, -6.0), (11.0, 12.0)], scale, stroke);
            icon_circle(painter, center, 0.0, -5.0, 6.0, scale, bold);
            icon_polyline(painter, center, &[(0.0, -5.0), (1.0, -9.0)], scale, thin);
            icon_polyline(painter, center, &[(0.0, -5.0), (4.0, -3.0)], scale, thin);
            icon_polyline(painter, center, &[(-5.0, 13.0), (0.0, 3.0), (5.0, 13.0)], scale, thin);
            icon_dot(painter, center, 0.0, 10.0 + pulse * 1.4, 1.5, scale, accent);
        }
        AnimationKind::CarmineEye => {
            // Fine almond outline, radial iris and a dark central pupil.
            let eye = [
                (-13.0, 0.0), (-8.0, -6.5), (0.0, -9.0), (8.0, -6.5),
                (13.0, 0.0), (8.0, 6.5), (0.0, 9.0), (-8.0, 6.5), (-13.0, 0.0),
            ];
            icon_polyline(painter, center, &eye, scale, bold);
            icon_circle(painter, center, 0.0, 0.0, 6.0, scale, stroke);
            icon_circle(painter, center, 0.0, 0.0, 3.2, scale, thin);
            icon_dot(painter, center, 0.0, 0.0, 2.0, scale, egui::Color32::from_rgb(10, 0, 2));
            for ray in 0..12 {
                let angle = ray as f32 * std::f32::consts::TAU / 12.0;
                let a = icon_point(center, angle.cos() * 4.0, angle.sin() * 4.0, scale);
                let b = icon_point(center, angle.cos() * 8.0, angle.sin() * 8.0, scale);
                painter.line_segment([a, b], thin);
            }
            icon_dot(painter, center, -2.0, -3.0, 1.0, scale, main);
        }
        AnimationKind::WhiteSpace => {
            // A hanging bulb above a simple cat silhouette, drawn in graphite.
            icon_polyline(
                painter,
                center,
                &[(0.0, -13.0), (0.0, -6.0)],
                scale,
                thin,
            );
            icon_circle(painter, center, 0.0, -2.0, 4.2, scale, bold);
            icon_polyline(
                painter,
                center,
                &[(-2.2, 1.0), (2.2, 1.0)],
                scale,
                stroke,
            );
            for i in 0..6 {
                let angle = i as f32 * std::f32::consts::TAU / 6.0;
                let inner = 6.0;
                let outer = if i % 2 == 0 { 9.0 } else { 7.5 };
                icon_polyline(
                    painter,
                    center,
                    &[
                        (angle.cos() * inner, -2.0 + angle.sin() * inner),
                        (angle.cos() * outer, -2.0 + angle.sin() * outer),
                    ],
                    scale,
                    thin,
                );
            }
            icon_polyline(
                painter,
                center,
                &[(-11.0, 12.0), (-9.0, 6.0), (-5.0, 5.0), (0.0, 7.0), (5.0, 5.0), (9.0, 6.0), (11.0, 12.0)],
                scale,
                bold,
            );
            icon_polyline(
                painter,
                center,
                &[(-8.0, 6.0), (-8.0, 0.0), (-4.0, -5.0), (0.0, 0.0), (4.0, -5.0), (8.0, 0.0), (8.0, 6.0)],
                scale,
                stroke,
            );
            icon_dot(painter, center, -3.0, 2.0, 0.8, scale, main);
            icon_dot(painter, center, 3.0, 2.0, 0.8, scale, main);
        }
    }
}

fn paint_white_space_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    let clipped = painter.with_clip_rect(rect);
    clipped.rect_filled(rect, 9.0, egui::Color32::from_rgb(250, 250, 250));

    let ink = egui::Color32::from_rgb(24, 24, 26);
    let mid = egui::Color32::from_rgb(115, 115, 118);
    let soft = egui::Color32::from_rgb(195, 195, 197);
    let w = rect.width();
    let h = rect.height();

    // Ink-heavy tree and swing to establish the White Space silhouette.
    clipped.circle_filled(
        egui::pos2(rect.left() + w * 0.10, rect.top() + h * 0.17),
        w * 0.30,
        ink,
    );
    clipped.circle_filled(
        egui::pos2(rect.left() + w * 0.29, rect.top() + h * 0.12),
        w * 0.18,
        ink,
    );
    clipped.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left() + w * 0.08, rect.top() + h * 0.19),
            egui::pos2(rect.left() + w * 0.15, rect.bottom()),
        ),
        2.0,
        ink,
    );
    let swing_x = rect.left() + w * 0.31;
    clipped.line_segment(
        [egui::pos2(swing_x, rect.top() + h * 0.26), egui::pos2(swing_x, rect.top() + h * 0.57)],
        egui::Stroke::new(1.3, ink),
    );
    clipped.line_segment(
        [egui::pos2(swing_x + w * 0.08, rect.top() + h * 0.26), egui::pos2(swing_x + w * 0.08, rect.top() + h * 0.57)],
        egui::Stroke::new(1.3, ink),
    );
    clipped.line_segment(
        [egui::pos2(swing_x - w * 0.02, rect.top() + h * 0.58), egui::pos2(swing_x + w * 0.10, rect.top() + h * 0.58)],
        egui::Stroke::new(2.0, ink),
    );

    // Hanging bulb, drawn with a tiny pulse in the surrounding pencil rays.
    let bulb = egui::pos2(rect.left() + w * 0.53, rect.top() + h * 0.20);
    clipped.line_segment(
        [egui::pos2(bulb.x, rect.top()), egui::pos2(bulb.x, bulb.y - h * 0.035)],
        egui::Stroke::new(1.0, ink),
    );
    clipped.circle_stroke(bulb, h * 0.045, egui::Stroke::new(1.4, ink));
    clipped.circle_filled(
        bulb,
        h * 0.025,
        egui::Color32::from_rgba_unmultiplied(235, 235, 235, (80.0 + 25.0 * (time * 1.3).sin().abs()) as u8),
    );
    for index in 0..7 {
        let angle = index as f32 * std::f32::consts::TAU / 7.0;
        let a = egui::pos2(bulb.x + angle.cos() * h * 0.06, bulb.y + angle.sin() * h * 0.06);
        let b = egui::pos2(bulb.x + angle.cos() * h * 0.09, bulb.y + angle.sin() * h * 0.09);
        clipped.line_segment([a, b], egui::Stroke::new(0.8, mid));
    }

    // Door and stairs fade into the white field.
    let door = egui::Rect::from_min_max(
        egui::pos2(rect.left() + w * 0.55, rect.top() + h * 0.43),
        egui::pos2(rect.left() + w * 0.66, rect.top() + h * 0.81),
    );
    clipped.rect_stroke(door, 1.0, egui::Stroke::new(1.5, ink), egui::StrokeKind::Outside);
    clipped.circle_filled(egui::pos2(door.right() - 4.0, door.center().y), 1.5, ink);
    for step in 0..7 {
        let x = door.right() + step as f32 * w * 0.025;
        let y = door.center().y + h * 0.03 - step as f32 * h * 0.025;
        clipped.line_segment(
            [egui::pos2(x, y), egui::pos2(x + w * 0.04, y)],
            egui::Stroke::new(1.0, mid),
        );
    }

    // Small black cat on the floor.
    let cat = egui::pos2(rect.left() + w * 0.48, rect.top() + h * 0.80);
    clipped.rect_filled(
        egui::Rect::from_center_size(
            cat + egui::vec2(w * 0.045, 0.0),
            egui::vec2(w * 0.19, h * 0.13),
        ),
        h * 0.065,
        egui::Color32::from_rgb(20, 20, 21),
    );
    clipped.circle_filled(cat, h * 0.075, egui::Color32::from_rgb(20, 20, 21));
    clipped.add(egui::Shape::convex_polygon(
        vec![
            cat + egui::vec2(-h * 0.065, -h * 0.025),
            cat + egui::vec2(-h * 0.035, -h * 0.14),
            cat + egui::vec2(-h * 0.005, -h * 0.025),
        ],
        egui::Color32::from_rgb(20, 20, 21),
        egui::Stroke::NONE,
    ));
    clipped.circle_filled(cat + egui::vec2(h * 0.035, 0.0), h * 0.008, egui::Color32::WHITE);
    clipped.circle_filled(cat + egui::vec2(h * 0.075, 0.0), h * 0.008, egui::Color32::WHITE);

    // Laptop on the right, with a bright little cat glyph on its dark display.
    let laptop = egui::Rect::from_min_max(
        egui::pos2(rect.left() + w * 0.76, rect.top() + h * 0.60),
        egui::pos2(rect.left() + w * 0.96, rect.top() + h * 0.81),
    );
    clipped.rect_filled(laptop, 2.0, egui::Color32::from_rgb(17, 17, 19));
    clipped.rect_stroke(laptop, 2.0, egui::Stroke::new(1.0, ink), egui::StrokeKind::Outside);
    clipped.text(
        laptop.center(),
        egui::Align2::CENTER_CENTER,
        " NEXUS\n ( o.o )\n  > ^ <",
        egui::FontId::monospace(5.0),
        egui::Color32::from_rgb(248, 248, 248),
    );
    clipped.line_segment(
        [egui::pos2(laptop.left() - 5.0, laptop.bottom() + 2.0), egui::pos2(laptop.right() + 6.0, laptop.bottom() + 2.0)],
        egui::Stroke::new(2.2_f32, ink),
    );

    // Rough pencil marks and a small framed memory at the edge.
    let photo = egui::Rect::from_min_max(
        egui::pos2(rect.left() + w * 0.04, rect.top() + h * 0.77),
        egui::pos2(rect.left() + w * 0.22, rect.bottom() - h * 0.035),
    );
    clipped.rect_filled(photo, 1.0, egui::Color32::from_rgb(238, 238, 238));
    clipped.rect_stroke(photo, 1.0, egui::Stroke::new(1.2_f32, ink), egui::StrokeKind::Outside);
    for index in 0..3 {
        clipped.circle_filled(
            egui::pos2(photo.left() + photo.width() * (0.27 + index as f32 * 0.23), photo.center().y - h * 0.015),
            h * 0.018,
            ink,
        );
    }
    for index in 0..24 {
        let x = rect.left() + w * (index as f32 / 24.0);
        let y = rect.top() + h * (0.90 + (index as f32 * 0.71).sin() * 0.008);
        clipped.line_segment(
            [egui::pos2(x, y), egui::pos2(x + w * 0.018, y - 1.5)],
            egui::Stroke::new(0.6_f32, if index % 3 == 0 { mid } else { soft }),
        );
    }
}

fn paint_long_hour_preview(painter: &egui::Painter, rect: egui::Rect, time: f32) {
    let clipped = painter.with_clip_rect(rect);
    let w = rect.width();
    let h = rect.height();
    clipped.rect_filled(rect, 7.0, egui::Color32::from_rgb(12, 14, 25));
    let sun = egui::pos2(rect.left() + w * 0.20, rect.top() + h * 0.44);
    clipped.circle_filled(sun, h * 0.14, egui::Color32::from_rgba_unmultiplied(205, 103, 69, 75));
    clipped.circle_filled(sun, h * 0.075, egui::Color32::from_rgb(184, 96, 64));
    for band in 0..5 {
        let y = rect.top() + h * (0.56 + band as f32 * 0.07);
        let mut points = Vec::with_capacity(29);
        for step in 0..29 {
            let t = step as f32 / 28.0;
            let x = rect.left() + t * w;
            points.push(egui::pos2(x, y + (x * 0.04 + time * 0.55 + band as f32).sin() * 1.7));
        }
        clipped.add(egui::Shape::line(points, egui::Stroke::new(
            0.7_f32,
            egui::Color32::from_rgb(87 + band as u8 * 4, 58 + band as u8 * 2, 52),
        )));
    }
    let cx = rect.left() + w * 0.65;
    let cy = rect.top() + h * 0.36;
    let radius = h * 0.27;
    let bronze = egui::Color32::from_rgb(195, 139, 86);
    clipped.circle_stroke(egui::pos2(cx, cy), radius, egui::Stroke::new(2.0_f32, bronze));
    clipped.circle_stroke(egui::pos2(cx, cy), radius * 0.86, egui::Stroke::new(0.7_f32, egui::Color32::from_rgb(119, 80, 57)));
    for i in 0..12 {
        let angle = i as f32 * std::f32::consts::TAU / 12.0;
        let outer = egui::pos2(cx + angle.cos() * radius * 0.82, cy + angle.sin() * radius * 0.82);
        let inner = egui::pos2(cx + angle.cos() * radius * 0.70, cy + angle.sin() * radius * 0.70);
        clipped.line_segment([inner, outer], egui::Stroke::new(if i % 3 == 0 { 1.3_f32 } else { 0.6_f32 }, bronze));
    }
    let minute = time * 0.014 - std::f32::consts::FRAC_PI_2;
    let hour = time * 0.0012 - std::f32::consts::FRAC_PI_2;
    clipped.line_segment([egui::pos2(cx, cy), egui::pos2(cx + minute.cos() * radius * 0.72, cy + minute.sin() * radius * 0.72)],
        egui::Stroke::new(1.3_f32, egui::Color32::from_rgb(235, 190, 133)));
    clipped.line_segment([egui::pos2(cx, cy), egui::pos2(cx + hour.cos() * radius * 0.48, cy + hour.sin() * radius * 0.48)],
        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(232, 210, 170)));
    clipped.circle_filled(egui::pos2(cx, cy), 2.0, egui::Color32::from_rgb(244, 198, 129));
    clipped.line_segment(
        [egui::pos2(cx - w * 0.17, rect.bottom() - h * 0.05), egui::pos2(cx - w * 0.10, cy + radius * 0.55)],
        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(87, 67, 61)),
    );
    clipped.line_segment(
        [egui::pos2(cx + w * 0.17, rect.bottom() - h * 0.05), egui::pos2(cx + w * 0.10, cy + radius * 0.55)],
        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(113, 76, 62)),
    );
    for i in 0..3 {
        let gx = cx + (i as f32 - 1.0) * w * 0.10;
        let gy = rect.bottom() - h * 0.12;
        clipped.circle_stroke(egui::pos2(gx, gy), h * (0.045 + (i % 2) as f32 * 0.012), egui::Stroke::new(1.0_f32, bronze));
    }
}

fn animation_card(
    ui: &mut egui::Ui,
    kind: AnimationKind,
    index: usize,
    width: f32,
    height: f32,
    time: f32,
    opacity: f32,
    horizontal_offset: f32,
    interactive: bool,
    mut audio: Option<&mut AudioEngine>,
    live_preview: &mut LivePreview,
    live_preview_enabled: bool,
    end_button_unlocked: bool,
    end_prompt_open: bool,
    end_prompt_opacity: f32,
    end_prompt_interactive: bool,
) -> Option<AnimationCardAction> {
    let size = egui::vec2(width, height);
    let (allocated_rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let compact = height < CARD_HEIGHT;
    let scale = (height / CARD_HEIGHT).clamp(0.72, 1.0);
    let ctx = ui.ctx().clone();
    let opacity = opacity.clamp(0.0, 1.0);
    let palette = palette_for(kind);
    let end_feature_visible = kind == AnimationKind::Cityfall && end_button_unlocked;

    // Cityfall's restricted action lives in a dedicated rail beside the
    // environment card. It no longer covers the artwork or module title.
    let side_width = if end_feature_visible {
        if width < 220.0 { 62.0 } else if width < 285.0 { 78.0 } else { 96.0 }
    } else {
        0.0
    };
    let side_gap = if end_feature_visible { 7.0 } else { 0.0 };
    let rect = if end_feature_visible {
        egui::Rect::from_min_max(
            allocated_rect.min,
            egui::pos2(allocated_rect.right() - side_width - side_gap, allocated_rect.bottom()),
        )
    } else {
        allocated_rect
    };
    let end_side_rect = if end_feature_visible {
        egui::Rect::from_min_size(
            egui::pos2(rect.right() + side_gap, allocated_rect.top()),
            egui::vec2(side_width, allocated_rect.height()),
        )
    } else {
        egui::Rect::from_min_max(allocated_rect.right_bottom(), allocated_rect.right_bottom())
    };
    let end_button_rect = egui::Rect::from_center_size(
        egui::pos2(end_side_rect.center().x, end_side_rect.top() + 44.0),
        egui::vec2((side_width - 10.0).max(48.0), 34.0),
    );

    // Keep the muffled hit target distinct from the card's launch targets.
    let control_rect = egui::Rect::from_min_size(
        egui::pos2(
            rect.right() - 111.0,
            rect.bottom() - if compact { 24.0 } else { 28.0 },
        ),
        egui::vec2(101.0, if compact { 18.0 } else { 20.0 }),
    );
    let top_launch_right = rect.right();
    let top_launch_rect = egui::Rect::from_min_max(
        rect.min,
        egui::pos2(top_launch_right, control_rect.top() - 3.0),
    );
    let lower_left_launch_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left(), control_rect.top() - 3.0),
        egui::pos2(control_rect.left() - 3.0, rect.bottom()),
    );

    let launch_sense = if interactive && !end_prompt_open { egui::Sense::click() } else { egui::Sense::hover() };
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

    let mut card_action = None;
    let end_button_response = if end_feature_visible && !end_prompt_open {
        let response = ui.interact(
            end_button_rect,
            egui::Id::new(("nexus_cityfall_end_button", index)),
            if interactive { egui::Sense::click() } else { egui::Sense::hover() },
        );
        if response.clicked() {
            card_action = Some(AnimationCardAction::OpenEndPrompt);
        }
        Some(response)
    } else {
        None
    };

    let prompt_panel = end_side_rect;
    let (prompt_no_response, prompt_yes_response) = if end_feature_visible && end_prompt_open {
        let button_width = ((prompt_panel.width() - 18.0) * 0.46).clamp(24.0, 42.0);
        let button_size = egui::vec2(button_width, 22.0);
        let button_y = prompt_panel.bottom() - button_size.y - 9.0;
        let no_rect = egui::Rect::from_center_size(
            egui::pos2(prompt_panel.center().x - button_width * 0.5 - 3.0, button_y + button_size.y * 0.5),
            button_size,
        );
        let yes_rect = egui::Rect::from_center_size(
            egui::pos2(prompt_panel.center().x + button_width * 0.5 + 3.0, button_y + button_size.y * 0.5),
            button_size,
        );
        let sense = if interactive && end_prompt_interactive {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let no_response = ui.interact(no_rect, egui::Id::new("nexus_cityfall_end_no"), sense);
        let yes_response = ui.interact(yes_rect, egui::Id::new("nexus_cityfall_end_yes"), sense);
        if no_response.clicked() {
            card_action = Some(AnimationCardAction::CancelEndPrompt);
        } else if yes_response.clicked() {
            card_action = Some(AnimationCardAction::ConfirmEndSequence);
        }
        (Some((no_rect, no_response)), Some((yes_rect, yes_response)))
    } else {
        (None, None)
    };

    let key = environment_key(kind);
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
    let end_button_hovered = end_button_response.as_ref().is_some_and(|response| response.hovered());
    let prompt_hovered = prompt_no_response.as_ref().is_some_and(|(_, response)| response.hovered())
        || prompt_yes_response.as_ref().is_some_and(|(_, response)| response.hovered());
    let hovered = interactive
        && (top_response.hovered() || lower_response.hovered() || control_response.hovered()
            || end_button_hovered || prompt_hovered);
    let hover = ctx.animate_value_with_time(
        egui::Id::new(("nexus_card_hover_v4", index)),
        if hovered { 1.0 } else { 0.0 },
        0.15,
    );
    if hovered && live_preview_enabled {
        live_preview.update_for(kind, time);
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
    let pressed = ctx.animate_value_with_time(
        egui::Id::new(("nexus_card_pressed_v4", index)),
        if top_response.is_pointer_button_down_on() || lower_response.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        0.055,
    );
    let end_button_hover = ctx.animate_value_with_time(
        egui::Id::new("nexus_cityfall_end_button_hover"),
        if end_button_hovered { 1.0 } else { 0.0 },
        0.10,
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
        egui::Stroke::new(1.3_f32 + hover * 0.8, fade_color(egui::Color32::WHITE, (0.25 + hover * 0.38) * opacity)),
    );

    // A brighter two-layer border and a small active rail make hover obvious.
    painter.rect_stroke(
        visual_rect,
        11.0,
        egui::Stroke::new(
            1.0_f32 + hover * 1.25,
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

    // Top metadata and animated module glyph.
    painter.text(
        visual_rect.left_top() + egui::vec2(16.0, 22.0 * scale),
        egui::Align2::LEFT_CENTER,
        format!("MODULE  {:02}", index + 1),
        egui::FontId::monospace(8.0),
        fade_color(MUTED, opacity),
    );
    let icon_center = visual_rect.right_top() + egui::vec2(-29.0 * scale, 32.0 * scale);
    painter.circle_filled(
        icon_center,
        17.0 * scale + hover * 4.0,
        egui::Color32::from_rgba_unmultiplied(
            palette.middle[0], palette.middle[1], palette.middle[2], (15.0 + hover * 32.0) as u8,
        ),
    );
    painter.circle_stroke(
        icon_center,
        17.0 * scale + hover * 4.0,
        egui::Stroke::new(
            1.0_f32 + hover * 0.8,
            egui::Color32::from_rgba_unmultiplied(
                palette.end[0], palette.end[1], palette.end[2], (65.0 + hover * 150.0) as u8,
            ),
        ),
    );
    // Environment icons are drawn as vector artwork rather than font glyphs.
    // This avoids missing-character boxes on systems with different fonts.
    paint_environment_icon(
        painter,
        kind,
        icon_center,
        14.0 + hover * 1.0,
        palette,
        time,
        hover,
        opacity,
    );

    painter.text(
        visual_rect.left_top() + egui::vec2(16.0, 54.0 * scale),
        egui::Align2::LEFT_CENTER,
        kind.name(),
        egui::FontId::proportional(19.0 * scale + hover * 1.0),
        fade_color(TEXT, opacity),
    );
    painter.text(
        visual_rect.left_top() + egui::vec2(16.0, 78.0 * scale),
        egui::Align2::LEFT_CENTER,
        kind.description(),
        egui::FontId::proportional(9.5 * scale),
        fade_color(egui::Color32::from_rgb(151, 169, 183), opacity),
    );

    // Atmospheric tags are intentionally kept inside the floating dossier.
    // The card itself stays clean and focuses on the environment identity.

    // Breathing module-status indicator along the lower edge.
    let pulse = (time * 1.25 + index as f32 * 0.73).sin() * 0.5 + 0.5;
    let live_color = egui::Color32::from_rgb(palette.middle[0], palette.middle[1], palette.middle[2]);
    painter.circle_filled(
        visual_rect.left_bottom() + egui::vec2(19.0 * scale, -16.0 * scale),
        2.0 * scale + pulse * 0.65 + hover * 0.6,
        fade_color(live_color, (0.60 + pulse * 0.35) * opacity),
    );
    painter.text(
        visual_rect.left_bottom() + egui::vec2(28.0 * scale, -16.0 * scale),
        egui::Align2::LEFT_CENTER,
        if hover > 0.35 { "READY  /  CLICK TO ENTER  ↗" } else { "MODULE READY" },
        egui::FontId::monospace(if compact { 6.4 } else { 7.0 }),
        fade_color(
            if hover > 0.35 {
                egui::Color32::from_rgb(palette.end[0], palette.end[1], palette.end[2])
            } else {
                MUTED
            },
            opacity,
        ),
    );

    // The red button is a separate hit target, not part of Cityfall's launch area.
    if end_feature_visible && !end_prompt_open {
        let visual_side_rect = end_side_rect.translate(egui::vec2(horizontal_offset, 0.0));
        let button = end_button_rect.translate(egui::vec2(horizontal_offset, 0.0));
        let rail = painter.with_clip_rect(visual_side_rect);
        rail.rect_filled(visual_side_rect, 9.0, egui::Color32::from_rgb(8, 11, 18));
        rail.rect_stroke(
            visual_side_rect,
            9.0,
            egui::Stroke::new(0.9_f32, egui::Color32::from_rgb(91, 43, 53)),
            egui::StrokeKind::Inside,
        );
        rail.text(
            egui::pos2(visual_side_rect.center().x, visual_side_rect.top() + 16.0),
            egui::Align2::CENTER_CENTER,
            "RESTRICTED",
            egui::FontId::monospace(if side_width < 70.0 { 5.2 } else { 6.0 }),
            egui::Color32::from_rgb(143, 102, 110),
        );
        rail.rect_filled(
            button.expand(5.0 + end_button_hover * 3.0),
            7.0,
            egui::Color32::from_rgba_unmultiplied(235, 27, 45, (30.0 + end_button_hover * 36.0) as u8),
        );
        rail.rect_filled(button, 6.0, egui::Color32::from_rgb(39, 10, 17));
        rail.rect_stroke(
            button,
            6.0,
            egui::Stroke::new(1.0_f32 + end_button_hover * 0.8, egui::Color32::from_rgb(211, 65, 78)),
            egui::StrokeKind::Inside,
        );
        let cap = button.shrink2(egui::vec2(3.0, 3.0));
        rail.rect_filled(
            cap.translate(egui::vec2(0.0, (time * 2.4).sin() * 0.55)),
            4.0,
            egui::Color32::from_rgb(133 + (end_button_hover * 48.0) as u8, 18, 30),
        );
        rail.circle_filled(
            egui::pos2(cap.left() + 8.0, cap.center().y),
            2.0,
            egui::Color32::from_rgb(255, 132, 139),
        );
        rail.text(
            cap.center() + egui::vec2(3.0, 0.0),
            egui::Align2::CENTER_CENTER,
            "PRESS",
            egui::FontId::monospace(if side_width < 70.0 { 6.0 } else { 7.0 }),
            egui::Color32::from_rgb(255, 225, 226),
        );
    }

    if end_feature_visible && end_prompt_open {
        let prompt_alpha = (245.0 * end_prompt_opacity.clamp(0.0, 1.0)) as u8;
        let panel = prompt_panel.translate(egui::vec2(horizontal_offset, 0.0));
        painter.rect_filled(
            panel.expand(3.0),
            8.0,
            egui::Color32::from_rgba_unmultiplied(199, 31, 49, (22.0 * end_prompt_opacity) as u8),
        );
        painter.rect_filled(
            panel,
            8.0,
            egui::Color32::from_rgba_unmultiplied(7, 10, 16, prompt_alpha),
        );
        painter.rect_stroke(
            panel,
            8.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(205, 66, 79, prompt_alpha)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            egui::pos2(panel.center().x, panel.top() + 18.0),
            egui::Align2::CENTER_CENTER,
            "CONFIRM",
            egui::FontId::monospace(if side_width < 70.0 { 6.0 } else { 7.0 }),
            fade_color(egui::Color32::from_rgb(255, 158, 164), end_prompt_opacity),
        );
        painter.text(
            egui::pos2(panel.center().x, panel.top() + 37.0),
            egui::Align2::CENTER_CENTER,
            "START END\nSIGNAL?",
            egui::FontId::monospace(if side_width < 70.0 { 5.6 } else { 6.6 }),
            fade_color(egui::Color32::from_rgb(221, 225, 228), end_prompt_opacity),
        );
        if let Some((no_rect, response)) = &prompt_no_response {
            let draw_rect = no_rect.translate(egui::vec2(horizontal_offset, 0.0));
            painter.rect_filled(draw_rect, 4.0, egui::Color32::from_rgba_unmultiplied(23, 31, 39, prompt_alpha));
            painter.rect_stroke(draw_rect, 4.0, egui::Stroke::new(0.8_f32, egui::Color32::from_rgba_unmultiplied(107, 124, 137, prompt_alpha)), egui::StrokeKind::Inside);
            painter.text(draw_rect.center(), egui::Align2::CENTER_CENTER, "NO", egui::FontId::monospace(6.5), fade_color(TEXT, end_prompt_opacity));
            if response.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
        }
        if let Some((yes_rect, response)) = &prompt_yes_response {
            let draw_rect = yes_rect.translate(egui::vec2(horizontal_offset, 0.0));
            painter.rect_filled(draw_rect, 4.0, egui::Color32::from_rgba_unmultiplied(105, 18, 31, prompt_alpha));
            painter.rect_stroke(draw_rect, 4.0, egui::Stroke::new(0.9_f32, egui::Color32::from_rgba_unmultiplied(229, 83, 95, prompt_alpha)), egui::StrokeKind::Inside);
            painter.text(draw_rect.center(), egui::Align2::CENTER_CENTER, "YES", egui::FontId::monospace(6.5), fade_color(TEXT, end_prompt_opacity));
            if response.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
        }
    }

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
            0.8_f32 + control_hover * 0.5,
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

    // Paint the live thumbnail after the card body and controls. The old
    // order drew this first, then covered it with the opaque card background.
    if live_preview_enabled && hover > 0.02 {
        let preview_size = egui::vec2(98.0 * scale, 34.0 * scale);
        let preview_rect = egui::Rect::from_min_size(
            egui::pos2(
                visual_rect.right() - preview_size.x - 12.0 * scale,
                visual_rect.top() + height * 0.56,
            ),
            preview_size,
        );
        painter.rect_filled(
            preview_rect.expand(2.0),
            6.0,
            egui::Color32::from_rgba_unmultiplied(
                palette.middle[0], palette.middle[1], palette.middle[2],
                (38.0 * hover * opacity) as u8,
            ),
        );
        live_preview.paint(&painter, preview_rect, hover * opacity);
        painter.text(
            egui::pos2(preview_rect.left() + 4.0, preview_rect.top() - 5.0),
            egui::Align2::LEFT_CENTER,
            "LIVE FEED",
            egui::FontId::monospace(5.8),
            fade_color(
                egui::Color32::from_rgb(palette.end[0], palette.end[1], palette.end[2]),
                hover * opacity,
            ),
        );
    }


    // Bring up a floating neon dossier beside the active card. The tiny
    // retained hover target lets the pointer move from the card into the panel.
    let dossier_state_id = egui::Id::new(("nexus_dossier_active", index));
    let dossier_start_id = egui::Id::new(("nexus_dossier_start", index));
    let dossier_was_active = ctx.data(|data| data.get_temp::<bool>(dossier_state_id).unwrap_or(false));
    let dossier_target = hovered || dossier_was_active;
    let mut dossier_start = ctx.data(|data| data.get_temp::<f32>(dossier_start_id).unwrap_or(-1.0));
    if dossier_target && dossier_start < 0.0 {
        dossier_start = time;
        ctx.data_mut(|data| data.insert_temp(dossier_start_id, dossier_start));
    }
    let flicker_elapsed = if dossier_start >= 0.0 { (time - dossier_start).max(0.0) } else { 1.5 };
    let dossier_opacity = ctx.animate_value_with_time(
        egui::Id::new(("nexus_dossier_opacity", index)),
        if dossier_target { 1.0 } else { 0.0 },
        0.22,
    );
    if dossier_opacity > 0.015 {
        let (dossier_rect, panel_hovered) = paint_environment_dossier(
            &ctx, kind, index, visual_rect, time, dossier_opacity, flicker_elapsed,
        );
        let pointer_in_bridge = ctx.input(|input| input.pointer.hover_pos())
            .is_some_and(|pointer| {
                visual_rect.expand(14.0).union(dossier_rect.expand(14.0)).contains(pointer)
            });
        let dossier_stays_active = hovered || panel_hovered || pointer_in_bridge;
        ctx.data_mut(|data| data.insert_temp(dossier_state_id, dossier_stays_active));
        if !dossier_stays_active {
            ctx.data_mut(|data| data.insert_temp(dossier_start_id, -1.0_f32));
        }
        ctx.request_repaint();
    } else {
        ctx.data_mut(|data| {
            data.insert_temp(dossier_state_id, false);
            data.insert_temp(dossier_start_id, -1.0_f32);
        });
    }

    if hovered || (hover > 0.001 && hover < 0.999) || pressed > 0.001
        || (control_hover > 0.001 && control_hover < 0.999)
        || (end_button_hover > 0.001 && end_button_hover < 0.999)
        || (end_feature_visible && (end_prompt_open || end_button_unlocked))
    {
        ctx.request_repaint();
    }

    if card_action.is_some() {
        card_action
    } else if interactive && !end_prompt_open && (top_response.clicked() || lower_response.clicked()) {
        Some(AnimationCardAction::Launch(kind))
    } else {
        None
    }
}


fn environment_index_classification(kind: AnimationKind) -> (&'static str, [u8; 3]) {
    use AnimationKind::*;
    match kind {
        Cityfall | DeadChannel | Flood | LiminalArchive | TrainStation | TheLongHour | WhiteSpace =>
            ("UNSTABLE", [238, 177, 105]),
        Origin | CarmineEye | Ton618 | FairyFountain | SunkenCathedral =>
            ("RESTRICTED", [239, 107, 121]),
        _ => ("STABLE", [91, 205, 231]),
    }
}

fn paint_environment_dossier(
    ctx: &egui::Context,
    kind: AnimationKind,
    index: usize,
    card_rect: egui::Rect,
    time: f32,
    opacity: f32,
    flicker_elapsed: f32,
) -> (egui::Rect, bool) {
    let bounds = ctx.content_rect().shrink(12.0);
    let panel_width = if bounds.width() < 1250.0 { 232.0 } else { 286.0 };
    let panel_height = 208.0;
    let open_to_left = card_rect.center().x < bounds.center().x;
    let connector_gap = if bounds.width() < 900.0 { 34.0 } else { 76.0 };
    let desired_x = if open_to_left {
        card_rect.left() - panel_width - connector_gap
    } else {
        card_rect.right() + connector_gap
    };
    let min_x = bounds.left() + 6.0;
    let max_x = (bounds.right() - panel_width - 6.0).max(min_x);
    let x = desired_x.clamp(min_x, max_x);
    let y = (card_rect.center().y - panel_height * 0.5)
        .clamp(bounds.top() + 8.0, (bounds.bottom() - panel_height - 8.0).max(bounds.top() + 8.0));
    let position = egui::pos2(x, y);
    let panel_rect = egui::Rect::from_min_size(position, egui::vec2(panel_width, panel_height));

    let area = egui::Area::new(egui::Id::new(("nexus_environment_dossier_area", index)))
        .order(egui::Order::Foreground)
        .fixed_pos(position)
        .movable(false)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(panel_width, panel_height),
                egui::Sense::hover(),
            );
            let painter = ui.painter();
            let palette = palette_for(kind);
            // A quick neon ignition: two brown-outs, a surge, then lock-on.
            const BOOT_FLICKER: [f32; 7] = [
                0.02, 0.18, 0.04, 0.64, 0.24, 1.0, 1.0,
            ];
            let boot_step = (flicker_elapsed / 0.04).floor() as usize;
            let boot_gain = BOOT_FLICKER.get(boot_step).copied().unwrap_or(1.0);
            let visible = (opacity * boot_gain).clamp(0.0, 1.0);
            let accent = egui::Color32::from_rgb(
                palette.middle[0],
                palette.middle[1],
                palette.middle[2],
            );
            let bright = egui::Color32::from_rgb(
                palette.end[0],
                palette.end[1],
                palette.end[2],
            );

            painter.rect_filled(
                rect.expand(7.0),
                12.0,
                egui::Color32::from_rgba_unmultiplied(
                    palette.middle[0],
                    palette.middle[1],
                    palette.middle[2],
                    (17.0 * visible) as u8,
                ),
            );
            painter.rect_filled(
                rect,
                9.0,
                egui::Color32::from_rgba_unmultiplied(5, 10, 17, (242.0 * visible) as u8),
            );
            painter.rect_stroke(
                rect,
                9.0,
                egui::Stroke::new(
                    1.0 + visible * 0.45,
                    egui::Color32::from_rgba_unmultiplied(
                        palette.end[0],
                        palette.end[1],
                        palette.end[2],
                        (150.0 * visible) as u8,
                    ),
                ),
                egui::StrokeKind::Inside,
            );

            // Draw a circuit-like tether from the card's live-feed window to
            // the dossier. Orthogonal segments, pulsing nodes and a rotating
            // scan reticle create the redacted-file connection motif.
            let wire = painter.with_clip_rect(ctx.content_rect());
            let card_scale = (card_rect.height() / CARD_HEIGHT).clamp(0.72, 1.0);
            let feed_size = egui::vec2(98.0 * card_scale, 34.0 * card_scale);
            let feed_rect = egui::Rect::from_min_size(
                egui::pos2(
                    card_rect.right() - feed_size.x - 12.0 * card_scale,
                    card_rect.top() + card_rect.height() * 0.56,
                ),
                feed_size,
            );
            // Anchor the wire to the environment card's outer edge, aligned with the
            // live-preview window. This keeps the connector outside the artwork
            // instead of drawing across the card's title and tags.
            let from = if open_to_left {
                egui::pos2(card_rect.left(), feed_rect.center().y)
            } else {
                egui::pos2(card_rect.right(), feed_rect.center().y)
            };
            let to = if open_to_left {
                egui::pos2(rect.right(), rect.top() + 55.0)
            } else {
                egui::pos2(rect.left(), rect.top() + 55.0)
            };
            let elbow_x = (from.x + to.x) * 0.5;
            let elbow_a = egui::pos2(elbow_x, from.y);
            let elbow_b = egui::pos2(elbow_x, to.y);
            let wire_alpha = (190.0 * visible) as u8;
            let wire_points = [from, elbow_a, elbow_b, to];
            for segment in wire_points.windows(2) {
                wire.line_segment(
                    [segment[0], segment[1]],
                    egui::Stroke::new(
                        3.0_f32,
                        egui::Color32::from_rgba_unmultiplied(
                            accent.r(), accent.g(), accent.b(), (28.0 * visible) as u8,
                        ),
                    ),
                );
                wire.line_segment(
                    [segment[0], segment[1]],
                    egui::Stroke::new(
                        1.0_f32,
                        egui::Color32::from_rgba_unmultiplied(
                            bright.r(),
                            bright.g(),
                            bright.b(),
                            wire_alpha,
                        ),
                    ),
                );
            }
            let hub = egui::pos2(elbow_x, (from.y + to.y) * 0.5);
            let hub_radius = 8.0;
            wire.circle_stroke(
                hub,
                hub_radius + 2.0,
                egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        bright.r(), bright.g(), bright.b(), (100.0 * visible) as u8,
                    ),
                ),
            );
            wire.circle_filled(
                hub,
                2.1,
                egui::Color32::from_rgba_unmultiplied(
                    bright.r(), bright.g(), bright.b(), wire_alpha,
                ),
            );
            let rotation = time * 2.2 + index as f32 * 0.37;
            let rotating_tip = hub + egui::vec2(rotation.cos(), rotation.sin()) * hub_radius;
            wire.line_segment(
                [hub, rotating_tip],
                egui::Stroke::new(
                    1.35_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        225, 246, 255, (210.0 * visible) as u8,
                    ),
                ),
            );
            wire.circle_stroke(
                from,
                4.5,
                egui::Stroke::new(
                    1.2_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        bright.r(), bright.g(), bright.b(), (210.0 * visible) as u8,
                    ),
                ),
            );
            wire.circle_filled(
                to,
                2.8,
                egui::Color32::from_rgba_unmultiplied(
                    bright.r(), bright.g(), bright.b(), (220.0 * visible) as u8,
                ),
            );

            // A small signal packet travels along the three straight wire runs.
            let length_a = (elbow_a.x - from.x).abs();
            let length_b = (elbow_b.y - elbow_a.y).abs();
            let length_c = (to.x - elbow_b.x).abs();
            let wire_length = (length_a + length_b + length_c).max(1.0);
            let travel = (time * 105.0 + index as f32 * 11.0).rem_euclid(wire_length);
            let packet = if travel < length_a {
                egui::pos2(from.x + (elbow_a.x - from.x).signum() * travel, from.y)
            } else if travel < length_a + length_b {
                egui::pos2(elbow_a.x, elbow_a.y + (elbow_b.y - elbow_a.y).signum() * (travel - length_a))
            } else {
                egui::pos2(elbow_b.x + (to.x - elbow_b.x).signum() * (travel - length_a - length_b), to.y)
            };
            wire.circle_filled(
                packet,
                2.1,
                egui::Color32::from_rgba_unmultiplied(
                    232, 249, 255, (235.0 * visible) as u8,
                ),
            );

            // Neon corner brackets and a moving scan beam make the dossier
            // feel like a small system panel coming online.
            let left = rect.left() + 9.0;
            let right = rect.right() - 9.0;
            let top = rect.top() + 8.0;
            let bottom = rect.bottom() - 8.0;
            let bracket = 12.0;
            let bracket_stroke = egui::Stroke::new(
                1.15_f32,
                egui::Color32::from_rgba_unmultiplied(
                    bright.r(), bright.g(), bright.b(), (205.0 * visible) as u8,
                ),
            );
            for (a, b) in [
                (egui::pos2(left, top), egui::pos2(left + bracket, top)),
                (egui::pos2(left, top), egui::pos2(left, top + bracket)),
                (egui::pos2(right, top), egui::pos2(right - bracket, top)),
                (egui::pos2(right, top), egui::pos2(right, top + bracket)),
                (egui::pos2(left, bottom), egui::pos2(left + bracket, bottom)),
                (egui::pos2(left, bottom), egui::pos2(left, bottom - bracket)),
                (egui::pos2(right, bottom), egui::pos2(right - bracket, bottom)),
                (egui::pos2(right, bottom), egui::pos2(right, bottom - bracket)),
            ] {
                painter.line_segment([a, b], bracket_stroke);
            }
            let scan_x = rect.left() + 12.0
                + (time * 92.0 + index as f32 * 19.0).rem_euclid((rect.width() - 24.0).max(1.0));
            painter.line_segment(
                [
                    egui::pos2(scan_x, rect.top() + 3.0),
                    egui::pos2(scan_x, rect.bottom() - 3.0),
                ],
                egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        bright.r(), bright.g(), bright.b(), (58.0 * visible) as u8,
                    ),
                ),
            );

            painter.text(
                egui::pos2(rect.left() + 15.0, rect.top() + 18.0),
                egui::Align2::LEFT_CENTER,
                "NEXUS  /  ENVIRONMENT INDEX",
                egui::FontId::monospace(6.7),
                egui::Color32::from_rgba_unmultiplied(
                    bright.r(), bright.g(), bright.b(), (220.0 * visible) as u8,
                ),
            );
            painter.text(
                egui::pos2(rect.right() - 15.0, rect.top() + 18.0),
                egui::Align2::RIGHT_CENTER,
                format!("ENTRY {:02}", index + 1),
                egui::FontId::monospace(6.4),
                egui::Color32::from_rgba_unmultiplied(148, 174, 193, (190.0 * visible) as u8),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 14.0, rect.top() + 31.0),
                    egui::pos2(rect.right() - 14.0, rect.top() + 31.0),
                ],
                egui::Stroke::new(
                    1.1_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        accent.r(), accent.g(), accent.b(), (155.0 * visible) as u8,
                    ),
                ),
            );

            let title_pos = egui::pos2(rect.left() + 15.0, rect.top() + 49.0);
            let title_jitter = if flicker_elapsed < 0.24 {
                ((time * 91.0 + index as f32).sin() * 1.1).round()
            } else {
                0.0
            };
            painter.text(
                title_pos + egui::vec2(title_jitter + 1.0, 0.0),
                egui::Align2::LEFT_CENTER,
                kind.name(),
                egui::FontId::proportional(15.5),
                egui::Color32::from_rgba_unmultiplied(
                    bright.r(), bright.g(), bright.b(), (95.0 * visible) as u8,
                ),
            );
            painter.text(
                title_pos,
                egui::Align2::LEFT_CENTER,
                kind.name(),
                egui::FontId::proportional(15.5),
                egui::Color32::from_rgba_unmultiplied(232, 243, 249, (245.0 * visible) as u8),
            );

            let (index_class, index_rgb) = environment_index_classification(kind);
            painter.text(
                egui::pos2(rect.left() + 15.0, rect.top() + 64.0),
                egui::Align2::LEFT_CENTER,
                "INDEX CLASSIFICATION",
                egui::FontId::monospace(5.8),
                egui::Color32::from_rgba_unmultiplied(126, 151, 171, (190.0 * visible) as u8),
            );
            painter.text(
                egui::pos2(rect.right() - 15.0, rect.top() + 64.0),
                egui::Align2::RIGHT_CENTER,
                index_class,
                egui::FontId::monospace(6.2),
                egui::Color32::from_rgba_unmultiplied(
                    index_rgb[0], index_rgb[1], index_rgb[2], (225.0 * visible) as u8,
                ),
            );

            // Wrap the environment description to keep long names and lore
            // text readable at both standard and compact window sizes.
            let max_chars = ((panel_width - 32.0) / 4.25).floor().max(24.0) as usize;
            let mut description_lines: Vec<String> = Vec::new();
            let mut line = String::new();
            for word in kind.description().split_whitespace() {
                if !line.is_empty() && line.len() + word.len() + 1 > max_chars {
                    description_lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
            if !line.is_empty() {
                description_lines.push(line);
            }
            for (line_index, description_line) in description_lines.iter().take(3).enumerate() {
                painter.text(
                    egui::pos2(
                        rect.left() + 15.0,
                        rect.top() + 82.0 + line_index as f32 * 10.5,
                    ),
                    egui::Align2::LEFT_CENTER,
                    description_line,
                    egui::FontId::proportional(8.0),
                    egui::Color32::from_rgba_unmultiplied(157, 177, 191, (215.0 * visible) as u8),
                );
            }

            painter.line_segment(
                [
                    egui::pos2(rect.left() + 14.0, rect.top() + 118.0),
                    egui::pos2(rect.right() - 14.0, rect.top() + 118.0),
                ],
                egui::Stroke::new(
                    0.65_f32,
                    egui::Color32::from_rgba_unmultiplied(98, 124, 145, (92.0 * visible) as u8),
                ),
            );
            painter.text(
                egui::pos2(rect.left() + 15.0, rect.top() + 131.0),
                egui::Align2::LEFT_CENTER,
                "ATMOSPHERIC SIGNATURE  /  TAG CLASSIFICATION",
                egui::FontId::monospace(5.9),
                egui::Color32::from_rgba_unmultiplied(126, 151, 171, (200.0 * visible) as u8),
            );

            let mut chip_x = rect.left() + 15.0;
            let mut chip_y = rect.top() + 142.0;
            let chip_right = rect.right() - 14.0;
            for tag in tag::tags_for(kind) {
                let label = tag.label();
                let chip_width = 12.0 + label.chars().count() as f32 * 4.15;
                if chip_x + chip_width > chip_right {
                    chip_x = rect.left() + 15.0;
                    chip_y += 16.0;
                }
                if chip_y > rect.top() + 174.0 {
                    break;
                }
                let chip_rect = egui::Rect::from_min_size(
                    egui::pos2(chip_x, chip_y),
                    egui::vec2(chip_width, 13.0),
                );
                let color = tag.color();
                painter.rect_filled(
                    chip_rect,
                    4.0,
                    egui::Color32::from_rgba_unmultiplied(
                        color[0], color[1], color[2], (32.0 * visible) as u8,
                    ),
                );
                painter.rect_stroke(
                    chip_rect,
                    4.0,
                    egui::Stroke::new(
                        0.65_f32,
                        egui::Color32::from_rgba_unmultiplied(
                            color[0], color[1], color[2], (105.0 * visible) as u8,
                        ),
                    ),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    chip_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::monospace(6.0),
                    egui::Color32::from_rgba_unmultiplied(211, 224, 233, (220.0 * visible) as u8),
                );
                chip_x += chip_width + 5.0;
            }

            painter.line_segment(
                [
                    egui::pos2(rect.left() + 14.0, rect.bottom() - 25.0),
                    egui::pos2(rect.right() - 14.0, rect.bottom() - 25.0),
                ],
                egui::Stroke::new(
                    0.65_f32,
                    egui::Color32::from_rgba_unmultiplied(98, 124, 145, (82.0 * visible) as u8),
                ),
            );
            let pulse = (time * 2.1 + index as f32 * 0.77).sin().abs();
            painter.circle_filled(
                egui::pos2(rect.left() + 18.0, rect.bottom() - 12.0),
                2.0 + pulse * 0.7,
                egui::Color32::from_rgba_unmultiplied(
                    bright.r(), bright.g(), bright.b(), (210.0 * visible) as u8,
                ),
            );
            painter.text(
                egui::pos2(rect.left() + 27.0, rect.bottom() - 12.0),
                egui::Align2::LEFT_CENTER,
                "ACCESS  /  SELECT MODULE TO INITIALIZE",
                egui::FontId::monospace(5.8),
                egui::Color32::from_rgba_unmultiplied(165, 187, 201, (210.0 * visible) as u8),
            );
            response.hovered()
        });

    (panel_rect, area.inner)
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
