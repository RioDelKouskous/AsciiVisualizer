pub mod menu;
pub mod player;
pub mod tag;

use crate::animations::AnimationKind;
use crate::engine::{Animation, Frame};
use eframe::egui;
use rand::Rng;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Player,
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

    transition: f32,
    transition_active: bool,
    transition_duration: f32,

    audio: Option<crate::audio::AudioEngine>,
    settings: crate::settings::Settings,

    gallery_active: bool,
    gallery_remaining: f32,
    gallery_previous: Option<AnimationKind>,
    pending_animation: Option<AnimationKind>,
}

impl Visualizer {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu,
            pending_screen: None,

            selected: None,
            animation: None,
            frame: Vec::new(),

            last_update: Instant::now(),
            accumulator: 0.0,

            fullscreen: false,

            transition: 0.0,
            transition_active: false,
            transition_duration: 0.8,

            audio: match crate::audio::AudioEngine::new() {
                Ok(audio) => Some(audio),
                Err(error) => {
                    eprintln!("Audio initialization failed: {error}");
                    None
                }
            },
            settings: crate::settings::load(),

            gallery_active: false,
            gallery_remaining: 300.0,
            gallery_previous: None,
            pending_animation: None,
        }
    }

    fn start_transition(&mut self, destination: Screen) {
        self.pending_screen = Some(destination);
        self.transition = 0.0;
        self.transition_duration = 0.8;
        self.transition_active = true;
    }

    fn activate_environment(&mut self, kind: AnimationKind, fade: Duration) {
        let animation = kind.create();
        let music_override = animation.music_path_override();
        self.animation = Some(animation);
        self.selected = Some(kind);
        self.frame.clear();
        self.last_update = Instant::now();
        self.accumulator = 0.0;

        let folder = environment_folder(kind);
        let default_path = format!("assets/music/{folder}/{folder}.ogg");
        let path = music_override.unwrap_or(default_path.as_str());

        if let Some(audio) = &mut self.audio {
            if let Err(error) = audio.play_with_fade(path, fade) {
                eprintln!("Could not play {path}: {error}");
                if music_override.is_some() {
                    if let Err(fallback_error) = audio.play_with_fade(&default_path, fade) {
                        eprintln!("Could not play fallback music: {fallback_error}");
                    }
                }
            }
        }
    }

    fn launch(&mut self, kind: AnimationKind, gallery: bool) {
        self.gallery_active = gallery;
        self.gallery_previous = Some(kind);
        self.gallery_remaining = self.settings.gallery_interval_seconds as f32;
        self.activate_environment(kind, Duration::from_millis(700));
        self.start_transition(Screen::Player);
    }

    fn start_gallery(&mut self) {
        let mut eligible = all_animation_kinds().to_vec();
        if self.settings.gallery_favorites_only {
            let favorites: Vec<_> = eligible.iter().copied()
                .filter(|kind| self.settings.is_favorite(environment_folder(*kind)))
                .collect();
            if !favorites.is_empty() {
                eligible = favorites;
            }
        }
        let mut rng = rand::rng();
        let index = rng.random_range(0..eligible.len());
        self.launch(eligible[index], true);
    }

    fn schedule_next_gallery_environment(&mut self) {
        let mut eligible = all_animation_kinds().to_vec();
        if self.settings.gallery_favorites_only {
            let favorites: Vec<_> = eligible.iter().copied()
                .filter(|kind| self.settings.is_favorite(environment_folder(*kind)))
                .collect();
            if !favorites.is_empty() {
                eligible = favorites;
            }
        }

        let previous = self.gallery_previous;
        eligible.retain(|kind| Some(*kind) != previous);
        if eligible.is_empty() {
            // A one-item favourites list has nowhere else to go. Keep the
            // current world rather than showing it twice in a row.
            self.gallery_remaining = self.settings.gallery_interval_seconds as f32;
            return;
        }

        let mut rng = rand::rng();
        let next = eligible[rng.random_range(0..eligible.len())];
        self.pending_animation = Some(next);
        self.start_transition(Screen::Player);
        self.transition_duration = (self.settings.gallery_transition_ms as f32 / 1000.0).clamp(0.5, 5.0);
    }
}

impl eframe::App for Visualizer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }

        if self.screen == Screen::Player
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.start_transition(Screen::Menu);
        }

        let now = Instant::now();
        let delta = now.duration_since(self.last_update).as_secs_f32();
        self.last_update = now;
        self.accumulator += delta.min(0.1);

        if self.screen == Screen::Player && self.gallery_active && !self.transition_active {
            self.gallery_remaining -= delta;
            if self.gallery_remaining <= 0.0 {
                self.schedule_next_gallery_environment();
            }
        }

        if self.transition_active {
            let previous = self.transition;
            self.transition = (self.transition + delta / self.transition_duration.max(0.1)).min(1.0);

            if previous < 0.5 && self.transition >= 0.5 {
                if let Some(destination) = self.pending_screen.take() {
                    self.screen = destination;
                    if destination == Screen::Menu {
                        self.animation = None;
                        self.gallery_active = false;
                        self.pending_animation = None;
                        if let Some(audio) = &mut self.audio {
                            audio.stop_with_fade(Duration::from_millis(500));
                        }
                    } else if let Some(kind) = self.pending_animation.take() {
                        let soundtrack_fade = if self.settings.gallery_audio_crossfade {
                            Duration::from_millis((self.settings.gallery_transition_ms / 2).max(250) as u64)
                        } else {
                            Duration::from_millis(1)
                        };
                        self.activate_environment(kind, soundtrack_fade);
                        self.gallery_previous = Some(kind);
                        self.gallery_remaining = self.settings.gallery_interval_seconds as f32;
                    }
                }
            }

            if self.transition >= 1.0 {
                self.transition_active = false;
                self.transition = 0.0;
            }
            ctx.request_repaint();
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(5, 8, 14)))
            .show(ctx, |ui| match self.screen {
                Screen::Menu => {
                    if let Some(action) = menu::show(ui, self.audio.as_mut(), &mut self.settings) {
                        match action {
                            menu::MenuAction::Launch(kind) => self.launch(kind, false),
                            menu::MenuAction::StartGallery => self.start_gallery(),
                        }
                    }
                }
                Screen::Player => {
                    player::show(
                        ui,
                        &mut self.animation,
                        &mut self.frame,
                        &mut self.accumulator,
                        self.settings.fps_limit,
                        self.settings.animation_quality,
                        self.settings.cell_size_for(self.selected.map(environment_folder).unwrap_or("")),
                        self.settings.glow_layers as usize,
                        self.settings.atmosphere.glow_scale(),
                        self.settings.atmosphere.color_scale(),
                    );
                }
            });

        if self.screen == Screen::Player {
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

            let accent = match self.selected {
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
                Some(AnimationKind::Tempest) => egui::Color32::from_rgb(214, 180, 128),
                Some(AnimationKind::Reach) => egui::Color32::from_rgb(255, 65, 65),
                Some(AnimationKind::Bloom) => egui::Color32::from_rgb(201, 159, 227),
                Some(AnimationKind::Yokai) => egui::Color32::from_rgb(181, 78, 120),
                Some(AnimationKind::Rooftops) => egui::Color32::from_rgb(173, 151, 118),
                Some(AnimationKind::Amethyst) => egui::Color32::from_rgb(170, 105, 225),
                Some(AnimationKind::TrainStation) => egui::Color32::from_rgb(165, 185, 205),
                Some(AnimationKind::Balatro) => egui::Color32::from_rgb(148, 67, 151),
                None => egui::Color32::from_rgb(65, 220, 255),
            };

            let seam_strength = (1.0 - ((progress - 0.5).abs() / 0.25)).clamp(0.0, 1.0);
            let alpha = |strength: f32| -> u8 {
                (seam_strength * strength * 255.0) as u8
            };
            let seam_start = egui::pos2(screen.left(), center_y);
            let seam_end = egui::pos2(screen.right(), center_y);

            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(22.0, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(0.10),
                )),
            );
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(12.0, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(0.22),
                )),
            );
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(6.0, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(0.55),
                )),
            );
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(2.0, egui::Color32::from_rgba_unmultiplied(
                    accent.r(), accent.g(), accent.b(), alpha(1.0),
                )),
            );
            ctx.request_repaint();
        }

        let frame_interval = Duration::from_secs_f32(1.0 / self.settings.fps_limit.clamp(15, 240) as f32);
        ctx.request_repaint_after(frame_interval);
    }
}

fn environment_folder(kind: AnimationKind) -> &'static str {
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

fn all_animation_kinds() -> [AnimationKind; 21] {
    [
        AnimationKind::Matrix, AnimationKind::Fire, AnimationKind::Waves,
        AnimationKind::Plasma, AnimationKind::Christmas, AnimationKind::Aurora,
        AnimationKind::Nebula, AnimationKind::Starfall, AnimationKind::Hollow,
        AnimationKind::Singularity, AnimationKind::Solstice, AnimationKind::Abyss,
        AnimationKind::Metropolis, AnimationKind::Tempest, AnimationKind::Reach,
        AnimationKind::Bloom, AnimationKind::Yokai, AnimationKind::Rooftops,
        AnimationKind::Amethyst, AnimationKind::TrainStation, AnimationKind::Balatro,
    ]
}
