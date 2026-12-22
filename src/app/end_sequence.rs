use crate::audio::AudioEngine;
use eframe::egui;
use rand::seq::SliceRandom;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    ImageConsent,
    Drop,
    Impact,
    Shatter,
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

struct GlitchImage {
    texture: egui::TextureHandle,
    aspect_ratio: f32,
}

struct DecodedGlitchImage {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

pub struct EndSequence {
    phase: Phase,
    phase_started_at: f64,
    message_index: usize,
    local_username: String,
    image_load_receiver: Option<Receiver<Vec<DecodedGlitchImage>>>,
    glitch_images: Vec<GlitchImage>,
}

impl Default for EndSequence {
    fn default() -> Self {
        Self {
            phase: Phase::Drop,
            phase_started_at: 0.0,
            message_index: 0,
            local_username: detect_local_username(),
            image_load_receiver: None,
            glitch_images: Vec::new(),
        }
    }
}

impl EndSequence {
    pub fn start(&mut self, time: f64) {
        let use_downloads_images = crate::settings::load().downloads_glitch_images_enabled;
        self.phase = if use_downloads_images { Phase::Drop } else { Phase::ImageConsent };
        self.phase_started_at = time;
        self.message_index = 0;
        self.local_username = detect_local_username();
        self.glitch_images.clear();
        self.image_load_receiver = use_downloads_images.then(begin_download_image_load);
    }

    pub fn clear_glitch_images(&mut self) {
        self.glitch_images.clear();
        self.image_load_receiver = None;
    }

    fn receive_glitch_images(&mut self, ctx: &egui::Context) {
        match self.image_load_receiver.as_ref().map(|receiver| receiver.try_recv()) {
            Some(Ok(images)) => {
                self.image_load_receiver = None;
                self.glitch_images.clear();
                for (index, decoded) in images.into_iter().enumerate() {
                    let aspect_ratio = decoded.width as f32 / decoded.height.max(1) as f32;
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(
                        [decoded.width, decoded.height],
                        &decoded.rgba,
                    );
                    let texture = ctx.load_texture(
                        format!("nexus-download-glitch-{index}"),
                        color_image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.glitch_images.push(GlitchImage { texture, aspect_ratio });
                }
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.image_load_receiver = None;
            }
            Some(Err(TryRecvError::Empty)) => {
                ctx.request_repaint_after(Duration::from_millis(90));
            }
            None => {}
        }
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
        self.receive_glitch_images(ctx);
        let screen = ui.max_rect();
        let painter = ui.painter_at(screen);
        let elapsed = (time - self.phase_started_at).max(0.0) as f32;

        match self.phase {
            Phase::ImageConsent => {
                let panel_width = screen.width().min(470.0).max(280.0);
                let panel = egui::Rect::from_center_size(
                    screen.center(),
                    egui::vec2(panel_width, 224.0),
                );
                painter.rect_filled(
                    screen,
                    0.0,
                    egui::Color32::from_black_alpha(172),
                );
                painter.rect_filled(
                    panel.expand(10.0),
                    12.0,
                    egui::Color32::from_rgba_unmultiplied(100, 24, 35, 18),
                );
                painter.rect_filled(
                    panel,
                    8.0,
                    egui::Color32::from_rgb(7, 12, 19),
                );
                painter.rect_stroke(
                    panel,
                    8.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(139, 54, 68)),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    egui::pos2(panel.center().x, panel.top() + 30.0),
                    egui::Align2::CENTER_CENTER,
                    "NEXUS // LOCAL IMAGE ACCESS",
                    egui::FontId::monospace(9.0),
                    egui::Color32::from_rgb(228, 99, 111),
                );
                painter.text(
                    egui::pos2(panel.center().x, panel.top() + 79.0),
                    egui::Align2::CENTER_CENTER,
                    "Allow NEXUS to briefly display up to 6 random",
                    egui::FontId::proportional(11.0),
                    egui::Color32::from_rgb(217, 225, 230),
                );
                painter.text(
                    egui::pos2(panel.center().x, panel.top() + 98.0),
                    egui::Align2::CENTER_CENTER,
                    "JPG / JPEG / PNG images from your Downloads folder?",
                    egui::FontId::proportional(11.0),
                    egui::Color32::from_rgb(217, 225, 230),
                );
                painter.text(
                    egui::pos2(panel.center().x, panel.top() + 135.0),
                    egui::Align2::CENTER_CENTER,
                    "LOCAL ONLY. NO UPLOADS. NOT NOW WILL SKIP THIS RUN.",
                    egui::FontId::monospace(6.5),
                    egui::Color32::from_rgb(112, 132, 148),
                );

                let button_width = ((panel.width() - 48.0) * 0.5).clamp(104.0, 190.0);
                let allow_rect = egui::Rect::from_center_size(
                    egui::pos2(panel.center().x - button_width * 0.5 - 8.0, panel.bottom() - 35.0),
                    egui::vec2(button_width, 30.0),
                );
                let skip_rect = egui::Rect::from_center_size(
                    egui::pos2(panel.center().x + button_width * 0.5 + 8.0, panel.bottom() - 35.0),
                    egui::vec2(button_width, 30.0),
                );
                let allow = ui.interact(allow_rect, egui::Id::new("nexus_download_images_allow"), egui::Sense::click());
                let skip = ui.interact(skip_rect, egui::Id::new("nexus_download_images_skip"), egui::Sense::click());
                paint_choice_button(&painter, allow_rect, "ALLOW", allow.hovered(), true, 1.0);
                paint_choice_button(&painter, skip_rect, "NOT NOW", skip.hovered(), false, 1.0);

                if allow.clicked() {
                    crate::settings::set_downloads_glitch_images_enabled(true);
                    self.image_load_receiver = Some(begin_download_image_load());
                    self.enter(Phase::Drop, time);
                } else if skip.clicked() {
                    self.enter(Phase::Drop, time);
                }
            }
            Phase::Drop => {
                // The live library remains visible underneath the incoming core.
                draw_falling_core(&painter, screen, elapsed);
                if elapsed >= 1.12 {
                    self.enter(Phase::Impact, time);
                }
            }
            Phase::Impact => {
                draw_impact(&painter, screen, elapsed);
                if elapsed >= 0.48 {
                    self.enter(Phase::Shatter, time);
                }
            }
            Phase::Shatter => {
                draw_library_shatter(&painter, screen, elapsed);
                if elapsed >= 1.48 {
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
                if self.glitch_images.is_empty() {
                    draw_unknown_profile(&painter, screen, time as f32, &self.local_username);
                } else {
                    draw_download_image_glitches(&painter, screen, time as f32, &self.glitch_images);
                }

                let greeting = format!(
                    "Hello, {}.\nI wondered when you would find this signal.",
                    self.local_username
                );
                let remaining_messages: [&str; 9] = [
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
                let messages: [&str; 10] = [
                    greeting.as_str(),
                    remaining_messages[0],
                    remaining_messages[1],
                    remaining_messages[2],
                    remaining_messages[3],
                    remaining_messages[4],
                    remaining_messages[5],
                    remaining_messages[6],
                    remaining_messages[7],
                    remaining_messages[8],
                ];

                let message = messages[self.message_index.min(messages.len() - 1)];
                let jitter = egui::vec2(
                    (time as f32 * 11.0).sin() * 1.2,
                    (time as f32 * 7.0).cos() * 0.7,
                );
                let text_center = screen.center() + egui::vec2(0.0, 116.0) + jitter;
                let font_size = if message.len() > 48 { 12.0 } else { 15.0 };
                painter.text(
                    text_center + egui::vec2(1.7, 0.0),
                    egui::Align2::CENTER_CENTER,
                    message,
                    egui::FontId::monospace(font_size),
                    egui::Color32::from_rgba_unmultiplied(155, 32, 45, 115),
                );
                painter.text(
                    text_center,
                    egui::Align2::CENTER_CENTER,
                    message,
                    egui::FontId::monospace(font_size),
                    egui::Color32::from_rgb(215, 220, 216),
                );
                painter.text(
                    egui::pos2(screen.center().x, screen.top() + 35.0),
                    egui::Align2::CENTER_CENTER,
                    format!("TRANSMISSION  {:02} / {:02}", self.message_index + 1, messages.len()),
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
                    if self.message_index + 1 < messages.len() {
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

fn detect_local_username() -> String {
    let candidate = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "Observer".to_owned());
    let cleaned: String = candidate
        .chars()
        .filter(|character| !character.is_control())
        .take(32)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    if cleaned.is_empty() {
        "Observer".to_owned()
    } else {
        cleaned
    }
}

fn seed_noise(seed: f32) -> f32 {
    let value = (seed.sin() * 43_758.547).fract();
    if value < 0.0 { value + 1.0 } else { value }
}

fn impact_origin(screen: egui::Rect) -> egui::Pos2 {
    egui::pos2(screen.center().x, screen.center().y + screen.height() * 0.075)
}

fn draw_falling_core(painter: &egui::Painter, screen: egui::Rect, elapsed: f32) {
    let progress = (elapsed / 1.12).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - progress).powi(3);
    let x = screen.center().x + (progress * std::f32::consts::PI).sin() * screen.width() * 0.016;
    let y = egui::lerp(
        (screen.top() - 90.0)..=(impact_origin(screen).y - 10.0),
        eased,
    );
    let center = egui::pos2(x, y);

    // Abstract energy-core streaks: intentionally graphic, not a realistic device.
    for layer in (0..5).rev() {
        let width = 8.0 + layer as f32 * 7.0;
        let length = 58.0 + layer as f32 * 30.0;
        let alpha = (70.0 + progress * 100.0 - layer as f32 * 10.0).clamp(0.0, 210.0) as u8;
        painter.line_segment(
            [
                center + egui::vec2(0.0, -length),
                center + egui::vec2(0.0, -20.0),
            ],
            egui::Stroke::new(
                width,
                egui::Color32::from_rgba_unmultiplied(255, 54 + layer as u8 * 12, 42, alpha),
            ),
        );
    }

    painter.circle_filled(
        center,
        37.0,
        egui::Color32::from_rgba_unmultiplied(235, 35, 48, 34),
    );
    painter.circle_filled(
        center,
        25.0,
        egui::Color32::from_rgba_unmultiplied(255, 92, 48, 105),
    );
    let angle = elapsed * 2.8;
    let rotate = |point: egui::Vec2| {
        egui::vec2(
            point.x * angle.cos() - point.y * angle.sin(),
            point.x * angle.sin() + point.y * angle.cos(),
        )
    };
    let shell = [
        egui::vec2(0.0, -30.0),
        egui::vec2(17.0, -7.0),
        egui::vec2(13.0, 19.0),
        egui::vec2(0.0, 34.0),
        egui::vec2(-13.0, 19.0),
        egui::vec2(-17.0, -7.0),
    ];
    let points = shell.iter().map(|point| center + rotate(*point)).collect();
    painter.add(egui::Shape::convex_polygon(
        points,
        egui::Color32::from_rgb(104, 18, 30),
        egui::Stroke::new(1.5, egui::Color32::from_rgb(255, 112, 80)),
    ));
    painter.circle_filled(center, 8.0, egui::Color32::from_rgb(255, 238, 205));
    painter.circle_stroke(
        center,
        21.0 + (elapsed * 10.0).sin().abs() * 3.0,
        egui::Stroke::new(1.2, egui::Color32::from_rgba_unmultiplied(255, 199, 144, 180)),
    );

    if progress < 0.90 {
        painter.text(
            egui::pos2(screen.center().x, screen.top() + 34.0),
            egui::Align2::CENTER_CENTER,
            "CITYFALL // CORE INBOUND",
            egui::FontId::monospace(8.0),
            egui::Color32::from_rgb(220, 83, 91),
        );
    }
}

fn draw_impact_fractures(painter: &egui::Painter, screen: egui::Rect, elapsed: f32) {
    let origin = impact_origin(screen);
    let reveal = (elapsed / 0.22).clamp(0.0, 1.0);
    for index in 0..26 {
        let seed = index as f32 + 3.0;
        let angle = seed * std::f32::consts::TAU / 26.0 + (seed_noise(seed * 4.7) - 0.5) * 0.15;
        let direction = egui::vec2(angle.cos(), angle.sin());
        let length = screen.width().max(screen.height()) * (0.54 + seed_noise(seed * 8.1) * 0.42) * reveal;
        let end = origin + direction * length;
        let alpha = (170.0 * reveal).clamp(0.0, 170.0) as u8;
        painter.line_segment(
            [origin, end],
            egui::Stroke::new(
                1.0 + seed_noise(seed * 2.3) * 1.5,
                egui::Color32::from_rgba_unmultiplied(210, 225, 228, alpha),
            ),
        );

        let branch_start = origin + direction * length * (0.38 + seed_noise(seed * 3.2) * 0.30);
        let side = egui::vec2(-direction.y, direction.x);
        let branch_direction = direction * (length * 0.14)
            + side * ((seed_noise(seed * 5.3) - 0.5) * length * 0.26);
        painter.line_segment(
            [branch_start, branch_start + branch_direction],
            egui::Stroke::new(
                0.75,
                egui::Color32::from_rgba_unmultiplied(125, 205, 222, (alpha as f32 * 0.78) as u8),
            ),
        );

        let branch_two = origin + direction * length * 0.72;
        painter.line_segment(
            [
                branch_two,
                branch_two + side * ((seed_noise(seed * 6.1) - 0.5) * length * 0.22),
            ],
            egui::Stroke::new(
                0.65,
                egui::Color32::from_rgba_unmultiplied(226, 85, 100, (alpha as f32 * 0.65) as u8),
            ),
        );
    }
}

fn draw_impact(painter: &egui::Painter, screen: egui::Rect, elapsed: f32) {
    let origin = impact_origin(screen);
    let growth = (elapsed / 0.43).clamp(0.0, 1.0);
    let radius = screen.width().max(screen.height()) * (0.025 + growth * 0.68);
    draw_impact_fractures(painter, screen, elapsed);

    painter.circle_filled(
        origin,
        48.0 + growth * screen.width() * 0.12,
        egui::Color32::from_rgba_unmultiplied(255, 71, 39, (92.0 * (1.0 - growth * 0.7)) as u8),
    );
    for ring in 0..4 {
        let delay = ring as f32 * 0.045;
        let ring_progress = ((elapsed - delay) / 0.44).clamp(0.0, 1.0);
        if ring_progress > 0.0 && ring_progress < 1.0 {
            painter.circle_stroke(
                origin,
                radius * (0.22 + ring_progress * 0.95),
                egui::Stroke::new(
                    1.2 + (1.0 - ring_progress) * 2.6,
                    egui::Color32::from_rgba_unmultiplied(
                        255, 174, 126, (170.0 * (1.0 - ring_progress)) as u8,
                    ),
                ),
            );
        }
    }

    // A single hard whiteout sells the impact before the GUI starts breaking apart.
    let flash_alpha = if elapsed < 0.075 {
        255.0
    } else {
        (1.0 - ((elapsed - 0.075) / 0.32).clamp(0.0, 1.0)).powf(1.45) * 255.0
    };
    if flash_alpha > 0.5 {
        painter.rect_filled(screen, 0.0, egui::Color32::from_white_alpha(flash_alpha as u8));
    }
}

fn draw_library_shatter(painter: &egui::Painter, screen: egui::Rect, elapsed: f32) {
    let progress = (elapsed / 1.48).clamp(0.0, 1.0);
    let darkness = (progress.powf(1.15) * 226.0).clamp(0.0, 226.0) as u8;
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_black_alpha(darkness),
    );

    const COLUMNS: usize = 12;
    const ROWS: usize = 8;
    let cell_width = screen.width() / COLUMNS as f32;
    let cell_height = screen.height() / ROWS as f32;
    let origin = impact_origin(screen);

    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let index = row * COLUMNS + column;
            let seed = index as f32 * 7.913 + 31.0;
            let random_a = seed_noise(seed);
            let random_b = seed_noise(seed * 1.71 + 4.0);
            let random_c = seed_noise(seed * 2.37 + 9.0);

            let start_center = egui::pos2(
                screen.left() + (column as f32 + 0.5) * cell_width,
                screen.top() + (row as f32 + 0.5) * cell_height,
            );
            let radial = start_center - origin;
            let radial_length = radial.length();
            let direction = if radial_length > 1.0 {
                radial / radial_length
            } else {
                let angle = random_a * std::f32::consts::TAU;
                egui::vec2(angle.cos(), angle.sin())
            };
            let speed = 180.0 + random_b * 330.0;
            let velocity = direction * speed
                + egui::vec2((random_c - 0.5) * 155.0, -55.0 + random_a * 125.0);
            let drift = velocity * elapsed
                + egui::vec2(0.0, (285.0 + random_b * 230.0) * elapsed * elapsed * 0.5);
            let spin = (random_a - 0.5) * (3.4 + random_c * 5.2) * elapsed;
            let (sin, cos) = spin.sin_cos();
            let half_width = cell_width * (0.47 + random_b * 0.12);
            let half_height = cell_height * (0.46 + random_c * 0.12);
            let rotate = |point: egui::Vec2| {
                egui::vec2(point.x * cos - point.y * sin, point.x * sin + point.y * cos)
            };
            let transform = |point: egui::Vec2| start_center + drift + rotate(point);

            let top_left = transform(egui::vec2(-half_width, -half_height));
            let top_right = transform(egui::vec2(half_width, -half_height));
            let bottom_right = transform(egui::vec2(half_width, half_height));
            let bottom_left = transform(egui::vec2(-half_width, half_height));

            let alpha = (244.0 * (1.0 - progress * 0.63)).clamp(24.0, 244.0) as u8;
            let base = if index % 4 == 0 {
                [18, 23, 31]
            } else if index % 4 == 1 {
                [10, 19, 28]
            } else if index % 4 == 2 {
                [20, 17, 26]
            } else {
                [12, 15, 23]
            };
            let fill = egui::Color32::from_rgba_unmultiplied(base[0], base[1], base[2], alpha);
            let edge = if index % 5 == 0 {
                egui::Color32::from_rgba_unmultiplied(205, 73, 87, (alpha as f32 * 0.82) as u8)
            } else {
                egui::Color32::from_rgba_unmultiplied(88, 194, 214, (alpha as f32 * 0.66) as u8)
            };
            let stroke = egui::Stroke::new(0.75, edge);

            // Two triangular glass pieces per UI tile, independently outlined.
            painter.add(egui::Shape::convex_polygon(
                vec![top_left, top_right, bottom_right],
                fill,
                stroke,
            ));
            painter.add(egui::Shape::convex_polygon(
                vec![top_left, bottom_right, bottom_left],
                egui::Color32::from_rgba_unmultiplied(
                    (base[0] + 4).min(255),
                    (base[1] + 5).min(255),
                    (base[2] + 7).min(255),
                    alpha,
                ),
                stroke,
            ));
        }
    }

    // Loose pixels and tearing lines trail the broken panels as they scatter.
    for index in 0..42 {
        let seed = index as f32 * 5.17 + 8.0;
        let angle = seed_noise(seed) * std::f32::consts::TAU;
        let speed = 70.0 + seed_noise(seed * 2.1) * 410.0;
        let distance = speed * elapsed;
        let point = origin
            + egui::vec2(angle.cos(), angle.sin()) * distance
            + egui::vec2(0.0, elapsed * elapsed * 120.0);
        let length = 3.0 + seed_noise(seed * 3.7) * 13.0;
        let end = point + egui::vec2(angle.cos(), angle.sin()) * length;
        let alpha = (195.0 * (1.0 - progress)).clamp(0.0, 195.0) as u8;
        painter.line_segment(
            [point, end],
            egui::Stroke::new(
                1.0 + seed_noise(seed * 4.3),
                egui::Color32::from_rgba_unmultiplied(255, 111, 84, alpha),
            ),
        );
    }

    if progress < 0.92 {
        let glitch_alpha = ((1.0 - progress) * 110.0) as u8;
        for band in 0..8 {
            let seed = band as f32 * 12.7 + elapsed * 7.0;
            let y = screen.top() + seed_noise(seed) * screen.height();
            let x = screen.left() + seed_noise(seed * 1.8) * screen.width() * 0.34;
            let width = screen.width() * (0.18 + seed_noise(seed * 2.2) * 0.56);
            painter.rect_filled(
                egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, 1.0 + seed_noise(seed * 4.0) * 3.0)),
                0.0,
                egui::Color32::from_rgba_unmultiplied(210, 58, 76, glitch_alpha),
            );
        }
    }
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

fn draw_unknown_profile(
    painter: &egui::Painter,
    screen: egui::Rect,
    time: f32,
    username: &str,
) {
    // The local account name is available without Discord authentication.
    // The portrait remains an abstract cache silhouette rather than pretending
    // that NEXUS has obtained a private Discord avatar.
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

    let label = format!("LOCAL ACCOUNT // {}", username);
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() + 12.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(5.8),
        egui::Color32::from_rgb(160, 119, 124),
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


fn begin_download_image_load() -> Receiver<Vec<DecodedGlitchImage>> {
    let (sender, receiver) = mpsc::channel();
    let spawn_result = std::thread::Builder::new()
        .name("nexus-download-image-glitches".to_owned())
        .spawn(move || {
            let images = load_download_glitch_images();
            let _ = sender.send(images);
        });
    if let Err(error) = spawn_result {
        eprintln!("NEXUS could not start the local image loader: {error}");
    }
    receiver
}

fn load_download_glitch_images() -> Vec<DecodedGlitchImage> {
    const MAX_ENTRIES_TO_CHECK: usize = 512;
    const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
    const MAX_IMAGES: usize = 6;
    const MAX_DECODE_ATTEMPTS: usize = 24;

    let Some(download_dir) = dirs::download_dir() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(download_dir) else {
        return Vec::new();
    };

    let mut candidates = Vec::new();
    for entry in entries.flatten().take(MAX_ENTRIES_TO_CHECK) {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }

        let path = entry.path();
        if path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with('.'))
        {
            continue;
        }

        let extension = path.extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !matches!(extension.as_str(), "jpg" | "jpeg" | "png") {
            continue;
        }

        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.len() < 128 || metadata.len() > MAX_FILE_BYTES {
            continue;
        }

        candidates.push(path);
    }

    let mut rng = rand::rng();
    candidates.shuffle(&mut rng);

    let mut decoded_images = Vec::new();
    for path in candidates.into_iter().take(MAX_DECODE_ATTEMPTS) {
        if decoded_images.len() >= MAX_IMAGES {
            break;
        }

        // A malformed local image should not be able to crash the UI thread.
        let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            decode_download_glitch_image(&path)
        }));
        if let Ok(Some(image)) = decoded {
            decoded_images.push(image);
        }
    }

    decoded_images
}

fn decode_download_glitch_image(path: &std::path::Path) -> Option<DecodedGlitchImage> {
    let mut reader = image::ImageReader::open(path).ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);

    let decoded = reader.decode().ok()?;
    let thumbnail = decoded.thumbnail(512, 512).to_rgba8();
    let width = thumbnail.width() as usize;
    let height = thumbnail.height() as usize;
    if width == 0 || height == 0 {
        return None;
    }

    Some(DecodedGlitchImage {
        width,
        height,
        rgba: thumbnail.into_raw(),
    })
}

fn draw_download_image_glitches(
    painter: &egui::Painter,
    screen: egui::Rect,
    time: f32,
    images: &[GlitchImage],
) {
    for (index, image) in images.iter().enumerate() {
        let clock = time * (1.21 + index as f32 * 0.045) + index as f32 * 2.137;
        let tick = clock.floor();
        let phase = clock.fract();
        let seed = tick + index as f32 * 29.71 + 6.0;
        let pulse = seed_noise(seed * 1.71 + 4.0);
        let visible = phase < (0.24 + pulse * 0.10)
            || (pulse > 0.77 && phase < 0.52);
        if !visible {
            continue;
        }

        let max_dimension = screen.width().min(screen.height())
            * (0.16 + seed_noise(seed * 2.13) * 0.13);
        let aspect = image.aspect_ratio.clamp(0.48, 2.08);
        let (width, height) = if aspect >= 1.0 {
            (max_dimension, max_dimension / aspect)
        } else {
            (max_dimension * aspect, max_dimension)
        };
        let max_x = (screen.width() - width - 18.0).max(0.0);
        let max_y = (screen.height() - height - 46.0).max(0.0);
        let x = screen.left() + 9.0 + seed_noise(seed * 3.17 + 1.0) * max_x;
        let y = screen.top() + 18.0 + seed_noise(seed * 4.31 + 9.0) * max_y;
        let rect = egui::Rect::from_min_size(
            egui::pos2(x, y),
            egui::vec2(width.max(44.0), height.max(44.0)),
        );
        let alpha = (142.0 + pulse * 106.0) as u8;

        painter.rect_filled(
            rect.expand(4.0),
            3.0,
            egui::Color32::from_rgba_unmultiplied(4, 8, 14, (alpha as f32 * 0.48) as u8),
        );
        painter.image(
            image.texture.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::from_white_alpha(alpha),
        );
        painter.rect_stroke(
            rect,
            1.0,
            egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgba_unmultiplied(204, 74, 91, alpha),
            ),
            egui::StrokeKind::Inside,
        );

        // Horizontal channel tears and scan slices make each real image feel
        // like a briefly recovered frame rather than a normal photo viewer.
        for slice in 0..5 {
            let slice_seed = seed * 8.17 + slice as f32 * 3.7;
            let stripe_y = rect.top() + seed_noise(slice_seed) * rect.height();
            let shift = (time * 23.0 + slice as f32 * 2.1).sin() * 12.0;
            let stripe_width = rect.width() * (0.30 + seed_noise(slice_seed * 1.3) * 0.70);
            let stripe = egui::Rect::from_min_size(
                egui::pos2(rect.left() + shift, stripe_y),
                egui::vec2(stripe_width, if slice % 2 == 0 { 2.0 } else { 1.0 }),
            );
            let color = if slice % 2 == 0 {
                egui::Color32::from_rgba_unmultiplied(219, 58, 82, (alpha as f32 * 0.56) as u8)
            } else {
                egui::Color32::from_rgba_unmultiplied(67, 205, 225, (alpha as f32 * 0.42) as u8)
            };
            painter.rect_filled(stripe, 0.0, color);
        }

        painter.text(
            egui::pos2(rect.center().x, rect.bottom() + 9.0),
            egui::Align2::CENTER_CENTER,
            format!("RECOVERED FRAME // {:02}", index + 1),
            egui::FontId::monospace(5.8),
            egui::Color32::from_rgb(151, 129, 137),
        );
    }
}
