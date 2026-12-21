use crate::audio::AudioEngine;
use eframe::egui;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Countdown,
    ButtonPressed,
    SignalFall,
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
                if elapsed >= 1.0 {
                    if let Some(engine) = audio.as_deref_mut() {
                        engine.play_end_button_click();
                    }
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
                if elapsed >= 1.0 {
                    self.enter(Phase::SignalFall, time);
                }
            }
            Phase::SignalFall => {
                painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(2, 3, 5));
                let progress = (elapsed / 1.75).clamp(0.0, 1.0);
                let x = screen.center().x + (time as f32 * 0.7).sin() * screen.width() * 0.025;
                let y = screen.top() - 24.0 + progress * (screen.height() + 55.0);
                let core = egui::pos2(x, y);
                for trail in 0..7 {
                    let offset = trail as f32 * 7.0;
                    let alpha = (110.0 - trail as f32 * 12.0).max(18.0) as u8;
                    painter.line_segment(
                        [
                            core - egui::vec2(0.0, 17.0 + offset),
                            core - egui::vec2(0.0, 7.0 + offset),
                        ],
                        egui::Stroke::new(
                            if trail == 0 { 3.0 } else { 1.0 },
                            egui::Color32::from_rgba_unmultiplied(255, 104, 83, alpha),
                        ),
                    );
                }
                painter.circle_filled(
                    core,
                    8.0 + (1.0 - progress) * 4.0,
                    egui::Color32::from_rgb(255, 222, 185),
                );
                painter.circle_filled(
                    core,
                    17.0 + (1.0 - progress) * 9.0,
                    egui::Color32::from_rgba_unmultiplied(255, 72, 67, 45),
                );

                if progress > 0.84 {
                    let flash = ((progress - 0.84) / 0.16).clamp(0.0, 1.0);
                    painter.rect_filled(
                        screen,
                        0.0,
                        egui::Color32::from_white_alpha((flash * 245.0) as u8),
                    );
                }
                painter.text(
                    egui::pos2(screen.center().x, screen.bottom() - 38.0),
                    egui::Align2::CENTER_CENTER,
                    "TOTAL INTERFACE FAILURE",
                    egui::FontId::monospace(9.0),
                    egui::Color32::from_rgb(178, 57, 65),
                );
                if elapsed >= 1.75 {
                    self.enter(Phase::BlackPause, time);
                }
            }
            Phase::BlackPause => {
                painter.rect_filled(screen, 0.0, egui::Color32::BLACK);
                if elapsed >= 1.1 {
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

                const MESSAGES: [&str; 7] = [
                    "Hello, Observer.",
                    "You found the key. It was never meant to open a door.",
                    "You thought the button was a way forward.",
                    "It was the last boundary keeping every world apart.",
                    "You pressed it. Now every world is silent.",
                    "The archive has nothing left to remember.",
                    "You wanted the end to arrive. It arrived.",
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
                    egui::pos2(screen.center().x, screen.bottom() - 34.0),
                    egui::Align2::CENTER_CENTER,
                    "CLICK TO CONTINUE",
                    egui::FontId::monospace(7.5),
                    egui::Color32::from_rgba_unmultiplied(130, 143, 148, 105),
                );

                let advance = ctx.input(|input| {
                    input.pointer.any_click()
                        || input.key_pressed(egui::Key::Space)
                        || input.key_pressed(egui::Key::Enter)
                });
                if advance || elapsed >= 3.1 {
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
    let visible = (time * 1.73).sin() > -0.28 || (time * 4.9).sin() > 0.93;
    if !visible {
        return;
    }
    let size = (screen.width().min(screen.height()) * 0.19).clamp(76.0, 138.0);
    let rect = egui::Rect::from_center_size(
        screen.center() + egui::vec2(0.0, -105.0),
        egui::vec2(size, size * 0.78),
    );
    painter.rect_filled(rect, 3.0, egui::Color32::from_rgba_unmultiplied(10, 15, 20, 190));
    painter.rect_stroke(rect, 3.0, egui::Stroke::new(0.8, egui::Color32::from_rgb(97, 60, 68)), egui::StrokeKind::Inside);
    let cx = rect.center().x + (time * 18.0).sin() * 2.5;
    let cy = rect.top() + rect.height() * 0.43;
    painter.circle_filled(egui::pos2(cx, cy), size * 0.18, egui::Color32::from_rgb(28, 32, 37));
    painter.circle_stroke(egui::pos2(cx, cy), size * 0.18, egui::Stroke::new(1.0, egui::Color32::from_rgb(124, 81, 88)));
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left() + size * 0.18, rect.top() + size * 0.53),
            egui::pos2(rect.right() - size * 0.18, rect.bottom() - size * 0.08),
        ),
        16.0,
        egui::Color32::from_rgb(23, 28, 33),
    );
    for slice in 0..5 {
        let y = rect.top() + (slice as f32 + 1.0) * rect.height() / 6.0;
        let shift = (time * 21.0 + slice as f32 * 1.7).sin() * 11.0;
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(rect.left() + shift, y), egui::vec2(rect.width() * 0.58, 1.0)),
            0.0,
            egui::Color32::from_rgba_unmultiplied(179, 68, 80, 65),
        );
    }
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() + 13.0),
        egui::Align2::CENTER_CENTER,
        "UNKNOWN PROFILE",
        egui::FontId::monospace(6.5),
        egui::Color32::from_rgb(105, 117, 124),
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
