//! NEXUS / 2048
//!
//! A self-contained, swipe-first 2048 side module for the NEXUS visualizer.
//! The public API stays small: the app owns the shared AudioEngine and passes
//! it to `game_2048::show` so the four stage tracks share NEXUS's audio mixer.

use eframe::egui;
use rand::Rng;
use std::time::Duration;

// -----------------------------------------------------------------------------
// Visual language
// -----------------------------------------------------------------------------

const COLOR_BACKGROUND: egui::Color32 = egui::Color32::from_rgb(5, 8, 15);
const COLOR_PANEL: egui::Color32 = egui::Color32::from_rgb(10, 18, 29);
const COLOR_PANEL_HI: egui::Color32 = egui::Color32::from_rgb(15, 29, 43);
const COLOR_TEXT: egui::Color32 = egui::Color32::from_rgb(231, 242, 249);
const COLOR_MUTED: egui::Color32 = egui::Color32::from_rgb(116, 140, 158);
const COLOR_CYAN: egui::Color32 = egui::Color32::from_rgb(91, 220, 245);
const COLOR_TEAL: egui::Color32 = egui::Color32::from_rgb(59, 190, 185);
const COLOR_GOLD: egui::Color32 = egui::Color32::from_rgb(250, 198, 104);
const COLOR_PURPLE: egui::Color32 = egui::Color32::from_rgb(177, 139, 247);

const SLIDE_DURATION: f64 = 0.165;
const SPAWN_DURATION: f64 = 0.205;
const MOVE_LOCK_DURATION: f64 = SLIDE_DURATION + SPAWN_DURATION;
const SWIPE_THRESHOLD: f32 = 24.0;

// -----------------------------------------------------------------------------
// Game model
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug)]
struct TileMotion {
    value: u32,
    from: usize,
    to: usize,
    consumed_by_merge: bool,
}

#[derive(Clone, Debug)]
struct MoveAnimation {
    started_at: f64,
    motions: Vec<TileMotion>,
    merge_targets: Vec<usize>,
    spawned_at: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
struct ConfettiPiece {
    angle: f32,
    speed: f32,
    delay: f32,
    size: f32,
    spin: f32,
    phase: f32,
    color: egui::Color32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VictoryAction {
    None,
    KeepPlaying,
    BackToLibrary,
}

/// Visual states are latched for the current run. Once a threshold is reached,
/// its effects remain active even if that tile is merged into a larger one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardPhase {
    Calm,
    Tension,
    Inferno,
    Ascended,
}

/// The hidden NEXUS 2048 game.
///
/// `show` returns `true` when the user asks to return to the NEXUS library.
pub struct Game2048 {
    board: [u32; 16],
    score: u32,
    best_score: u32,

    has_won: bool,
    keep_playing: bool,
    victory_started_at: Option<f64>,
    victory_confetti: Vec<ConfettiPiece>,

    move_animation: Option<MoveAnimation>,
    drag_origin: Option<egui::Pos2>,
    drag_current: Option<egui::Pos2>,

    score_pulse_started_at: Option<f64>,
    last_score_gain: u32,

    // Progressive board events: 1024 -> tension, 2048 -> fire, 4096 -> ascension.
    tension_started_at: Option<f64>,
    flames_started_at: Option<f64>,
    ascension_started_at: Option<f64>,
    ascension_origin: Option<usize>,
}

impl Default for Game2048 {
    fn default() -> Self {
        let mut game = Self {
            board: [0; 16],
            score: 0,
            best_score: 0,
            has_won: false,
            keep_playing: false,
            victory_started_at: None,
            victory_confetti: Vec::new(),
            move_animation: None,
            drag_origin: None,
            drag_current: None,
            score_pulse_started_at: None,
            last_score_gain: 0,
            tension_started_at: None,
            flames_started_at: None,
            ascension_started_at: None,
            ascension_origin: None,
        };

        game.spawn_tile();
        game.spawn_tile();
        game
    }
}

impl Game2048 {
    pub fn new() -> Self {
        Self::default()
    }

    fn phase(&self) -> BoardPhase {
        if self.ascension_started_at.is_some() {
            BoardPhase::Ascended
        } else if self.flames_started_at.is_some() {
            BoardPhase::Inferno
        } else if self.tension_started_at.is_some() {
            BoardPhase::Tension
        } else {
            BoardPhase::Calm
        }
    }

    fn refresh_power_stages(&mut self, now: f64) {
        let maximum = self.board.iter().copied().max().unwrap_or(0);

        if maximum >= 1024 && self.tension_started_at.is_none() {
            self.tension_started_at = Some(now);
        }

        if maximum >= 2048 {
            if self.flames_started_at.is_none() {
                self.flames_started_at = Some(now);
            }
            // Reaching 2048 unlocks the optional celebration but does NOT stop
            // the board. The player can continue building toward 4096.
            self.has_won = true;
            self.keep_playing = true;
        }

        if maximum >= 4096 {
            if self.ascension_started_at.is_none() {
                self.ascension_started_at = Some(now);
            }
            self.ascension_origin = self.board.iter().position(|value| *value >= 4096);
        }
    }

    /// Starts a fresh board while preserving the session's best score.
    pub fn reset(&mut self) {
        let best_score = self.best_score;
        *self = Self::default();
        self.best_score = best_score;
    }

    fn spawn_tile(&mut self) -> Option<usize> {
        let empty_cells: Vec<usize> = self
            .board
            .iter()
            .enumerate()
            .filter_map(|(index, value)| (*value == 0).then_some(index))
            .collect();

        if empty_cells.is_empty() {
            return None;
        }

        let mut rng = rand::rng();
        let chosen = empty_cells[rng.random_range(0..empty_cells.len())];
        //self.board[chosen] = if rng.random_range(0..10) == 0 { 4 } else { 2 };
        self.board[chosen] = 256;
        Some(chosen)
    }

    fn game_over(&self) -> bool {
        if self.board.iter().any(|value| *value == 0) {
            return false;
        }

        for row in 0..4 {
            for column in 0..4 {
                let index = row * 4 + column;
                if column < 3 && self.board[index] == self.board[index + 1] {
                    return false;
                }
                if row < 3 && self.board[index] == self.board[index + 4] {
                    return false;
                }
            }
        }

        true
    }

    fn input_locked(&self, now: f64) -> bool {
        if let Some(animation) = &self.move_animation {
            now < animation.started_at + MOVE_LOCK_DURATION
        } else {
            false
        }
    }

    fn update_timers(&mut self, now: f64) {
        if self
            .move_animation
            .as_ref()
            .is_some_and(|animation| now >= animation.started_at + MOVE_LOCK_DURATION)
        {
            self.move_animation = None;
        }

        if self
            .score_pulse_started_at
            .is_some_and(|started| now - started > 0.9)
        {
            self.score_pulse_started_at = None;
            self.last_score_gain = 0;
        }
    }

    fn apply_move(&mut self, direction: Direction, now: f64) -> bool {
        if self.input_locked(now) || self.victory_started_at.is_some() {
            return false;
        }

        if self.has_won && !self.keep_playing {
            return false;
        }

        if self.game_over() {
            return false;
        }

        let before = self.board;
        let mut next_board = [0_u32; 16];
        let mut motions = Vec::with_capacity(16);
        let mut merge_targets = Vec::with_capacity(4);
        let mut gained = 0_u32;

        for line in 0..4 {
            let indices = line_indices(direction, line);
            let pieces: Vec<(u32, usize)> = indices
                .iter()
                .filter_map(|index| {
                    let value = before[*index];
                    (value != 0).then_some((value, *index))
                })
                .collect();

            let mut source = 0_usize;
            let mut destination = 0_usize;

            while source < pieces.len() && destination < 4 {
                let target_index = indices[destination];
                let (value, from_index) = pieces[source];

                if source + 1 < pieces.len() && pieces[source + 1].0 == value {
                    let (other_value, other_from) = pieces[source + 1];
                    let merged_value = value.saturating_mul(2);
                    next_board[target_index] = merged_value;
                    gained = gained.saturating_add(merged_value);
                    merge_targets.push(target_index);

                    motions.push(TileMotion {
                        value,
                        from: from_index,
                        to: target_index,
                        consumed_by_merge: false,
                    });
                    motions.push(TileMotion {
                        value: other_value,
                        from: other_from,
                        to: target_index,
                        consumed_by_merge: true,
                    });

                    source += 2;
                } else {
                    next_board[target_index] = value;
                    motions.push(TileMotion {
                        value,
                        from: from_index,
                        to: target_index,
                        consumed_by_merge: false,
                    });
                    source += 1;
                }

                destination += 1;
            }
        }

        if next_board == before {
            return false;
        }

        self.board = next_board;
        self.score = self.score.saturating_add(gained);
        self.best_score = self.best_score.max(self.score);
        self.last_score_gain = gained;
        self.score_pulse_started_at = Some(now);

        let spawned_at = self.spawn_tile();
        self.move_animation = Some(MoveAnimation {
            started_at: now,
            motions,
            merge_targets,
            spawned_at,
        });


        self.refresh_power_stages(now);

        true
    }

    fn begin_victory(&mut self, now: f64) {
        if !self.has_won || self.victory_started_at.is_some() {
            return;
        }

        self.victory_started_at = Some(now);
        self.victory_confetti.clear();

        let mut rng = rand::rng();
        let palette = [
            COLOR_CYAN,
            COLOR_TEAL,
            COLOR_GOLD,
            COLOR_PURPLE,
            egui::Color32::from_rgb(248, 239, 222),
            egui::Color32::from_rgb(244, 139, 109),
            egui::Color32::from_rgb(133, 186, 255),
        ];

        for _ in 0..190 {
            self.victory_confetti.push(ConfettiPiece {
                angle: rng.random_range(0.0..std::f32::consts::TAU),
                speed: rng.random_range(105.0..430.0),
                delay: rng.random_range(0.0..0.55),
                size: rng.random_range(3.0..9.0),
                spin: rng.random_range(-9.0..9.0),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                color: palette[rng.random_range(0..palette.len())],
            });
        }
    }

    fn continue_after_victory(&mut self) {
        self.victory_started_at = None;
        self.victory_confetti.clear();
        self.keep_playing = true;
    }
}

fn line_indices(direction: Direction, line: usize) -> [usize; 4] {
    match direction {
        Direction::Left => [line * 4, line * 4 + 1, line * 4 + 2, line * 4 + 3],
        Direction::Right => [line * 4 + 3, line * 4 + 2, line * 4 + 1, line * 4],
        Direction::Up => [line, line + 4, line + 8, line + 12],
        Direction::Down => [line + 12, line + 8, line + 4, line],
    }
}

// -----------------------------------------------------------------------------
// Public screen entry point
// -----------------------------------------------------------------------------

/// Draws the complete 2048 side module.
///
/// Movement is intentionally swipe/drag only: drag across the board and
/// release. There are no arrow-key or on-screen arrow controls.
pub fn show(
    ui: &mut egui::Ui,
    game: &mut Game2048,
    mut audio: Option<&mut crate::audio::AudioEngine>,
) -> bool {
    let now = ui.ctx().input(|input| input.time);
    let screen = ui.max_rect();

    game.update_timers(now);
    let music_stage = match game.phase() {
        BoardPhase::Calm => 0,
        BoardPhase::Tension => 1,
        BoardPhase::Inferno => 2,
        BoardPhase::Ascended => 3,
    };
    if let Some(engine) = audio.as_deref_mut() {
        engine.sync_2048_music(music_stage);
    }
    // Keep the animated backdrops fluid without requesting an unnecessarily
    // aggressive 250 FPS repaint loop. Egui can still repaint sooner when the
    // user interacts with the board.
    let repaint_delay = Duration::from_millis(if game.phase() == BoardPhase::Calm { 8 } else { 4 });
    ui.ctx().request_repaint_after(repaint_delay);

    paint_ambient_background(ui, screen, now as f32, game);

    let scale = (screen.width() / 1200.0)
        .min(screen.height() / 820.0)
        .clamp(0.72, 1.14);

    // Reserve a little extra vertical room for the independent 2048 music bar.
    let fixed_height = 300.0 * scale;
    let board_size = (screen.width() - 72.0 * scale)
        .min(screen.height() - fixed_height - 54.0 * scale)
        .clamp(170.0, 520.0);
    let content_height = fixed_height + board_size;
    let top = screen.center().y - content_height * 0.5;

    let score_y = top + 74.0 * scale;
    let score_w = 134.0 * scale;
    let score_h = 54.0 * scale;
    let score_gap = 13.0 * scale;
    let score_total_w = score_w * 2.0 + score_gap;
    let score_left = screen.center().x - score_total_w * 0.5;

    let board_top = score_y + score_h + 16.0 * scale;
    let base_board_rect = egui::Rect::from_center_size(
        egui::pos2(screen.center().x, board_top + board_size * 0.5),
        egui::vec2(board_size, board_size),
    );
    let board_rect = base_board_rect.translate(board_shake_offset(game, now, scale));

    // All stage effects are painted behind the controls and tiles. They never
    // intercept pointer input, so the board remains playable throughout.
    paint_board_stage_effects(ui, screen, board_rect, game, now, scale);
    paint_heading(ui, screen.center().x, top, scale, now as f32, game);

    paint_score_card(
        ui,
        egui::Rect::from_min_size(
            egui::pos2(score_left, score_y),
            egui::vec2(score_w, score_h),
        ),
        "SCORE",
        game.score,
        true,
        scale,
        now,
        game.score_pulse_started_at,
        game.last_score_gain,
    );
    paint_score_card(
        ui,
        egui::Rect::from_min_size(
            egui::pos2(score_left + score_w + score_gap, score_y),
            egui::vec2(score_w, score_h),
        ),
        "BEST",
        game.best_score,
        false,
        scale,
        now,
        None,
        0,
    );

    let board_response = ui
        .interact(
            board_rect,
            ui.make_persistent_id("nexus_2048_swipe_board"),
            egui::Sense::drag(),
        )
        .on_hover_cursor(egui::CursorIcon::Grab);

    if board_response.drag_started() {
        game.drag_origin = board_response.interact_pointer_pos();
        game.drag_current = game.drag_origin;
    }

    if board_response.dragged() {
        game.drag_current = board_response
            .interact_pointer_pos()
            .or(game.drag_current);
        ui.ctx().request_repaint();
    }

    let mut swipe_to_apply = None;
    if board_response.drag_stopped() {
        let end = board_response
            .interact_pointer_pos()
            .or(game.drag_current);
        if let (Some(start), Some(end)) = (game.drag_origin.take(), end) {
            let delta = end - start;
            if delta.length() >= SWIPE_THRESHOLD {
                swipe_to_apply = Some(direction_from_delta(delta));
            }
        }
        game.drag_current = None;
    }

    paint_board(ui, board_rect, game, now);
    paint_swipe_feedback(ui, board_rect, game, scale);

    if let Some(direction) = swipe_to_apply {
        game.apply_move(direction, now);
        ui.ctx().request_repaint();
    }

    let action_top = board_rect.bottom() + 14.0 * scale;
    let action_w = 142.0 * scale;
    let action_h = 40.0 * scale;
    let action_gap = 12.0 * scale;
    let action_total = action_w * 2.0 + action_gap;
    let action_left = screen.center().x - action_total * 0.5;

    let reset_rect = egui::Rect::from_min_size(
        egui::pos2(action_left, action_top),
        egui::vec2(action_w, action_h),
    );
    let back_rect = egui::Rect::from_min_size(
        egui::pos2(action_left + action_w + action_gap, action_top),
        egui::vec2(action_w, action_h),
    );

    let victory_active = game.victory_started_at.is_some();
    let mut back_requested = false;

    if !victory_active {
        if draw_button(
            ui,
            reset_rect,
            "nexus_2048_new_game",
            "NEW GAME",
            ButtonStyle::Quiet,
            scale,
            now as f32,
        ) {
            game.reset();
            ui.ctx().request_repaint();
        }

        back_requested = draw_button(
            ui,
            back_rect,
            "nexus_2048_back_to_library",
            "BACK TO LIBRARY",
            ButtonStyle::Primary,
            scale,
            now as f32,
        );

        let hint_y = action_top + action_h + 8.0 * scale;
        let hint = if board_response.dragged() {
            "RELEASE TO SEND THE TILES"
        } else {
            "DRAG ANYWHERE ON THE BOARD TO SLIDE"
        };
        draw_centered_text(
            ui,
            egui::pos2(screen.center().x, hint_y + 8.0 * scale),
            hint,
            8.5 * scale,
            if board_response.dragged() { COLOR_CYAN } else { COLOR_MUTED },
        );

        let secret_top = hint_y + 24.0 * scale;
        if game.has_won && game.ascension_started_at.is_none() {
            let secret_rect = egui::Rect::from_center_size(
                egui::pos2(screen.center().x, secret_top + 21.0 * scale),
                egui::vec2(286.0 * scale, 42.0 * scale),
            );
            if draw_button(
                ui,
                secret_rect,
                "nexus_2048_win_button",
                "CLICK ME FOR THE WIN",
                ButtonStyle::Victory,
                scale,
                now as f32,
            ) {
                game.begin_victory(now);
                ui.ctx().request_repaint();
            }
        } else if game.game_over() {
            draw_centered_text(
                ui,
                egui::pos2(screen.center().x, secret_top + 19.0 * scale),
                "NO MOVES LEFT  /  START A NEW GAME",
                9.0 * scale,
                egui::Color32::from_rgb(240, 139, 132),
            );
        } else if game.ascension_started_at.is_some() {
            draw_centered_text(
                ui,
                egui::pos2(screen.center().x, secret_top + 19.0 * scale),
                "4096 CORE BREACH  /  ASCENDED FREE PLAY",
                9.0 * scale,
                egui::Color32::from_rgb(175, 207, 255),
            );
        } else if game.keep_playing {
            draw_centered_text(
                ui,
                egui::pos2(screen.center().x, secret_top + 19.0 * scale),
                "2048 ACHIEVED  /  FREE PLAY ENABLED",
                9.0 * scale,
                COLOR_GOLD,
            );
        } else {
            draw_centered_text(
                ui,
                egui::pos2(screen.center().x, secret_top + 19.0 * scale),
                "MERGE. BREATHE. REPEAT.",
                8.0 * scale,
                egui::Color32::from_rgb(74, 99, 119),
            );
        }
    }

    if let Some(started_at) = game.victory_started_at {
        match paint_victory(ui, screen, scale, now, started_at, &game.victory_confetti) {
            VictoryAction::KeepPlaying => {
                game.continue_after_victory();
                ui.ctx().request_repaint();
            }
            VictoryAction::BackToLibrary => back_requested = true,
            VictoryAction::None => {}
        }
    }

    paint_music_control(ui, screen, scale, audio.as_deref_mut(), music_stage);

    if back_requested {
        if let Some(engine) = audio.as_deref_mut() {
            engine.stop_2048_music();
        }
    }

    back_requested
}

fn paint_music_control(
    ui: &mut egui::Ui,
    screen: egui::Rect,
    scale: f32,
    mut audio: Option<&mut crate::audio::AudioEngine>,
    stage: u8,
) {
    let width = 392.0 * scale;
    let height = 30.0 * scale;
    let rect = egui::Rect::from_center_size(
        egui::pos2(screen.center().x, screen.bottom() - 29.0 * scale),
        egui::vec2(width.min(screen.width() - 24.0 * scale), height),
    );
    let painter = ui.painter_at(rect.expand(8.0 * scale));
    let accent = match stage {
        0 => COLOR_CYAN,
        1 => egui::Color32::from_rgb(255, 75, 88),
        2 => egui::Color32::from_rgb(255, 146, 66),
        _ => egui::Color32::from_rgb(145, 190, 255),
    };

    painter.rect_filled(
        rect.expand(2.0 * scale),
        16.0 * scale,
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 12),
    );
    painter.rect_filled(rect, 14.0 * scale, egui::Color32::from_rgba_unmultiplied(8, 15, 26, 238));
    painter.rect_stroke(
        rect,
        14.0 * scale,
        egui::Stroke::new(
            1.0 * scale,
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 65),
        ),
        egui::StrokeKind::Outside,
    );

    let mut volume = audio
        .as_deref()
        .map_or(0.65, |engine| engine.game_music_volume());
    let label_color = if audio.is_some() { COLOR_TEXT } else { COLOR_MUTED };
    painter.text(
        egui::pos2(rect.left() + 13.0 * scale, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "MUSIC",
        egui::FontId::monospace(8.0 * scale),
        label_color,
    );
    painter.text(
        egui::pos2(rect.left() + 67.0 * scale, rect.center().y),
        egui::Align2::LEFT_CENTER,
        format!("STEP {}", stage + 1),
        egui::FontId::monospace(7.5 * scale),
        accent,
    );

    let track_left = rect.left() + 128.0 * scale;
    let track_right = rect.right() - 48.0 * scale;
    let track_y = rect.center().y;
    let track_rect = egui::Rect::from_min_max(
        egui::pos2(track_left, track_y - 2.0 * scale),
        egui::pos2(track_right, track_y + 2.0 * scale),
    );
    let slider_hit = egui::Rect::from_min_max(
        egui::pos2(track_left - 8.0 * scale, rect.top()),
        egui::pos2(track_right + 8.0 * scale, rect.bottom()),
    );
    let response = ui
        .interact(
            slider_hit,
            ui.make_persistent_id("nexus_2048_music_volume"),
            egui::Sense::click_and_drag(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    if audio.is_some() && (response.dragged() || response.clicked()) {
        if let Some(pointer) = response
            .interact_pointer_pos()
            .or_else(|| ui.ctx().input(|input| input.pointer.hover_pos()))
        {
            volume = ((pointer.x - track_left) / (track_right - track_left).max(1.0))
                .clamp(0.0, 1.0);
            if let Some(engine) = audio.as_deref_mut() {
                engine.set_game_music_volume(volume);
            }
        }
    }

    let fill_right = track_left + (track_right - track_left) * volume;
    painter.rect_filled(
        track_rect,
        3.0 * scale,
        egui::Color32::from_rgba_unmultiplied(104, 128, 150, 70),
    );
    if fill_right > track_left {
        painter.rect_filled(
            egui::Rect::from_min_max(
                track_rect.min,
                egui::pos2(fill_right, track_rect.bottom()),
            ),
            3.0 * scale,
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 210),
        );
    }
    let knob_x = fill_right;
    painter.circle_filled(
        egui::pos2(knob_x, track_y),
        6.0 * scale,
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45),
    );
    painter.circle_filled(
        egui::pos2(knob_x, track_y),
        4.0 * scale,
        if audio.is_some() { COLOR_TEXT } else { COLOR_MUTED },
    );
    painter.text(
        egui::pos2(rect.right() - 12.0 * scale, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        format!("{:.0}%", volume * 100.0),
        egui::FontId::monospace(7.5 * scale),
        label_color,
    );

    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.ctx().request_repaint();
    }
}

fn direction_from_delta(delta: egui::Vec2) -> Direction {
    if delta.x.abs() >= delta.y.abs() {
        if delta.x < 0.0 {
            Direction::Left
        } else {
            Direction::Right
        }
    } else if delta.y < 0.0 {
        Direction::Up
    } else {
        Direction::Down
    }
}

// -----------------------------------------------------------------------------
// Layout and background
// -----------------------------------------------------------------------------

fn paint_ambient_background(ui: &egui::Ui, screen: egui::Rect, time: f32, game: &Game2048) {
    let painter = ui.painter_at(screen);
    painter.rect_filled(screen, 0.0_f32, COLOR_BACKGROUND);

    let center = screen.center();
    let drift_a = (time * 0.19).sin() * 22.0;
    let drift_b = (time * 0.13 + 1.7).cos() * 26.0;

    painter.circle_filled(
        center + egui::vec2(-screen.width() * 0.25 + drift_a, -screen.height() * 0.24),
        screen.width().min(screen.height()) * 0.58,
        egui::Color32::from_rgba_unmultiplied(17, 100, 145, 17),
    );
    painter.circle_filled(
        center + egui::vec2(screen.width() * 0.29, screen.height() * 0.25 + drift_b),
        screen.width().min(screen.height()) * 0.48,
        egui::Color32::from_rgba_unmultiplied(85, 48, 143, 13),
    );

    let grid = 58.0_f32;
    let (grid_speed_x, grid_speed_y) = match game.phase() {
        BoardPhase::Calm => (0.0_f32, 0.0_f32),
        BoardPhase::Tension => (0.10_f32, 0.045_f32),
        BoardPhase::Inferno => (-0.035_f32, -0.13_f32),
        BoardPhase::Ascended => (0.075_f32, 0.055_f32),
    };
    let grid_offset_x = fract(time * grid_speed_x) * grid;
    let grid_offset_y = fract(time * grid_speed_y) * grid;
    let vertical_count = (screen.width() / grid).ceil() as usize;
    let horizontal_count = (screen.height() / grid).ceil() as usize;

    for column in 0..=(vertical_count + 1) {
        let x = screen.left() - grid + grid_offset_x + column as f32 * grid;
        painter.line_segment(
            [egui::pos2(x, screen.top()), egui::pos2(x, screen.bottom())],
            egui::Stroke::new(
                0.55_f32,
                egui::Color32::from_rgba_unmultiplied(82, 133, 154, 10),
            ),
        );
    }

    for row in 0..=(horizontal_count + 1) {
        let y = screen.top() - grid + grid_offset_y + row as f32 * grid;
        painter.line_segment(
            [egui::pos2(screen.left(), y), egui::pos2(screen.right(), y)],
            egui::Stroke::new(
                0.55_f32,
                egui::Color32::from_rgba_unmultiplied(82, 133, 154, 10),
            ),
        );
    }

    // Small points of light keep the dark background from feeling empty.
    for index in 0..38 {
        let seed = index as f32;
        let x_factor = fract((seed * 0.7548777 + 0.17).sin() * 437.2);
        let y_factor = fract((seed * 0.5698403 + 0.53).sin() * 271.9);
        let twinkle = 0.5 + 0.5 * (time * (0.55 + seed * 0.013) + seed * 1.7).sin();
        let alpha = (7.0 + twinkle * 17.0) as u8;
        painter.circle_filled(
            egui::pos2(
                screen.left() + x_factor * screen.width(),
                screen.top() + y_factor * screen.height(),
            ),
            0.8 + twinkle * 1.1,
            egui::Color32::from_rgba_unmultiplied(139, 202, 221, alpha),
        );
    }

    // The base grid is intentionally quiet. The current game phase adds its
    // own animated world behind it, so the background never feels frozen.
    paint_phase_backdrop(&painter, screen, time, game);

    let edge = screen.shrink(12.0);
    painter.rect_stroke(
        edge,
        12.0,
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(74, 128, 151, 28),
        ),
        egui::StrokeKind::Inside,
    );
}


/// Phase-aware animated backdrops. These effects fill the whole viewport,
/// rather than only decorating the board perimeter. All positions are derived
/// from time and fixed seeds, so the paint loop stays allocation-free.
fn paint_phase_backdrop(
    painter: &egui::Painter,
    screen: egui::Rect,
    time: f32,
    game: &Game2048,
) {
    match game.phase() {
        BoardPhase::Calm => {}
        BoardPhase::Tension => paint_tension_backdrop(painter, screen, time),
        BoardPhase::Inferno => paint_inferno_backdrop(painter, screen, time),
        BoardPhase::Ascended => paint_ascension_backdrop(painter, screen, time),
    }
}

/// 1024: the room becomes a live containment chamber. Red scan fields move
/// across the whole screen, warning rings rotate, and signal particles drift
/// through the space. The board remains almost perfectly still.
fn paint_tension_backdrop(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(56, 4, 17, 24),
    );

    let center = screen.center();
    let short_side = screen.width().min(screen.height());
    let pulse = 0.5 + 0.5 * (time * 2.3).sin();
    let sweep = fract(time * 0.115);

    // Slow rotating warning rings, segmented like a containment scanner.
    for ring in 0..4 {
        let radius = short_side * (0.20 + ring as f32 * 0.145);
        let segments = 76;
        let rotation = -time * (0.10 + ring as f32 * 0.025)
            + ring as f32 * 0.72;
        for segment in 0..segments {
            if (segment + ring * 9) % (ring + 4) == 0 {
                continue;
            }
            let a1 = segment as f32 / segments as f32 * std::f32::consts::TAU + rotation;
            let a2 = (segment as f32 + 0.72) / segments as f32
                * std::f32::consts::TAU
                + rotation;
            let p1 = center + egui::vec2(a1.cos(), a1.sin()) * radius;
            let p2 = center + egui::vec2(a2.cos(), a2.sin()) * radius;
            let alpha = (10.0 + pulse * 8.0) as u8;
            painter.line_segment(
                [p1, p2],
                egui::Stroke::new(
                    if ring == 0 { 1.15_f32 } else { 0.7_f32 },
                    egui::Color32::from_rgba_unmultiplied(255, 54, 68, alpha),
                ),
            );
        }
    }

    // A broad horizontal scanner sweeps from top to bottom with a faint wake.
    let scan_y = screen.top() + sweep * screen.height();
    let wake = egui::Rect::from_min_max(
        egui::pos2(screen.left(), scan_y - 26.0),
        egui::pos2(screen.right(), scan_y + 26.0),
    );
    painter.rect_filled(
        wake,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 20, 42, 7),
    );
    painter.line_segment(
        [egui::pos2(screen.left(), scan_y), egui::pos2(screen.right(), scan_y)],
        egui::Stroke::new(
            1.1_f32,
            egui::Color32::from_rgba_unmultiplied(255, 78, 89, (20.0 + pulse * 26.0) as u8),
        ),
    );

    // A second vertical sweep creates a moving crosshair over the background.
    let vertical_x = screen.left() + fract(time * 0.071 + 0.43) * screen.width();
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(vertical_x - 8.0, screen.top()),
            egui::pos2(vertical_x + 8.0, screen.bottom()),
        ),
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 24, 48, 5),
    );
    painter.line_segment(
        [egui::pos2(vertical_x, screen.top()), egui::pos2(vertical_x, screen.bottom())],
        egui::Stroke::new(
            0.8_f32,
            egui::Color32::from_rgba_unmultiplied(255, 74, 84, 19),
        ),
    );

    // Tiny red signal fragments drift diagonally like unstable telemetry.
    for index in 0..74 {
        let seed = index as f32;
        let x = screen.left()
            + fract(seed * 0.6180339 + time * (0.012 + (index % 5) as f32 * 0.002))
                * screen.width();
        let y = screen.top()
            + fract(seed * 0.4142135 + time * (0.035 + (index % 7) as f32 * 0.004))
                * screen.height();
        let twinkle = 0.5 + 0.5 * (time * 3.1 + seed * 1.7).sin();
        let alpha = (9.0 + twinkle * 24.0) as u8;
        let length = 3.0 + (index % 4) as f32 * 2.5;
        painter.line_segment(
            [egui::pos2(x - length, y + length * 0.45), egui::pos2(x, y)],
            egui::Stroke::new(
                if index % 9 == 0 { 1.35_f32 } else { 0.65_f32 },
                egui::Color32::from_rgba_unmultiplied(255, 83, 91, alpha),
            ),
        );
    }

    // Short warning bars travel along the left and right margins.
    for index in 0..12 {
        let seed = index as f32;
        let y = screen.top()
            + fract(seed * 0.173 + time * (0.07 + (index % 3) as f32 * 0.012))
                * screen.height();
        let width = 8.0 + (index % 4) as f32 * 7.0;
        let alpha = (12.0 + pulse * 22.0) as u8;
        for x in [screen.left() + 14.0, screen.right() - 14.0 - width] {
            painter.line_segment(
                [egui::pos2(x, y), egui::pos2(x + width, y)],
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 54, 67, alpha)),
            );
        }
    }
}

/// 2048: the background becomes a furnace. Large heat currents flow behind the
/// board, smoky light pools drift slowly, and dozens of sparks rise through the
/// whole viewport rather than staying trapped around the board's edges.
fn paint_inferno_backdrop(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(58, 13, 5, 25),
    );

    let center = screen.center();
    let short_side = screen.width().min(screen.height());
    let pulse = 0.5 + 0.5 * (time * 1.35).sin();

    // Broad, slow-moving pools of hot light make the background feel deep.
    for cloud in 0..5 {
        let seed = cloud as f32;
        let angle = time * (0.055 + seed * 0.009) + seed * 1.256637;
        let orbit_x = screen.width() * (0.20 + (cloud % 3) as f32 * 0.13);
        let orbit_y = screen.height() * (0.12 + (cloud % 2) as f32 * 0.17);
        let point = center + egui::vec2(angle.cos() * orbit_x, angle.sin() * orbit_y);
        let radius = short_side * (0.22 + (cloud % 3) as f32 * 0.085);
        let color = if cloud % 2 == 0 {
            egui::Color32::from_rgba_unmultiplied(219, 44, 8, 8)
        } else {
            egui::Color32::from_rgba_unmultiplied(255, 113, 24, 7)
        };
        painter.circle_filled(point, radius, color);
    }

    // Flowing heat ribbons snake upward across the complete background.
    for ribbon in 0..8 {
        let seed = ribbon as f32;
        let base_y = screen.top() + (ribbon as f32 + 0.5) / 8.0 * screen.height();
        let mut previous = None;
        for step in 0..42 {
            let u = step as f32 / 41.0;
            let x = screen.left() + u * screen.width();
            let wave_a = (u * 8.0 + time * (0.45 + seed * 0.025) + seed * 1.7).sin();
            let wave_b = (u * 15.0 - time * 0.32 + seed * 2.3).cos();
            let y = base_y + wave_a * (15.0 + (ribbon % 3) as f32 * 5.0) + wave_b * 5.0;
            let point = egui::pos2(x, y);
            if let Some(old) = previous {
                let hue = if ribbon % 3 == 0 {
                    egui::Color32::from_rgba_unmultiplied(255, 174, 76, 17)
                } else {
                    egui::Color32::from_rgba_unmultiplied(255, 75, 26, 13)
                };
                painter.line_segment(
                    [old, point],
                    egui::Stroke::new((1.0 + pulse * 1.2) * (1.0 + (ribbon % 2) as f32) , hue),
                );
            }
            previous = Some(point);
        }
    }

    // Rising embers: positions wrap so the field is continuously replenished.
    for index in 0..132 {
        let seed = index as f32;
        let speed = 0.055 + (index % 9) as f32 * 0.009;
        let travel = fract(time * speed + seed * 0.173);
        let x_base = fract(seed * 0.6180339 + 0.19) * screen.width();
        let sway = (time * (0.7 + (index % 5) as f32 * 0.13) + seed * 2.1).sin()
            * (5.0 + (index % 6) as f32 * 3.0);
        let x = screen.left() + x_base + sway;
        let y = screen.bottom() - travel * (screen.height() + 24.0) + 12.0;
        let bright = 0.5 + 0.5 * (time * 2.0 + seed * 1.9).sin();
        let alpha = ((1.0 - travel * 0.42) * (38.0 + bright * 105.0)).clamp(0.0, 155.0) as u8;
        let size = (0.7 + (index % 4) as f32 * 0.42) * (0.7 + bright * 0.45);
        let color = if index % 5 == 0 {
            egui::Color32::from_rgba_unmultiplied(255, 226, 145, alpha)
        } else if index % 3 == 0 {
            egui::Color32::from_rgba_unmultiplied(255, 124, 42, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(255, 62, 18, alpha)
        };
        let tail = egui::pos2(x - sway * 0.06, y + 4.0 + size * 4.0);
        let point = egui::pos2(x, y);
        painter.line_segment(
            [tail, point],
            egui::Stroke::new(size.max(0.75), with_alpha(color, 0.65)),
        );
        painter.circle_filled(point, size, color);
    }

    // A moving lower furnace glow grounds the scene without covering the UI.
    let glow_y = screen.bottom() - short_side * (0.10 + pulse * 0.035);
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(screen.left(), glow_y),
            screen.right_bottom(),
        ),
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 54, 12, (5.0 + pulse * 7.0) as u8),
    );
}

/// 4096: the static grid gives way to a living cosmic rift. Slowly rotating
/// spiral arms, drifting nebulae, giant orbital ellipses and a parallax star
/// field continue moving long after the initial breach animation has finished.
fn paint_ascension_backdrop(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(12, 13, 48, 31),
    );

    let center = screen.center();
    let short_side = screen.width().min(screen.height());
    let long_side = screen.width().max(screen.height());
    let breathe = 0.5 + 0.5 * (time * 0.42).sin();

    // Drifting nebula masses. Their motion is slow and broad, creating depth
    // without the distracting shake from the earlier version.
    for cloud in 0..7 {
        let seed = cloud as f32;
        let angle = time * (0.035 + seed * 0.004) + seed * 0.8975979;
        let point = center
            + egui::vec2(
                angle.cos() * screen.width() * (0.18 + (cloud % 3) as f32 * 0.11),
                angle.sin() * screen.height() * (0.16 + (cloud % 2) as f32 * 0.15),
            );
        let radius = short_side * (0.19 + (cloud % 4) as f32 * 0.055);
        let color = match cloud % 4 {
            0 => egui::Color32::from_rgba_unmultiplied(36, 104, 214, 9),
            1 => egui::Color32::from_rgba_unmultiplied(126, 62, 211, 10),
            2 => egui::Color32::from_rgba_unmultiplied(20, 171, 183, 8),
            _ => egui::Color32::from_rgba_unmultiplied(190, 133, 255, 7),
        };
        painter.circle_filled(point, radius, color);
    }

    // Three immense spiral arms rotate around the viewport. The board covers
    // their center, leaving luminous arcs visible around all four sides.
    for arm in 0..3 {
        let seed = arm as f32;
        let arm_offset = seed * std::f32::consts::TAU / 3.0;
        let mut previous_outer = None;
        let mut previous_inner = None;
        for step in 0..68 {
            let u = step as f32 / 67.0;
            let radius = short_side * (0.055 + u * 0.78);
            let angle = u * std::f32::consts::TAU * 1.48
                + arm_offset
                + time * (0.075 + seed * 0.009);
            let width_warp = 1.0 + 0.075 * (time * 0.31 + u * 8.0 + seed).sin();
            let point = center
                + egui::vec2(
                    angle.cos() * radius * width_warp * (screen.width() / short_side),
                    angle.sin() * radius * width_warp * (screen.height() / short_side),
                );
            if let Some(old) = previous_outer {
                let color = match arm {
                    0 => egui::Color32::from_rgba_unmultiplied(76, 164, 255, (23.0 + breathe * 12.0) as u8),
                    1 => egui::Color32::from_rgba_unmultiplied(185, 102, 255, (25.0 + breathe * 13.0) as u8),
                    _ => egui::Color32::from_rgba_unmultiplied(50, 222, 209, (20.0 + breathe * 11.0) as u8),
                };
                painter.line_segment([old, point], egui::Stroke::new(10.0_f32, with_alpha(color, 0.72)));
                painter.line_segment([old, point], egui::Stroke::new(1.8_f32, color));
            }
            previous_outer = Some(point);

            // A second, thinner companion strand gives the spiral a braided,
            // dimensional look as it slowly precesses.
            let inner_angle = angle + 0.24 + (u * 10.0 + time * 0.24).sin() * 0.045;
            let inner_radius = radius * 0.88;
            let companion = center
                + egui::vec2(
                    inner_angle.cos() * inner_radius * (screen.width() / short_side),
                    inner_angle.sin() * inner_radius * (screen.height() / short_side),
                );
            if let Some(old) = previous_inner {
                painter.line_segment(
                    [old, companion],
                    egui::Stroke::new(
                        0.85_f32,
                        egui::Color32::from_rgba_unmultiplied(164, 205, 255, 20),
                    ),
                );
            }
            previous_inner = Some(companion);
        }
    }

    // Huge partial orbit rings, larger than the board, rotate in opposing
    // directions. Their broken segments make the background visibly alive.
    for orbit in 0..4 {
        let seed = orbit as f32;
        let radius_x = screen.width() * (0.27 + seed * 0.105);
        let radius_y = screen.height() * (0.25 + seed * 0.115);
        let direction = if orbit % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
        let rotation = time * (0.035 + seed * 0.012) * direction + seed * 0.48;
        let segments = 82;
        for segment in 0..segments {
            if (segment + orbit * 11) % (orbit + 4) == 0 {
                continue;
            }
            let a1 = segment as f32 / segments as f32 * std::f32::consts::TAU + rotation;
            let a2 = (segment as f32 + 0.78) / segments as f32 * std::f32::consts::TAU + rotation;
            let point_a = center + egui::vec2(a1.cos() * radius_x, a1.sin() * radius_y);
            let point_b = center + egui::vec2(a2.cos() * radius_x, a2.sin() * radius_y);
            let (r, g, b) = match orbit % 3 {
                0 => (74, 175, 255),
                1 => (164, 106, 255),
                _ => (57, 204, 207),
            };
            let alpha = (13.0 + breathe * 12.0 + if segment % 13 == 0 { 12.0 } else { 0.0 }) as u8;
            painter.line_segment(
                [point_a, point_b],
                egui::Stroke::new(
                    if segment % 13 == 0 { 1.35_f32 } else { 0.65_f32 },
                    egui::Color32::from_rgba_unmultiplied(r, g, b, alpha),
                ),
            );
        }
    }

    // Parallax starfield. Stars drift at different speeds and some leave a
    // short luminous trail, giving the impression of forward motion through a
    // huge space rather than a static wallpaper.
    for index in 0..136 {
        let seed = index as f32;
        let speed = 0.022 + (index % 11) as f32 * 0.0038;
        let x_factor = fract(seed * 0.7548777 + 0.11 + time * speed * (if index % 2 == 0 { 1.0 } else { -0.58 }));
        let y_factor = fract(seed * 0.5698403 + 0.37 + time * speed * (0.42 + (index % 5) as f32 * 0.13));
        let point = egui::pos2(
            screen.left() + x_factor * screen.width(),
            screen.top() + y_factor * screen.height(),
        );
        let twinkle = 0.5 + 0.5 * (time * (0.8 + (index % 7) as f32 * 0.14) + seed * 2.3).sin();
        let radius = 0.55 + twinkle * (if index % 13 == 0 { 1.9 } else { 0.85 });
        let alpha = (21.0 + twinkle * 68.0) as u8;
        let color = match index % 5 {
            0 => egui::Color32::from_rgba_unmultiplied(150, 203, 255, alpha),
            1 => egui::Color32::from_rgba_unmultiplied(213, 174, 255, alpha),
            2 => egui::Color32::from_rgba_unmultiplied(111, 240, 222, alpha),
            _ => egui::Color32::from_rgba_unmultiplied(222, 235, 255, alpha),
        };
        painter.circle_filled(point, radius, color);
        if index % 9 == 0 {
            let trail = point - egui::vec2(4.0 + twinkle * 5.0, 2.0 + twinkle * 2.0);
            painter.line_segment(
                [trail, point],
                egui::Stroke::new(0.8_f32, with_alpha(color, 0.58)),
            );
        }
    }

    // A moving lens flare travels around the screen edge and softly illuminates
    // the nebula. It remains subtle enough not to compete with the tile values.
    let flare_angle = time * 0.12;
    let flare_center = center
        + egui::vec2(
            flare_angle.cos() * screen.width() * 0.39,
            flare_angle.sin() * screen.height() * 0.38,
        );
    painter.circle_filled(
        flare_center,
        long_side * 0.095,
        egui::Color32::from_rgba_unmultiplied(76, 165, 255, (9.0 + breathe * 7.0) as u8),
    );
    painter.circle_filled(
        flare_center,
        long_side * 0.035,
        egui::Color32::from_rgba_unmultiplied(156, 207, 255, (9.0 + breathe * 12.0) as u8),
    );
}

fn paint_heading(
    ui: &egui::Ui,
    center_x: f32,
    top: f32,
    scale: f32,
    time: f32,
    game: &Game2048,
) {
    let painter = ui.painter();
    let breathe = 0.5 + 0.5 * (time * 0.8).sin();
    let accent_alpha = (150.0 + breathe * 80.0) as u8;

    painter.text(
        egui::pos2(center_x, top + 5.0 * scale),
        egui::Align2::CENTER_CENTER,
        "N E X U S   /   H I D D E N   M O D U L E",
        egui::FontId::monospace(8.5 * scale),
        egui::Color32::from_rgba_unmultiplied(91, 220, 245, accent_alpha),
    );

    let (main_title, title_color) = match game.phase() {
        BoardPhase::Calm => ("2048", COLOR_TEXT),
        BoardPhase::Tension => ("1024", egui::Color32::from_rgb(255, 116, 113)),
        BoardPhase::Inferno => ("2048", egui::Color32::from_rgb(255, 183, 109)),
        BoardPhase::Ascended => ("4096", egui::Color32::from_rgb(173, 220, 255)),
    };
    painter.text(
        egui::pos2(center_x, top + 29.0 * scale),
        egui::Align2::CENTER_CENTER,
        main_title,
        egui::FontId::proportional(35.0 * scale),
        title_color,
    );

    let (subtitle, subtitle_color) = match game.phase() {
        BoardPhase::Calm => ("MERGE THE NUMBERS. REACH THE IMPOSSIBLE.", COLOR_MUTED),
        BoardPhase::Tension => (
            "CRITICAL MASS DETECTED  //  STABILITY FAILING",
            egui::Color32::from_rgb(255, 112, 105),
        ),
        BoardPhase::Inferno => (
            "THERMAL RUNAWAY  //  THE BOARD IS BURNING",
            egui::Color32::from_rgb(255, 166, 86),
        ),
        BoardPhase::Ascended => (
            "CORE BREACH  //  REALITY IS NO LONGER STABLE",
            egui::Color32::from_rgb(151, 204, 255),
        ),
    };
    painter.text(
        egui::pos2(center_x, top + 57.0 * scale),
        egui::Align2::CENTER_CENTER,
        subtitle,
        egui::FontId::monospace(8.0 * scale),
        subtitle_color,
    );
}

fn paint_score_card(
    ui: &egui::Ui,
    rect: egui::Rect,
    label: &str,
    value: u32,
    is_score: bool,
    scale: f32,
    now: f64,
    pulse_started_at: Option<f64>,
    last_gain: u32,
) {
    let painter = ui.painter();
    let pulse = pulse_started_at
        .map(|started| (1.0 - ((now - started) / 0.9) as f32).clamp(0.0, 1.0))
        .unwrap_or(0.0);
    let expansion = if is_score { pulse * 2.0 * scale } else { 0.0 };
    let card = rect.expand(expansion);

    painter.rect_filled(
        card.translate(egui::vec2(0.0, 3.0 * scale)),
        10.0 * scale,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 70),
    );
    painter.rect_filled(card, 10.0 * scale, COLOR_PANEL);
    painter.rect_stroke(
        card,
        10.0 * scale,
        egui::Stroke::new(
            1.0_f32,
            if is_score {
                egui::Color32::from_rgb(38, 101, 120)
            } else {
                egui::Color32::from_rgb(42, 70, 91)
            },
        ),
        egui::StrokeKind::Inside,
    );

    painter.text(
        egui::pos2(card.center().x, card.top() + 13.0 * scale),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(8.0 * scale),
        COLOR_MUTED,
    );
    painter.text(
        egui::pos2(card.center().x, card.top() + 36.0 * scale),
        egui::Align2::CENTER_CENTER,
        value.to_string(),
        egui::FontId::proportional(19.0 * scale + pulse * 2.0 * scale),
        if is_score { COLOR_TEXT } else { COLOR_CYAN },
    );

    if is_score && pulse > 0.05 && last_gain > 0 {
        let float_y = card.top() - 4.0 * scale - pulse * 18.0 * scale;
        painter.text(
            egui::pos2(card.right() - 9.0 * scale, float_y),
            egui::Align2::RIGHT_CENTER,
            format!("+{last_gain}"),
            egui::FontId::proportional(10.0 * scale),
            egui::Color32::from_rgba_unmultiplied(111, 240, 203, (pulse * 255.0) as u8),
        );
    }
}

// -----------------------------------------------------------------------------
// Board and tile rendering
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Progressive board events: tension, inferno and ascension
// -----------------------------------------------------------------------------

fn board_shake_offset(game: &Game2048, now: f64, scale: f32) -> egui::Vec2 {
    // The board itself should remain readable and comfortable to play. Most of
    // the tension now comes from the surrounding world, with only a tiny
    // heartbeat-like positional response here.
    let (started_at, amplitude) = match game.phase() {
        BoardPhase::Calm => return egui::Vec2::ZERO,
        BoardPhase::Tension => (game.tension_started_at.unwrap_or(now), 0.28_f32),
        BoardPhase::Inferno => (game.flames_started_at.unwrap_or(now), 0.15_f32),
        BoardPhase::Ascended => (game.ascension_started_at.unwrap_or(now), 0.045_f32),
    };

    let elapsed = (now - started_at).max(0.0) as f32;
    let heartbeat = (0.5 + 0.5 * (elapsed * 2.2).sin()).powi(9);
    let whisper = (elapsed * 8.0).sin() * amplitude * 0.14;
    let pulse = heartbeat * amplitude * 0.18;

    egui::vec2(
        (elapsed * 6.1).sin() * amplitude * 0.34 + whisper,
        (elapsed * 5.3 + 0.8).cos() * amplitude * 0.27 + pulse,
    ) * scale
}

fn paint_board_stage_effects(
    ui: &egui::Ui,
    screen: egui::Rect,
    board: egui::Rect,
    game: &Game2048,
    now: f64,
    scale: f32,
) {
    match game.phase() {
        BoardPhase::Calm => {}
        BoardPhase::Tension => {
            paint_tension_effects(
                ui,
                screen,
                board,
                now,
                game.tension_started_at.unwrap_or(now),
                scale,
            );
        }
        BoardPhase::Inferno => {
            paint_flame_effects(
                ui,
                board,
                now,
                game.flames_started_at.unwrap_or(now),
                scale,
            );
        }
        BoardPhase::Ascended => {
            paint_ascension_effects(
                ui,
                screen,
                board,
                game,
                now,
                game.ascension_started_at.unwrap_or(now),
                scale,
            );
        }
    }
}

/// The 1024 state is intentionally uncomfortable but restrained: a pulse like
/// a heartbeat, jittering corners, intermittent scanline interference, and a
/// small amount of deterministic visual static.
fn paint_tension_effects(
    ui: &egui::Ui,
    screen: egui::Rect,
    board: egui::Rect,
    now: f64,
    started_at: f64,
    scale: f32,
) {
    let elapsed = (now - started_at).max(0.0) as f32;
    let painter = ui.painter_at(screen);
    let heartbeat = (0.5 + 0.5 * (elapsed * 2.7).sin()).powi(7);
    let flicker = 0.5 + 0.5 * (elapsed * 11.0 + (elapsed * 2.1).sin()).sin();
    let severity = (0.25 + (elapsed / 5.0).clamp(0.0, 0.55) + heartbeat * 0.18).min(0.92);

    painter.rect_filled(
        board.expand(22.0 * scale),
        27.0 * scale,
        egui::Color32::from_rgba_unmultiplied(120, 10, 22, (severity * 15.0) as u8),
    );
    painter.rect_stroke(
        board.expand(4.0 * scale),
        23.0 * scale,
        egui::Stroke::new(
            (1.0 + heartbeat * 2.2) * scale,
            egui::Color32::from_rgba_unmultiplied(255, 58, 65, (110.0 + heartbeat * 125.0) as u8),
        ),
        egui::StrokeKind::Outside,
    );
    painter.rect_stroke(
        board.expand((8.0 + flicker * 4.0) * scale),
        27.0 * scale,
        egui::Stroke::new(
            1.0_f32 * scale,
            egui::Color32::from_rgba_unmultiplied(184, 37, 56, (26.0 + flicker * 42.0) as u8),
        ),
        egui::StrokeKind::Outside,
    );

    // Four offset corner marks make the board feel like a containment field.
    let bracket_color = egui::Color32::from_rgba_unmultiplied(
        255,
        77,
        82,
        (95.0 + heartbeat * 125.0) as u8,
    );
    let arm = 27.0 * scale;
    let inset = 13.0 * scale;
    let corners = [
        (egui::pos2(board.left() - inset, board.top() - inset), 1.0_f32, 1.0_f32),
        (egui::pos2(board.right() + inset, board.top() - inset), -1.0_f32, 1.0_f32),
        (egui::pos2(board.left() - inset, board.bottom() + inset), 1.0_f32, -1.0_f32),
        (egui::pos2(board.right() + inset, board.bottom() + inset), -1.0_f32, -1.0_f32),
    ];
    for (point, sx, sy) in corners {
        painter.line_segment(
            [point, point + egui::vec2(arm * sx, 0.0)],
            egui::Stroke::new(1.5_f32 * scale, bracket_color),
        );
        painter.line_segment(
            [point, point + egui::vec2(0.0, arm * sy)],
            egui::Stroke::new(1.5_f32 * scale, bracket_color),
        );
    }

    // A few horizontal interference lines sweep across the outer field.
    for line in 0..9 {
        let phase = fract(elapsed * (0.12 + line as f32 * 0.007) + line as f32 * 0.173);
        let y = screen.top() + phase * screen.height();
        let distance_to_board = if y < board.top() {
            board.top() - y
        } else if y > board.bottom() {
            y - board.bottom()
        } else {
            0.0
        };
        if distance_to_board < 16.0 * scale || distance_to_board > 105.0 * scale {
            continue;
        }
        let x_shift = (elapsed * 3.0 + line as f32 * 5.1).sin() * 22.0 * scale;
        let x1 = board.left() - 65.0 * scale + x_shift;
        let x2 = board.right() + 65.0 * scale + x_shift;
        painter.line_segment(
            [egui::pos2(x1, y), egui::pos2(x2, y)],
            egui::Stroke::new(
                (if line % 3 == 0 { 1.2_f32 } else { 0.6_f32 }) * scale,
                egui::Color32::from_rgba_unmultiplied(255, 70, 76, (9.0 + flicker * 20.0) as u8),
            ),
        );
    }

    // Static fragments live outside the board and never cover the numbers.
    for index in 0..26 {
        let seed = index as f32;
        let side = index % 4;
        let travel = fract(elapsed * (0.19 + seed * 0.002) + seed * 0.381);
        let tangent = (fract(seed * 0.6180339 + 0.13) - 0.5) * board.width() * 0.84;
        let outward = 18.0 * scale + travel * 40.0 * scale;
        let point = match side {
            0 => egui::pos2(board.left() + board.width() * 0.5 + tangent, board.top() - outward),
            1 => egui::pos2(board.right() + outward, board.top() + board.height() * 0.5 + tangent),
            2 => egui::pos2(board.left() + board.width() * 0.5 + tangent, board.bottom() + outward),
            _ => egui::pos2(board.left() - outward, board.top() + board.height() * 0.5 + tangent),
        };
        let alpha = ((1.0 - travel) * (48.0 + flicker * 55.0)).clamp(0.0, 110.0) as u8;
        painter.circle_filled(
            point,
            (0.8 + (seed % 3.0) * 0.45) * scale,
            egui::Color32::from_rgba_unmultiplied(255, 91, 94, alpha),
        );
    }

    // Brief red pulses wash the very perimeter, like warning lights flashing.
    let pulse_alpha = (heartbeat * 18.0 + flicker * 4.0) as u8;
    painter.rect_filled(
        egui::Rect::from_min_max(screen.min, egui::pos2(screen.right(), screen.top() + 4.0 * scale)),
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 26, 42, pulse_alpha),
    );
}

fn flame_side_geometry(board: egui::Rect, side: usize, along: f32) -> (egui::Vec2, egui::Vec2, egui::Pos2) {
    match side {
        0 => (
            egui::vec2(1.0, 0.0),
            egui::vec2(0.0, -1.0),
            egui::pos2(board.left() + along * board.width(), board.top() + 1.0),
        ),
        1 => (
            egui::vec2(1.0, 0.0),
            egui::vec2(0.0, 1.0),
            egui::pos2(board.left() + along * board.width(), board.bottom() - 1.0),
        ),
        2 => (
            egui::vec2(0.0, 1.0),
            egui::vec2(-1.0, 0.0),
            egui::pos2(board.left() + 1.0, board.top() + along * board.height()),
        ),
        _ => (
            egui::vec2(0.0, 1.0),
            egui::vec2(1.0, 0.0),
            egui::pos2(board.right() - 1.0, board.top() + along * board.height()),
        ),
    }
}

fn draw_flame_tongue(
    painter: &egui::Painter,
    base: egui::Pos2,
    tangent: egui::Vec2,
    outward: egui::Vec2,
    height: f32,
    width: f32,
    sway: f32,
    color: egui::Color32,
) {
    let left = base - tangent * (width * 0.50);
    let right = base + tangent * (width * 0.50);
    let shoulder_left = base - tangent * (width * 0.34) + outward * (height * 0.48);
    let shoulder_right = base + tangent * (width * 0.31) + outward * (height * 0.40);
    let tip = base + tangent * sway + outward * height;
    let points = vec![left, shoulder_left, tip, shoulder_right, right];
    painter.add(egui::Shape::convex_polygon(points, color, egui::Stroke::NONE));
}

/// A hot perimeter made from tapered, individually animated flame tongues and
/// embers. It is rendered outside the hit area, leaving every tile swipeable.
fn paint_flame_effects(
    ui: &egui::Ui,
    board: egui::Rect,
    now: f64,
    started_at: f64,
    scale: f32,
) {
    let elapsed = (now - started_at).max(0.0) as f32;
    let painter = ui.painter_at(board.expand(66.0 * scale));
    let pulse = 0.5 + 0.5 * (elapsed * 2.6).sin();

    painter.rect_stroke(
        board.expand(5.0 * scale),
        25.0 * scale,
        egui::Stroke::new(
            (2.0 + pulse * 1.7) * scale,
            egui::Color32::from_rgba_unmultiplied(255, 100, 34, (105.0 + pulse * 120.0) as u8),
        ),
        egui::StrokeKind::Outside,
    );
    painter.rect_stroke(
        board.expand(11.0 * scale),
        29.0 * scale,
        egui::Stroke::new(
            2.0_f32 * scale,
            egui::Color32::from_rgba_unmultiplied(236, 55, 22, (22.0 + pulse * 34.0) as u8),
        ),
        egui::StrokeKind::Outside,
    );

    for side_index in 0..4 {
        for flame_index in 0..19 {
            let seed = flame_index as f32 + side_index as f32 * 13.7;
            let along = (flame_index as f32 + 0.5) / 19.0;
            let (tangent, outward, base) = flame_side_geometry(board, side_index, along);
            let wave = 0.5 + 0.5 * (elapsed * (7.0 + (seed % 4.0)) + seed * 1.73).sin();
            let flutter = (elapsed * 13.0 + seed * 2.31).sin();
            let height = (8.0 + wave * 22.0 + (seed % 3.0) * 2.8) * scale;
            let width = (7.0 + (seed % 4.0) * 2.2 + wave * 3.5) * scale;
            let sway = flutter * width * 0.34;

            draw_flame_tongue(
                &painter,
                base,
                tangent,
                outward,
                height,
                width,
                sway,
                egui::Color32::from_rgba_unmultiplied(255, 74, 22, (105.0 + wave * 105.0) as u8),
            );
            draw_flame_tongue(
                &painter,
                base + outward * (2.0 * scale),
                tangent,
                outward,
                height * 0.59,
                width * 0.43,
                sway * 0.55,
                egui::Color32::from_rgba_unmultiplied(255, 190, 64, (82.0 + wave * 115.0) as u8),
            );
        }
    }

    // Embers lift away from all four edges in staggered streams.
    for index in 0..72 {
        let seed = index as f32;
        let side = index % 4;
        let age = fract(now as f32 * (0.24 + (seed % 7.0) * 0.009) + seed * 0.173);
        let along = fract(seed * 0.6180339 + 0.21);
        let tangent_offset = (along - 0.5) * board.width() * 0.96
            + (elapsed * (1.6 + seed * 0.006) + seed).sin() * 7.0 * scale;
        let distance = (5.0 + age * 48.0) * scale;
        let point = match side {
            0 => egui::pos2(board.center().x + tangent_offset, board.top() - distance),
            1 => egui::pos2(board.right() + distance, board.center().y + tangent_offset),
            2 => egui::pos2(board.center().x + tangent_offset, board.bottom() + distance),
            _ => egui::pos2(board.left() - distance, board.center().y + tangent_offset),
        };
        let alpha = ((1.0 - age) * (85.0 + pulse * 105.0)).clamp(0.0, 210.0) as u8;
        let radius = (0.8 + (seed % 3.0) * 0.45) * scale;
        let color = if index % 4 == 0 {
            egui::Color32::from_rgba_unmultiplied(255, 226, 130, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(255, 93, 34, alpha)
        };
        painter.circle_filled(point, radius, color);
        if index % 5 == 0 {
            painter.circle_filled(point, radius * 2.7, with_alpha(color, 0.16));
        }
    }
}

/// A one-shot reality-break event at 4096. The game board is painted afterwards
/// and remains fully interactive; the spectacle lives behind and around it.
fn paint_ascension_effects(
    ui: &egui::Ui,
    screen: egui::Rect,
    board: egui::Rect,
    game: &Game2048,
    now: f64,
    started_at: f64,
    scale: f32,
) {
    let elapsed = (now - started_at).max(0.0) as f32;
    let painter = ui.painter_at(screen);
    let short_side = screen.width().min(screen.height());
    let center = board.center();
    let intro = (1.0 - (elapsed / 6.5)).clamp(0.0, 1.0);
    let flash = (1.0 - elapsed / 0.72).clamp(0.0, 1.0);
    let surge = (0.5 + 0.5 * (elapsed * 1.8).sin()).powi(3);

    // The initial core flare briefly floods the entire world with cold light.
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(166, 216, 255, (flash * 118.0) as u8),
    );
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(32, 12, 72, (intro * 16.0) as u8),
    );

    // Expanding shockwaves ripple from the board's center.
    for ring in 0..11 {
        let age = elapsed - ring as f32 * 0.115;
        if age < 0.0 || age > 5.6 {
            continue;
        }
        let progress = age / 5.6;
        let radius = board.width() * 0.48 + progress * short_side * 0.72;
        let fade = (1.0 - progress).powf(1.2);
        let color = if ring % 2 == 0 { COLOR_CYAN } else { COLOR_PURPLE };
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new(
                (1.0 + fade * 2.4) * scale,
                with_alpha(color, fade * (0.34 + flash * 0.24)),
            ),
        );
    }

    // Rotating radial beams form a huge dimensional aperture behind the board.
    let rotation = elapsed * 0.19;
    if elapsed < 7.0 {
      for ray in 0..88 {
        let angle = ray as f32 / 88.0 * std::f32::consts::TAU + rotation;
        let inner = board.width() * 0.69;
        let outer = short_side * (0.48 + (ray % 5) as f32 * 0.045);
        let start = center + egui::vec2(angle.cos(), angle.sin()) * inner;
        let end = center + egui::vec2(angle.cos(), angle.sin()) * outer;
        let color = match ray % 5 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            _ => COLOR_PURPLE,
        };
        let strength = if ray % 7 == 0 { 0.42 } else { 0.13 };
        painter.line_segment(
            [start, end],
            egui::Stroke::new(
                (if ray % 7 == 0 { 1.8_f32 } else { 0.7_f32 }) * scale,
                with_alpha(color, strength * (0.25 + intro * 0.75)),
            ),
        );
      }
    }

    // Three segmented orbital rings rotate in opposite directions, remaining
    // visible around the square board like the rings of a contained star.
    let orbit_count = if elapsed < 6.5 { 3 } else { 2 };
    let orbit_segments = if elapsed < 6.5 { 56 } else { 32 };
    for orbit in 0..orbit_count {
        let radius_x = board.width() * (0.77 + orbit as f32 * 0.105);
        let radius_y = board.height() * (0.77 + orbit as f32 * 0.105);
        let direction = if orbit % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
        let offset = elapsed * (0.16 + orbit as f32 * 0.045) * direction;
        for segment in 0..orbit_segments {
            if (segment + orbit * 7) % (orbit + 3) == 0 {
                continue;
            }
            let a1 = segment as f32 / orbit_segments as f32 * std::f32::consts::TAU + offset;
            let a2 = (segment as f32 + 0.78) / orbit_segments as f32 * std::f32::consts::TAU + offset;
            let p1 = center + egui::vec2(a1.cos() * radius_x, a1.sin() * radius_y);
            let p2 = center + egui::vec2(a2.cos() * radius_x, a2.sin() * radius_y);
            let color = if (segment + orbit) % 3 == 0 { COLOR_CYAN } else { COLOR_PURPLE };
            painter.line_segment(
                [p1, p2],
                egui::Stroke::new(
                    (1.0 + surge * 0.7) * scale,
                    with_alpha(color, 0.17 + intro * 0.26),
                ),
            );
        }
    }

    // Lightning fractures jump from the screen's edges toward the 4096 source.
    // Their geometry is deterministic, so no allocations or random calls are
    // needed in the high-frequency paint loop.
    let origin = game
        .ascension_origin
        .and_then(|index| board_cells(board).get(index).copied())
        .map(|cell| cell.center())
        .unwrap_or(center);
    if elapsed < 6.3 {
      for bolt in 0..12 {
        let seed = bolt as f32;
        let angle = seed / 12.0 * std::f32::consts::TAU + elapsed * 0.09;
        let source_radius = short_side * 0.69;
        let source = center + egui::vec2(angle.cos(), angle.sin()) * source_radius;
        let segments = 7;
        let mut previous = source;
        for step in 1..=segments {
            let t = step as f32 / segments as f32;
            let base = egui::pos2(
                source.x + (origin.x - source.x) * t,
                source.y + (origin.y - source.y) * t,
            );
            let perpendicular = egui::vec2(-angle.sin(), angle.cos());
            let jagged = (elapsed * 17.0 + seed * 7.1 + step as f32 * 3.7).sin()
                * (1.0 - t) * 24.0 * scale;
            let point = if step == segments {
                origin
            } else {
                base + perpendicular * jagged
            };
            let alpha = (0.10 + intro * 0.28 + flash * 0.20) * (1.0 - t * 0.38);
            painter.line_segment(
                [previous, point],
                egui::Stroke::new(3.4_f32 * scale, with_alpha(COLOR_PURPLE, alpha * 0.28)),
            );
            painter.line_segment(
                [previous, point],
                egui::Stroke::new(1.1_f32 * scale, with_alpha(COLOR_CYAN, alpha)),
            );
            previous = point;
        }
      }
    }

    // Reality fractures radiate from the 4096 tile. Each crack is a short,
    // jagged chain with a faint violet underglow and a cold cyan core.
    if elapsed < 3.9 {
        let crack_fade = (1.0 - elapsed / 3.9).clamp(0.0, 1.0);
        for crack in 0..18 {
            let seed = crack as f32;
            let angle = seed / 18.0 * std::f32::consts::TAU
                + (seed * 3.71).sin() * 0.10
                + elapsed * 0.07;
            let direction = egui::vec2(angle.cos(), angle.sin());
            let perpendicular = egui::vec2(-direction.y, direction.x);
            let mut previous = origin;

            for step in 1..=6 {
                let progress = step as f32 / 6.0;
                let distance = short_side * (0.12 + progress * 0.67);
                let jagged = (elapsed * 10.0 + seed * 5.3 + step as f32 * 4.7).sin()
                    * (1.0 - progress * 0.35)
                    * 13.0
                    * scale;
                let point = origin + direction * distance + perpendicular * jagged;
                let alpha = crack_fade * (0.12 + (1.0 - progress) * 0.22);
                painter.line_segment(
                    [previous, point],
                    egui::Stroke::new(3.0_f32 * scale, with_alpha(COLOR_PURPLE, alpha * 0.34)),
                );
                painter.line_segment(
                    [previous, point],
                    egui::Stroke::new(0.85_f32 * scale, with_alpha(COLOR_CYAN, alpha)),
                );
                previous = point;
            }

            // A smaller branch splits off some of the main fractures.
            if crack % 3 == 0 {
                let branch_origin = origin + direction * (short_side * 0.34);
                let branch_angle = angle + if crack % 2 == 0 { 0.62 } else { -0.62 };
                let branch_direction = egui::vec2(branch_angle.cos(), branch_angle.sin());
                let branch_perpendicular = egui::vec2(-branch_direction.y, branch_direction.x);
                let branch_end = branch_origin
                    + branch_direction * (short_side * 0.25)
                    + branch_perpendicular * (elapsed * 7.0 + seed).sin() * 9.0 * scale;
                painter.line_segment(
                    [branch_origin, branch_end],
                    egui::Stroke::new(2.2_f32 * scale, with_alpha(COLOR_PURPLE, crack_fade * 0.16)),
                );
                painter.line_segment(
                    [branch_origin, branch_end],
                    egui::Stroke::new(0.7_f32 * scale, with_alpha(COLOR_CYAN, crack_fade * 0.38)),
                );
            }
        }
    }

    // A cloud of orbiting fragments makes the event feel like the board has
    // shattered and reassembled into a new state of matter.
    let fragment_count = if elapsed < 6.5 { 104 } else { 48 };
    for index in 0..fragment_count {
        let seed = index as f32;
        let direction = if index % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
        let angle = seed * 2.3999632 + elapsed * (0.45 + (seed % 5.0) * 0.045) * direction;
        let orbit = board.width() * (0.67 + fract(seed * 0.7548777) * 0.50);
        let wobble = (elapsed * 2.2 + seed * 1.9).sin() * 8.0 * scale;
        let point = center
            + egui::vec2(angle.cos(), angle.sin()) * (orbit + wobble);
        let alpha = (0.20 + surge * 0.48 + intro * 0.22).clamp(0.0, 0.85);
        let color = match index % 4 {
            0 => COLOR_GOLD,
            1 => COLOR_CYAN,
            2 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(225, 238, 255),
        };
        let radius = (0.8 + (seed % 3.0) * 0.55) * scale;
        painter.circle_filled(point, radius, with_alpha(color, alpha));
        if index % 6 == 0 {
            let tail = point - egui::vec2(angle.cos(), angle.sin()) * (8.0 + surge * 9.0) * scale;
            painter.line_segment(
                [tail, point],
                egui::Stroke::new(1.0_f32 * scale, with_alpha(color, alpha * 0.48)),
            );
        }
    }

    // The 4096 tile sends a local pulse through the orbital field.
    painter.circle_stroke(
        origin,
        board.width() * (0.10 + fract(elapsed * 0.23) * 0.72),
        egui::Stroke::new(
            1.8_f32 * scale,
            with_alpha(COLOR_CYAN, (1.0 - fract(elapsed * 0.23)) * 0.62),
        ),
    );

    // A brief status flare beneath the header, never over the play area.
    let banner_y = board.top() - 10.0 * scale;
    painter.line_segment(
        [egui::pos2(board.left() + 24.0 * scale, banner_y), egui::pos2(board.right() - 24.0 * scale, banner_y)],
        egui::Stroke::new(
            1.0_f32 * scale,
            with_alpha(COLOR_CYAN, 0.10 + intro * 0.30 + surge * 0.12),
        ),
    );
}

fn paint_board(ui: &egui::Ui, rect: egui::Rect, game: &Game2048, now: f64) {
    let painter = ui.painter_at(rect.expand(70.0));
    let outer_radius = 20.0_f32;
    let phase = game.phase();
    let pulse = 0.5 + 0.5 * (now as f32 * 2.1).sin();
    let (halo, border, surface) = match phase {
        BoardPhase::Calm => (
            egui::Color32::from_rgba_unmultiplied(39, 160, 185, 16),
            egui::Color32::from_rgb(48, 100, 122),
            egui::Color32::from_rgb(9, 18, 29),
        ),
        BoardPhase::Tension => (
            egui::Color32::from_rgba_unmultiplied(244, 39, 55, (20.0 + pulse * 17.0) as u8),
            egui::Color32::from_rgb(177, 52, 65),
            egui::Color32::from_rgb(23, 12, 22),
        ),
        BoardPhase::Inferno => (
            egui::Color32::from_rgba_unmultiplied(255, 104, 35, (28.0 + pulse * 22.0) as u8),
            egui::Color32::from_rgb(245, 128, 57),
            egui::Color32::from_rgb(30, 17, 20),
        ),
        BoardPhase::Ascended => (
            egui::Color32::from_rgba_unmultiplied(126, 125, 255, (35.0 + pulse * 27.0) as u8),
            egui::Color32::from_rgb(112, 206, 245),
            egui::Color32::from_rgb(8, 15, 35),
        ),
    };

    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 10.0)),
        outer_radius,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 105),
    );
    painter.rect_filled(rect.expand(6.0), outer_radius + 5.0, halo);
    painter.rect_filled(rect.expand(3.0), outer_radius + 2.0, halo);
    painter.rect_filled(rect, outer_radius, surface);
    painter.rect_stroke(
        rect,
        outer_radius,
        egui::Stroke::new(
            if phase == BoardPhase::Ascended { 1.9_f32 } else { 1.25_f32 },
            border,
        ),
        egui::StrokeKind::Inside,
    );

    if phase == BoardPhase::Ascended {
        // The post-breach board looks less like a UI panel and more like a
        // contained object suspended in a cold, luminous field.
        for layer in 0..3 {
            let margin = (9.0 + layer as f32 * 6.0) + pulse * 2.0;
            let color = if layer == 1 { COLOR_PURPLE } else { COLOR_CYAN };
            painter.rect_stroke(
                rect.expand(margin),
                outer_radius + margin,
                egui::Stroke::new(
                    (0.65 + pulse * 0.60) * (1.0 - layer as f32 * 0.16),
                    with_alpha(color, 0.12 + pulse * 0.13),
                ),
                egui::StrokeKind::Outside,
            );
        }

        // Tiny moving lights follow the edges like energy travelling through
        // the frame. Their positions are calculated, not randomly regenerated.
        for index in 0..24 {
            let angle = now as f32 * 0.55 + index as f32 / 24.0 * std::f32::consts::TAU;
            let radius = rect.width() * 0.51;
            let point = rect.center() + egui::vec2(angle.cos(), angle.sin()) * radius;
            let color = if index % 3 == 0 { COLOR_GOLD } else { COLOR_CYAN };
            painter.circle_filled(
                point,
                1.0 + (now as f32 * 3.0 + index as f32).sin().abs() * 1.5,
                with_alpha(color, 0.28 + pulse * 0.35),
            );
        }
    }

    let empty_cell_color = match phase {
        BoardPhase::Calm => egui::Color32::from_rgb(15, 28, 41),
        BoardPhase::Tension => egui::Color32::from_rgb(35, 18, 30),
        BoardPhase::Inferno => egui::Color32::from_rgb(43, 23, 24),
        BoardPhase::Ascended => egui::Color32::from_rgb(18, 23, 52),
    };
    let cells = board_cells(rect);
    for cell in cells {
        painter.rect_filled(
            cell,
            (cell.width() * 0.145).clamp(7.0, 13.0),
            empty_cell_color,
        );
    }

    if let Some(animation) = &game.move_animation {
        let elapsed = (now - animation.started_at).max(0.0);
        if elapsed < SLIDE_DURATION {
            let progress = (elapsed / SLIDE_DURATION).clamp(0.0, 1.0) as f32;
            let eased = ease_out_quart(progress);

            // The tile being absorbed is drawn first so its partner lands above it.
            for motion in animation.motions.iter().filter(|motion| motion.consumed_by_merge) {
                paint_moving_tile(&painter, &cells, *motion, eased, progress, true, now);
            }
            for motion in animation.motions.iter().filter(|motion| !motion.consumed_by_merge) {
                paint_moving_tile(&painter, &cells, *motion, eased, progress, false, now);
            }
            return;
        }
    }

    let animation = game.move_animation.as_ref();
    let elapsed = animation
        .map(|animation| (now - animation.started_at).max(0.0))
        .unwrap_or(f64::MAX);
    let spawn_progress = animation
        .map(|_| ((elapsed - SLIDE_DURATION) / SPAWN_DURATION).clamp(0.0, 1.0) as f32)
        .unwrap_or(1.0);

    for index in 0..16 {
        let value = game.board[index];
        if value == 0 {
            continue;
        }

        let is_spawned = animation
            .and_then(|animation| animation.spawned_at)
            .is_some_and(|spawned_at| spawned_at == index);
        let is_merged = animation
            .is_some_and(|animation| animation.merge_targets.contains(&index));

        if is_spawned && elapsed < SLIDE_DURATION {
            continue;
        }

        let scale = if is_spawned {
            0.32 + 0.68 * ease_out_back(spawn_progress)
        } else if is_merged {
            let merge_progress = ((elapsed - SLIDE_DURATION) / 0.24).clamp(0.0, 1.0) as f32;
            0.88 + 0.12 * ease_out_back(merge_progress)
        } else {
            1.0
        };

        paint_tile(&painter, cells[index], value, 1.0, scale, now);
    }
}

fn board_cells(board: egui::Rect) -> [egui::Rect; 16] {
    let padding = (board.width() * 0.030).clamp(8.0, 15.0);
    let gap = (board.width() * 0.021).clamp(5.0, 10.0);
    let cell_size = (board.width() - padding * 2.0 - gap * 3.0) / 4.0;

    std::array::from_fn(|index| {
        let row = index / 4;
        let column = index % 4;
        let x = board.left() + padding + column as f32 * (cell_size + gap);
        let y = board.top() + padding + row as f32 * (cell_size + gap);
        egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(cell_size, cell_size))
    })
}

fn paint_moving_tile(
    painter: &egui::Painter,
    cells: &[egui::Rect; 16],
    motion: TileMotion,
    eased_progress: f32,
    linear_progress: f32,
    consumed: bool,
    now: f64,
) {
    let from = cells[motion.from].center();
    let to = cells[motion.to].center();
    let center = egui::pos2(
        from.x + (to.x - from.x) * eased_progress,
        from.y + (to.y - from.y) * eased_progress,
    );

    let base_size = cells[motion.from].size();
    let scale = if consumed {
        1.0 - 0.28 * ease_in_cubic(linear_progress)
    } else {
        1.0 + 0.025 * (linear_progress * std::f32::consts::PI).sin()
    };
    let alpha = if consumed {
        (1.0 - ease_in_cubic(linear_progress) * 0.88).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let tile_rect = egui::Rect::from_center_size(center, base_size * scale);
    paint_tile(painter, tile_rect, motion.value, alpha, 1.0, now);
}

fn paint_tile(
    painter: &egui::Painter,
    slot: egui::Rect,
    value: u32,
    alpha: f32,
    scale: f32,
    now: f64,
) {
    if value == 0 || alpha <= 0.015 {
        return;
    }

    let rect = egui::Rect::from_center_size(slot.center(), slot.size() * scale.max(0.05));
    let side = rect.width();
    let radius = (side * 0.155).clamp(7.0, 15.0);
    let fill = tile_fill(value);
    let shadow_color = egui::Color32::from_rgba_unmultiplied(
        0,
        0,
        0,
        (62.0 * alpha).clamp(0.0, 255.0) as u8,
    );

    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 3.0)),
        radius,
        shadow_color,
    );

    if value >= 128 {
        let glow = tile_glow(value);
        painter.rect_filled(
            rect.expand(2.0),
            radius + 2.0,
            with_alpha(glow, 0.12 * alpha),
        );
    }

    if value >= 2048 {
        let pulse_speed = if value >= 4096 { 2.4_f32 } else { 4.2_f32 };
        let pulse = 0.5 + 0.5 * (now as f32 * pulse_speed).sin();
        let aura = if value >= 4096 { COLOR_PURPLE } else { egui::Color32::from_rgb(255, 104, 38) };
        painter.rect_filled(
            rect.expand((4.0 + pulse * 5.0) * (if value >= 4096 { 1.35 } else { 1.0 })),
            radius + 7.0,
            with_alpha(aura, (0.10 + pulse * 0.13) * alpha),
        );
    }

    painter.rect_filled(rect, radius, with_alpha(fill, alpha));
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(
            if value >= 2048 { 1.8_f32 } else { 1.0_f32 },
            with_alpha(tile_edge(value), alpha),
        ),
        egui::StrokeKind::Inside,
    );

    // A small top sheen gives the tiles a glassy, tactile surface.
    let sheen_y = rect.top() + 5.0;
    painter.line_segment(
        [
            egui::pos2(rect.left() + radius * 0.75, sheen_y),
            egui::pos2(rect.right() - radius * 0.75, sheen_y),
        ],
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, (31.0 * alpha) as u8),
        ),
    );

    let digits = value.to_string().len();
    let ratio = match digits {
        1 | 2 => 0.385,
        3 => 0.335,
        4 => 0.285,
        _ => 0.235,
    };
    let font_size = (side * ratio).clamp(14.0, 47.0);
    let text_color = tile_text(value);
    let text = value.to_string();

    if value >= 4096 {
        let rotation = now as f32 * 0.9;
        painter.circle_stroke(
            rect.center(),
            side * (0.43 + (now as f32 * 1.7).sin().abs() * 0.025),
            egui::Stroke::new(1.0_f32, with_alpha(COLOR_CYAN, 0.62)),
        );
        for orb in 0..4 {
            let direction = if orb % 2 == 0 { 1.0_f32 } else { -0.78_f32 };
            let angle = rotation * direction
                + orb as f32 * std::f32::consts::FRAC_PI_2;
            let radius = side * (0.35 + (orb % 2) as f32 * 0.045);
            let point = rect.center() + egui::vec2(angle.cos(), angle.sin()) * radius;
            painter.circle_filled(
                point,
                (1.7 + (now as f32 * 3.0 + orb as f32).sin().abs()) * alpha,
                with_alpha(if orb % 2 == 0 { COLOR_CYAN } else { COLOR_GOLD }, 0.82 * alpha),
            );
        }
    }

    painter.text(
        rect.center() + egui::vec2(0.0, 1.4),
        egui::Align2::CENTER_CENTER,
        &text,
        egui::FontId::proportional(font_size),
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, (42.0 * alpha) as u8),
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(font_size),
        with_alpha(text_color, alpha),
    );

    if value >= 2048 {
        let shimmer = 0.5 + 0.5 * (now as f32 * 2.2).sin();
        let accent = egui::Color32::from_rgba_unmultiplied(
            255,
            244,
            198,
            (34.0 + shimmer * 48.0) as u8,
        );
        painter.circle_stroke(
            rect.center(),
            side * (0.37 + shimmer * 0.035),
            egui::Stroke::new(1.0_f32, accent),
        );
    }
}

fn paint_swipe_feedback(ui: &egui::Ui, board: egui::Rect, game: &Game2048, scale: f32) {
    let (Some(start), Some(end)) = (game.drag_origin, game.drag_current) else {
        return;
    };

    let painter = ui.painter();
    let delta = end - start;
    if delta.length() < 3.0 {
        return;
    }

    let board_clip = board.shrink(3.0);
    let start = clamp_point(start, board_clip);
    let end = clamp_point(end, board_clip);
    painter.line_segment(
        [start, end],
        egui::Stroke::new(
            3.0 * scale,
            egui::Color32::from_rgba_unmultiplied(91, 220, 245, 90),
        ),
    );
    painter.circle_filled(
        end,
        5.0 * scale,
        egui::Color32::from_rgba_unmultiplied(126, 238, 255, 190),
    );
}

fn clamp_point(point: egui::Pos2, rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(
        point.x.clamp(rect.left(), rect.right()),
        point.y.clamp(rect.top(), rect.bottom()),
    )
}

fn tile_fill(value: u32) -> egui::Color32 {
    match value {
        2 => egui::Color32::from_rgb(25, 50, 65),
        4 => egui::Color32::from_rgb(31, 70, 86),
        8 => egui::Color32::from_rgb(28, 99, 120),
        16 => egui::Color32::from_rgb(31, 122, 145),
        32 => egui::Color32::from_rgb(43, 147, 164),
        64 => egui::Color32::from_rgb(61, 164, 174),
        128 => egui::Color32::from_rgb(136, 112, 59),
        256 => egui::Color32::from_rgb(165, 126, 56),
        512 => egui::Color32::from_rgb(193, 139, 54),
        1024 => egui::Color32::from_rgb(205, 88, 55),
        2048 => egui::Color32::from_rgb(239, 112, 43),
        _ if value >= 4096 => egui::Color32::from_rgb(77, 75, 160),
        _ => egui::Color32::from_rgb(145, 104, 187),
    }
}

fn tile_edge(value: u32) -> egui::Color32 {
    match value {
        2 | 4 => egui::Color32::from_rgb(72, 133, 151),
        8 | 16 | 32 | 64 => egui::Color32::from_rgb(116, 221, 225),
        128 | 256 | 512 => egui::Color32::from_rgb(247, 205, 116),
        1024 => egui::Color32::from_rgb(255, 142, 104),
        2048 => egui::Color32::from_rgb(255, 204, 126),
        _ if value >= 4096 => egui::Color32::from_rgb(170, 223, 255),
        _ => egui::Color32::from_rgb(220, 183, 255),
    }
}

fn tile_glow(value: u32) -> egui::Color32 {
    if value >= 4096 {
        COLOR_CYAN
    } else if value >= 2048 {
        egui::Color32::from_rgb(255, 112, 42)
    } else if value >= 128 {
        egui::Color32::from_rgb(231, 172, 81)
    } else {
        COLOR_CYAN
    }
}

fn tile_text(value: u32) -> egui::Color32 {
    if value <= 8 {
        egui::Color32::from_rgb(212, 236, 243)
    } else if value <= 64 {
        egui::Color32::from_rgb(237, 250, 250)
    } else if value >= 4096 {
        egui::Color32::from_rgb(241, 247, 255)
    } else {
        egui::Color32::from_rgb(22, 25, 31)
    }
}

// -----------------------------------------------------------------------------
// Buttons and typography
// -----------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum ButtonStyle {
    Quiet,
    Primary,
    Victory,
}

fn draw_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: &str,
    label: &str,
    style: ButtonStyle,
    scale: f32,
    time: f32,
) -> bool {
    let response = ui
        .interact(rect, ui.make_persistent_id(id), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let lift = if pressed { 0.0 } else if hovered { -2.0 * scale } else { 0.0 };
    let visual_rect = rect.translate(egui::vec2(0.0, lift));
    let painter = ui.painter();
    let radius = 11.0 * scale;

    let (fill, edge, text_color) = match style {
        ButtonStyle::Quiet => (
            if hovered { COLOR_PANEL_HI } else { COLOR_PANEL },
            egui::Color32::from_rgb(51, 91, 111),
            COLOR_TEXT,
        ),
        ButtonStyle::Primary => (
            if hovered {
                egui::Color32::from_rgb(19, 62, 77)
            } else {
                egui::Color32::from_rgb(13, 43, 56)
            },
            egui::Color32::from_rgb(66, 164, 188),
            COLOR_CYAN,
        ),
        ButtonStyle::Victory => {
            let pulse = 0.5 + 0.5 * (time * 2.8).sin();
            let base = if hovered {
                egui::Color32::from_rgb(101, 76, 36)
            } else {
                egui::Color32::from_rgb(65, 53, 34)
            };
            let glow = (24.0 + pulse * 25.0) as u8;
            painter.rect_filled(
                visual_rect.expand(4.0 * scale),
                radius + 4.0 * scale,
                egui::Color32::from_rgba_unmultiplied(246, 184, 82, glow),
            );
            (
                base,
                egui::Color32::from_rgb(249, 205, 117),
                egui::Color32::from_rgb(255, 226, 165),
            )
        }
    };

    painter.rect_filled(
        visual_rect.translate(egui::vec2(0.0, 3.0 * scale)),
        radius,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 74),
    );
    painter.rect_filled(visual_rect, radius, fill);
    painter.rect_stroke(
        visual_rect,
        radius,
        egui::Stroke::new(if hovered { 1.6_f32 } else { 1.0_f32 }, edge),
        egui::StrokeKind::Inside,
    );

    painter.text(
        visual_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(9.0 * scale),
        text_color,
    );

    response.clicked()
}

fn draw_centered_text(
    ui: &egui::Ui,
    position: egui::Pos2,
    text: &str,
    size: f32,
    color: egui::Color32,
) {
    ui.painter().text(
        position,
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::monospace(size),
        color,
    );
}

// -----------------------------------------------------------------------------
// Victory sequence
// -----------------------------------------------------------------------------

fn paint_victory(
    ui: &mut egui::Ui,
    screen: egui::Rect,
    scale: f32,
    now: f64,
    started_at: f64,
    confetti: &[ConfettiPiece],
) -> VictoryAction {
    let elapsed = (now - started_at).max(0.0) as f32;
    let painter = ui.painter_at(screen);
    let center = screen.center();

    // A short white-cyan flash launches the sequence, then the game fades away.
    let flash = (1.0 - elapsed / 0.58).clamp(0.0, 1.0);
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(45, 154, 184, (flash * 62.0) as u8),
    );
    painter.rect_filled(
        screen,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(3, 7, 13, 168),
    );

    // Expanding rings, staggered so the whole screen feels like it is opening.
    for ring in 0..6 {
        let phase = (elapsed * 0.72 + ring as f32 * 0.22) % 1.75;
        let radius = 28.0 * scale + phase * 270.0 * scale;
        let fade = (1.0 - phase / 1.75).clamp(0.0, 1.0);
        let color = if ring % 2 == 0 { COLOR_CYAN } else { COLOR_GOLD };
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new(
                (1.0_f32 + fade * 2.0) * scale,
                with_alpha(color, fade * 0.55),
            ),
        );
    }

    // Rotating radial beams behind the hero tile.
    let rotation = elapsed * 0.22;
    for ray in 0..48 {
        let angle = ray as f32 / 48.0 * std::f32::consts::TAU + rotation;
        let inner = 82.0 * scale;
        let outer = (screen.width().min(screen.height()) * 0.72).max(250.0) * scale;
        let p1 = center + egui::vec2(angle.cos(), angle.sin()) * inner;
        let p2 = center + egui::vec2(angle.cos(), angle.sin()) * outer;
        let strength = if ray % 3 == 0 { 0.16 } else { 0.065 };
        let color = if ray % 4 == 0 { COLOR_GOLD } else { COLOR_CYAN };
        painter.line_segment(
            [p1, p2],
            egui::Stroke::new(
                if ray % 3 == 0 { 1.3_f32 } else { 0.7_f32 } * scale,
                with_alpha(color, strength),
            ),
        );
    }

    paint_confetti(&painter, screen, center, elapsed, confetti);

    // The title eases in from above.
    let title_progress = ease_out_back((elapsed / 0.82).clamp(0.0, 1.0));
    let title_alpha = (elapsed / 0.25).clamp(0.0, 1.0);
    let title_y = center.y - 150.0 * scale - (1.0 - title_progress) * 65.0 * scale;
    painter.text(
        egui::pos2(center.x, title_y),
        egui::Align2::CENTER_CENTER,
        "YOU ACTUALLY DID IT.",
        egui::FontId::proportional(27.0 * scale),
        with_alpha(COLOR_TEXT, title_alpha),
    );
    painter.text(
        egui::pos2(center.x, title_y + 34.0 * scale),
        egui::Align2::CENTER_CENTER,
        "THE NEXUS HAS BEEN CONQUERED",
        egui::FontId::monospace(9.0 * scale),
        with_alpha(COLOR_CYAN, title_alpha * 0.92),
    );

    // The 2048 tile has a deliberately oversized, elastic entrance.
    let hero_progress = ease_out_back((elapsed / 0.92).clamp(0.0, 1.0));
    let hero_scale = 0.12 + hero_progress * 0.88;
    let hero_size = egui::vec2(218.0 * scale, 142.0 * scale) * hero_scale;
    let hero_rect = egui::Rect::from_center_size(
        center + egui::vec2(0.0, 24.0 * scale),
        hero_size,
    );

    painter.rect_filled(
        hero_rect.expand(20.0 * scale),
        36.0 * scale,
        egui::Color32::from_rgba_unmultiplied(250, 196, 99, 22),
    );
    painter.rect_filled(
        hero_rect.translate(egui::vec2(0.0, 9.0 * scale)),
        24.0 * scale,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 115),
    );
    painter.rect_filled(
        hero_rect,
        24.0 * scale,
        egui::Color32::from_rgb(217, 159, 69),
    );
    painter.rect_stroke(
        hero_rect,
        24.0 * scale,
        egui::Stroke::new(2.0_f32 * scale, egui::Color32::from_rgb(255, 231, 165)),
        egui::StrokeKind::Inside,
    );

    if hero_scale > 0.45 {
        painter.text(
            hero_rect.center(),
            egui::Align2::CENTER_CENTER,
            "2048",
            egui::FontId::proportional(69.0 * scale * hero_scale),
            egui::Color32::from_rgb(34, 30, 25),
        );
    }

    // A few sparkles orbit around the hero tile.
    for sparkle in 0..18 {
        let phase = elapsed * (0.55 + sparkle as f32 * 0.012)
            + sparkle as f32 * std::f32::consts::TAU / 18.0;
        let orbit = (150.0 + (sparkle % 4) as f32 * 27.0) * scale;
        let point = center
            + egui::vec2(phase.cos(), phase.sin()) * orbit
            + egui::vec2(0.0, 24.0 * scale);
        let pulse = 0.5 + 0.5 * (elapsed * 3.0 + sparkle as f32).sin();
        painter.circle_filled(
            point,
            (1.2 + pulse * 2.1) * scale,
            with_alpha(if sparkle % 3 == 0 { COLOR_GOLD } else { COLOR_CYAN }, 0.35 + pulse * 0.55),
        );
    }

    if elapsed < 5.15 {
        painter.text(
            egui::pos2(center.x, center.y + 142.0 * scale),
            egui::Align2::CENTER_CENTER,
            "A PERFECT MERGE. A PERFECT MOMENT.",
            egui::FontId::monospace(8.5 * scale),
            egui::Color32::from_rgba_unmultiplied(188, 213, 225, 175),
        );
        ui.ctx().request_repaint_after(Duration::from_millis(8));
        return VictoryAction::None;
    }

    // The celebration settles into a final card with two clear choices.
    let card_width = (420.0 * scale).min(screen.width() - 48.0);
    let card_rect = egui::Rect::from_center_size(
        egui::pos2(center.x, screen.bottom() - 62.0 * scale),
        egui::vec2(card_width, 62.0 * scale),
    );
    painter.rect_filled(
        card_rect.translate(egui::vec2(0.0, 4.0 * scale)),
        15.0 * scale,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 105),
    );
    painter.rect_filled(
        card_rect,
        15.0 * scale,
        egui::Color32::from_rgba_unmultiplied(10, 22, 34, 238),
    );
    painter.rect_stroke(
        card_rect,
        15.0 * scale,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(73, 139, 159)),
        egui::StrokeKind::Inside,
    );

    let button_gap = 12.0 * scale;
    let button_width = ((card_width - 44.0 * scale - button_gap) * 0.5).max(120.0 * scale);
    let button_height = 38.0 * scale;
    let buttons_total = button_width * 2.0 + button_gap;
    let buttons_left = card_rect.center().x - buttons_total * 0.5;
    let button_top = card_rect.center().y - button_height * 0.5;

    let keep_rect = egui::Rect::from_min_size(
        egui::pos2(buttons_left, button_top),
        egui::vec2(button_width, button_height),
    );
    let back_rect = egui::Rect::from_min_size(
        egui::pos2(buttons_left + button_width + button_gap, button_top),
        egui::vec2(button_width, button_height),
    );

    let keep_clicked = draw_button(
        ui,
        keep_rect,
        "nexus_2048_victory_keep_playing",
        "KEEP PLAYING",
        ButtonStyle::Victory,
        scale,
        now as f32,
    );
    let back_clicked = draw_button(
        ui,
        back_rect,
        "nexus_2048_victory_back",
        "BACK TO LIBRARY",
        ButtonStyle::Primary,
        scale,
        now as f32,
    );

    if keep_clicked {
        VictoryAction::KeepPlaying
    } else if back_clicked {
        VictoryAction::BackToLibrary
    } else {
        ui.ctx().request_repaint_after(Duration::from_millis(80));
        VictoryAction::None
    }
}

fn paint_confetti(
    painter: &egui::Painter,
    screen: egui::Rect,
    center: egui::Pos2,
    elapsed: f32,
    pieces: &[ConfettiPiece],
) {
    for piece in pieces {
        let age = elapsed - piece.delay;
        if age <= 0.0 || age >= 5.8 {
            continue;
        }

        let fade_in = (age / 0.16).clamp(0.0, 1.0);
        let fade_out = ((5.8 - age) / 1.2).clamp(0.0, 1.0);
        let alpha = fade_in.min(fade_out);
        let distance = piece.speed * age * 0.58;
        let drift = (age * 2.4 + piece.phase).sin() * 22.0;
        let x = center.x + piece.angle.cos() * distance + drift;
        let y = center.y
            + piece.angle.sin() * distance
            + 0.5 * 115.0 * age * age
            + (age * 1.4 + piece.phase).sin() * 8.0;

        if x < screen.left() - 30.0
            || x > screen.right() + 30.0
            || y < screen.top() - 30.0
            || y > screen.bottom() + 30.0
        {
            continue;
        }

        let rotation = piece.spin * age + piece.phase;
        let half_w = piece.size * (0.75 + 0.3 * (age * 4.0 + piece.phase).sin());
        let half_h = piece.size * 0.48;
        let corners = [
            egui::vec2(-half_w, -half_h),
            egui::vec2(half_w, -half_h),
            egui::vec2(half_w, half_h),
            egui::vec2(-half_w, half_h),
        ];
        let points: Vec<egui::Pos2> = corners
            .iter()
            .map(|corner| {
                let rotated = egui::vec2(
                    corner.x * rotation.cos() - corner.y * rotation.sin(),
                    corner.x * rotation.sin() + corner.y * rotation.cos(),
                );
                egui::pos2(x + rotated.x, y + rotated.y)
            })
            .collect();

        painter.add(egui::Shape::convex_polygon(
            points,
            with_alpha(piece.color, alpha * 0.94),
            egui::Stroke::NONE,
        ));
    }
}

// -----------------------------------------------------------------------------
// Small utilities
// -----------------------------------------------------------------------------

fn with_alpha(color: egui::Color32, alpha: f32) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (alpha.clamp(0.0, 1.0) * color.a() as f32) as u8,
    )
}

fn fract(value: f32) -> f32 {
    value - value.floor()
}

fn ease_out_quart(value: f32) -> f32 {
    let inverse = 1.0 - value.clamp(0.0, 1.0);
    1.0 - inverse * inverse * inverse * inverse
}

fn ease_in_cubic(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * value
}

fn ease_out_back(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    let c1 = 1.70158_f32;
    let c3 = c1 + 1.0;
    1.0 + c3 * (value - 1.0).powi(3) + c1 * (value - 1.0).powi(2)
}
