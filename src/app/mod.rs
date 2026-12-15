pub mod menu;
pub mod player;

use crate::animations::AnimationKind;
use crate::engine::{Animation, Frame};
use eframe::egui;
use std::time::Instant;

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

    audio: Option<crate::audio::AudioEngine>,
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

    fn launch(&mut self, kind: AnimationKind) {
        self.animation = Some(kind.create());
        self.selected = Some(kind);
        self.frame.clear();

        self.last_update = Instant::now();
        self.accumulator = 0.0;

        // Find the matching music folder.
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
            AnimationKind::Tempest => "tempest",
            AnimationKind::Reach => "reach",
            AnimationKind::Bloom => "bloom",
            AnimationKind::Yokai => "yokai",
            AnimationKind::Rooftops => "rooftops",
            AnimationKind::Amethyst => "amethyst",
        };

        let path = format!("assets/music/{folder}/{folder}.ogg");

        // Play the matching song, if audio is available.
        if let Some(audio) = &mut self.audio {
            if let Err(error) = audio.play(&path) {
                eprintln!("Could not play {path}: {error}");
            }
        }

        self.start_transition(Screen::Player);
    }
}

impl eframe::App for Visualizer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Fullscreen toggle
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;

            ctx.send_viewport_cmd(
                egui::ViewportCommand::Fullscreen(self.fullscreen),
            );
        }

        // Return to library
        if self.screen == Screen::Player
            && !self.transition_active
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.start_transition(Screen::Menu);
        }

        // Timing
        let now = Instant::now();
        let delta = now.duration_since(self.last_update).as_secs_f32();
        self.last_update = now;

        self.accumulator += delta.min(0.1);

        // Player/menu shutter transition progression
        if self.transition_active {
            let previous = self.transition;
            self.transition = (self.transition + delta / 0.8).min(1.0);

            // Switch screens exactly at the midpoint.
            if previous < 0.5 && self.transition >= 0.5 {
                if let Some(destination) = self.pending_screen.take() {
                    self.screen = destination;

                    if destination == Screen::Menu {
                        self.animation = None;

                        if let Some(audio) = &mut self.audio {
                            audio.stop();
                        }
                    }
                }
            }

            // Finish transition.
            if self.transition >= 1.0 {
                self.transition_active = false;
                self.transition = 0.0;
            }

            ctx.request_repaint();
        }

        // Main interface
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(8, 9, 12)),
            )
            .show(ctx, |ui| match self.screen {
                Screen::Menu => {
                    if let Some(kind) = menu::show(ui, self.audio.as_mut()) {
                        self.launch(kind);
                    }
                }

                Screen::Player => {
                    player::show(
                        ui,
                        &mut self.animation,
                        &mut self.frame,
                        &mut self.accumulator,
                    );
                }
            });


        // Play thunder when the active animation reports a lightning strike.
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

        // NEXUS shutter transition between menu and player.
        if self.transition_active {
            let progress = self.transition.clamp(0.0, 1.0);

            // Panels close, then open.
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

            // Top panel
            painter.rect_filled(
                egui::Rect::from_min_max(
                    screen.min,
                    egui::pos2(screen.right(), top_edge),
                ),
                0.0,
                panel_color,
            );

            // Bottom panel
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(screen.left(), bottom_edge),
                    screen.max,
                ),
                0.0,
                panel_color,
            );

            // Animation-matched energy seam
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
                Some(AnimationKind::Amethyst) => egui::Color32::from_rgb(240, 125, 225),
                None => egui::Color32::from_rgb(65, 220, 255),
            };

            let seam_strength =
                (1.0 - ((progress - 0.5).abs() / 0.25)).clamp(0.0, 1.0);

            let alpha = |strength: f32| -> u8 {
                (seam_strength * strength * 255.0) as u8
            };

            let seam_start = egui::pos2(screen.left(), center_y);
            let seam_end = egui::pos2(screen.right(), center_y);

            // Outer glow
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(
                    22.0_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        alpha(0.10),
                    ),
                ),
            );

            // Middle glow
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(
                    12.0_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        alpha(0.22),
                    ),
                ),
            );

            // Inner glow
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(
                    6.0_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        alpha(0.55),
                    ),
                ),
            );

            // Bright central core
            painter.line_segment(
                [seam_start, seam_end],
                egui::Stroke::new(
                    2.0_f32,
                    egui::Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        alpha(1.0),
                    ),
                ),
            );

            ctx.request_repaint();
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(8));
    }
}
