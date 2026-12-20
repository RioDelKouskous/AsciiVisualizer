pub mod borderless;
pub mod discord_rpc;
pub mod game_2048;
pub mod hack_archive;
pub mod menu;
pub mod player;
pub mod tag;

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
}

pub struct Visualizer {
    screen: Screen,
    pending_screen: Option<Screen>,

    selected: Option<AnimationKind>,
    animation: Option<Box<dyn Animation>>,
    frame: Frame,

    last_update: Instant,
    accumulator: f32,

    fullscreen: bool,

    always_on_top: bool,
    borderless: bool,
    borderless_window: borderless::BorderlessWindow,
    window_level_initialized: bool,
    discord_rpc_enabled: bool,
    discord_rpc: DiscordPresence,
    game_2048: game_2048::Game2048,
    matrix_hack_unlocked: bool,
    matrix_hack_seen: bool,

    transition: f32,
    transition_active: bool,

    audio: Option<crate::audio::AudioEngine>,
}

impl Visualizer {
    pub fn new() -> Self {
        let saved_settings = crate::settings::load();
        let discord_rpc_enabled = saved_settings.discord_rpc_enabled;
        let discord_rpc = DiscordPresence::new(discord_rpc_enabled);
        discord_rpc.set_activity(
            "Browsing the NEXUS library",
            "Choosing an ambient environment",
        );
        Self {
            screen: Screen::Menu,
            pending_screen: None,

            selected: None,
            animation: None,
            frame: Vec::new(),

            last_update: Instant::now(),
            accumulator: 0.0,

            fullscreen: false,

            always_on_top: saved_settings.always_on_top,
            borderless: saved_settings.borderless,
            borderless_window: borderless::BorderlessWindow::default(),
            window_level_initialized: false,
            discord_rpc_enabled,
            discord_rpc,
            game_2048: game_2048::Game2048::new(),
            matrix_hack_unlocked: saved_settings.matrix_hack_unlocked,
            matrix_hack_seen: saved_settings.matrix_hack_seen,

            transition: 0.0,
            transition_active: false,

            audio: match crate::audio::AudioEngine::new() {
                Ok(audio) => Some(audio),
                Err(error) => {
                    eprintln!("Audio initialization failed: {error}");
                    None
                }
            },
        }
    }

    fn start_transition(&mut self, destination: Screen) {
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
        }
    }

    fn launch(&mut self, kind: AnimationKind) {
        let animation = kind.create();
        let music_override = animation.music_path_override();
        self.animation = Some(animation);
        self.selected = Some(kind);
        self.frame.clear();

        self.last_update = Instant::now();
        self.accumulator = 0.0;

        let folder = match kind {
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
            // Reuse the celestial Starfall score for the secret Origin world.
            AnimationKind::Origin => "starfall",
            AnimationKind::Eclipse => "eclipse",
            AnimationKind::Cityfall => "cityfall",
        };

        let default_path = format!("assets/music/{folder}/{folder}.ogg");
        let path = music_override.unwrap_or(default_path.as_str());

        if let Some(audio) = &mut self.audio {
            if let Err(error) = audio.play(path) {
                eprintln!("Could not play {path}: {error}");
                if music_override.is_some() {
                    if let Err(fallback_error) = audio.play(&default_path) {
                        eprintln!("Could not play fallback music: {fallback_error}");
                    }
                }
            }
        }

        self.start_transition(Screen::Player);
    }
}

impl eframe::App for Visualizer {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Emergency toggle: Ctrl+Shift+B always switches borderless mode,
        // even if the custom title controls are difficult to reach.
        if ctx.input(|input| {
            input.modifiers.ctrl
                && input.modifiers.shift
                && input.key_pressed(egui::Key::B)
        }) {
            self.borderless = !self.borderless;
            crate::settings::set_borderless(self.borderless);
        }

        self.borderless_window.sync(
            ctx,
            frame,
            self.borderless,
            self.borderless && !self.fullscreen,
        );

        if !self.window_level_initialized {
            let level = if self.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            self.window_level_initialized = true;
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }

        if matches!(self.screen, Screen::Player | Screen::Game2048 | Screen::HackArchive)
            && !self.transition_active
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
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

        if self.transition_active {
            let previous = self.transition;
            self.transition = (self.transition + delta / 0.8).min(1.0);

            if previous < 0.5 && self.transition >= 0.5 {
                if let Some(destination) = self.pending_screen.take() {
                    self.screen = destination;
                    self.update_discord_presence();
                    if destination == Screen::Menu {
                        self.animation = None;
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
            }
            ctx.request_repaint();
        }

        let mut game_back_requested = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(5, 8, 14)))
            .show(ctx, |ui| {
                if self.borderless && !self.fullscreen {
                    borderless::show_titlebar(ui, ctx);
                }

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
                            &mut self.always_on_top,
                            &mut self.borderless,
                            &mut self.discord_rpc_enabled,
                            self.matrix_hack_unlocked,
                            self.matrix_hack_unlocked && !self.matrix_hack_seen,
                        ) {
                            match action {
                                menu::MenuAction::Launch(kind) => self.launch(kind),
                                menu::MenuAction::Open2048 => {
                                    self.start_transition(Screen::Game2048);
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
                            let level = if self.always_on_top {
                                egui::WindowLevel::AlwaysOnTop
                            } else {
                                egui::WindowLevel::Normal
                            };
                            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                            crate::settings::set_always_on_top(self.always_on_top);
                        }

                        if self.borderless != previous_borderless_state {
                            crate::settings::set_borderless(self.borderless);
                        }

                        if self.discord_rpc_enabled != previous_discord_rpc_state {
                            crate::settings::set_discord_rpc_enabled(self.discord_rpc_enabled);
                            self.discord_rpc.set_enabled(self.discord_rpc_enabled);
                            if self.discord_rpc_enabled {
                                self.update_discord_presence();
                            }
                        }
                    }
                    Screen::Player => {
                        player::show(
                            ui,
                            &mut self.animation,
                            &mut self.frame,
                            &mut self.accumulator,
                            PLAYER_FPS_LIMIT,
                            PLAYER_ANIMATION_QUALITY,
                            PLAYER_CELL_SIZE,
                            PLAYER_GLOW_LAYERS,
                            PLAYER_GLOW_SCALE,
                            PLAYER_COLOR_SCALE,
                        );
                    }
                    Screen::HackArchive => {
                        if hack_archive::show(ui) && !self.transition_active {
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
        if self.borderless && !self.fullscreen {
            borderless::show_resize_handles(ctx);
        }

        if game_back_requested && !self.transition_active {
            self.start_transition(Screen::Menu);
        }

        if self.screen == Screen::Player {
            let (audio_stop_request, hack_unlock_request, music_request, exit_request) = self.animation
                .as_mut()
                .map(|animation| {
                    (
                        animation.take_audio_stop_request(),
                        animation.take_hack_unlock_request(),
                        animation.take_music_request(),
                        animation.take_exit_to_library(),
                    )
                })
                .unwrap_or((false, false, None, None));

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
            let coverage = if progress < 0.5 {
                progress * 2.0
            } else {
                (1.0 - progress) * 2.0
            };

            let screen = ctx.content_rect();
            let center_y = screen.center().y;
            let half_height = screen.height() * 0.5 * coverage;
            let top_edge = screen.top() + half_height;
            let bottom_edge = screen.bottom() - half_height;

            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("nexus_shutter"),
            ));
            let panel_color = egui::Color32::from_rgb(3, 7, 12);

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
                Some(AnimationKind::Abyss) => egui::Color32::from_rgb(88, 60, 247),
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
                None => egui::Color32::from_rgb(65, 220, 255),
                }
            };

            let seam_strength = (1.0 - ((progress - 0.5).abs() / 0.25)).clamp(0.0, 1.0);
            let alpha = |strength: f32| -> u8 {
                (seam_strength * strength * 255.0) as u8
            };
            let seam_start = egui::pos2(screen.left(), center_y);
            let seam_end = egui::pos2(screen.right(), center_y);

            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(22.0_f32, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(0.10),
                )),
            );
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(12.0_f32, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(0.22),
                )),
            );
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(6.0_f32, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(0.55),
                )),
            );
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(1.0),
                )),
            );
            ctx.request_repaint();
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(8));
    }
}
