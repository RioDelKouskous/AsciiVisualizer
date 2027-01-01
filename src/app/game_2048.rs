//! NEXUS / 2048
//!
//! A self-contained, swipe-first 2048 side module for the NEXUS visualizer.
//! The public API stays small: the app owns the shared AudioEngine and passes
//! it to `game_2048::show` so all six stage tracks share NEXUS's audio mixer.

use eframe::egui;
use rand::Rng;
use std::time::Duration;
use std::path::PathBuf;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinaleAction {
    None,
    ReturnToBoard,
    BackToLibrary,
}

/// Visual states are latched for the current run. Once a threshold is reached,
/// its effects remain active even if that tile is merged into a larger one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardPhase {
    Calm,
    Surge,
    Tension,
    Inferno,
    Ascended,
    Transcendent,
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

    // Progressive board events: 512 -> awakening, 1024 -> tension,
    // 2048 -> fire, 4096 -> ascension, 8192 -> the hidden final frontier.
    // Each phase stays active for the run.
    surge_started_at: Option<f64>,
    tension_started_at: Option<f64>,
    flames_started_at: Option<f64>,
    ascension_started_at: Option<f64>,
    ascension_origin: Option<usize>,
    transcendence_started_at: Option<f64>,
    transcendence_origin: Option<usize>,
    finale_open: bool,
    finale_started_at: Option<f64>,
    finale_charge_started_at: Option<f64>,
    // One point per successful move made after 8192. The trace is replayed
    // as a constellation during the final celebration.
    constellation_trace: Vec<[f32; 2]>,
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
            surge_started_at: None,
            tension_started_at: None,
            flames_started_at: None,
            ascension_started_at: None,
            ascension_origin: None,
            transcendence_started_at: None,
            transcendence_origin: None,
            finale_open: false,
            finale_started_at: None,
            finale_charge_started_at: None,
            constellation_trace: Vec::new(),
        };

        game.spawn_tile();
        game.spawn_tile();
        game
    }
}

impl Game2048 {
    /// Resumes the saved run, or starts a fresh one when there is none.
    pub fn new() -> Self {
        save_path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|contents| Self::from_save(&contents))
            .unwrap_or_default()
    }

    fn to_save(&self) -> String {
        let join = |values: Vec<String>| values.join(",");
        format!(
            "board={}\nscore={}\nbest={}\nstage={}\ntrace={}\n",
            join(self.board.iter().map(u32::to_string).collect()),
            self.score,
            self.best_score,
            self.latched_stage_tile(),
            join(self.constellation_trace.iter().map(|[x, y]| format!("{x:.4}:{y:.4}")).collect()),
        )
    }

    /// Rejects anything that is not a plausible board, so a damaged file
    /// falls back to a new game.
    fn from_save(contents: &str) -> Option<Self> {
        let field = |name: &str| {
            contents
                .lines()
                .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
        };
        let board: Vec<u32> = field("board")?
            .split(',')
            .map(|value| value.parse().ok())
            .collect::<Option<_>>()?;
        let board: [u32; 16] = board.try_into().ok()?;
        if board.iter().all(|v| *v == 0) || board.iter().any(|v| *v == 1 || (*v != 0 && !v.is_power_of_two())) {
            return None;
        }

        let mut game = Self::default();
        game.board = board;
        game.score = field("score")?.parse().ok()?;
        game.best_score = field("best")?.parse::<u32>().ok()?.max(game.score);
        game.constellation_trace = field("trace")
            .unwrap_or_default()
            .split(',')
            .filter_map(|pair| {
                let (x, y) = pair.split_once(':')?;
                Some([x.parse().ok()?, y.parse().ok()?])
            })
            .take(720)
            .collect();

        // Restore latched effects far in the past so intros do not replay.
        let stage: u32 = field("stage").and_then(|v| v.parse().ok()).unwrap_or(0);
        game.latch_stages(stage.max(board.into_iter().max().unwrap_or(0)), -1_000.0);
        Some(game)
    }

    /// The tile value of the highest stage this run has reached.
    fn latched_stage_tile(&self) -> u32 {
        match self.phase() {
            BoardPhase::Calm => 0,
            BoardPhase::Surge => 512,
            BoardPhase::Tension => 1024,
            BoardPhase::Inferno => 2048,
            BoardPhase::Ascended => 4096,
            BoardPhase::Transcendent => 8192,
        }
    }

    fn persist(&self) {
        // Unit tests must never touch the player's real save.
        if cfg!(test) {
            return;
        }
        let Some(path) = save_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Write then rename, so closing mid-write cannot truncate the save.
        let temporary = path.with_extension("tmp");
        if std::fs::write(&temporary, self.to_save()).is_ok() {
            if let Err(error) = std::fs::rename(&temporary, &path) {
                eprintln!("Could not save the 2048 run: {error}");
            }
        }
    }

    fn phase(&self) -> BoardPhase {
        if self.transcendence_started_at.is_some() {
            BoardPhase::Transcendent
        } else if self.ascension_started_at.is_some() {
            BoardPhase::Ascended
        } else if self.flames_started_at.is_some() {
            BoardPhase::Inferno
        } else if self.tension_started_at.is_some() {
            BoardPhase::Tension
        } else if self.surge_started_at.is_some() {
            BoardPhase::Surge
        } else {
            BoardPhase::Calm
        }
    }

    fn refresh_power_stages(&mut self, now: f64) {
        let maximum = self.board.iter().copied().max().unwrap_or(0);
        self.latch_stages(maximum, now);
    }

    fn latch_stages(&mut self, maximum: u32, now: f64) {
        if maximum >= 512 && self.surge_started_at.is_none() {
            self.surge_started_at = Some(now);
        }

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

        if maximum >= 8192 && self.transcendence_started_at.is_none() {
            self.transcendence_started_at = Some(now);
            self.transcendence_origin = self.board.iter().position(|value| *value >= 8192);
        }
    }

    fn record_constellation_step(&mut self) {
        let Some((index, _)) = self.board.iter().enumerate().max_by_key(|(_, value)| *value) else {
            return;
        };

        let row = index / 4;
        let column = index % 4;
        let sequence = self.constellation_trace.len() as f32;
        let angle = sequence * 2.399_963_1;
        let orbit = 0.055 + fract(sequence * 0.618_034) * 0.105;
        let x = (0.14 + column as f32 * 0.24 + angle.cos() * orbit).clamp(0.055, 0.945);
        let y = (0.17 + row as f32 * 0.22 + angle.sin() * orbit).clamp(0.055, 0.945);
        self.constellation_trace.push([x, y]);

        // Bound memory use for very long free-play runs while preserving a
        // generous history for the final star-map.
        if self.constellation_trace.len() > 720 {
            self.constellation_trace.drain(..120);
        }
    }

    fn gravity_intensity(&self, now: f64) -> f32 {
        let Some(started_at) = self.transcendence_started_at else {
            return 0.0;
        };
        let elapsed = (now - started_at).max(0.0) as f32;
        if elapsed < 5.0 {
            return 0.0;
        }
        let phase = (elapsed - 5.0) % 15.5;
        if phase > 3.65 {
            return 0.0;
        }
        let envelope = (phase / 3.65).clamp(0.0, 1.0);
        (envelope * std::f32::consts::PI).sin().max(0.0).powf(1.35)
    }

    fn gravity_seed(&self, now: f64) -> f32 {
        let Some(started_at) = self.transcendence_started_at else {
            return 0.0;
        };
        (((now - started_at).max(0.0) as f32 - 5.0).max(0.0) / 15.5).floor()
    }

    /// Starts a fresh board while preserving the session's best score.
    pub fn reset(&mut self) {
        let best_score = self.best_score;
        *self = Self::default();
        self.best_score = best_score;
        self.persist();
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
        let roll = rng.random_range(0..2);
        self.board[chosen] = if crate::settings::load().key_mode_enabled() {
            if roll == 0 { 64 } else { 128 }
        } else if roll == 0 {
            4
        } else {
            2
        };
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
        if self.phase() == BoardPhase::Transcendent {
            self.record_constellation_step();
        }
        self.persist();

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
// Persistent secret unlock
// -----------------------------------------------------------------------------

fn save_path() -> Option<PathBuf> {
    crate::settings::user_data_dir().map(|directory| directory.join("2048_run.txt"))
}

fn origin_unlock_path() -> Option<PathBuf> {
    crate::settings::user_data_dir().map(|directory| directory.join("origin_unlocked.flag"))
}

/// Returns true once the player has completed the 8192 finale at least once.
pub fn origin_is_unlocked() -> bool {
    origin_unlock_path().is_some_and(|path| path.is_file())
}

fn persist_origin_unlock() {
    let Some(path) = origin_unlock_path() else { return; };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, b"NEXUS ORIGIN UNLOCKED\n");
}

/// Consumes the hidden environment unlock when the player refuses the Light.
pub fn consume_origin_unlock() {
    if let Some(path) = origin_unlock_path() {
        let _ = std::fs::remove_file(path);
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
        BoardPhase::Surge => 1,
        BoardPhase::Tension => 2,
        BoardPhase::Inferno => 3,
        BoardPhase::Ascended => 4,
        BoardPhase::Transcendent => 5,
    };
    if let Some(engine) = audio.as_deref_mut() {
        engine.sync_2048_music(music_stage);
    }

    // The final thank-you sequence is a separate, full-screen experience.
    // Returning from it restores the still-playable cosmic board.
    if game.finale_open {
        ui.ctx().request_repaint_after(Duration::from_millis(8));
        match paint_true_finale(
            ui,
            screen,
            now,
            game.finale_started_at.unwrap_or(now),
            game.score,
            game.best_score,
            &game.constellation_trace,
        ) {
            FinaleAction::ReturnToBoard => {
                game.finale_open = false;
                game.finale_started_at = None;
                ui.ctx().request_repaint();
            }
            FinaleAction::BackToLibrary => {
                game.finale_open = false;
                game.finale_started_at = None;
                if let Some(engine) = audio.as_deref_mut() {
                    engine.stop_2048_music();
                }
                return true;
            }
            FinaleAction::None => {}
        }
        return false;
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
    let cosmic_drift = if game.phase() == BoardPhase::Transcendent {
        egui::vec2(
            (now as f32 * 0.43).sin() * 7.5 * scale,
            (now as f32 * 0.37 + 0.9).cos() * 5.5 * scale,
        )
    } else {
        egui::Vec2::ZERO
    };
    let board_rect = base_board_rect.translate(board_shake_offset(game, now, scale) + cosmic_drift);

    // All stage effects are painted behind the controls and tiles. They never
    // intercept pointer input, so the board remains playable throughout.
    paint_board_stage_effects(ui, screen, board_rect, game, now, scale);
    paint_heading(ui, screen.center().x, top, scale, now as f32, game);

    if game.phase() == BoardPhase::Transcendent {
        paint_transcendent_score_hud(
            ui,
            screen,
            score_y,
            game.score,
            game.best_score,
            scale,
            now as f32,
        );
    } else {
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
    }

    // The visible 8192 board breaks into four floating islands. Keep the swipe
    // target slightly larger than the original board so the player never has
    // to chase a drifting panel with the cursor.
    let board_hit_rect = if game.phase() == BoardPhase::Transcendent {
        board_rect.expand(34.0 * scale)
    } else {
        board_rect
    };
    let board_response = ui
        .interact(
            board_hit_rect,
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
    if game.phase() == BoardPhase::Transcendent {
        let transcendence_elapsed =
            (now - game.transcendence_started_at.unwrap_or(now)).max(0.0) as f32;
        let fx_painter = ui.painter_at(screen);
        paint_transcendence_shards(
            &fx_painter,
            screen,
            board_rect,
            transcendence_elapsed,
            scale,
        );
        paint_transcendent_ui_fragments(
            &fx_painter,
            screen,
            board_rect,
            transcendence_elapsed,
            scale,
        );
        paint_transcendent_foreground_energy(
            &fx_painter,
            screen,
            board_rect,
            transcendence_elapsed,
            scale,
        );
        let gravity = game.gravity_intensity(now);
        if gravity > 0.015 {
            paint_gravity_anomaly(
                &fx_painter,
                board_rect,
                now as f32,
                gravity,
                game.gravity_seed(now),
                scale,
            );
        }
    }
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
        if game.phase() != BoardPhase::Transcendent {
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
        }

        let secret_top = hint_y + 24.0 * scale;
        if game.phase() == BoardPhase::Transcendent {
            let final_rect = egui::Rect::from_center_size(
                egui::pos2(screen.center().x, screen.bottom() - 88.0 * scale),
                egui::vec2((420.0 * scale).min(screen.width() - 34.0 * scale), 48.0 * scale),
            );
            if paint_finale_unlock_button(
                ui,
                final_rect,
                scale,
                now,
                &mut game.finale_charge_started_at,
            ) {
                // The secret unlock is earned as soon as the fully charged
                // final seal opens the celebration, even if the app closes
                // before the player chooses where to go next.
                persist_origin_unlock();
                game.finale_open = true;
                game.finale_started_at = Some(now);
                game.finale_charge_started_at = None;
                ui.ctx().request_repaint();
            }
        } else if game.has_won && game.ascension_started_at.is_none() {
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
        3 => egui::Color32::from_rgb(255, 116, 92),
        4 => egui::Color32::from_rgb(145, 190, 255),
        _ => egui::Color32::from_rgb(255, 226, 164),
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
        BoardPhase::Surge => (0.035_f32, -0.022_f32),
        BoardPhase::Tension => (0.10_f32, 0.045_f32),
        BoardPhase::Inferno => (-0.035_f32, -0.13_f32),
        BoardPhase::Ascended => (0.075_f32, 0.055_f32),
        BoardPhase::Transcendent => (0.18_f32, -0.12_f32),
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
        BoardPhase::Surge => paint_surge_backdrop(painter, screen, time),
        BoardPhase::Tension => paint_tension_backdrop(painter, screen, time),
        BoardPhase::Inferno => paint_inferno_backdrop(painter, screen, time),
        BoardPhase::Ascended => paint_ascension_backdrop(painter, screen, time),
        BoardPhase::Transcendent => paint_transcendent_backdrop(painter, screen, time),
    }
}

/// 512: the room begins to awaken. Soft teal pulses, orbiting sparks and
/// luminous arcs add energy without overwhelming the board.
fn paint_surge_backdrop(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    let center = screen.center();
    let short_side = screen.width().min(screen.height());
    let breath = 0.5 + 0.5 * (time * 0.72).sin();

    // A soft central bloom gives the first milestone a clear, positive lift.
    painter.circle_filled(
        center + egui::vec2((time * 0.19).sin() * short_side * 0.12, (time * 0.14).cos() * short_side * 0.08),
        short_side * (0.30 + breath * 0.045),
        egui::Color32::from_rgba_unmultiplied(23, 171, 183, (8.0 + breath * 7.0) as u8),
    );
    painter.circle_filled(
        center,
        short_side * (0.17 + breath * 0.025),
        egui::Color32::from_rgba_unmultiplied(69, 220, 196, (5.0 + breath * 6.0) as u8),
    );

    // Fine orbit rings move slowly around the screen centre.
    for ring in 0..3 {
        let radius = short_side * (0.22 + ring as f32 * 0.115);
        let rotation = time * (0.055 + ring as f32 * 0.018) + ring as f32 * 0.9;
        for segment in 0..72 {
            if (segment + ring * 7) % (ring + 5) == 0 { continue; }
            let a1 = segment as f32 / 72.0 * std::f32::consts::TAU + rotation;
            let a2 = (segment as f32 + 0.58) / 72.0 * std::f32::consts::TAU + rotation;
            let p1 = center + egui::vec2(a1.cos(), a1.sin()) * radius;
            let p2 = center + egui::vec2(a2.cos(), a2.sin()) * radius;
            let alpha = (7.0 + breath * 10.0) as u8;
            let color = if ring == 1 {
                egui::Color32::from_rgba_unmultiplied(106, 237, 211, alpha)
            } else {
                egui::Color32::from_rgba_unmultiplied(78, 177, 220, alpha)
            };
            painter.line_segment([p1, p2], egui::Stroke::new(0.8_f32, color));
        }
    }

    // Small sparks drift upward in loose, staggered streams.
    for index in 0..64 {
        let seed = index as f32;
        let x = screen.left() + fract(seed * 0.6180339 + (time * (0.012 + (index % 5) as f32 * 0.002)).sin() * 0.035 + 0.1) * screen.width();
        let y = screen.top() + fract(seed * 0.4142135 - time * (0.018 + (index % 7) as f32 * 0.002)) * screen.height();
        let twinkle = 0.5 + 0.5 * (time * (1.2 + seed * 0.009) + seed * 2.4).sin();
        let alpha = (12.0 + twinkle * 30.0) as u8;
        let radius = 0.7 + twinkle * 1.15;
        let color = if index % 5 == 0 {
            egui::Color32::from_rgba_unmultiplied(255, 207, 126, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(104, 239, 211, alpha)
        };
        painter.circle_filled(egui::pos2(x, y), radius, color);
        if index % 8 == 0 { painter.circle_filled(egui::pos2(x, y), radius * 3.0, with_alpha(color, 0.12)); }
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

    let kicker = if game.phase() == BoardPhase::Transcendent {
        "N E X U S   /   O U T S I D E   T H E   K N O W N"
    } else {
        "N E X U S   /   H I D D E N   M O D U L E"
    };
    painter.text(
        egui::pos2(center_x, top + 5.0 * scale),
        egui::Align2::CENTER_CENTER,
        kicker,
        egui::FontId::monospace(8.5 * scale),
        if game.phase() == BoardPhase::Transcendent {
            egui::Color32::from_rgba_unmultiplied(255, 222, 169, accent_alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(91, 220, 245, accent_alpha)
        },
    );

    let (main_title, title_color) = match game.phase() {
        BoardPhase::Calm => ("2048", COLOR_TEXT),
        BoardPhase::Surge => ("512", egui::Color32::from_rgb(112, 241, 213)),
        BoardPhase::Tension => ("1024", egui::Color32::from_rgb(255, 116, 113)),
        BoardPhase::Inferno => ("2048", egui::Color32::from_rgb(255, 183, 109)),
        BoardPhase::Ascended => ("4096", egui::Color32::from_rgb(173, 220, 255)),
        BoardPhase::Transcendent => ("8192", egui::Color32::from_rgb(255, 232, 179)),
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
        BoardPhase::Surge => (
            "FIRST RESONANCE DETECTED  //  ENERGY AWAKENING",
            egui::Color32::from_rgb(104, 229, 205),
        ),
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
        BoardPhase::Transcendent => (
            "THE FINAL FRONTIER  //  YOU FOUND THE IMPOSSIBLE",
            egui::Color32::from_rgb(246, 220, 180),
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

fn paint_transcendent_score_hud(
    ui: &egui::Ui,
    screen: egui::Rect,
    y: f32,
    score: u32,
    best: u32,
    scale: f32,
    time: f32,
) {
    let painter = ui.painter_at(screen);
    let pulse = 0.5 + 0.5 * (time * 1.8).sin();
    let center = screen.center().x;
    let gap = 176.0 * scale;
    for (x, label, value, accent, align) in [
        (center - gap, "SCORE", score, COLOR_CYAN, egui::Align2::CENTER_CENTER),
        (center + gap, "BEST", best, COLOR_GOLD, egui::Align2::CENTER_CENTER),
    ] {
        painter.text(
            egui::pos2(x, y + 9.0 * scale),
            align,
            label,
            egui::FontId::monospace(7.5 * scale),
            with_alpha(accent, 0.78),
        );
        painter.text(
            egui::pos2(x, y + 31.0 * scale),
            align,
            value.to_string(),
            egui::FontId::proportional(17.0 * scale),
            with_alpha(egui::Color32::from_rgb(243, 244, 255), 0.88 + pulse * 0.12),
        );
        painter.line_segment(
            [egui::pos2(x - 44.0 * scale, y + 45.0 * scale), egui::pos2(x + 44.0 * scale, y + 45.0 * scale)],
            egui::Stroke::new(0.8 * scale, with_alpha(accent, 0.32 + pulse * 0.18)),
        );
    }
}

/// The 8192 backdrop is a new, much larger universe: overlapping nebulae,
/// star lanes and a distant event horizon. Everything is deterministic.
fn paint_transcendent_backdrop(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(2, 3, 14));
    let center = screen.center();
    let short = screen.width().min(screen.height());

    // Deep nebula clouds: soft overlapping discs rather than a flat gradient.
    let clouds = [
        (0.19_f32, 0.31_f32, 0.32_f32, 0.16_f32, 0.30_f32),
        (0.78_f32, 0.26_f32, 0.24_f32, 0.12_f32, 0.23_f32),
        (0.72_f32, 0.78_f32, 0.32_f32, 0.18_f32, 0.25_f32),
        (0.24_f32, 0.79_f32, 0.25_f32, 0.13_f32, 0.22_f32),
    ];
    for (index, (xf, yf, radius, drift, alpha)) in clouds.iter().enumerate() {
        let angle = time * (0.035 + index as f32 * 0.009) + index as f32 * 1.8;
        let point = egui::pos2(
            screen.left() + *xf * screen.width() + angle.cos() * short * *drift * 0.12,
            screen.top() + *yf * screen.height() + angle.sin() * short * *drift * 0.12,
        );
        let color = match index % 4 {
            0 => egui::Color32::from_rgb(47, 86, 191),
            1 => egui::Color32::from_rgb(139, 65, 186),
            2 => egui::Color32::from_rgb(42, 137, 166),
            _ => egui::Color32::from_rgb(186, 128, 75),
        };
        for layer in (0..6).rev() {
            let r = short * *radius * (0.48 + layer as f32 * 0.145);
            painter.circle_filled(point, r, with_alpha(color, *alpha * (1.0 - layer as f32 * 0.105)));
        }
    }

    // A rotating galaxy current bends around the board's future position.
    for arm in 0..4 {
        let base_angle = time * (0.035 + arm as f32 * 0.008)
            + arm as f32 * std::f32::consts::TAU / 4.0;
        let mut previous = None;
        for step in 0..48 {
            let t = step as f32 / 47.0;
            let angle = base_angle + t * 1.8;
            let radius = short * (0.08 + t * 0.62);
            let point = center + egui::vec2(angle.cos() * radius * 1.18, angle.sin() * radius * 0.68);
            if let Some(old) = previous {
                let color = if arm % 2 == 0 { COLOR_CYAN } else { COLOR_PURPLE };
                painter.line_segment(
                    [old, point],
                    egui::Stroke::new(1.0 + (1.0 - t) * 1.5, with_alpha(color, (1.0 - t) * 0.10)),
                );
            }
            previous = Some(point);
        }
    }

    // Event-horizon rings set the scale of the new space.
    for ring in 0..8 {
        let phase = fract(time * (0.018 + ring as f32 * 0.002) + ring as f32 * 0.13);
        let radius = short * (0.15 + ring as f32 * 0.092 + phase * 0.018);
        let color = if ring % 3 == 0 { COLOR_GOLD } else if ring % 2 == 0 { COLOR_CYAN } else { COLOR_PURPLE };
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new(0.65 + (ring % 3) as f32 * 0.25, with_alpha(color, 0.045)),
        );
    }

    // Star field with gentle twinkle and a few very long-distance streaks.
    for index in 0..190 {
        let seed = index as f32;
        let x = fract((seed * 12.9898 + 0.7).sin() * 43758.5453);
        let y = fract((seed * 78.233 + 2.1).sin() * 19341.173);
        let twinkle = 0.5 + 0.5 * (time * (0.45 + (index % 9) as f32 * 0.075) + seed * 2.17).sin();
        let color = match index % 11 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_PURPLE,
            3 => COLOR_CYAN,
            _ => egui::Color32::from_rgb(204, 221, 255),
        };
        let point = egui::pos2(screen.left() + x * screen.width(), screen.top() + y * screen.height());
        let radius = if index % 23 == 0 { 2.0 + twinkle * 1.4 } else { 0.55 + twinkle * 0.9 };
        painter.circle_filled(point, radius, with_alpha(color, 0.18 + twinkle * 0.56));
        if index % 29 == 0 {
            let tail = point - egui::vec2(9.0 + twinkle * 15.0, 3.0 + twinkle * 5.0);
            painter.line_segment([tail, point], egui::Stroke::new(0.8_f32, with_alpha(color, 0.32)));
        }
    }
}

fn paint_transcendent_effects(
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
    let center = board.center();
    let short = screen.width().min(screen.height());
    let intro = (1.0 - elapsed / 7.5).clamp(0.0, 1.0);
    let pulse = 0.5 + 0.5 * (elapsed * 1.12).sin();
    let flash = (1.0 - elapsed / 1.05).clamp(0.0, 1.0);

    // The 8192 merge tears a hole in the previous screen before revealing space.
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgba_unmultiplied(231, 236, 255, (flash * 148.0) as u8),
    );
    for ring in 0..14 {
        let age = elapsed - ring as f32 * 0.075;
        if age < 0.0 || age > 5.2 { continue; }
        let t = age / 5.2;
        let radius = board.width() * 0.18 + t * short * 0.88;
        let color = match ring % 3 { 0 => COLOR_GOLD, 1 => COLOR_CYAN, _ => COLOR_PURPLE };
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new((1.0 + (1.0 - t) * 3.0) * scale, with_alpha(color, (1.0 - t) * 0.62)),
        );
    }

    // Cathedral-like light rays unfold behind the floating board.
    let rotation = elapsed * 0.11;
    for ray in 0..112 {
        let angle = ray as f32 / 112.0 * std::f32::consts::TAU + rotation;
        let inner = board.width() * 0.68;
        let outer = short * (0.48 + (ray % 7) as f32 * 0.055);
        let start = center + egui::vec2(angle.cos(), angle.sin()) * inner;
        let end = center + egui::vec2(angle.cos(), angle.sin()) * outer;
        let color = match ray % 5 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            _ => COLOR_PURPLE,
        };
        let strength = if ray % 9 == 0 { 0.28 } else { 0.075 };
        painter.line_segment(
            [start, end],
            egui::Stroke::new(if ray % 9 == 0 { 1.45 } else { 0.55 } * scale, with_alpha(color, strength * (0.30 + intro * 0.70))),
        );
    }

    // Three large, segmented orbital rings rotate at different inclinations.
    for orbit in 0..4 {
        let direction = if orbit % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
        let offset = elapsed * (0.10 + orbit as f32 * 0.037) * direction;
        let rx = board.width() * (0.82 + orbit as f32 * 0.14);
        let ry = board.height() * (0.80 + orbit as f32 * 0.12);
        for segment in 0..84 {
            if (segment + orbit * 11) % (orbit + 4) == 0 { continue; }
            let a = segment as f32 / 84.0 * std::f32::consts::TAU + offset;
            let b = (segment as f32 + 0.72) / 84.0 * std::f32::consts::TAU + offset;
            let p1 = center + egui::vec2(a.cos() * rx, a.sin() * ry);
            let p2 = center + egui::vec2(b.cos() * rx, b.sin() * ry);
            let color = match (segment + orbit) % 4 {
                0 => COLOR_GOLD,
                1 => COLOR_CYAN,
                _ => COLOR_PURPLE,
            };
            painter.line_segment(
                [p1, p2],
                egui::Stroke::new((0.7 + pulse * 0.55) * scale, with_alpha(color, 0.12 + intro * 0.24)),
            );
        }
    }

    // Beams and luminous particles orbit the board rather than crossing its cells.
    for index in 0..116 {
        let seed = index as f32;
        let direction = if index % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
        let angle = seed * 2.3999632 + elapsed * (0.16 + (index % 7) as f32 * 0.019) * direction;
        let orbit = board.width() * (0.70 + fract(seed * 0.7548777) * 0.56);
        let wobble = (elapsed * 1.7 + seed * 1.3).sin() * 7.0 * scale;
        let point = center + egui::vec2(angle.cos(), angle.sin()) * (orbit + wobble);
        let color = match index % 5 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            3 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(235, 239, 255),
        };
        let alpha = (0.28 + pulse * 0.38 + intro * 0.16).clamp(0.0, 0.88);
        let radius = (0.75 + (seed % 4.0) * 0.48) * scale;
        painter.circle_filled(point, radius, with_alpha(color, alpha));
        if index % 7 == 0 {
            let tail = point - egui::vec2(angle.cos(), angle.sin()) * (7.0 + pulse * 11.0) * scale;
            painter.line_segment([tail, point], egui::Stroke::new(0.8 * scale, with_alpha(color, alpha * 0.52)));
        }
    }

    // The 8192 tile becomes the singularity's anchor point.
    let origin = game.transcendence_origin
        .and_then(|index| transcendent_board_cells(
            board,
            elapsed,
            game.gravity_intensity(now),
            game.gravity_seed(now),
        ).get(index).copied())
        .map(|cell| cell.center())
        .unwrap_or(center);
    let pulse_radius = board.width() * (0.12 + fract(elapsed * 0.17) * 0.85);
    painter.circle_stroke(origin, pulse_radius, egui::Stroke::new(1.7 * scale, with_alpha(COLOR_GOLD, (1.0 - fract(elapsed * 0.17)) * 0.64)));

    // Repeated supernova shockwaves: three overlapping shells expand through
    // the starfield at different speeds, keeping the final phase alive long
    // after the initial whiteout has passed.
    for wave in 0..4 {
        let phase = fract(elapsed * (0.105 + wave as f32 * 0.013) + wave as f32 * 0.247);
        let radius = board.width() * (0.55 + phase * (1.55 + wave as f32 * 0.12));
        let color = match wave % 3 {
            0 => COLOR_GOLD,
            1 => COLOR_CYAN,
            _ => COLOR_PURPLE,
        };
        let alpha = (1.0 - phase).powf(1.35) * (0.34 + pulse * 0.16);
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new((1.0 + (1.0 - phase) * 3.0) * scale, with_alpha(color, alpha)),
        );
        painter.circle_stroke(
            center,
            radius + 4.0 * scale,
            egui::Stroke::new(0.7 * scale, with_alpha(color, alpha * 0.35)),
        );
    }

    // Jagged dimensional lightning lashes out from the board's event horizon.
    // Fixed seeds keep the bolts stable and cheap to calculate every frame.
    for bolt in 0..15 {
        let seed = bolt as f32;
        let direction = seed * 2.3999632 + elapsed * (0.12 + (bolt % 4) as f32 * 0.025)
            * if bolt % 2 == 0 { 1.0 } else { -1.0 };
        let axis = egui::vec2(direction.cos(), direction.sin());
        let tangent = egui::vec2(-axis.y, axis.x);
        let start = center + axis * (board.width() * (0.48 + fract(seed * 0.31) * 0.12));
        let reach = short * (0.34 + fract(seed * 0.713) * 0.24);
        let color = match bolt % 4 {
            0 => COLOR_GOLD,
            1 => COLOR_CYAN,
            2 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(220, 236, 255),
        };
        let mut previous = start;
        for step in 1..=8 {
            let t = step as f32 / 8.0;
            let jagged = if step == 8 {
                0.0
            } else {
                (elapsed * 5.2 + seed * 3.1 + step as f32 * 2.7).sin()
                    * (5.0 + step as f32 * 1.4)
                    * scale
            };
            let point = start + axis * (reach * t) + tangent * jagged;
            let strength = (0.26 + pulse * 0.28) * (1.0 - t * 0.42);
            painter.line_segment(
                [previous, point],
                egui::Stroke::new((3.2 - t * 1.5) * scale, with_alpha(color, strength * 0.22)),
            );
            painter.line_segment(
                [previous, point],
                egui::Stroke::new((0.85 + (bolt % 3) as f32 * 0.18) * scale, with_alpha(color, strength)),
            );
            previous = point;
        }
    }

    // A dense belt of fast-moving motes makes the space around the board feel
    // charged, not simply decorated with a few slow stars.
    for mote in 0..184 {
        let seed = mote as f32;
        let direction = seed * 2.3999632 + elapsed * (0.22 + (mote % 9) as f32 * 0.018)
            * if mote % 2 == 0 { 1.0 } else { -1.0 };
        let orbit = board.width() * (0.78 + fract(seed * 0.6180339) * 0.78);
        let wobble = (elapsed * (1.1 + (mote % 5) as f32 * 0.21) + seed * 1.7).sin()
            * (4.0 + (mote % 7) as f32 * 1.7)
            * scale;
        let point = center + egui::vec2(direction.cos(), direction.sin()) * (orbit + wobble);
        let color = match mote % 6 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            3 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(226, 238, 255),
        };
        let shimmer = 0.5 + 0.5 * (elapsed * (2.0 + (mote % 6) as f32 * 0.35) + seed).sin();
        let radius = (0.65 + shimmer * (1.1 + (mote % 4) as f32 * 0.45)) * scale;
        painter.circle_filled(point, radius * 2.8, with_alpha(color, 0.055 + shimmer * 0.075));
        painter.circle_filled(point, radius, with_alpha(color, 0.35 + shimmer * 0.52));
    }

}

fn paint_transcendence_shards(
    painter: &egui::Painter,
    screen: egui::Rect,
    board: egui::Rect,
    elapsed: f32,
    scale: f32,
) {
    let center = screen.center();
    let short = screen.width().min(screen.height());
    for index in 0..72 {
        let seed = index as f32;
        let side = index % 4;
        let along = fract(seed * 0.6180339 + 0.19);
        let origin = match side {
            0 => egui::pos2(board.left() + along * board.width(), board.top() - (8.0 + seed % 13.0) * scale),
            1 => egui::pos2(board.right() + (8.0 + seed % 13.0) * scale, board.top() + along * board.height()),
            2 => egui::pos2(board.left() + along * board.width(), board.bottom() + (8.0 + seed % 13.0) * scale),
            _ => egui::pos2(board.left() - (8.0 + seed % 13.0) * scale, board.top() + along * board.height()),
        };
        let delay = (index % 12) as f32 * 0.035;
        let travel = ease_out_quart(((elapsed - delay) / (3.4 + (index % 5) as f32 * 0.11)).clamp(0.0, 1.0));
        let direction = (origin - center).normalized();
        let tangent = egui::vec2(-direction.y, direction.x);
        let distance = short * (0.16 + fract(seed * 0.271) * 0.66) * travel;
        let sway = (elapsed * (0.7 + (index % 4) as f32 * 0.12) + seed).sin() * 13.0 * scale;
        let point = origin + direction * distance + tangent * sway;
        let size = (3.0 + fract(seed * 0.41) * 10.0) * scale * (1.0 - travel * 0.22);
        let rotation = elapsed * (0.7 + fract(seed * 0.37)) + seed * 2.4;
        let c = rotation.cos();
        let sn = rotation.sin();
        let local = [
            egui::vec2(-size, -size * 0.25),
            egui::vec2(size * 0.88, -size * 0.58),
            egui::vec2(size * 0.34, size),
        ];
        let points = local.map(|v| point + egui::vec2(v.x * c - v.y * sn, v.x * sn + v.y * c));
        let color = match index % 5 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            3 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(218, 230, 255),
        };
        let alpha = (0.42 * (1.0 - travel * 0.72)).clamp(0.04, 0.42);
        painter.add(egui::Shape::convex_polygon(
            points.to_vec(),
            with_alpha(color, alpha),
            egui::Stroke::new(0.65 * scale, with_alpha(color, alpha * 0.85)),
        ));
        if index % 3 == 0 {
            painter.line_segment(
                [point, point + direction * (size * 1.8)],
                egui::Stroke::new(0.55 * scale, with_alpha(color, alpha * 0.5)),
            );
        }
    }
}


/// The old 2048 interface shatters into glass-like fragments. Most fragments
/// travel toward the edges, leaving the floating board readable in the middle.
fn paint_transcendent_ui_fragments(
    painter: &egui::Painter,
    screen: egui::Rect,
    board: egui::Rect,
    elapsed: f32,
    scale: f32,
) {
    let short = screen.width().min(screen.height());
    let progress = ease_out_quart((elapsed / 4.8).clamp(0.0, 1.0));

    for index in 0..52 {
        let seed = index as f32;
        let origin = match index % 4 {
            // Old title and score panels.
            0 => egui::pos2(
                screen.center().x + (fract(seed * 0.371) - 0.5) * screen.width() * 0.43,
                board.top() - (92.0 + fract(seed * 0.619) * 74.0) * scale,
            ),
            // Former action buttons and status text.
            1 => egui::pos2(
                screen.center().x + (fract(seed * 0.517) - 0.5) * screen.width() * 0.52,
                board.bottom() + (48.0 + fract(seed * 0.733) * 90.0) * scale,
            ),
            // Left-side UI frame.
            2 => egui::pos2(
                screen.left() + (14.0 + fract(seed * 0.283) * 100.0) * scale,
                screen.center().y + (fract(seed * 0.819) - 0.5) * screen.height() * 0.62,
            ),
            // Right-side UI frame.
            _ => egui::pos2(
                screen.right() - (14.0 + fract(seed * 0.449) * 100.0) * scale,
                screen.center().y + (fract(seed * 0.927) - 0.5) * screen.height() * 0.62,
            ),
        };
        let radial = (origin - screen.center()).normalized();
        let tangent = egui::vec2(-radial.y, radial.x);
        let distance = short * (0.018 + fract(seed * 0.381) * 0.105) * progress;
        let sway = (elapsed * (0.72 + (index % 5) as f32 * 0.16) + seed * 2.2).sin()
            * (8.0 + fract(seed * 0.27) * 15.0)
            * scale;
        let point = origin + radial * distance + tangent * sway;
        let size = (4.0 + fract(seed * 0.713) * 13.0) * scale;
        let rotation = elapsed * (0.42 + fract(seed * 0.37) * 1.1) + seed * 2.81;
        let c = rotation.cos();
        let sn = rotation.sin();
        let local = if index % 3 == 0 {
            [
                egui::vec2(-size * 1.25, -size * 0.38),
                egui::vec2(size * 0.9, -size * 0.8),
                egui::vec2(size * 0.72, size * 0.95),
                egui::vec2(-size * 0.45, size * 0.55),
            ]
        } else {
            [
                egui::vec2(-size, -size * 0.45),
                egui::vec2(size * 0.9, -size * 0.62),
                egui::vec2(size * 0.68, size * 0.88),
                egui::vec2(-size * 0.34, size * 0.64),
            ]
        };
        let points: Vec<egui::Pos2> = local
            .iter()
            .map(|v| point + egui::vec2(v.x * c - v.y * sn, v.x * sn + v.y * c))
            .collect();
        let color = match index % 5 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            3 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(225, 238, 255),
        };
        let alpha = (0.34 - progress * 0.06) * (0.68 + 0.32 * (elapsed * 1.8 + seed).sin().abs());
        painter.add(egui::Shape::convex_polygon(
            points,
            with_alpha(color, alpha * 0.10),
            egui::Stroke::new(0.8 * scale, with_alpha(color, alpha * 0.72)),
        ));
        if index % 2 == 0 {
            painter.line_segment(
                [point - radial * (size * 1.7), point + radial * (size * 1.7)],
                egui::Stroke::new(0.65 * scale, with_alpha(color, alpha * 0.42)),
            );
        }
    }

    // Hairline cracks remain around the outer viewport, like the old HUD has
    // fractured and its glass has drifted just beyond the playable area.
    let crack_alpha = 0.12 + 0.07 * (elapsed * 1.4).sin().abs();
    for side in 0..4 {
        for crack in 0..8 {
            let t = (crack as f32 + 0.5) / 8.0;
            let (origin, direction) = match side {
                0 => (egui::pos2(screen.left() + t * screen.width(), screen.top() + 8.0 * scale), egui::vec2(0.35, 1.0)),
                1 => (egui::pos2(screen.right() - 8.0 * scale, screen.top() + t * screen.height()), egui::vec2(-1.0, 0.25)),
                2 => (egui::pos2(screen.left() + t * screen.width(), screen.bottom() - 8.0 * scale), egui::vec2(0.2, -1.0)),
                _ => (egui::pos2(screen.left() + 8.0 * scale, screen.top() + t * screen.height()), egui::vec2(1.0, -0.2)),
            };
            let tangent = egui::vec2(-direction.y, direction.x);
            let end = origin + direction * (12.0 + (crack % 4) as f32 * 6.0) * scale
                + tangent * ((crack as f32 * 2.1 + elapsed).sin() * 9.0 * scale);
            painter.line_segment([origin, end], egui::Stroke::new(0.7 * scale, with_alpha(COLOR_CYAN, crack_alpha)));
        }
    }
}

/// Foreground arcs and short comet streaks provide a sense of scale and speed
/// without ever sitting over the centre of the board for long.
fn paint_transcendent_foreground_energy(
    painter: &egui::Painter,
    screen: egui::Rect,
    board: egui::Rect,
    elapsed: f32,
    scale: f32,
) {
    let center = screen.center();
    let short = screen.width().min(screen.height());

    for arc in 0..9 {
        let seed = arc as f32;
        let angle = elapsed * (0.11 + (arc % 3) as f32 * 0.035) + seed * 0.81;
        let radius = short * (0.37 + fract(seed * 0.417) * 0.23);
        let mut previous = None;
        for step in 0..28 {
            let t = step as f32 / 27.0;
            let theta = angle + (t - 0.5) * (0.48 + fract(seed * 0.23) * 0.50);
            let wobble = (elapsed * 1.25 + seed * 2.4 + t * 8.0).sin() * 8.0 * scale;
            let point = center + egui::vec2(theta.cos() * (radius + wobble), theta.sin() * (radius * 0.72 + wobble));
            if let Some(old) = previous {
                let color = if arc % 3 == 0 { COLOR_GOLD } else if arc % 3 == 1 { COLOR_CYAN } else { COLOR_PURPLE };
                let fade = (1.0 - (t - 0.5).abs() * 1.45).clamp(0.0, 1.0);
                painter.line_segment([old, point], egui::Stroke::new(1.8 * scale, with_alpha(color, 0.08 * fade)));
                painter.line_segment([old, point], egui::Stroke::new(0.55 * scale, with_alpha(color, 0.34 * fade)));
            }
            previous = Some(point);
        }
    }

    // Occasional comets cross the far field, not the board. Their trajectories
    // are deterministic and loop at different rates for a layered starfield.
    for comet in 0..18 {
        let seed = comet as f32;
        let phase = fract(elapsed * (0.035 + (comet % 5) as f32 * 0.009) + seed * 0.173);
        let edge = match comet % 4 {
            0 => egui::pos2(screen.left() + phase * screen.width(), screen.top() + (18.0 + seed * 9.0) * scale),
            1 => egui::pos2(screen.right() - (18.0 + seed * 8.0) * scale, screen.top() + phase * screen.height()),
            2 => egui::pos2(screen.left() + phase * screen.width(), screen.bottom() - (18.0 + seed * 7.0) * scale),
            _ => egui::pos2(screen.left() + (18.0 + seed * 6.0) * scale, screen.top() + phase * screen.height()),
        };
        let toward = (center - edge).normalized();
        let perpendicular = egui::vec2(-toward.y, toward.x);
        let point = edge + toward * (short * 0.055) + perpendicular * (seed * 3.0).sin() * 10.0 * scale;
        if point.distance(center) > board.width() * 0.68 {
            let color = if comet % 3 == 0 { COLOR_GOLD } else if comet % 3 == 1 { COLOR_CYAN } else { COLOR_PURPLE };
            let tail = point - toward * (18.0 + (comet % 4) as f32 * 7.0) * scale;
            painter.line_segment([tail, point], egui::Stroke::new(2.8 * scale, with_alpha(color, 0.12)));
            painter.line_segment([tail, point], egui::Stroke::new(0.85 * scale, with_alpha(color, 0.58)));
            painter.circle_filled(point, 1.3 * scale, with_alpha(egui::Color32::WHITE, 0.82));
        }
    }
}

fn paint_finale_unlock_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    scale: f32,
    now: f64,
    charge_started_at: &mut Option<f64>,
) -> bool {
    const CHARGE_SECONDS: f64 = 2.65;
    let response = ui
        .interact(rect, ui.make_persistent_id("nexus_2048_8192_finale_unlock"), egui::Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    if pressed {
        charge_started_at.get_or_insert(now);
    } else {
        *charge_started_at = None;
    }
    let progress = (*charge_started_at)
        .map(|started| ((now - started) / CHARGE_SECONDS).clamp(0.0, 1.0) as f32)
        .unwrap_or(0.0);
    let ready = progress >= 1.0;
    let pulse = 0.5 + 0.5 * (now as f32 * (2.1 + progress * 2.4)).sin();
    let lift = if pressed { 1.2 * scale } else if hovered { -2.0 * scale } else { 0.0 };
    let visual = rect.translate(egui::vec2(0.0, lift));
    let painter = ui.painter();

    let bloom = 0.12 + progress * 0.26 + pulse * 0.06;
    painter.rect_filled(
        visual.expand((11.0 + pulse * 5.0 + progress * 14.0) * scale),
        23.0 * scale,
        egui::Color32::from_rgba_unmultiplied(176, 150, 255, (bloom * 150.0) as u8),
    );
    painter.rect_filled(
        visual.expand(5.0 * scale),
        19.0 * scale,
        egui::Color32::from_rgba_unmultiplied(246, 203, 125, (18.0 + pulse * 20.0 + progress * 58.0) as u8),
    );
    painter.rect_filled(
        visual.translate(egui::vec2(0.0, 4.0 * scale)),
        16.0 * scale,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120),
    );
    painter.rect_filled(
        visual,
        16.0 * scale,
        if ready { egui::Color32::from_rgb(66, 58, 91) }
        else if pressed { egui::Color32::from_rgb(40, 37, 76) }
        else if hovered { egui::Color32::from_rgb(46, 43, 82) }
        else { egui::Color32::from_rgb(25, 28, 57) },
    );
    painter.rect_stroke(
        visual,
        16.0 * scale,
        egui::Stroke::new(1.2 * scale + pulse * 0.6 * scale + progress * 1.1 * scale, egui::Color32::from_rgb(241, 211, 157)),
        egui::StrokeKind::Inside,
    );

    // The energy meter fills from left to right as the player holds the seal.
    let meter = egui::Rect::from_min_max(
        egui::pos2(visual.left() + 15.0 * scale, visual.bottom() - 3.0 * scale),
        egui::pos2(visual.left() + 15.0 * scale + (visual.width() - 30.0 * scale) * progress, visual.bottom() - 1.0 * scale),
    );
    if progress > 0.0 {
        painter.rect_filled(meter.expand(2.0 * scale), 2.0 * scale, with_alpha(COLOR_GOLD, 0.20 + progress * 0.25));
        painter.rect_filled(meter, 1.0 * scale, COLOR_GOLD);
    }

    // A segmented orbit visibly charges around the button rather than using a
    // generic progress bar alone.
    let orbit_center = visual.center();
    let orbit_radius = visual.height() * 0.78;
    let segments = (64.0 * progress).ceil() as usize;
    let mut previous = None;
    for segment in 0..segments {
        let angle_a = -std::f32::consts::FRAC_PI_2 + segment as f32 / 64.0 * std::f32::consts::TAU;
        let angle_b = -std::f32::consts::FRAC_PI_2 + (segment + 1) as f32 / 64.0 * std::f32::consts::TAU;
        let a = orbit_center + egui::vec2(angle_a.cos(), angle_a.sin()) * orbit_radius;
        let b = orbit_center + egui::vec2(angle_b.cos(), angle_b.sin()) * orbit_radius;
        painter.line_segment([a, b], egui::Stroke::new(1.0 * scale, with_alpha(COLOR_GOLD, 0.48 + progress * 0.44)));
        previous = Some(b);
    }
    if let Some(point) = previous {
        painter.circle_filled(point, (2.0 + pulse * 1.2) * scale, egui::Color32::WHITE);
        painter.circle_filled(point, (7.0 + pulse * 2.0) * scale, with_alpha(COLOR_GOLD, 0.18 + progress * 0.28));
    }

    for side in [-1.0_f32, 1.0] {
        let x = orbit_center.x + side * (visual.width() * 0.43);
        let y = orbit_center.y + (now as f32 * 1.5 + side).sin() * 8.0 * scale;
        painter.circle_filled(egui::pos2(x, y), (2.1 + pulse * 1.2 + progress) * scale, COLOR_GOLD);
        painter.circle_filled(egui::pos2(x, y), (7.0 + pulse * 3.0 + progress * 4.0) * scale, with_alpha(COLOR_GOLD, 0.16 + progress * 0.20));
    }

    let label = if ready { "THE CONSTELLATION IS ALIGNED" }
        else if progress > 0.04 { "KEEP HOLDING  /  OPENING THE FINAL FRONTIER" }
        else { "HOLD TO OPEN THE FINAL CELEBRATION" };
    let sublabel = if ready { "REVEALING THE ORIGIN" }
        else { "HOLD STEADY  ·  DO NOT RELEASE" };
    painter.text(
        egui::pos2(orbit_center.x, orbit_center.y - 5.0 * scale),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(8.7 * scale),
        egui::Color32::from_rgb(255, 239, 204),
    );
    painter.text(
        egui::pos2(orbit_center.x, orbit_center.y + 10.0 * scale),
        egui::Align2::CENTER_CENTER,
        sublabel,
        egui::FontId::monospace(6.2 * scale),
        egui::Color32::from_rgb(185, 197, 232),
    );
    ready
}

fn paint_constellation_replay(
    painter: &egui::Painter,
    screen: egui::Rect,
    elapsed: f32,
    trace: &[[f32; 2]],
    scale: f32,
) {
    let count = trace.len();
    if count == 0 {
        return;
    }
    let reveal = ((elapsed - 0.35) / 3.8).clamp(0.0, 1.0);
    let visible = ((count as f32 * reveal).ceil() as usize).clamp(1, count);
    let map_point = |point: [f32; 2]| {
        egui::pos2(
            screen.left() + screen.width() * (0.10 + point[0] * 0.80),
            screen.top() + screen.height() * (0.10 + point[1] * 0.49),
        )
    };

    let mut previous = None;
    for (index, point) in trace.iter().take(visible).enumerate() {
        let position = map_point(*point);
        let progress = index as f32 / count.max(1) as f32;
        let fade = (0.20 + progress * 0.48) * reveal;
        if let Some(old) = previous {
            painter.line_segment(
                [old, position],
                egui::Stroke::new(3.0 * scale, with_alpha(COLOR_CYAN, fade * 0.10)),
            );
            painter.line_segment(
                [old, position],
                egui::Stroke::new(0.72 * scale, with_alpha(if index % 5 == 0 { COLOR_GOLD } else { COLOR_CYAN }, fade * 0.68)),
            );
        }
        let twinkle = 0.5 + 0.5 * (elapsed * (1.2 + (index % 5) as f32 * 0.18) + index as f32).sin();
        let color = if index % 7 == 0 { COLOR_GOLD } else if index % 3 == 0 { COLOR_PURPLE } else { COLOR_CYAN };
        painter.circle_filled(position, (1.1 + twinkle * 1.55) * scale, with_alpha(color, fade + twinkle * 0.28));
        if index % 4 == 0 {
            painter.circle_stroke(position, (3.5 + twinkle * 2.0) * scale, egui::Stroke::new(0.55 * scale, with_alpha(color, fade * 0.35)));
        }
        previous = Some(position);
    }

    painter.text(
        egui::pos2(screen.center().x, screen.top() + 45.0 * scale),
        egui::Align2::CENTER_CENTER,
        "YOUR MOVES  /  WRITTEN INTO THE STARS",
        egui::FontId::monospace(7.3 * scale),
        with_alpha(COLOR_CYAN, 0.34 + reveal * 0.42),
    );
}

fn paint_true_finale(
    ui: &mut egui::Ui,
    screen: egui::Rect,
    now: f64,
    started_at: f64,
    score: u32,
    best: u32,
    constellation_trace: &[[f32; 2]],
) -> FinaleAction {
    let elapsed = (now - started_at).max(0.0) as f32;
    let scale = (screen.width() / 1200.0).min(screen.height() / 820.0).clamp(0.72, 1.14);
    let painter = ui.painter_at(screen);
    let center = screen.center();
    let short = screen.width().min(screen.height());
    let pulse = 0.5 + 0.5 * (elapsed * 1.35).sin();

    paint_transcendent_backdrop(&painter, screen, elapsed * 0.72);
    paint_constellation_replay(&painter, screen, elapsed, constellation_trace, scale);

    // The finale opens the singularity into a bright, slow-moving crown.
    let flash = (1.0 - elapsed / 1.25).clamp(0.0, 1.0);
    painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(255, 242, 210, (flash * 112.0) as u8));
    for ring in 0..15 {
        let phase = fract(elapsed * (0.045 + ring as f32 * 0.0015) + ring as f32 * 0.071);
        let radius = short * (0.08 + ring as f32 * 0.045 + phase * 0.035);
        let color = match ring % 3 { 0 => COLOR_GOLD, 1 => COLOR_CYAN, _ => COLOR_PURPLE };
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new((0.75 + pulse * 1.0) * scale, with_alpha(color, 0.13 + pulse * 0.11)),
        );
    }

    // A celebratory halo of drifting sparks, with no random work in the frame loop.
    for index in 0..220 {
        let seed = index as f32;
        let angle = seed * 2.3999632 + elapsed * (0.12 + (index % 7) as f32 * 0.012);
        let orbit = short * (0.15 + fract(seed * 0.7548777) * 0.47);
        let wobble = (elapsed * 0.8 + seed * 1.7).sin() * 17.0 * scale;
        let point = center + egui::vec2(angle.cos(), angle.sin()) * (orbit + wobble);
        let color = match index % 5 {
            0 => COLOR_GOLD,
            1 | 2 => COLOR_CYAN,
            3 => COLOR_PURPLE,
            _ => egui::Color32::from_rgb(255, 246, 222),
        };
        let twinkle = 0.5 + 0.5 * (elapsed * (0.9 + (index % 5) as f32 * 0.17) + seed).sin();
        painter.circle_filled(point, (0.7 + twinkle * 1.65) * scale, with_alpha(color, 0.28 + twinkle * 0.62));
        if index % 8 == 0 {
            let tail = point - egui::vec2(angle.cos(), angle.sin()) * (8.0 + twinkle * 13.0) * scale;
            painter.line_segment([tail, point], egui::Stroke::new(1.0 * scale, with_alpha(color, 0.38 + twinkle * 0.28)));
        }
    }

    // The impossible tile floats in a luminous, multi-layered frame.
    let hero_size = egui::vec2(246.0, 148.0) * scale;
    let hero_center = center + egui::vec2(0.0, -22.0 * scale);
    let hero_rect = egui::Rect::from_center_size(hero_center, hero_size);
    painter.rect_filled(hero_rect.expand(38.0 * scale), 44.0 * scale, egui::Color32::from_rgba_unmultiplied(248, 198, 111, (16.0 + pulse * 17.0) as u8));
    painter.rect_filled(hero_rect.expand(19.0 * scale), 33.0 * scale, egui::Color32::from_rgba_unmultiplied(117, 153, 255, (18.0 + pulse * 17.0) as u8));
    painter.rect_filled(hero_rect.translate(egui::vec2(0.0, 9.0 * scale)), 26.0 * scale, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120));
    painter.rect_filled(hero_rect, 26.0 * scale, egui::Color32::from_rgb(69, 58, 95));
    painter.rect_stroke(hero_rect, 26.0 * scale, egui::Stroke::new(2.0 * scale, egui::Color32::from_rgb(255, 233, 183)), egui::StrokeKind::Inside);
    painter.rect_stroke(hero_rect.shrink(8.0 * scale), 20.0 * scale, egui::Stroke::new(0.75 * scale, with_alpha(COLOR_CYAN, 0.55)), egui::StrokeKind::Inside);
    painter.text(hero_center, egui::Align2::CENTER_CENTER, "8192", egui::FontId::proportional(75.0 * scale), egui::Color32::from_rgb(255, 240, 207));

    // Opening title with a quiet afterglow.
    let title_alpha = (elapsed / 0.55).clamp(0.0, 1.0);
    painter.text(
        egui::pos2(center.x, hero_rect.top() - 92.0 * scale),
        egui::Align2::CENTER_CENTER,
        "YOU FOUND THE EDGE OF THE UNIVERSE",
        egui::FontId::proportional(21.0 * scale),
        with_alpha(egui::Color32::from_rgb(246, 240, 255), title_alpha),
    );
    painter.text(
        egui::pos2(center.x, hero_rect.top() - 62.0 * scale),
        egui::Align2::CENTER_CENTER,
        "THE IMPOSSIBLE WAS ONLY THE BEGINNING",
        egui::FontId::monospace(8.5 * scale),
        with_alpha(COLOR_GOLD, title_alpha * 0.95),
    );

    let message_y = hero_rect.bottom() + 43.0 * scale;
    painter.text(
        egui::pos2(center.x, message_y),
        egui::Align2::CENTER_CENTER,
        "THANK YOU FOR PLAYING NEXUS 2048",
        egui::FontId::monospace(10.0 * scale),
        with_alpha(egui::Color32::from_rgb(235, 238, 255), title_alpha),
    );
    painter.text(
        egui::pos2(center.x, message_y + 25.0 * scale),
        egui::Align2::CENTER_CENTER,
        "For every merge, every restart, and every number you thought was impossible.",
        egui::FontId::proportional(10.0 * scale),
        with_alpha(egui::Color32::from_rgb(191, 203, 230), title_alpha * 0.90),
    );
    painter.text(
        egui::pos2(center.x, message_y + 44.0 * scale),
        egui::Align2::CENTER_CENTER,
        "You kept going. You made it here. This little universe is yours.",
        egui::FontId::proportional(10.0 * scale),
        with_alpha(egui::Color32::from_rgb(191, 203, 230), title_alpha * 0.90),
    );

    // A small engraved record of the run.
    let stat_y = message_y + 76.0 * scale;
    painter.text(
        egui::pos2(center.x - 100.0 * scale, stat_y),
        egui::Align2::CENTER_CENTER,
        format!("FINAL SCORE  {}", score),
        egui::FontId::monospace(7.5 * scale),
        with_alpha(COLOR_CYAN, 0.78),
    );
    painter.text(
        egui::pos2(center.x + 100.0 * scale, stat_y),
        egui::Align2::CENTER_CENTER,
        format!("BEST  {}", best),
        egui::FontId::monospace(7.5 * scale),
        with_alpha(COLOR_GOLD, 0.78),
    );
    painter.text(
        egui::pos2(center.x, stat_y + 23.0 * scale),
        egui::Align2::CENTER_CENTER,
        "A NEW WORLD AWAITS  /  THE ORIGIN",
        egui::FontId::monospace(7.3 * scale),
        with_alpha(COLOR_GOLD, 0.84 + pulse * 0.12),
    );

    // The final call-to-action sits at the bottom, framed like a ceremonial seal.
    let card_width = (560.0 * scale).min(screen.width() - 44.0 * scale);
    let card_height = 66.0 * scale;
    let card_rect = egui::Rect::from_center_size(
        egui::pos2(center.x, screen.bottom() - 62.0 * scale),
        egui::vec2(card_width, card_height),
    );
    painter.rect_filled(card_rect.expand(14.0 * scale), 25.0 * scale, egui::Color32::from_rgba_unmultiplied(145, 128, 255, (12.0 + pulse * 14.0) as u8));
    painter.rect_filled(card_rect.translate(egui::vec2(0.0, 4.0 * scale)), 19.0 * scale, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120));
    painter.rect_filled(card_rect, 19.0 * scale, egui::Color32::from_rgba_unmultiplied(12, 18, 39, 242));
    painter.rect_stroke(card_rect, 19.0 * scale, egui::Stroke::new(1.0 * scale, with_alpha(COLOR_GOLD, 0.62 + pulse * 0.22)), egui::StrokeKind::Inside);

    let gap = 12.0 * scale;
    let button_width = ((card_width - 44.0 * scale - gap) * 0.5).max(130.0 * scale);
    let button_height = 40.0 * scale;
    let total = button_width * 2.0 + gap;
    let left = center.x - total * 0.5;
    let top = card_rect.center().y - button_height * 0.5;
    let return_rect = egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(button_width, button_height));
    let library_rect = egui::Rect::from_min_size(egui::pos2(left + button_width + gap, top), egui::vec2(button_width, button_height));

    let return_clicked = draw_button(ui, return_rect, "nexus_2048_finale_return", "RETURN TO THE BOARD", ButtonStyle::Victory, scale, now as f32);
    let library_clicked = draw_button(ui, library_rect, "nexus_2048_finale_library", "BACK TO NEXUS", ButtonStyle::Primary, scale, now as f32);

    ui.ctx().request_repaint_after(Duration::from_millis(12));
    if return_clicked {
        FinaleAction::ReturnToBoard
    } else if library_clicked {
        FinaleAction::BackToLibrary
    } else {
        FinaleAction::None
    }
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
        BoardPhase::Surge => (game.surge_started_at.unwrap_or(now), 0.075_f32),
        BoardPhase::Tension => (game.tension_started_at.unwrap_or(now), 0.28_f32),
        BoardPhase::Inferno => (game.flames_started_at.unwrap_or(now), 0.15_f32),
        BoardPhase::Ascended => (game.ascension_started_at.unwrap_or(now), 0.045_f32),
        BoardPhase::Transcendent => (game.transcendence_started_at.unwrap_or(now), 0.018_f32),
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
        BoardPhase::Surge => {
            paint_surge_effects(
                ui,
                screen,
                board,
                now,
                game.surge_started_at.unwrap_or(now),
                scale,
            );
        }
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
        BoardPhase::Transcendent => {
            paint_transcendent_effects(
                ui,
                screen,
                board,
                game,
                now,
                game.transcendence_started_at.unwrap_or(now),
                scale,
            );
        }
    }
}

/// The 512 state is a controlled awakening: a luminous perimeter, orbiting
/// motes and slow energy arcs. It stays outside the tile hit area.
fn paint_surge_effects(
    ui: &egui::Ui,
    screen: egui::Rect,
    board: egui::Rect,
    now: f64,
    started_at: f64,
    scale: f32,
) {
    let elapsed = (now - started_at).max(0.0) as f32;
    let painter = ui.painter_at(screen);
    let pulse = 0.5 + 0.5 * (elapsed * 1.15).sin();
    let glow_alpha = (22.0 + pulse * 34.0) as u8;

    // Teal halo and two breathing outlines mark the board's first awakening.
    painter.rect_filled(
        board.expand(20.0 * scale),
        29.0 * scale,
        egui::Color32::from_rgba_unmultiplied(20, 167, 162, (5.0 + pulse * 7.0) as u8),
    );
    painter.rect_stroke(
        board.expand(5.0 * scale),
        25.0 * scale,
        egui::Stroke::new((1.2 + pulse * 1.25) * scale, egui::Color32::from_rgba_unmultiplied(81, 236, 206, glow_alpha)),
        egui::StrokeKind::Outside,
    );
    painter.rect_stroke(
        board.expand((12.0 + pulse * 4.0) * scale),
        30.0 * scale,
        egui::Stroke::new(0.85 * scale, egui::Color32::from_rgba_unmultiplied(83, 169, 236, (16.0 + pulse * 24.0) as u8)),
        egui::StrokeKind::Outside,
    );

    // Four short, moving light-bars travel around the perimeter.
    let perimeter = 2.0 * (board.width() + board.height());
    for index in 0..4 {
        let distance = fract(elapsed * (0.075 + index as f32 * 0.009) + index as f32 * 0.25) * perimeter;
        let point = if distance < board.width() {
            egui::pos2(board.left() + distance, board.top() - 8.0 * scale)
        } else if distance < board.width() + board.height() {
            egui::pos2(board.right() + 8.0 * scale, board.top() + (distance - board.width()))
        } else if distance < 2.0 * board.width() + board.height() {
            egui::pos2(board.right() - (distance - board.width() - board.height()), board.bottom() + 8.0 * scale)
        } else {
            egui::pos2(board.left() - 8.0 * scale, board.bottom() - (distance - 2.0 * board.width() - board.height()))
        };
        let color = if index % 2 == 0 {
            egui::Color32::from_rgba_unmultiplied(117, 247, 215, 175)
        } else {
            egui::Color32::from_rgba_unmultiplied(117, 190, 255, 155)
        };
        painter.circle_filled(point, (2.0 + pulse * 1.2) * scale, color);
        painter.circle_filled(point, (7.0 + pulse * 3.0) * scale, with_alpha(color, 0.16));
    }

    // Floating fragments rise around the outside of the board, never over it.
    for index in 0..34 {
        let seed = index as f32;
        let side = index % 4;
        let travel = fract(elapsed * (0.085 + (index % 5) as f32 * 0.008) + seed * 0.271);
        let offset = (fract(seed * 0.6180339 + 0.37) - 0.5) * (if side % 2 == 0 { board.width() } else { board.height() });
        let distance = (16.0 + travel * 56.0) * scale;
        let point = match side {
            0 => egui::pos2(board.center().x + offset, board.top() - distance),
            1 => egui::pos2(board.right() + distance, board.center().y + offset),
            2 => egui::pos2(board.center().x + offset, board.bottom() + distance),
            _ => egui::pos2(board.left() - distance, board.center().y + offset),
        };
        let alpha = ((1.0 - travel) * (35.0 + pulse * 55.0)).clamp(0.0, 100.0) as u8;
        let color = if index % 6 == 0 {
            egui::Color32::from_rgba_unmultiplied(255, 211, 135, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(99, 231, 211, alpha)
        };
        painter.circle_filled(point, (0.8 + (seed % 3.0) * 0.35) * scale, color);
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

fn paint_gravity_anomaly(
    painter: &egui::Painter,
    board: egui::Rect,
    time: f32,
    intensity: f32,
    seed: f32,
    scale: f32,
) {
    let center = board.center()
        + egui::vec2(
            (seed * 2.31 + time * 0.34).sin() * board.width() * 0.19,
            (seed * 1.73 + time * 0.29).cos() * board.height() * 0.16,
        );
    let radius = board.width() * (0.11 + intensity * 0.055);

    // A compact dark lens sits over the shifting gravitational focus, with
    // several luminous rings to make the distortion readable at a glance.
    painter.circle_filled(center, radius * 0.54, egui::Color32::from_rgba_unmultiplied(3, 5, 19, (42.0 * intensity) as u8));
    for ring in 0..5 {
        let ring_phase = time * (0.34 + ring as f32 * 0.045) + seed * 1.7 + ring as f32 * 0.71;
        let ring_radius = radius * (0.72 + ring as f32 * 0.27) * (1.0 + ring_phase.sin() * 0.035);
        let color = match ring % 3 { 0 => COLOR_CYAN, 1 => COLOR_PURPLE, _ => COLOR_GOLD };
        painter.circle_stroke(
            center,
            ring_radius,
            egui::Stroke::new((0.7 + intensity * 1.35) * scale, with_alpha(color, 0.11 + intensity * 0.29)),
        );
    }

    // Curved orbit filaments bend around the focus like light passing a black hole.
    for arm in 0..6 {
        let arm_seed = arm as f32;
        let base_angle = arm_seed * std::f32::consts::TAU / 6.0 + time * (0.27 + seed * 0.012);
        let mut previous = None;
        for step in 0..34 {
            let t = step as f32 / 33.0;
            let angle = base_angle + t * (1.25 + intensity * 1.7);
            let orbit = radius * (0.75 + t * (1.35 + intensity * 0.75));
            let point = center + egui::vec2(angle.cos() * orbit, angle.sin() * orbit * 0.72);
            if let Some(old) = previous {
                let color = if arm % 2 == 0 { COLOR_CYAN } else { COLOR_PURPLE };
                let alpha = (0.12 + intensity * 0.30) * (1.0 - t * 0.48);
                painter.line_segment([old, point], egui::Stroke::new(2.7 * scale, with_alpha(color, alpha * 0.25)));
                painter.line_segment([old, point], egui::Stroke::new(0.85 * scale, with_alpha(color, alpha)));
            }
            previous = Some(point);
        }
    }

    // Infalling sparks accelerate as they approach the lens.
    for index in 0..28 {
        let value = index as f32;
        let angle = value * 2.399_963_1 + time * (0.42 + intensity * 0.9) * if index % 2 == 0 { 1.0 } else { -1.0 };
        let distance = radius * (1.1 + fract(value * 0.618_034) * 1.7);
        let point = center + egui::vec2(angle.cos(), angle.sin() * 0.76) * distance;
        let tail = point - (point - center).normalized() * (5.0 + intensity * 12.0) * scale;
        let color = if index % 3 == 0 { COLOR_GOLD } else if index % 3 == 1 { COLOR_CYAN } else { COLOR_PURPLE };
        painter.line_segment([tail, point], egui::Stroke::new(2.0 * scale, with_alpha(color, intensity * 0.22)));
        painter.circle_filled(point, (0.75 + intensity * 1.55) * scale, with_alpha(egui::Color32::WHITE, intensity * 0.72));
    }

    let flare = 0.5 + 0.5 * (time * 5.1 + seed).sin();
    painter.circle_stroke(center, radius * (0.58 + flare * 0.12), egui::Stroke::new(1.2 * scale, with_alpha(COLOR_GOLD, intensity * (0.35 + flare * 0.35))));
}

fn paint_board(ui: &egui::Ui, rect: egui::Rect, game: &Game2048, now: f64) {
    let painter = ui.painter_at(rect.expand(76.0));
    let outer_radius = 20.0_f32;
    let phase = game.phase();
    let pulse = 0.5 + 0.5 * (now as f32 * 2.1).sin();
    let (halo, border, surface) = match phase {
        BoardPhase::Calm => (
            egui::Color32::from_rgba_unmultiplied(39, 160, 185, 16),
            egui::Color32::from_rgb(48, 100, 122),
            egui::Color32::from_rgb(9, 18, 29),
        ),
        BoardPhase::Surge => (
            egui::Color32::from_rgba_unmultiplied(58, 223, 196, (24.0 + pulse * 21.0) as u8),
            egui::Color32::from_rgb(77, 201, 188),
            egui::Color32::from_rgb(8, 24, 31),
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
        BoardPhase::Transcendent => (
            egui::Color32::from_rgba_unmultiplied(215, 164, 255, (48.0 + pulse * 34.0) as u8),
            egui::Color32::from_rgb(255, 223, 174),
            egui::Color32::from_rgb(10, 9, 29),
        ),
    };

    // At 8192 the original single slab is gone. Each quadrant is now an
    // independent floating plate, with its own slow drift and a visible gap.
    let cells = if phase == BoardPhase::Transcendent {
        let elapsed = (now - game.transcendence_started_at.unwrap_or(now)).max(0.0) as f32;
        let gravity = game.gravity_intensity(now);
        let gravity_seed = game.gravity_seed(now);
        let floating_cells = transcendent_board_cells(rect, elapsed, gravity, gravity_seed);
        paint_transcendent_board_islands(&painter, rect, &floating_cells, elapsed, gravity, gravity_seed);
        floating_cells
    } else {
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
            for index in 0..24 {
                let angle = now as f32 * 0.55 + index as f32 / 24.0 * std::f32::consts::TAU;
                let point = rect.center() + egui::vec2(angle.cos(), angle.sin()) * rect.width() * 0.51;
                let color = if index % 3 == 0 { COLOR_GOLD } else { COLOR_CYAN };
                painter.circle_filled(
                    point,
                    1.0 + (now as f32 * 3.0 + index as f32).sin().abs() * 1.5,
                    with_alpha(color, 0.28 + pulse * 0.35),
                );
            }
        }
        board_cells(rect)
    };

    let empty_cell_color = match phase {
        BoardPhase::Calm => egui::Color32::from_rgb(15, 28, 41),
        BoardPhase::Surge => egui::Color32::from_rgb(13, 37, 43),
        BoardPhase::Tension => egui::Color32::from_rgb(35, 18, 30),
        BoardPhase::Inferno => egui::Color32::from_rgb(43, 23, 24),
        BoardPhase::Ascended => egui::Color32::from_rgb(18, 23, 52),
        BoardPhase::Transcendent => egui::Color32::from_rgb(22, 14, 43),
    };
    for (index, cell) in cells.iter().enumerate() {
        let cell_pulse = if phase == BoardPhase::Transcendent {
            0.5 + 0.5 * (now as f32 * 1.8 + index as f32 * 0.43).sin()
        } else {
            0.0
        };
        if phase == BoardPhase::Transcendent {
            painter.rect_filled(
                cell.expand(2.6),
                (cell.width() * 0.17).clamp(7.0, 13.0),
                with_alpha(if index % 4 == 0 { COLOR_CYAN } else { COLOR_PURPLE }, 0.055 + cell_pulse * 0.045),
            );
        }
        painter.rect_filled(
            *cell,
            (cell.width() * 0.145).clamp(7.0, 13.0),
            if phase == BoardPhase::Transcendent && cell_pulse > 0.72 {
                egui::Color32::from_rgb(27, 21, 51)
            } else {
                empty_cell_color
            },
        );
    }

    if let Some(animation) = &game.move_animation {
        let elapsed = (now - animation.started_at).max(0.0);
        if elapsed < SLIDE_DURATION {
            let progress = (elapsed / SLIDE_DURATION).clamp(0.0, 1.0) as f32;
            let eased = ease_out_quart(progress);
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

        let tile_scale = if is_spawned {
            0.32 + 0.68 * ease_out_back(spawn_progress)
        } else if is_merged {
            let merge_progress = ((elapsed - SLIDE_DURATION) / 0.24).clamp(0.0, 1.0) as f32;
            0.88 + 0.12 * ease_out_back(merge_progress)
        } else {
            1.0
        };
        paint_tile(&painter, cells[index], value, 1.0, tile_scale, now);
    }
}

/// Four independently drifting 2x2 fragments. The input hitbox remains the
/// original board rectangle (plus a generous margin), so the presentation
/// never makes the game harder to control.
fn transcendent_board_cells(
    board: egui::Rect,
    time: f32,
    gravity: f32,
    gravity_seed: f32,
) -> [egui::Rect; 16] {
    let base = board_cells(board);
    // The board does not instantly teleport into pieces: it visibly fractures
    // over the first 2.4 seconds after the 8192 merge.
    let fracture = ease_out_quart((time / 2.4).clamp(0.0, 1.0));
    let visual_scale = 1.0 - 0.045 * fracture;
    std::array::from_fn(|index| {
        let row = index / 4;
        let column = index % 4;
        let quadrant = (row / 2) * 2 + (column / 2);
        let direction = match quadrant {
            0 => egui::vec2(-1.0, -1.0),
            1 => egui::vec2(1.0, -1.0),
            2 => egui::vec2(-1.0, 1.0),
            _ => egui::vec2(1.0, 1.0),
        };
        let phase = quadrant as f32 * 1.67;
        let float_x = (time * (0.72 + quadrant as f32 * 0.035) + phase).sin() * 3.2 * fracture;
        let float_y = (time * (0.61 + quadrant as f32 * 0.042) + phase * 1.31).cos() * 2.9 * fracture;
        let separation = (18.0 + (time * 0.85 + phase).sin() * 2.7) * fracture;
        let quadrant_offset = direction * separation + egui::vec2(float_x, float_y);
        let cell_wobble = egui::vec2(
            (time * 1.05 + index as f32 * 1.9).sin() * 1.55 * fracture,
            (time * 0.91 + index as f32 * 1.3).cos() * 1.4 * fracture,
        );
        let singularity = board.center()
            + egui::vec2(
                (gravity_seed * 2.31 + time * 0.34).sin() * board.width() * 0.19,
                (gravity_seed * 1.73 + time * 0.29).cos() * board.height() * 0.16,
            );
        let radial = base[index].center() - singularity;
        let pull = -radial.normalized() * (gravity * board.width() * 0.055);
        let tangent = egui::vec2(-radial.y, radial.x).normalized()
            * (gravity * (time * 2.2 + index as f32 * 0.47 + gravity_seed).sin() * 6.5);
        let center = board.center() + (base[index].center() - board.center()) * visual_scale
            + quadrant_offset + cell_wobble + pull + tangent;
        let gravity_scale = 1.0 - gravity * (0.025 + (index % 3) as f32 * 0.006);
        egui::Rect::from_center_size(center, base[index].size() * visual_scale * gravity_scale)
    })
}

fn paint_transcendent_board_islands(
    painter: &egui::Painter,
    board: egui::Rect,
    cells: &[egui::Rect; 16],
    time: f32,
    gravity: f32,
    gravity_seed: f32,
) {
    let center = board.center();
    let pulse = 0.5 + 0.5 * (time * 1.25).sin();
    let fracture = ease_out_quart((time / 2.4).clamp(0.0, 1.0));
    let mut plates = [board; 4];

    for quadrant in 0..4 {
        let row = (quadrant / 2) * 2;
        let column = (quadrant % 2) * 2;
        let indices = [row * 4 + column, row * 4 + column + 1, (row + 1) * 4 + column, (row + 1) * 4 + column + 1];
        let min = egui::pos2(
            indices.iter().map(|index| cells[*index].left()).fold(f32::INFINITY, f32::min),
            indices.iter().map(|index| cells[*index].top()).fold(f32::INFINITY, f32::min),
        );
        let max = egui::pos2(
            indices.iter().map(|index| cells[*index].right()).fold(f32::NEG_INFINITY, f32::max),
            indices.iter().map(|index| cells[*index].bottom()).fold(f32::NEG_INFINITY, f32::max),
        );
        let plate = egui::Rect::from_min_max(min, max).expand(8.5);
        plates[quadrant] = plate;
    }

    // Short, flickering energy tethers bridge the newly opened central gap.
    for (quadrant, plate) in plates.iter().enumerate() {
        let direction = (plate.center() - center).normalized();
        let inner = center + direction * (board.width() * 0.055);
        let outer = plate.center() - direction * (plate.width() * 0.34);
        let color = if quadrant % 2 == 0 { COLOR_CYAN } else { COLOR_GOLD };
        let flicker = 0.45 + 0.55 * (time * (3.1 + quadrant as f32 * 0.37) + quadrant as f32).sin().abs();
        painter.line_segment([inner, outer], egui::Stroke::new(5.2 + gravity * 4.0, with_alpha(color, (0.06 + flicker * 0.07 + gravity * 0.08) * fracture)));
        painter.line_segment([inner, outer], egui::Stroke::new(1.0 + gravity * 0.8, with_alpha(color, (0.22 + flicker * 0.42 + gravity * 0.20) * fracture)));
        painter.circle_filled(inner, 2.3 + flicker * 1.1, with_alpha(color, (0.35 + flicker * 0.45) * fracture));
    }

    for (quadrant, plate) in plates.iter().enumerate() {
        let color = match quadrant {
            0 => COLOR_CYAN,
            1 => COLOR_PURPLE,
            2 => COLOR_GOLD,
            _ => egui::Color32::from_rgb(143, 191, 255),
        };
        let phase = quadrant as f32 * 1.41;
        let drift = egui::vec2(
            (time * 0.63 + phase).sin() * 2.0 * fracture
                + (gravity_seed * 2.0 + phase).sin() * gravity * 5.0,
            (time * 0.57 + phase).cos() * 1.8 * fracture
                + (gravity_seed * 1.7 + phase).cos() * gravity * 4.0,
        );
        let plate = plate.translate(drift);
        let radius = 14.0;

        painter.rect_filled(
            plate.translate(egui::vec2(0.0, 8.0)),
            radius,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, 155),
        );
        painter.rect_filled(
            plate.expand(8.0 + pulse * 2.0),
            radius + 8.0,
            with_alpha(color, 0.075 + pulse * 0.055),
        );
        painter.rect_filled(
            plate,
            radius,
            egui::Color32::from_rgba_unmultiplied(9, 11, 34, 238),
        );
        painter.rect_stroke(
            plate,
            radius,
            egui::Stroke::new(1.15 + pulse * 0.45, with_alpha(color, 0.62 + pulse * 0.25)),
            egui::StrokeKind::Inside,
        );
        painter.rect_stroke(
            plate.shrink(4.0),
            radius - 4.0,
            egui::Stroke::new(0.65_f32, with_alpha(COLOR_GOLD, 0.16 + pulse * 0.12)),
            egui::StrokeKind::Inside,
        );

        // Tiny corner emitters make each detached section feel engineered,
        // almost like a floating piece of a much larger machine.
        for corner in 0..4 {
            let point = match corner {
                0 => plate.left_top(),
                1 => plate.right_top(),
                2 => plate.left_bottom(),
                _ => plate.right_bottom(),
            };
            painter.circle_filled(point, 3.0 + pulse * 1.2, with_alpha(color, 0.20 + pulse * 0.25));
            painter.circle_filled(point, 1.15, with_alpha(egui::Color32::WHITE, 0.72));
        }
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
    if value >= 8192 {
        return egui::Color32::from_rgb(244, 216, 157);
    }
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
    if value >= 8192 {
        return egui::Color32::from_rgb(255, 249, 218);
    }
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
    if value >= 8192 {
        egui::Color32::from_rgb(255, 218, 147)
    } else if value >= 4096 {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn game_with(board: [u32; 16]) -> Game2048 {
        let mut game = Game2048::default();
        game.board = board;
        game
    }

    #[test]
    fn save_round_trip_keeps_board_scores_and_stage() {
        let mut board = [0; 16];
        board[3] = 4096;
        let mut game = game_with(board);
        game.score = 900;
        game.best_score = 1200;
        game.latch_stages(4096, 5.0);
        game.constellation_trace = vec![[0.25, 0.5]];

        let loaded = Game2048::from_save(&game.to_save()).expect("valid save");
        assert_eq!(loaded.board, board);
        assert_eq!((loaded.score, loaded.best_score), (900, 1200));
        assert!(loaded.phase() == BoardPhase::Ascended && loaded.has_won);
        assert_eq!(loaded.constellation_trace, vec![[0.25, 0.5]]);
    }

    #[test]
    fn damaged_saves_are_rejected() {
        for bad in ["", "board=1,2,3", "board=3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0\nscore=0\nbest=0"] {
            assert!(Game2048::from_save(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_move_merges_each_pair_once() {
        let mut board = [0; 16];
        board[..4].copy_from_slice(&[2, 2, 2, 2]);
        let mut game = game_with(board);
        assert!(game.apply_move(Direction::Left, 0.0));
        assert_eq!(&game.board[..2], &[4, 4]);
        assert_eq!(game.score, 8);
    }
}
