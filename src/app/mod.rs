pub mod borderless;
pub mod discord_rpc;
pub mod end_sequence;
pub mod game_2048;
#[cfg(target_os = "windows")]
pub mod haircut_video;
pub mod hack_archive;
pub mod menu;
pub mod nexus_os;
pub mod player;
pub mod tag;
pub mod transitions;

use crate::animations::AnimationKind;
use crate::engine::{Animation, Frame};
use eframe::egui;
use std::time::Instant;
use self::discord_rpc::DiscordPresence;

// Rendering defaults for the environment player. These keep the animation
// smooth without asking the simulation to do excessive work every frame.
const PLAYER_FPS_LIMIT: u32 = 144;
const PLAYER_ANIMATION_QUALITY: f32 = 1.0;
const PLAYER_CELL_SIZE: f32 = 16.0;
const PLAYER_GLOW_LAYERS: usize = 4;
const PLAYER_GLOW_SCALE: f32 = 1.0;
const PLAYER_COLOR_SCALE: f32 = 1.0;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Player,
    Game2048,
    HackArchive,
    Interruption,
    EndSequence,
    NexusOs,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InterruptionPhase {
    Glitch,
    BlackPause,
    Vhs,
    FinalSting,
}

pub struct Visualizer {
    screen: Screen,
    pending_screen: Option<Screen>,

    selected: Option<AnimationKind>,
    animation: Option<Box<dyn Animation>>,
    frame: Frame,
    live_preview: menu::LivePreview,
    live_preview_enabled: bool,

    last_update: Instant,
    accumulator: f32,

    fullscreen: bool,
    ui_scale: f32,

    always_on_top: bool,
    borderless: bool,
    borderless_window: borderless::BorderlessWindow,
    window_level_initialized: bool,
    discord_rpc_enabled: bool,
    carmine_eye_gpu_enabled: bool,
    discord_rpc: DiscordPresence,
    game_2048: game_2048::Game2048,
    matrix_hack_unlocked: bool,
    matrix_hack_seen: bool,
    origin_knowledge_record_unlocked: bool,
    cityfall_record_unlocked: bool,
    hollow_record_unlocked: bool,
    interruption_record_unlocked: bool,
    singularity_record_unlocked: bool,
    nexus_os: nexus_os::NexusOs,
    nexus_os_unlocked: bool,
    nexus_os_icon_seen: bool,
    nexus_os_previous_fullscreen: bool,
    nexus_os_fullscreen_pending: bool,

    interruption_phase: InterruptionPhase,
    interruption_elapsed: f32,
    interruption_glitch_duration: f32,
    interruption_message_index: usize,
    end_sequence: end_sequence::EndSequence,

    transition: f32,
    transition_active: bool,
    glyph_transition: bool,

    audio: Option<crate::audio::AudioEngine>,

    #[cfg(target_os = "windows")]
    haircut_video: Option<haircut_video::HaircutVideo>,

    #[cfg(target_os = "windows")]
    update_check_receiver: std::sync::mpsc::Receiver<Result<Option<crate::updater::UpdateInfo>, String>>,
    #[cfg(target_os = "windows")]
    update_available: Option<crate::updater::UpdateInfo>,
    #[cfg(target_os = "windows")]
    update_check_complete: bool,
    #[cfg(target_os = "windows")]
    update_dismissed: bool,
    #[cfg(target_os = "windows")]
    update_downloading: bool,
    #[cfg(target_os = "windows")]
    update_download_receiver: Option<std::sync::mpsc::Receiver<Result<crate::updater::PreparedUpdate, String>>>,
    #[cfg(target_os = "windows")]
    update_error: Option<String>,
    #[cfg(target_os = "windows")]
    update_install_requested: bool,
}

impl Visualizer {
    pub fn new() -> Self {
        let saved_settings = crate::settings::load();
        // The YES ending creates the recovery shell on the next launch only.
        // Once exit.bat has returned the player to the library, future boots
        // stay in the library until the nexusOS desktop shortcut is selected.
        let nexus_os_should_boot =
            saved_settings.end_sequence_completed && !saved_settings.nexus_os_unlocked;
        let discord_rpc_enabled = !cfg!(target_os = "android") && saved_settings.discord_rpc_enabled;
        let discord_rpc = DiscordPresence::new(discord_rpc_enabled);
        if nexus_os_should_boot {
            discord_rpc.set_activity(
                "Booting nexusOS Recovery Edition",
                "Recovering instance 02 / Observer present",
            );
        } else {
            discord_rpc.set_activity(
                "Browsing the NEXUS library",
                "Choosing an ambient environment",
            );
        }
        let mut nexus_os = nexus_os::NexusOs::new(saved_settings.nexus_os_lore_progress);
        if nexus_os_should_boot {
            nexus_os.start_boot();
        }

        #[cfg(target_os = "windows")]
        let update_check_receiver = {
            let (sender, receiver) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let result = crate::updater::check_for_update();
                let _ = sender.send(result);
            });
            receiver
        };

        Self {
            screen: if nexus_os_should_boot { Screen::NexusOs } else { Screen::Menu },
            pending_screen: None,

            selected: None,
            animation: None,
            frame: Vec::new(),
            live_preview: menu::LivePreview::default(),
            live_preview_enabled: saved_settings.live_preview_enabled,

            last_update: Instant::now(),
            accumulator: 0.0,

            fullscreen: false,
            ui_scale: saved_settings.ui_scale,

            always_on_top: saved_settings.always_on_top,
            borderless: saved_settings.borderless,
            borderless_window: borderless::BorderlessWindow::default(),
            window_level_initialized: false,
            discord_rpc_enabled,
            carmine_eye_gpu_enabled: saved_settings.carmine_eye_gpu_enabled,
            discord_rpc,
            game_2048: game_2048::Game2048::new(),
            matrix_hack_unlocked: saved_settings.matrix_hack_unlocked,
            matrix_hack_seen: saved_settings.matrix_hack_seen,
            origin_knowledge_record_unlocked: saved_settings.archive_origin_knowledge_unlocked,
            cityfall_record_unlocked: saved_settings.archive_cityfall_record_unlocked,
            hollow_record_unlocked: saved_settings.archive_hollow_record_unlocked,
            interruption_record_unlocked: saved_settings.archive_interruption_record_unlocked,
            singularity_record_unlocked: saved_settings.archive_singularity_record_unlocked,
            nexus_os,
            nexus_os_unlocked: saved_settings.nexus_os_unlocked,
            nexus_os_icon_seen: saved_settings.nexus_os_icon_seen,
            nexus_os_previous_fullscreen: false,
            nexus_os_fullscreen_pending: nexus_os_should_boot,

            interruption_phase: InterruptionPhase::Glitch,
            interruption_elapsed: 0.0,
            interruption_glitch_duration: 0.0,
            interruption_message_index: 0,
            end_sequence: end_sequence::EndSequence::default(),

            transition: 0.0,
            transition_active: false,
            glyph_transition: false,

            audio: match crate::audio::AudioEngine::new() {
                Ok(audio) => Some(audio),
                Err(error) => {
                    eprintln!("Audio initialization failed: {error}");
                    None
                }
            },
            #[cfg(target_os = "windows")]
            haircut_video: None,
            #[cfg(target_os = "windows")]
            update_check_receiver,
            #[cfg(target_os = "windows")]
            update_available: None,
            #[cfg(target_os = "windows")]
            update_check_complete: false,
            #[cfg(target_os = "windows")]
            update_dismissed: false,
            #[cfg(target_os = "windows")]
            update_downloading: false,
            #[cfg(target_os = "windows")]
            update_download_receiver: None,
            #[cfg(target_os = "windows")]
            update_error: None,
            #[cfg(target_os = "windows")]
            update_install_requested: false,
        }
    }

    #[cfg(target_os = "windows")]
    fn start_update_download(&mut self, info: crate::updater::UpdateInfo) {
        let (sender, receiver) = std::sync::mpsc::channel();
        self.update_download_receiver = Some(receiver);
        self.update_downloading = true;
        self.update_error = None;
        std::thread::spawn(move || {
            let result = crate::updater::prepare_update(&info);
            let _ = sender.send(result);
        });
    }

    #[cfg(target_os = "windows")]
    fn poll_update_messages(&mut self, ctx: &egui::Context) {
        if !self.update_check_complete {
            match self.update_check_receiver.try_recv() {
                Ok(Ok(Some(info))) => {
                    self.update_available = Some(info);
                    self.update_check_complete = true;
                }
                Ok(Ok(None)) => self.update_check_complete = true,
                Ok(Err(error)) => {
                    eprintln!("NEXUS update check: {error}");
                    self.update_check_complete = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(350));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.update_check_complete = true,
            }
        }

        let mut finished_result = None;
        if let Some(receiver) = &self.update_download_receiver {
            match receiver.try_recv() {
                Ok(result) => finished_result = Some(result),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    finished_result = Some(Err("The update download worker stopped unexpectedly.".to_owned()));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(180));
                }
            }
        }
        if let Some(result) = finished_result {
            self.update_download_receiver = None;
            self.update_downloading = false;
            match result {
                Ok(prepared) => match crate::updater::launch_apply_script(prepared, std::process::id()) {
                    Ok(()) => self.update_install_requested = true,
                    Err(error) => self.update_error = Some(error),
                },
                Err(error) => self.update_error = Some(error),
            }
        }
        if self.update_install_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    #[cfg(target_os = "windows")]
    fn show_update_dialog(&mut self, ctx: &egui::Context) {
        let Some(info) = self.update_available.clone() else { return; };
        if self.update_dismissed { return; }
        let downloading = self.update_downloading;
        let update_error = self.update_error.clone();
        let current_version = env!("CARGO_PKG_VERSION");
        let mut install_requested = false;
        let mut dismiss_requested = false;
        egui::Window::new("NEXUS UPDATE AVAILABLE")
            .id(egui::Id::new("nexus_update_dialog"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_width(330.0);
                ui.label(egui::RichText::new(format!("NEXUS {} is available", info.version)).strong().size(16.0));
                ui.label(format!("Installed version: {current_version}"));
                ui.add_space(6.0);
                ui.label("A newer release is ready. Your settings, unlocked secrets and local archive progress are stored separately and will be kept.");
                if !info.notes.trim().is_empty() {
                    ui.add_space(5.0);
                    let notes = info.notes.lines().take(4).collect::<Vec<_>>().join("\n");
                    ui.label(egui::RichText::new(notes).weak().size(11.0));
                }
                ui.add_space(10.0);
                if info.asset.is_some() {
                    if downloading {
                        ui.horizontal(|ui| { ui.spinner(); ui.label("Downloading and verifying the Windows update…"); });
                    } else if ui.add_sized([ui.available_width(), 34.0], egui::Button::new("DOWNLOAD & INSTALL")).clicked() {
                        install_requested = true;
                    }
                } else {
                    ui.label("Automatic installation is not available for this release yet.");
                    ui.label("The Windows update package has not been published. Please check again later.");
                }
                if let Some(error) = &update_error {
                    ui.add_space(6.0);
                    ui.colored_label(egui::Color32::from_rgb(240, 115, 105), error.as_str());
                }
                ui.add_space(6.0);
                if !downloading && ui.button("LATER").clicked() { dismiss_requested = true; }
            });
        if install_requested { self.start_update_download(info); }
        if dismiss_requested { self.update_dismissed = true; }
        if self.update_downloading {
            ctx.request_repaint_after(std::time::Duration::from_millis(180));
        }
    }

    fn start_transition(&mut self, destination: Screen) {
        self.glyph_transition = destination == Screen::Player || self.screen == Screen::Player;
        self.pending_screen = Some(destination);
        self.transition = 0.0;
        self.transition_active = true;
    }

    fn update_discord_presence(&self) {
        match self.screen {
            Screen::Menu => self.discord_rpc.set_activity(
                "Browsing the NEXUS library",
                "Choosing an ambient environment",
            ),
            Screen::Player => {
                if let Some(kind) = self.selected {
                    self.discord_rpc.set_activity(
                        format!("Exploring {}", kind.name()),
                        "Viewing an ambient environment",
                    );
                }
            }
            Screen::Game2048 => self.discord_rpc.set_activity(
                "Playing NEXUS 2048",
                "Trying to reach the 8192 final frontier",
            ),
            Screen::HackArchive => self.discord_rpc.set_activity(
                "Accessing the NEXUS restricted archive",
                "Inspecting redacted records",
            ),
            Screen::Interruption => self.discord_rpc.set_activity(
                "Receiving an unknown transmission",
                "Signal source unavailable",
            ),
            Screen::EndSequence => self.discord_rpc.set_activity(
                "The archive has reached its final state",
                "Observer authorization accepted",
            ),
            Screen::NexusOs => self.discord_rpc.set_activity(
                "Running nexusOS Recovery Edition",
                "Recovering instance 02 / Observer present",
            ),
        }
    }

    fn launch(&mut self, kind: AnimationKind) {
        #[cfg(target_os = "windows")]
        {
            // Roll exactly once per Fairy Fountain launch. The clip is started
            // lazily after the entry transition so none of its runtime is lost.
            self.haircut_video = if kind == AnimationKind::FairyFountain {
                haircut_video::HaircutVideo::roll()
            } else {
                None
            };
        }

        let animation = kind.create();
        let music_override = animation.music_path_override();
        self.animation = Some(animation);
        self.selected = Some(kind);
        self.frame.clear();

        self.last_update = Instant::now();
        self.accumulator = 0.0;

        let folder = match kind {
            AnimationKind::TheLongHour => None,
            AnimationKind::Matrix => Some("matrix"),
            AnimationKind::Fire => Some("fire"),
            AnimationKind::Waves => Some("waves"),
            AnimationKind::Plasma => Some("plasma"),
            AnimationKind::Christmas => Some("christmas"),
            AnimationKind::Aurora => Some("aurora"),
            AnimationKind::Nebula => Some("nebula"),
            AnimationKind::Starfall => Some("starfall"),
            AnimationKind::Hollow => Some("hollow"),
            AnimationKind::Singularity => Some("singularity"),
            AnimationKind::Solstice => Some("solstice"),
            AnimationKind::Abyss => Some("abyss"),
            AnimationKind::Metropolis => Some("metropolis"),
            AnimationKind::Cloudspire => Some("cloudspire"),
            AnimationKind::Pressure => Some("pressure"),
            AnimationKind::Paleoreef => Some("paleoreef"),
            AnimationKind::Tempest => Some("tempest"),
            AnimationKind::Reach => Some("reach"),
            AnimationKind::Bloom => Some("bloom"),
            AnimationKind::Yokai => Some("yokai"),
            AnimationKind::Rooftops => Some("rooftops"),
            AnimationKind::Amethyst => Some("amethyst"),
            AnimationKind::TrainStation => Some("train_station"),
            AnimationKind::Balatro => Some("balatro"),
            // Reuse the celestial Starfall score for the secret Origin world.
            AnimationKind::Origin => Some("starfall"),
            AnimationKind::Eclipse => Some("eclipse"),
            AnimationKind::Cityfall => Some("cityfall"),
            AnimationKind::Fallout => Some("fallout"),
            AnimationKind::DeadChannel => Some("dead_channel"),
            AnimationKind::Flood => Some("flood"),
            AnimationKind::CarmineEye => Some("carmine_eye"),
            AnimationKind::Rainline => Some("rainline"),
            AnimationKind::SunkenCathedral => Some("sunken_cathedral"),
            AnimationKind::Emberfall => Some("emberfall"),
            AnimationKind::LiminalArchive => Some("liminal_archive"),
            AnimationKind::MilkyWay => Some("milky_way"),
            AnimationKind::Ton618 => Some("ton618"),
            AnimationKind::FairyFountain => Some("fairy_fountain"),
        };

        if let Some(audio) = &mut self.audio {
            if let Some(folder) = folder {
                let default_path = format!("assets/music/{folder}/{folder}.ogg");
                let path = music_override.unwrap_or(default_path.as_str());
                if let Err(error) = audio.play(path) {
                    eprintln!("Could not play {path}: {error}");
                    if music_override.is_some() {
                        if let Err(fallback_error) = audio.play(&default_path) {
                            eprintln!("Could not play fallback music: {fallback_error}");
                        }
                    }
                }
            } else {
                audio.stop();
            }
        }

        self.start_transition(Screen::Player);
    }
}

fn show_interruption_screen(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    frozen_frame: &Frame,
    phase: InterruptionPhase,
    message_index: usize,
    elapsed: f32,
) {
    let screen = ui.max_rect();
    let painter = ui.painter_at(screen);

    match phase {
        InterruptionPhase::Glitch => {
            // The camera effectively locks onto Platform 3's display. Everything
            // outside that small area drops to black; the display and a little
            // of the surrounding pillar/roof remain visible in monochrome.
            painter.rect_filled(screen, 0.0, egui::Color32::BLACK);

            let focus_rect = egui::Rect::from_min_max(
                egui::pos2(
                    screen.left() + screen.width() * 0.665,
                    screen.top() + screen.height() * 0.125,
                ),
                egui::pos2(
                    (screen.left() + screen.width() * 1.005).min(screen.right()),
                    screen.top() + screen.height() * 0.392,
                ),
            );

            let height = frozen_frame.len();
            let width = frozen_frame.first().map_or(0, |row| row.len());
            if width > 0 && height > 0 {
                let font = egui::FontId::monospace(PLAYER_CELL_SIZE);
                let (cell_w, cell_h) = ctx.fonts_mut(|fonts| {
                    (fonts.glyph_width(&font, 'W'), fonts.row_height(&font))
                });

                // A 90Hz visual clock makes the distortions snap rather than
                // glide. Several adjacent ticks deliberately reuse the same
                // visual seed, producing tiny frozen micro-frames.
                let frame_tick = (elapsed * 90.0).floor() as i32;
                let cycle = frame_tick.rem_euclid(19);
                let visual_tick = if (9..=11).contains(&cycle) {
                    frame_tick - (cycle - 8)
                } else {
                    frame_tick
                };
                let seed = visual_tick as f32;
                let noise = |value: f32| -> f32 {
                    let raw = (value.sin() * 43_758.547).fract();
                    if raw < 0.0 { raw + 1.0 } else { raw }
                };

                // Draw only the clock-side crop, using luminance for a hard
                // black-and-white security-camera look.
                let focus_painter = ui.painter_at(focus_rect);
                let global_jitter_x = (noise(seed * 1.71 + 2.0) - 0.5) * 7.0;
                let global_jitter_y = (noise(seed * 1.37 + 8.0) - 0.5) * 2.0;
                let contrast = 1.12 + noise(seed * 0.73 + 19.0) * 0.46;

                for (y, row) in frozen_frame.iter().enumerate() {
                    let base_y = screen.top() + y as f32 * cell_h;
                    if base_y > focus_rect.bottom() || base_y + cell_h < focus_rect.top() {
                        continue;
                    }

                    // Independent row offsets create fast horizontal tape tears.
                    let row_noise = noise(y as f32 * 4.13 + seed * 1.91);
                    let row_offset = if row_noise > 0.79 {
                        (noise(y as f32 * 9.7 + seed * 2.63) - 0.5) * 17.0
                    } else {
                        0.0
                    };

                    for (x, cell) in row.iter().enumerate() {
                        let Some(cell) = cell else { continue };
                        let px = screen.left() + x as f32 * cell_w
                            + global_jitter_x + row_offset;
                        let py = base_y + global_jitter_y;
                        if px + cell_w < focus_rect.left()
                            || px > focus_rect.right()
                            || py + cell_h < focus_rect.top()
                            || py > focus_rect.bottom()
                        {
                            continue;
                        }

                        let [red, green, blue] = cell.color;
                        let luminance = red as f32 * 0.2126
                            + green as f32 * 0.7152
                            + blue as f32 * 0.0722;
                        let gray = ((luminance - 92.0) * contrast + 138.0)
                            .clamp(0.0, 255.0) as u8;
                        focus_painter.text(
                            egui::pos2(px, py),
                            egui::Align2::LEFT_TOP,
                            cell.character,
                            font.clone(),
                            egui::Color32::from_gray(gray),
                        );
                    }
                }

                // Thick, high-speed monochrome tearing stays constrained to
                // the Platform 3 screen and the immediate space around it.
                let tear_count = 4 + (noise(seed * 2.11 + 31.0) * 7.0) as usize;
                for index in 0..tear_count {
                    let n = index as f32;
                    let y_mix = noise(seed * 3.17 + n * 11.3 + 5.0);
                    let y = focus_rect.top() + y_mix * focus_rect.height();
                    let band_h = 1.0 + noise(seed * 5.71 + n * 7.9) * 5.0;
                    let shift = (noise(seed * 7.13 + n * 13.1) - 0.5) * 28.0;
                    let inset = noise(seed * 4.37 + n * 3.2) * focus_rect.width() * 0.12;
                    let left = focus_rect.left() + inset + shift;
                    let right = (left + focus_rect.width() * (0.42 + noise(n + seed) * 0.58))
                        .min(focus_rect.right());
                    let gray = if index % 3 == 0 { 245 } else if index % 3 == 1 { 24 } else { 174 };
                    let alpha = if index % 4 == 0 { 145 } else { 68 };
                    if right > left {
                        focus_painter.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(left.max(focus_rect.left()), y),
                                egui::vec2(right - left.max(focus_rect.left()), band_h),
                            ),
                            0.0,
                            egui::Color32::from_rgba_unmultiplied(gray, gray, gray, alpha),
                        );
                    }
                }

                // CRT scanlines and a subtle vignette around the locked-on panel.
                for y in (0..(focus_rect.height() as usize)).step_by(3) {
                    let py = focus_rect.top() + y as f32;
                    focus_painter.line_segment(
                        [egui::pos2(focus_rect.left(), py), egui::pos2(focus_rect.right(), py)],
                        egui::Stroke::new(1.0_f32, egui::Color32::from_black_alpha(76)),
                    );
                }
                focus_painter.rect_stroke(
                    focus_rect.shrink(1.0),
                    0.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_gray(92)),
                    egui::StrokeKind::Inside,
                );

                // Brief sync-loss dips: only the focused CRT darkens, never the
                // entire app window. The reused seed gives the requested pause.
                if cycle == 5 || cycle == 6 || cycle == 15 {
                    focus_painter.rect_filled(
                        focus_rect,
                        0.0,
                        egui::Color32::from_black_alpha(if cycle == 15 { 96 } else { 54 }),
                    );
                }
            }
        }
        InterruptionPhase::BlackPause | InterruptionPhase::FinalSting => {
            painter.rect_filled(screen, 0.0, egui::Color32::BLACK);
        }
        InterruptionPhase::Vhs => {
            painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(3, 4, 5));
            let t = ctx.input(|input| input.time) as f32;

            // Low-contrast scanlines and sparse noise: enough to read as VHS, not a busy overlay.
            for y in (0..(screen.height() as usize)).step_by(5) {
                let py = screen.top() + y as f32;
                painter.line_segment(
                    [egui::pos2(screen.left(), py), egui::pos2(screen.right(), py)],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_black_alpha(48)),
                );
            }
            for index in 0..54 {
                let seed = index as f32 * 2.117 + t * 0.73;
                let x = screen.left() + (seed.sin() * 0.5 + 0.5) * screen.width();
                let y = screen.top() + ((seed * 1.73).cos() * 0.5 + 0.5) * screen.height();
                let w = 1.0 + (seed.cos().abs() * 3.0);
                painter.rect_filled(
                    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, 1.0)),
                    0.0,
                    egui::Color32::from_white_alpha(13),
                );
            }
            let tracking_y = screen.top() + ((t * 0.21).fract()) * screen.height();
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(screen.left(), tracking_y),
                    egui::vec2(screen.width(), 2.0),
                ),
                0.0,
                egui::Color32::from_white_alpha(17),
            );

            const MESSAGES: [&str; 4] = [
                "why are you searching for an end?",
                "it's just a visualizer after all.",
                "don't even try to search in the archives anymore.",
                "there's no point. It's useless.",
            ];
            let message = MESSAGES[message_index.min(MESSAGES.len() - 1)];
            let flicker = 0.88 + 0.12 * (t * 8.3).sin().abs();
            let x_jitter = ((t * 13.0).sin() * 1.6).round();
            let y_jitter = ((t * 9.0).cos() * 0.8).round();
            let center = screen.center() + egui::vec2(x_jitter, y_jitter);
            let text_color = egui::Color32::from_rgba_unmultiplied(
                220,
                224,
                222,
                (flicker * 245.0) as u8,
            );
            painter.text(
                center + egui::vec2(1.8, 0.0),
                egui::Align2::CENTER_CENTER,
                message,
                egui::FontId::monospace(if message.len() > 44 { 15.0 } else { 18.0 }),
                egui::Color32::from_rgba_unmultiplied(120, 35, 45, 80),
            );
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                message,
                egui::FontId::monospace(if message.len() > 44 { 15.0 } else { 18.0 }),
                text_color,
            );
            painter.text(
                egui::pos2(screen.center().x, screen.bottom() - 34.0),
                egui::Align2::CENTER_CENTER,
                " ",
                egui::FontId::monospace(8.0),
                egui::Color32::from_white_alpha(30),
            );
        }
    }

    ctx.request_repaint_after(std::time::Duration::from_millis(if phase == InterruptionPhase::Glitch { 8 } else { 16 }));
}

impl eframe::App for Visualizer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "windows")]
        self.poll_update_messages(ctx);
        ctx.set_zoom_factor(self.ui_scale.clamp(0.70, 1.15));

        // The recovery shell opens as a dedicated fullscreen environment, but
        // the player can still use F11 to temporarily return to windowed mode.
        if self.nexus_os_fullscreen_pending && self.screen == Screen::NexusOs {
            self.nexus_os_previous_fullscreen = self.fullscreen;
            self.fullscreen = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            self.nexus_os_fullscreen_pending = false;
        }

        // Emergency toggle: Ctrl+Shift+B always switches borderless mode,
        // even if the custom title controls are difficult to reach.
        #[cfg(not(target_os = "android"))]
        if ctx.input(|input| {
            input.modifiers.ctrl
                && input.modifiers.shift
                && input.key_pressed(egui::Key::B)
        }) {
            self.borderless = !self.borderless;
            crate::settings::set_borderless(self.borderless);
        }

        #[cfg(not(target_os = "android"))]
        {
            self.borderless_window.sync(
                ctx,
                _frame,
                self.borderless,
                self.borderless && !self.fullscreen,
            );
        }

        #[cfg(not(target_os = "android"))]
        if !self.window_level_initialized {
            let level = if self.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            self.window_level_initialized = true;
        }

        let animation_blocks_escape = self.screen == Screen::EndSequence
            || self.animation
                .as_ref()
                .map(|animation| animation.blocks_escape())
                .unwrap_or(false);

        if !cfg!(target_os = "android")
            && !animation_blocks_escape
            && ctx.input(|i| i.key_pressed(egui::Key::F11))
        {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }

        if matches!(self.screen, Screen::Player | Screen::Game2048)
            && !self.transition_active
            && !animation_blocks_escape
            && ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::BrowserBack))
        {
            if self.screen == Screen::Game2048 {
                if let Some(audio) = &mut self.audio {
                    audio.stop_2048_music();
                }
            }
            self.start_transition(Screen::Menu);
        }

        let now = Instant::now();
        let delta = now.duration_since(self.last_update).as_secs_f32();
        self.last_update = now;
        self.accumulator += delta.min(0.1);

        // The scripted sequence owns the screen and input until it completes.
        // ESC is intentionally not handled for Screen::Interruption.
        if self.screen == Screen::Interruption {
            self.interruption_elapsed += delta.max(0.0);
            match self.interruption_phase {
                InterruptionPhase::Glitch if self.interruption_elapsed >= self.interruption_glitch_duration => {
                    if let Some(audio) = &mut self.audio {
                        audio.stop_cinematic_immediate();
                    }
                    self.interruption_phase = InterruptionPhase::BlackPause;
                    self.interruption_elapsed = 0.0;
                }
                InterruptionPhase::BlackPause if self.interruption_elapsed >= 1.5 => {
                    if let Some(audio) = &mut self.audio {
                        audio.play_interruption_static_loop();
                    }
                    self.interruption_phase = InterruptionPhase::Vhs;
                    self.interruption_elapsed = 0.0;
                }
                InterruptionPhase::FinalSting if self.interruption_elapsed >= 1.5 => {
                    if let Some(audio) = &mut self.audio {
                        audio.stop_cinematic_immediate();
                        audio.stop();
                        audio.stop_2048_music();
                    }
                    if !self.interruption_record_unlocked {
                        crate::settings::unlock_interruption_record();
                        self.interruption_record_unlocked = true;
                    }
                    self.screen = Screen::Menu;
                    self.animation = None;
                    self.frame.clear();
                    self.accumulator = 0.0;
                    self.update_discord_presence();
                }
                _ => {}
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        if self.transition_active {
            let previous = self.transition;
            self.transition = (self.transition + delta / 0.8).min(1.0);

            if previous < 0.5 && self.transition >= 0.5 {
                if let Some(destination) = self.pending_screen.take() {
                    self.screen = destination;
                    self.update_discord_presence();
                    if destination == Screen::Menu {
                        self.animation = None;
                        #[cfg(target_os = "windows")]
                        {
                            self.haircut_video = None;
                        }
                        if let Some(audio) = &mut self.audio {
                            audio.stop();
                            audio.stop_2048_music();
                        }
                    }
                }
            }

            if self.transition >= 1.0 {
                self.transition_active = false;
                self.transition = 0.0;
                self.glyph_transition = false;
            }
            ctx.request_repaint();
        }

        let mut game_back_requested = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(5, 8, 14)))
            .show(ctx, |ui| {
                #[cfg(target_os = "android")]
                ui.add_space(24.0);

                if self.borderless && !self.fullscreen && self.screen != Screen::Interruption && self.screen != Screen::EndSequence
                    && self.screen != Screen::NexusOs
                    && !animation_blocks_escape
                    && !cfg!(target_os = "android")
                {
                    borderless::show_titlebar(ui, ctx);
                }

                #[cfg(target_os = "android")]
                let content_size = egui::vec2(
                    ui.available_width(),
                    (ui.available_height() - 60.0).max(0.0),
                );
                #[cfg(not(target_os = "android"))]
                let content_size = ui.available_size();
                ui.allocate_ui_with_layout(
                    content_size,
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| match self.screen {
                    Screen::Menu => {
                        let previous_pin_state = self.always_on_top;
                        let previous_borderless_state = self.borderless;
                        let previous_discord_rpc_state = self.discord_rpc_enabled;
                        if let Some(action) = menu::show(
                            ui,
                            self.audio.as_mut(),
                            &mut self.live_preview,
                            &mut self.live_preview_enabled,
                            &mut self.ui_scale,
                            &mut self.always_on_top,
                            &mut self.borderless,
                            &mut self.discord_rpc_enabled,
                            &mut self.carmine_eye_gpu_enabled,
                            self.matrix_hack_unlocked,
                            self.matrix_hack_unlocked && !self.matrix_hack_seen,
                            false,
                        ) {
                            match action {
                                menu::MenuAction::Launch(kind) => self.launch(kind),
                                menu::MenuAction::Open2048 => {
                                    self.start_transition(Screen::Game2048);
                                }
                                menu::MenuAction::StartEndSequence => {
                                    self.end_sequence.start(ctx.input(|input| input.time));
                                    if let Some(audio) = &mut self.audio {
                                        audio.stop();
                                        audio.stop_cinematic_immediate();
                                    }
                                    self.screen = Screen::EndSequence;
                                    self.update_discord_presence();
                                }
                                menu::MenuAction::OpenHackArchive => {
                                    self.matrix_hack_seen = true;
                                    crate::settings::set_matrix_hack_seen(true);
                                    if let Some(audio) = &mut self.audio {
                                        if let Err(error) = audio.play("assets/music/archive/archive.ogg") {
                                            eprintln!("Could not play archive soundtrack: {error}");
                                        }
                                    }
                                    self.start_transition(Screen::HackArchive);
                                }
                            }
                        }

                        if self.always_on_top != previous_pin_state {
                            #[cfg(not(target_os = "android"))]
                            {
                                let level = if self.always_on_top {
                                    egui::WindowLevel::AlwaysOnTop
                                } else {
                                    egui::WindowLevel::Normal
                                };
                                ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                            }
                            crate::settings::set_always_on_top(self.always_on_top);
                        }

                        if self.borderless != previous_borderless_state {
                            crate::settings::set_borderless(self.borderless);
                        }

                        if self.discord_rpc_enabled != previous_discord_rpc_state {
                            #[cfg(not(target_os = "android"))]
                            {
                                crate::settings::set_discord_rpc_enabled(self.discord_rpc_enabled);
                                self.discord_rpc.set_enabled(self.discord_rpc_enabled);
                                if self.discord_rpc_enabled {
                                    self.update_discord_presence();
                                }
                            }
                            #[cfg(target_os = "android")]
                            {
                                self.discord_rpc_enabled = false;
                                crate::settings::set_discord_rpc_enabled(false);
                            }
                        }

                        if self.nexus_os_unlocked {
                            let (clicked, first_notice) = nexus_os::show_library_return_icon(
                                ui,
                                ctx,
                                !self.nexus_os_icon_seen,
                            );
                            if first_notice {
                                self.nexus_os_icon_seen = true;
                                crate::settings::mark_nexus_os_icon_seen();
                            }
                            if clicked {
                                self.nexus_os_icon_seen = true;
                                crate::settings::mark_nexus_os_icon_seen();
                                self.nexus_os_previous_fullscreen = self.fullscreen;
                                self.fullscreen = true;
                                self.nexus_os_fullscreen_pending = false;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                                self.nexus_os.start_boot();
                                if let Some(audio) = &mut self.audio {
                                    audio.play_os_sound("Windows XP Restore.wav");
                                }
                                self.start_transition(Screen::NexusOs);
                            }
                        }
                    }
                    Screen::Player => {
                        let eye_detail = self.selected == Some(AnimationKind::CarmineEye);
                        let fine_ascii_grid = eye_detail
                            || self.selected == Some(AnimationKind::MilkyWay)
                            || self.selected == Some(AnimationKind::LiminalArchive);
                        // On Windows, the rare clip replaces Fairy Fountain as
                        // the Player scene. Start it at the exact same hand-off
                        // point as the normal environment, while the shutter is
                        // opening, rather than waiting for the transition to end.
                        #[cfg(target_os = "windows")]
                        let haircut_video_active = self.haircut_video.is_some();
                        #[cfg(not(target_os = "windows"))]
                        let haircut_video_active = false;

                        #[cfg(target_os = "windows")]
                        {
                            let finished = self.haircut_video.as_mut()
                                .is_some_and(|video| video.show(ui, ctx));
                            if finished {
                                self.haircut_video = None;
                            }
                            // The hidden environment stays frozen and resumes
                            // from its initial state when the clip has ended.
                            if haircut_video_active {
                                self.accumulator = 0.0;
                            }
                        }

                        #[cfg(not(target_os = "android"))]
                        if !haircut_video_active {
                            player::show(
                                ui,
                                &mut self.animation,
                                &mut self.frame,
                                &mut self.accumulator,
                                if eye_detail { 120 } else { PLAYER_FPS_LIMIT },
                                PLAYER_ANIMATION_QUALITY,
                                if fine_ascii_grid { 9.5 } else { PLAYER_CELL_SIZE },
                                PLAYER_GLOW_LAYERS,
                                if eye_detail { 1.22 } else { PLAYER_GLOW_SCALE },
                                PLAYER_COLOR_SCALE,
                                self.carmine_eye_gpu_enabled,
                                _frame.wgpu_render_state(),
                            );
                        }
                        #[cfg(target_os = "android")]
                        player::show(
                            ui,
                            &mut self.animation,
                            &mut self.frame,
                            &mut self.accumulator,
                            if eye_detail { 72 } else { PLAYER_FPS_LIMIT },
                            PLAYER_ANIMATION_QUALITY,
                            if fine_ascii_grid { 9.5 } else { PLAYER_CELL_SIZE },
                            PLAYER_GLOW_LAYERS,
                            if eye_detail { 1.22 } else { PLAYER_GLOW_SCALE },
                            PLAYER_COLOR_SCALE,
                            self.carmine_eye_gpu_enabled,
                        );
                    }
                    Screen::HackArchive => {
                        if hack_archive::show(
                            ui,
                            self.origin_knowledge_record_unlocked,
                            self.cityfall_record_unlocked,
                            self.hollow_record_unlocked,
                            self.interruption_record_unlocked,
                            self.singularity_record_unlocked,
                        ) && !self.transition_active {
                            self.start_transition(Screen::Menu);
                        }
                    }
                    Screen::Interruption => {
                        show_interruption_screen(
                            ui,
                            ctx,
                            &self.frame,
                            self.interruption_phase,
                            self.interruption_message_index,
                            self.interruption_elapsed,
                        );
                    }
                    Screen::EndSequence => {
                        // Repaint the real library beneath the cinematic. This
                        // keeps every card and panel visible while the incoming
                        // core destroys the scene; the frozen mode blocks input.
                        let _ = ui.add_enabled_ui(false, |menu_ui| {
                            menu::show(
                                menu_ui,
                                None,
                                &mut self.live_preview,
                                &mut self.live_preview_enabled,
                                &mut self.ui_scale,
                                &mut self.always_on_top,
                                &mut self.borderless,
                                &mut self.discord_rpc_enabled,
                                &mut self.carmine_eye_gpu_enabled,
                                self.matrix_hack_unlocked,
                                self.matrix_hack_unlocked && !self.matrix_hack_seen,
                                true,
                            )
                        });
                        match self.end_sequence.show(
                            ui,
                            ctx,
                            ctx.input(|input| input.time),
                            self.audio.as_mut(),
                        ) {
                            end_sequence::Outcome::Running => {}
                            end_sequence::Outcome::Restore => {
                                self.screen = Screen::Menu;
                                self.update_discord_presence();
                            }
                            end_sequence::Outcome::Exit => {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    }
                    Screen::NexusOs => {
                        if self.nexus_os.show(ui, ctx, delta.min(0.1), self.audio.as_mut())
                            && !self.transition_active
                        {
                            if !self.nexus_os_unlocked {
                                crate::settings::unlock_nexus_os();
                                self.nexus_os_unlocked = true;
                            }
                            self.fullscreen = self.nexus_os_previous_fullscreen;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
                            self.start_transition(Screen::Menu);
                        }
                    }
                    Screen::Game2048 => {
                        let exiting_to_menu = self.transition_active
                            && self.pending_screen == Some(Screen::Menu);
                        let game_audio = if exiting_to_menu {
                            None
                        } else {
                            self.audio.as_mut()
                        };
                        game_back_requested = game_2048::show(
                            ui,
                            &mut self.game_2048,
                            game_audio,
                        );
                    }
                    },
                );
            });

        // The transparent edge/corner handles sit above the app content but
        // occupy only a few points along the outer border.
        if self.borderless && !self.fullscreen && self.screen != Screen::Interruption && self.screen != Screen::EndSequence
            && self.screen != Screen::NexusOs
            && !animation_blocks_escape
            && !cfg!(target_os = "android")
        {
            borderless::show_resize_handles(ctx);
        }

        if game_back_requested && !self.transition_active {
            self.start_transition(Screen::Menu);
        }

        if self.screen == Screen::Interruption
            && self.interruption_phase == InterruptionPhase::Vhs
            && ctx.input(|input| input.pointer.any_click())
        {
            if self.interruption_message_index < 3 {
                self.interruption_message_index += 1;
                self.interruption_elapsed = 0.0;
            } else {
                if let Some(audio) = &mut self.audio {
                    audio.stop_cinematic_immediate();
                    audio.play_random_music_sting();
                }
                self.interruption_phase = InterruptionPhase::FinalSting;
                self.interruption_elapsed = 0.0;
            }
        }

        if self.screen == Screen::Player {
            let (audio_stop_request, hack_unlock_request, origin_record_unlock_request, cityfall_record_unlock_request, hollow_record_unlock_request, singularity_record_unlock_request, midnight_sequence_request, music_request, exit_request) = self.animation
                .as_mut()
                .map(|animation| {
                    (
                        animation.take_audio_stop_request(),
                        animation.take_hack_unlock_request(),
                        animation.take_origin_knowledge_unlock_request(),
                        animation.take_cityfall_record_unlock_request(),
                        animation.take_hollow_record_unlock_request(),
                        animation.take_singularity_record_unlock_request(),
                        animation.take_midnight_sequence_request(),
                        animation.take_music_request(),
                        animation.take_exit_to_library(),
                    )
                })
                .unwrap_or((false, false, false, false, false, false, false, None, None));

            if audio_stop_request {
                if let Some(audio) = &mut self.audio {
                    // Hard-stop the environment music first, then play the
                    // glass impact on its independent one-shot audio bus.
                    audio.stop_immediate();
                }
            }

            if hack_unlock_request {
                if let Some(audio) = &mut self.audio {
                    audio.play_glassbreak();
                }
            }

            if hack_unlock_request && !self.matrix_hack_unlocked {
                crate::settings::unlock_matrix_archive();
                self.matrix_hack_unlocked = true;
                self.matrix_hack_seen = false;
            }

            if origin_record_unlock_request && !self.origin_knowledge_record_unlocked {
                crate::settings::unlock_origin_knowledge_record();
                self.origin_knowledge_record_unlocked = true;
            }

            if cityfall_record_unlock_request && !self.cityfall_record_unlocked {
                crate::settings::unlock_cityfall_record();
                self.cityfall_record_unlocked = true;
            }

            if hollow_record_unlock_request && !self.hollow_record_unlocked {
                crate::settings::unlock_hollow_record();
                self.hollow_record_unlocked = true;
            }

            if singularity_record_unlock_request && !self.singularity_record_unlocked {
                crate::settings::unlock_singularity_record();
                self.singularity_record_unlocked = true;
            }

            if midnight_sequence_request
                && self.selected == Some(AnimationKind::TrainStation)
                && (!self.interruption_record_unlocked
                    || crate::settings::load().train_station_midnight_glitch_enabled)
            {
                if let Some(audio) = &mut self.audio {
                    audio.stop_immediate();
                    self.interruption_glitch_duration = audio.play_interruption_glitch();
                } else {
                    self.interruption_glitch_duration = 3.5;
                }
                self.interruption_phase = InterruptionPhase::Glitch;
                self.interruption_elapsed = 0.0;
                self.interruption_message_index = 0;
                self.screen = Screen::Interruption;
                self.update_discord_presence();
            }

            if let Some(path) = music_request {
                if let Some(audio) = &mut self.audio {
                    if let Err(error) = audio.play(path) {
                        eprintln!("Could not play Origin knowledge track {path}: {error}");
                    }
                }
            }

            if let Some(revoke_unlock) = exit_request {
                if revoke_unlock {
                    game_2048::consume_origin_unlock();
                    self.game_2048.reset();
                }
                if !self.transition_active {
                    self.start_transition(Screen::Menu);
                }
            }

            let thunder_event = self.animation
                .as_mut()
                .map(|animation| animation.take_thunder_event())
                .unwrap_or(false);
            if thunder_event {
                if let Some(audio) = &mut self.audio {
                    audio.play_thunder();
                }
            }
        }

        if self.transition_active {
            let progress = self.transition.clamp(0.0, 1.0);
            let phase = if progress < 0.5 { progress * 2.0 } else { (1.0 - progress) * 2.0 };
            let coverage = phase * phase * (3.0 - 2.0 * phase);
            let screen = ctx.content_rect();
            let center_y = screen.center().y;
            let half_height = screen.height() * 0.5 * coverage;
            let top_edge = screen.top() + half_height;
            let bottom_edge = screen.bottom() - half_height;

            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("nexus_shutter"),
            ));
            let accent = if self.screen == Screen::HackArchive {
                egui::Color32::from_rgb(255, 55, 72)
            } else {
                match self.selected {
                    Some(AnimationKind::Matrix) => egui::Color32::from_rgb(65, 255, 145),
                    Some(AnimationKind::Fire) => egui::Color32::from_rgb(255, 145, 65),
                    Some(AnimationKind::Waves) => egui::Color32::from_rgb(65, 190, 255),
                    Some(AnimationKind::Plasma) => egui::Color32::from_rgb(190, 105, 255),
                    Some(AnimationKind::Christmas) => egui::Color32::from_rgb(100, 220, 180),
                    Some(AnimationKind::Aurora) => egui::Color32::from_rgb(90, 235, 190),
                    Some(AnimationKind::Nebula) => egui::Color32::from_rgb(185, 95, 255),
                    Some(AnimationKind::Starfall) => egui::Color32::from_rgb(105, 155, 255),
                    Some(AnimationKind::Hollow) => egui::Color32::from_rgb(117, 117, 139),
                    Some(AnimationKind::Singularity) => egui::Color32::from_rgb(245, 139, 5),
                    Some(AnimationKind::Solstice) => egui::Color32::from_rgb(255, 215, 0),
                    Some(AnimationKind::Abyss) => egui::Color32::from_rgb(88, 160, 247),
                    Some(AnimationKind::Metropolis) => egui::Color32::from_rgb(166, 166, 188),
                    Some(AnimationKind::Cloudspire) => egui::Color32::from_rgb(255, 205, 117),
                    Some(AnimationKind::Pressure) => egui::Color32::from_rgb(240, 35, 55),
                    Some(AnimationKind::Paleoreef) => egui::Color32::from_rgb(72, 196, 190),
                    Some(AnimationKind::Tempest) => egui::Color32::from_rgb(214, 180, 128),
                    Some(AnimationKind::Reach) => egui::Color32::from_rgb(255, 65, 65),
                    Some(AnimationKind::Bloom) => egui::Color32::from_rgb(201, 159, 227),
                    Some(AnimationKind::Yokai) => egui::Color32::from_rgb(181, 78, 120),
                    Some(AnimationKind::Rooftops) => egui::Color32::from_rgb(173, 151, 118),
                    Some(AnimationKind::Amethyst) => egui::Color32::from_rgb(170, 105, 225),
                    Some(AnimationKind::TrainStation) => egui::Color32::from_rgb(165, 185, 205),
                    Some(AnimationKind::Balatro) => egui::Color32::from_rgb(148, 67, 151),
                    Some(AnimationKind::Origin) => egui::Color32::from_rgb(255, 232, 190),
                    Some(AnimationKind::Eclipse) => egui::Color32::from_rgb(255, 66, 34),
                    Some(AnimationKind::Cityfall) => egui::Color32::from_rgb(255, 190, 122),
                    Some(AnimationKind::Fallout) => egui::Color32::from_rgb(135, 151, 94),
                    Some(AnimationKind::DeadChannel) => egui::Color32::from_rgb(205, 75, 84),
                    Some(AnimationKind::Flood) => egui::Color32::from_rgb(112, 190, 75),
                    Some(AnimationKind::CarmineEye) => egui::Color32::from_rgb(238, 65, 60),
                    Some(AnimationKind::Rainline) => egui::Color32::from_rgb(72, 184, 232),
                    Some(AnimationKind::SunkenCathedral) => egui::Color32::from_rgb(74, 190, 182),
                    Some(AnimationKind::Emberfall) => egui::Color32::from_rgb(255, 126, 54),
                    Some(AnimationKind::LiminalArchive) => egui::Color32::from_rgb(232, 197, 112),
                    Some(AnimationKind::MilkyWay) => egui::Color32::from_rgb(149, 139, 255),
                    Some(AnimationKind::Ton618) => egui::Color32::from_rgb(255, 190, 105),
                    Some(AnimationKind::FairyFountain) => egui::Color32::from_rgb(255, 214, 143),
                    Some(AnimationKind::TheLongHour) => egui::Color32::from_rgb(205, 151, 93),
                    None => egui::Color32::from_rgb(65, 220, 255),
                }
            };

            if self.glyph_transition {
                let transition_time = ctx.input(|input| input.time) as f32;
                transitions::paint_glyph_dissolution(
                    &painter,
                    screen,
                    progress,
                    phase,
                    accent,
                    transition_time,
                );
            } else {
                let panel_color = egui::Color32::from_rgb(2, 5, 11);
                painter.rect_filled(
                    egui::Rect::from_min_max(screen.min, egui::pos2(screen.right(), top_edge)),
                    0.0,
                    panel_color,
                );
                painter.rect_filled(
                    egui::Rect::from_min_max(egui::pos2(screen.left(), bottom_edge), screen.max),
                    0.0,
                    panel_color,
                );

            let seam_strength = (1.0 - ((progress - 0.5).abs() / 0.5)).clamp(0.0, 1.0);
            let alpha = |strength: f32| -> u8 {
                (seam_strength * strength * 255.0).clamp(0.0, 255.0) as u8
            };
            let seam_start = egui::pos2(screen.left(), center_y);
            let seam_end = egui::pos2(screen.right(), center_y);

            // The dark shutter is edged by a broad chromatic bloom and a crisp
            // luminous seam, giving each environment a short cinematic arrival.
            for (thickness, strength) in [(34.0_f32, 0.055_f32), (22.0_f32, 0.11_f32), (12.0_f32, 0.22_f32), (5.0_f32, 0.52_f32), (1.8_f32, 1.0_f32)] {
                painter.line_segment(
                    [seam_start, seam_end],
                    egui::Stroke::new(
                        thickness,
                        egui::Color32::from_rgba_unmultiplied(
                            accent.r(), accent.g(), accent.b(), alpha(strength),
                        ),
                    ),
                );
            }
            painter.line_segment(
                [egui::pos2(screen.left(), top_edge), egui::pos2(screen.right(), top_edge)],
                egui::Stroke::new(0.9_f32, egui::Color32::from_rgba_unmultiplied(220, 235, 255, alpha(0.7_f32))),
            );
            painter.line_segment(
                [egui::pos2(screen.left(), bottom_edge), egui::pos2(screen.right(), bottom_edge)],
                egui::Stroke::new(0.9_f32, egui::Color32::from_rgba_unmultiplied(220, 235, 255, alpha(0.7_f32))),
            );

            // Fast data-like glints travel across the aperture only during its
            // bright midpoint; the count is fixed and deliberately lightweight.
            for index in 0..44 {
                let seed = index as f32;
                let x = screen.left() + (seed * 83.0 + progress * screen.width() * 1.8)
                    .rem_euclid(screen.width().max(1.0));
                let drift = (seed * 2.31 + progress * 18.0).sin();
                let y = center_y + drift * (7.0 + seam_strength * 27.0);
                let sparkle = (seam_strength * (0.25 + (seed * 1.71 + progress * 24.0).sin().abs() * 0.75) * 180.0) as u8;
                if sparkle > 5 {
                    let point = egui::pos2(x, y);
                    painter.circle_filled(
                        point,
                        if index % 7 == 0 { 1.7 } else { 0.8 },
                        egui::Color32::from_rgba_unmultiplied(218, 237, 255, sparkle),
                    );
                }
            }

            // Brief center flash at the exact screen hand-off.
            if seam_strength > 0.9 {
                let flash = ((seam_strength - 0.9) * 10.0 * 40.0) as u8;
                painter.rect_filled(
                    screen,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), flash),
                );
            }
            }
            ctx.request_repaint();
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(8));
        #[cfg(target_os = "windows")]
        self.show_update_dialog(ctx);
    }
}
