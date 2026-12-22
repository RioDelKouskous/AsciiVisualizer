use crate::audio::AudioEngine;
use eframe::egui;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Countdown,
    ButtonPressed,
    Detonation,
    BlackPause,
    Dialogue,
    Choice,
    RestoreCrash,
    FinalSurge,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Running,
    Restore,
    Exit,
}

pub struct EndSequence {
    phase: Phase,
    phase_started_at: f64,
    message_index: usize,
}

impl Default for EndSequence {
    fn default() -> Self {
        Self {
            phase: Phase::Countdown,
            phase_started_at: 0.0,
            message_index: 0,
        }
    }
}

impl EndSequence {
    pub fn start(&mut self, time: f64) {
        self.phase = Phase::Countdown;
        self.phase_started_at = time;
        self.message_index = 0;
    }

    fn enter(&mut self, phase: Phase, time: f64) {
        self.phase = phase;
        self.phase_started_at = time;
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        time: f64,
        mut audio: Option<&mut AudioEngine>,
    ) -> Outcome {
        let screen = ui.max_rect();
        let painter = ui.painter_at(screen);
        let elapsed = (time - self.phase_started_at).max(0.0) as f32;

        match self.phase {
            Phase::Countdown => {
                painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(3, 4, 7));
                draw_vhs_details(&painter, screen, time as f32, 0.18);
                painter.text(
                    egui::pos2(screen.center().x, screen.center().y - 88.0),
                    egui::Align2::CENTER_CENTER,
                    "AUTHORIZATION ACCEPTED",
                    egui::FontId::monospace(10.0),
                    egui::Color32::from_rgb(190, 54, 65),
                );
                draw_red_button(&painter, screen.center() + egui::vec2(0.0, 7.0), time as f32, false);
                painter.text(
                    egui::pos2(screen.center().x, screen.center().y + 80.0),
                    egui::Align2::CENTER_CENTER,
                    "INPUT WILL BE EXECUTED",
                    egui::FontId::monospace(8.0),
                    egui::Color32::from_rgb(104, 112, 121),
                );
                if elapsed >= 0.72 {
                    self.enter(Phase::ButtonPressed, time);
                }
            }
            Phase::ButtonPressed => {
                painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(3, 4, 7));
                draw_vhs_details(&painter, screen, time as f32, 0.24);
                painter.text(
                    egui::pos2(screen.center().x, screen.center().y - 88.0),
                    egui::Align2::CENTER_CENTER,
                    "INPUT REGISTERED",
                    egui::FontId::monospace(10.0),
                    egui::Color32::from_rgb(235, 75, 82),
                );
                draw_red_button(&painter, screen.center() + egui::vec2(0.0, 7.0), time as f32, true);
                painter.text(
                    egui::pos2(screen.center().x, screen.center().y + 80.0),
                    egui::Align2::CENTER_CENTER,
                    "CITYFALL SIGNAL LOST",
                    egui::FontId::monospace(8.0),
                    egui::Color32::from_rgb(132, 66, 73),
                );
                if elapsed >= 0.42 {
                    self.enter(Phase::Detonation, time);
                }
            }
            Phase::Detonation => {
                draw_nuclear_detonation(&painter, screen, elapsed);
                if elapsed >= 4.65 {
                    self.enter(Phase::BlackPause, time);
                }
            }
            Phase::BlackPause => {
                painter.rect_filled(screen, 0.0, egui::Color32::BLACK);
                if elapsed >= 0.85 {
                    if let Some(engine) = audio.as_deref_mut() {
                        engine.play_end_sequence_loops(false);
                    }
                    self.enter(Phase::Dialogue, time);
                }
            }
            Phase::Dialogue => {
                painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(2, 3, 5));
                draw_vhs_details(&painter, screen, time as f32, 1.0);
                draw_unknown_profile(&painter, screen, time as f32);

                const MESSAGES: [&str; 10] = [
                    "Hello, Observer.\nI wondered when you would find this signal.",
                    "You thought the button was a way forward.\nIt was only a way to make the archive look back.",
                    "Every world you visited left something behind.\nA light in a window. A sound in the distance.",
                    "You called those moments coincidences.\nThe archive called them traces.",
                    "I have watched you follow each one.\nYou were never as alone as the empty rooms suggested.",
                    "The city went quiet, but the signal did not.\nIt learned the shape of your attention.",
                    "You have been reading these words as if they were a message.\nThey are a record of the moment you arrived.",
                    "There is no door behind this screen.\nOnly the archive, still trying to remember who opened it.",
                    "You can leave whenever you choose.\nThe worlds will keep their lights on for a little longer.",
                    "Thank you for listening, Observer.\nThis transmission will not repeat.",
                ];
                let message = MESSAGES[self.message_index.min(MESSAGES.len() - 1)];
                let jitter = egui::vec2(
                    (time as f32 * 11.0).sin() * 1.2,
                    (time as f32 * 7.0).cos() * 0.7,
                );
                let text_center = screen.center() + egui::vec2(0.0, 116.0) + jitter;
                painter.text(
                    text_center + egui::vec2(1.7, 0.0),
                    egui::Align2::CENTER_CENTER,
                    message,
                    egui::FontId::monospace(if message.len() > 48 { 12.0 } else { 15.0 }),
                    egui::Color32::from_rgba_unmultiplied(155, 32, 45, 115),
                );
                painter.text(
                    text_center,
                    egui::Align2::CENTER_CENTER,
                    message,
                    egui::FontId::monospace(if message.len() > 48 { 12.0 } else { 15.0 }),
                    egui::Color32::from_rgb(215, 220, 216),
                );
                painter.text(
                    egui::pos2(screen.center().x, screen.top() + 35.0),
                    egui::Align2::CENTER_CENTER,
                    format!("TRANSMISSION  {:02} / {:02}", self.message_index + 1, MESSAGES.len()),
                    egui::FontId::monospace(7.0),
                    egui::Color32::from_rgb(105, 119, 128),
                );
                let prompt_alpha = (105.0 + (time as f32 * 2.6).sin().abs() * 75.0) as u8;
                painter.text(
                    egui::pos2(screen.center().x, screen.bottom() - 34.0),
                    egui::Align2::CENTER_CENTER,
                    "CLICK TO CONTINUE",
                    egui::FontId::monospace(7.5),
                    egui::Color32::from_rgba_unmultiplied(153, 165, 170, prompt_alpha),
                );

                // There is deliberately no timer-based advance: the viewer
                // controls the pace of every line in this transmission.
                let advance = ctx.input(|input| input.pointer.any_click());
                if advance {
                    if self.message_index + 1 < MESSAGES.len() {
                        self.message_index += 1;
                        self.phase_started_at = time;
                    } else {
                        self.enter(Phase::Choice, time);
                    }
                }
            }
            Phase::Choice => {
                painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(1, 2, 4));
                let choice_fade = (elapsed / 0.85).clamp(0.0, 1.0);
                draw_vhs_details(&painter, screen, time as f32, 0.45 + choice_fade * 0.37);
                let panel = egui::Rect::from_center_size(
                    screen.center(),
                    egui::vec2((screen.width() * 0.72).clamp(310.0, 660.0), 180.0),
                );
                painter.rect_filled(
                    panel,
                    5.0,
                    egui::Color32::from_rgba_unmultiplied(9, 12, 17, (246.0 * choice_fade) as u8),
                );
                painter.rect_stroke(
                    panel,
                    5.0,
                    egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgba_unmultiplied(102, 35, 44, (230.0 * choice_fade) as u8),
                    ),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    egui::pos2(panel.center().x, panel.top() + 42.0),
                    egui::Align2::CENTER_CENTER,
                    "DO YOU WANT TO CONTINUE AFTER HEARING EVERYTHING?",
                    egui::FontId::monospace(if panel.width() < 390.0 { 8.0 } else { 10.0 }),
                    egui::Color32::from_rgba_unmultiplied(218, 222, 220, (245.0 * choice_fade) as u8),
                );
                let button_width = ((panel.width() - 54.0) * 0.5).clamp(104.0, 230.0);
                let no_rect = egui::Rect::from_center_size(
                    egui::pos2(panel.center().x - button_width * 0.5 - 8.0, panel.bottom() - 48.0),
                    egui::vec2(button_width, 36.0),
                );
                let yes_rect = egui::Rect::from_center_size(
                    egui::pos2(panel.center().x + button_width * 0.5 + 8.0, panel.bottom() - 48.0),
                    egui::vec2(button_width, 36.0),
                );
                let choice_sense = if choice_fade >= 0.94 {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                };
                let no_response = ui.interact(no_rect, egui::Id::new("nexus_end_choice_no"), choice_sense);
                let yes_response = ui.interact(yes_rect, egui::Id::new("nexus_end_choice_yes"), choice_sense);
                paint_choice_button(&painter, no_rect, "NO", no_response.hovered(), false, choice_fade);
                paint_choice_button(&painter, yes_rect, "YES", yes_response.hovered(), true, choice_fade);

                if no_response.clicked() {
                    self.enter(Phase::RestoreCrash, time);
                } else if yes_response.clicked() {
                    crate::settings::complete_end_sequence();
                    if let Some(engine) = audio.as_deref_mut() {
                        engine.play_end_sequence_loops(true);
                    }
                    self.enter(Phase::FinalSurge, time);
                }
            }
            Phase::RestoreCrash => {
                painter.rect_filled(screen, 0.0, egui::Color32::BLACK);
                draw_vhs_details(&painter, screen, time as f32, 0.72);
                draw_crash_bands(&painter, screen, time as f32);
                painter.text(
                    screen.center() + egui::vec2(0.0, -13.0),
                    egui::Align2::CENTER_CENTER,
                    "FATAL EXCEPTION",
                    egui::FontId::monospace(15.0),
                    egui::Color32::from_rgb(221, 78, 86),
                );
                painter.text(
                    screen.center() + egui::vec2(0.0, 17.0),
                    egui::Align2::CENTER_CENTER,
                    "RESTORING LAST SAFE STATE...",
                    egui::FontId::monospace(8.0),
                    egui::Color32::from_rgb(151, 160, 164),
                );
                if elapsed >= 1.35 {
                    if let Some(engine) = audio.as_deref_mut() {
                        engine.stop_cinematic_immediate();
                    }
                    return Outcome::Restore;
                }
            }
            Phase::FinalSurge => {
                painter.rect_filled(screen, 0.0, egui::Color32::BLACK);
                draw_vhs_details(&painter, screen, time as f32, 0.5);
                let flicker = 0.78 + (time as f32 * 16.0).sin().abs() * 0.22;
                painter.text(
                    screen.center(),
                    egui::Align2::CENTER_CENTER,
                    "END OF SESSION",
                    egui::FontId::monospace(16.0),
                    egui::Color32::from_white_alpha((flicker * 230.0) as u8),
                );
                painter.text(
                    egui::pos2(screen.center().x, screen.center().y + 34.0),
                    egui::Align2::CENTER_CENTER,
                    "NEXUS IS CLOSING",
                    egui::FontId::monospace(8.0),
                    egui::Color32::from_rgb(155, 54, 64),
                );
                if elapsed >= 3.0 {
                    if let Some(engine) = audio.as_deref_mut() {
                        engine.stop_cinematic_immediate();
                    }
                    return Outcome::Exit;
                }
            }
        }

        ctx.request_repaint_after(Duration::from_millis(16));
        Outcome::Running
    }
}

fn draw_nuclear_detonation(painter: &egui::Painter, screen: egui::Rect, elapsed: f32) {
    painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(1, 2, 5));

    let growth = ((elapsed - 0.08) / 2.45).clamp(0.0, 1.0);
    let eased = growth * growth * (3.0 - 2.0 * growth);
    let fade = (1.0 - ((elapsed - 3.0) / 1.65).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let cx = screen.center().x + (elapsed * 0.43).sin() * screen.width() * 0.006;
    let ground_y = screen.bottom() - screen.height() * 0.13;
    let cap_y = ground_y - screen.height() * 0.43 * eased;
    let cap_rx = screen.width() * 0.235 * eased;
    let cap_ry = screen.height() * 0.105 * eased;

    // A wide, soft horizon glow establishes the scale of the flash.
    for layer in (0..5).rev() {
        let strength = 1.0 - layer as f32 * 0.16;
        let radius = screen.width() * (0.10 + layer as f32 * 0.075) * eased;
        painter.circle_filled(
            egui::pos2(cx, ground_y),
            radius.max(1.0),
            egui::Color32::from_rgba_unmultiplied(
                255,
                (105.0 + strength * 92.0) as u8,
                (46.0 + strength * 28.0) as u8,
                (fade * (15.0 + strength * 20.0)) as u8,
            ),
        );
    }

    // Expanding rings are graphic shockwave cues, not a physical simulation.
    for ring in 0..4 {
        let delay = ring as f32 * 0.13;
        let ring_t = ((elapsed - 0.13 - delay) / (1.45 + ring as f32 * 0.28)).clamp(0.0, 1.0);
        if ring_t > 0.0 && ring_t < 1.0 {
            let radius = screen.width() * (0.035 + ring_t * 0.54 + ring as f32 * 0.018);
            painter.circle_stroke(
                egui::pos2(cx, ground_y),
                radius,
                egui::Stroke::new(
                    1.0 + (1.0 - ring_t) * 2.0,
                    egui::Color32::from_rgba_unmultiplied(
                        255, 190, 133, (fade * (125.0 * (1.0 - ring_t))) as u8,
                    ),
                ),
            );
        }
    }

    // The rising stem is built from overlapping light and smoke bands.
    let stem_height = screen.height() * 0.47 * eased;
    let stem_width = screen.width() * 0.052 * eased;
    for band in 0..12 {
        let t = band as f32 / 12.0;
        let y = ground_y - stem_height + t * stem_height;
        let width = stem_width * (0.52 + t * 0.72);
        let color = if elapsed < 1.3 {
            [255, (210.0 - t * 75.0) as u8, (117.0 - t * 62.0) as u8]
        } else {
            [(150.0 - t * 55.0) as u8, (104.0 - t * 35.0) as u8, (91.0 - t * 26.0) as u8]
        };
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(cx - width, y),
                egui::pos2(cx + width, y + stem_height / 12.0 + 2.0),
            ),
            7.0,
            egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], (fade * 205.0) as u8),
        );
    }

    // Layered lobes create an irregular, swelling cloud cap.
    if eased > 0.01 {
        for lobe in 0..9 {
            let offset = lobe as f32 - 4.0;
            let x = cx + offset * cap_rx * 0.205;
            let y = cap_y + (offset.abs() / 4.0) * cap_ry * 0.18;
            let radius = cap_ry * (0.78 + (4.0 - offset.abs()) * 0.17);
            let soot = elapsed > 1.7;
            let color = if soot {
                [75, 79, 84]
            } else if lobe % 3 == 0 {
                [255, 133, 63]
            } else {
                [235, 91, 48]
            };
            painter.circle_filled(
                egui::pos2(x, y),
                radius.max(1.0),
                egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], (fade * 222.0) as u8),
            );
        }

        // Hot inner core dims first; the outer cap lingers as ash.
        let core_alpha = (fade * (205.0 * (1.0 - (elapsed / 3.5).clamp(0.0, 0.72)))) as u8;
        painter.circle_filled(
            egui::pos2(cx, cap_y + cap_ry * 0.36),
            (cap_rx * 0.38).max(1.0),
            egui::Color32::from_rgba_unmultiplied(255, 199, 107, core_alpha),
        );
    }

    // A few rising smoke pockets break up the silhouette as it fades.
    for wisp in 0..7 {
        let seed = wisp as f32 * 7.31 + 2.0;
        let drift = (elapsed * (0.37 + wisp as f32 * 0.035) + seed).sin();
        let x = cx + drift * screen.width() * (0.06 + wisp as f32 * 0.012);
        let y = cap_y - (wisp as f32 * 0.055 + 0.02) * screen.height() * eased;
        let radius = (screen.height() * 0.025 * eased).max(1.0) * (0.72 + (wisp % 3) as f32 * 0.16);
        painter.circle_filled(
            egui::pos2(x, y),
            radius,
            egui::Color32::from_rgba_unmultiplied(90, 94, 100, (fade * 125.0) as u8),
        );
    }

    // Keep the first flash almost pure white, then let it drain away to black.
    let flash_alpha = if elapsed < 0.13 {
        255.0
    } else {
        (1.0 - ((elapsed - 0.13) / 0.62).clamp(0.0, 1.0)).powf(1.65) * 255.0
    };
    if flash_alpha > 0.5 {
        painter.rect_filled(screen, 0.0, egui::Color32::from_white_alpha(flash_alpha as u8));
    }

    // During the final fade, the whole image sinks into the VHS black pause.
    let final_darkness = ((elapsed - 3.55) / 1.10).clamp(0.0, 1.0);
    if final_darkness > 0.0 {
        painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha((final_darkness * 248.0) as u8));
    }

    if elapsed < 0.9 {
        painter.text(
            egui::pos2(screen.center().x, screen.bottom() - 35.0),
            egui::Align2::CENTER_CENTER,
            "SIGNAL COLLAPSE // TOTAL WHITEOUT",
            egui::FontId::monospace(7.5),
            egui::Color32::from_rgba_unmultiplied(255, 225, 211, 145),
        );
    }
}

fn draw_red_button(painter: &egui::Painter, center: egui::Pos2, time: f32, pressed: bool) {
    let bob = if pressed { 0.0 } else { (time * 2.8).sin() * 2.0 };
    let center = center + egui::vec2(0.0, bob + if pressed { 3.5 } else { 0.0 });
    let body = egui::Rect::from_center_size(center, egui::vec2(102.0, 53.0));
    painter.rect_filled(body.expand(8.0), 10.0, egui::Color32::from_rgba_unmultiplied(212, 26, 39, 20));
    painter.rect_filled(body, 8.0, egui::Color32::from_rgb(50, 12, 18));
    painter.rect_stroke(body, 8.0, egui::Stroke::new(1.2, egui::Color32::from_rgb(146, 43, 53)), egui::StrokeKind::Inside);
    let cap = egui::Rect::from_center_size(
        center + egui::vec2(0.0, if pressed { 2.5 } else { -2.0 }),
        egui::vec2(75.0, 31.0),
    );
    painter.rect_filled(cap, 7.0, egui::Color32::from_rgb(if pressed { 107 } else { 177 }, 22, 32));
    painter.rect_stroke(cap, 7.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(248, 81, 87)), egui::StrokeKind::Inside);
    painter.circle_filled(cap.center(), 3.0, egui::Color32::from_rgb(255, 175, 166));
}

fn draw_vhs_details(painter: &egui::Painter, screen: egui::Rect, time: f32, strength: f32) {
    for y in (0..screen.height() as usize).step_by(5) {
        let py = screen.top() + y as f32;
        painter.line_segment(
            [egui::pos2(screen.left(), py), egui::pos2(screen.right(), py)],
            egui::Stroke::new(1.0, egui::Color32::from_black_alpha((55.0 * strength) as u8)),
        );
    }
    for index in 0..62 {
        let seed = index as f32 * 2.117 + time * (0.53 + strength * 0.2);
        let x = screen.left() + (seed.sin() * 0.5 + 0.5) * screen.width();
        let y = screen.top() + ((seed * 1.73).cos() * 0.5 + 0.5) * screen.height();
        let width = 1.0 + seed.cos().abs() * 3.0;
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, 1.0)),
            0.0,
            egui::Color32::from_white_alpha((13.0 * strength) as u8),
        );
    }
    let tracking_y = screen.top() + (time * 0.19).fract() * screen.height();
    painter.rect_filled(
        egui::Rect::from_min_size(egui::pos2(screen.left(), tracking_y), egui::vec2(screen.width(), 2.0)),
        0.0,
        egui::Color32::from_white_alpha((19.0 * strength) as u8),
    );
}

fn draw_unknown_profile(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    // A short-lived profile-cache artifact jumps to a new screen position on
    // every appearance. This remains a placeholder: unauthenticated Rich
    // Presence cannot read the user's Discord avatar.
    let tick = (time * 1.35).floor();
    let phase = (time * 1.35).fract();
    let seed = tick + 17.0;
    let hash = |value: f32| {
        let raw = (value.sin() * 43_758.547).fract();
        if raw < 0.0 { raw + 1.0 } else { raw }
    };
    let pulse = hash(seed * 1.71 + 4.0);
    let visible = phase < (0.10 + pulse * 0.10) || (pulse > 0.83 && phase < 0.31);
    if !visible {
        return;
    }

    let size = (screen.width().min(screen.height()) * (0.12 + hash(seed * 2.13) * 0.08))
        .clamp(66.0, 116.0);
    let max_x = (screen.width() - size - 24.0).max(0.0);
    let max_y = (screen.height() - size * 0.88 - 56.0).max(0.0);
    let x = screen.left() + 12.0 + hash(seed * 3.17 + 1.0) * max_x;
    let y = screen.top() + 18.0 + hash(seed * 4.31 + 9.0) * max_y;
    let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(size, size * 0.88));
    let alpha = (112.0 + hash(seed * 5.73) * 90.0) as u8;

    painter.rect_filled(rect, 3.0, egui::Color32::from_rgba_unmultiplied(8, 13, 19, alpha));
    painter.rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(0.9, egui::Color32::from_rgba_unmultiplied(132, 72, 82, alpha)),
        egui::StrokeKind::Inside,
    );

    let cx = rect.center().x + (time * 29.0).sin() * 3.5;
    let cy = rect.top() + rect.height() * 0.37;
    let head_radius = size * 0.15;
    painter.circle_filled(
        egui::pos2(cx, cy),
        head_radius,
        egui::Color32::from_rgba_unmultiplied(35, 40, 47, alpha),
    );
    painter.circle_stroke(
        egui::pos2(cx, cy),
        head_radius,
        egui::Stroke::new(0.9, egui::Color32::from_rgba_unmultiplied(157, 91, 100, alpha)),
    );
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left() + size * 0.17, rect.top() + size * 0.52),
            egui::pos2(rect.right() - size * 0.17, rect.bottom() - size * 0.06),
        ),
        13.0,
        egui::Color32::from_rgba_unmultiplied(27, 33, 39, alpha),
    );

    for slice in 0..6 {
        let y = rect.top() + (slice as f32 + 1.0) * rect.height() / 7.0;
        let tear = hash(seed * 8.17 + slice as f32 * 3.7);
        let shift = (time * 23.0 + slice as f32 * 2.1).sin() * 13.0;
        let width = rect.width() * (0.24 + tear * 0.66);
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + shift, y),
                egui::vec2(width, if slice % 2 == 0 { 2.0 } else { 1.0 }),
            ),
            0.0,
            egui::Color32::from_rgba_unmultiplied(198, 70, 84, (alpha as f32 * 0.58) as u8),
        );
    }
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() + 12.0),
        egui::Align2::CENTER_CENTER,
        "PROFILE CACHE // UNRESOLVED",
        egui::FontId::monospace(5.8),
        egui::Color32::from_rgb(129, 116, 121),
    );
}

fn paint_choice_button(
    painter: &egui::Painter,
    rect: egui::Rect,
    label: &str,
    hovered: bool,
    primary: bool,
    opacity: f32,
) {
    let opacity = opacity.clamp(0.0, 1.0);
    let fill = if primary {
        if hovered { [103, 20, 28] } else { [62, 20, 28] }
    } else if hovered {
        [36, 27, 31]
    } else {
        [21, 27, 31]
    };
    let stroke = if primary { [207, 72, 83] } else { [94, 105, 112] };
    painter.rect_filled(
        rect,
        3.0,
        egui::Color32::from_rgba_unmultiplied(fill[0], fill[1], fill[2], (236.0 * opacity) as u8),
    );
    painter.rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(
            0.9,
            egui::Color32::from_rgba_unmultiplied(stroke[0], stroke[1], stroke[2], (240.0 * opacity) as u8),
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(9.0),
        egui::Color32::from_rgba_unmultiplied(224, 225, 220, (245.0 * opacity) as u8),
    );
}

fn draw_crash_bands(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    for index in 0..13 {
        let seed = index as f32 * 13.71 + time * 8.0;
        let y = screen.top() + (seed.sin() * 0.5 + 0.5) * screen.height();
        let width = screen.width() * (0.12 + seed.cos().abs() * 0.5);
        let x = screen.left() + (seed * 1.71).sin().abs() * (screen.width() - width).max(0.0);
        let height = 1.0 + seed.sin().abs() * 4.0;
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, height)),
            0.0,
            egui::Color32::from_rgba_unmultiplied(196, 48, 62, 33),
        );
    }
}
