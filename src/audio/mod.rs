use kira::{
    AudioManager, AudioManagerSettings, DefaultBackend,
    effect::filter::FilterBuilder,
    sound::{
        static_sound::StaticSoundData,
        streaming::{StreamingSoundData, StreamingSoundHandle},
    },
    track::{TrackBuilder, TrackHandle},
    Tween,
};

use rand::Rng;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

// Thunder is intentionally quieter and more muffled than the music.
const THUNDER_GAIN: f32 = 0.30;
const THUNDER_CUTOFF_HZ: f64 = 850.0;

pub struct AudioEngine {
    // Keep the manager alive for the lifetime of every sound/track.
    _manager: AudioManager<DefaultBackend>,

    // Music tracks: individual environments choose between these two.
    muffled_track: TrackHandle,
    clean_track: TrackHandle,

    // Dedicated track for environmental sound effects.
    sfx_track: TrackHandle,
    // Clear, unfiltered one-shot impact SFX, separate from the muffled ambience bus.
    impact_track: TrackHandle,
    glassbreak_sound: Option<StaticSoundData>,
    thunder_sounds: Vec<StaticSoundData>,
    last_thunder_index: Option<usize>,

    current_song: Option<StreamingSoundHandle<kira::sound::FromFileError>>,
    current_path: Option<PathBuf>,
    current_environment: Option<String>,

    // Dedicated 2048 music bus. Two alternating tracks allow instant
    // hard-cuts between Step1..Step6 without touching environment music.
    game_music_tracks: [TrackHandle; 2],
    game_music_songs: [Option<StreamingSoundHandle<kira::sound::FromFileError>>; 2],
    game_music_active_track: Option<usize>,
    game_music_stage: Option<u8>,
    game_music_volume: f32,

    volume: f32,
    sfx_enabled: bool,
    default_muffled: bool,
    muffled_environments: BTreeMap<String, bool>,
}

impl AudioEngine {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut manager =
            AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())?;

        let muffled_track = manager.add_sub_track(
            TrackBuilder::new()
                .with_effect(FilterBuilder::new().cutoff(350.0_f64)),
        )?;

        let clean_track = manager.add_sub_track(TrackBuilder::new())?;

        let sfx_track = manager.add_sub_track(
            TrackBuilder::new()
                .with_effect(FilterBuilder::new().cutoff(THUNDER_CUTOFF_HZ)),
        )?;
        let impact_track = manager.add_sub_track(TrackBuilder::new())?;

        // The Matrix anomaly's glass impact is loaded once and kept ready.
        let glassbreak_path = Path::new("assets/sfx/glassbreak.mp3");
        let glassbreak_sound = match StaticSoundData::from_file(glassbreak_path) {
            Ok(sound) => Some(sound),
            Err(error) => {
                eprintln!("Could not load glass-break SFX {}: {error}", glassbreak_path.display());
                None
            }
        };

        // Separate, independently controlled tracks for the hidden 2048 game.
        let mut game_music_a = manager.add_sub_track(TrackBuilder::new())?;
        let mut game_music_b = manager.add_sub_track(TrackBuilder::new())?;
        game_music_a.set_volume(-60.0_f32, Tween::default());
        game_music_b.set_volume(-60.0_f32, Tween::default());

        // Cache short SFX in memory so lightning does not trigger file I/O.
        let mut thunder_sounds = Vec::with_capacity(3);
        for name in ["Thunder1", "Thunder2", "Thunder3"] {
            let path = Path::new("assets/sfx").join(format!("{name}.mp3"));
            match StaticSoundData::from_file(&path) {
                Ok(sound) => thunder_sounds.push(sound),
                Err(error) => {
                    eprintln!("Could not load SFX {}: {error}", path.display());
                }
            }
        }

        if thunder_sounds.is_empty() {
            eprintln!("No thunder SFX could be loaded from assets/sfx.");
        }

        let saved = crate::settings::load();

        let mut engine = Self {
            _manager: manager,
            muffled_track,
            clean_track,
            sfx_track,
            impact_track,
            glassbreak_sound,
            thunder_sounds,
            last_thunder_index: None,
            current_song: None,
            current_path: None,
            current_environment: None,
            game_music_tracks: [game_music_a, game_music_b],
            game_music_songs: [None, None],
            game_music_active_track: None,
            game_music_stage: None,
            game_music_volume: 0.65,
            volume: saved.volume,
            sfx_enabled: saved.sfx_enabled,
            default_muffled: saved.default_muffled,
            muffled_environments: saved.muffled_environments,
        };

        engine.apply_volumes();
        Ok(engine)
    }

    fn environment_from_path(path: &Path) -> String {
        path.parent()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "default".to_owned())
    }

    fn persist(&self) {
        // Update only audio preferences. This preserves window, Discord RPC,
        // and any future preferences without needing to enumerate every field.
        let mut settings = crate::settings::load();
        settings.volume = self.volume;
        settings.sfx_enabled = self.sfx_enabled;
        settings.default_muffled = self.default_muffled;
        settings.muffled_environments = self.muffled_environments.clone();
        crate::settings::save(settings);
    }

    fn apply_volumes(&mut self) {
        let music_db = to_decibels(self.volume);
        self.muffled_track.set_volume(music_db, Tween::default());
        self.clean_track.set_volume(music_db, Tween::default());

        let sfx_gain = if self.sfx_enabled {
            self.volume * THUNDER_GAIN
        } else {
            0.0
        };
        self.sfx_track
            .set_volume(to_decibels(sfx_gain), Tween::default());
        let impact_gain = if self.sfx_enabled { self.volume * 0.92 } else { 0.0 };
        self.impact_track
            .set_volume(to_decibels(impact_gain), Tween::default());
    }

    pub fn play(
        &mut self,
        path: impl AsRef<Path>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.stop();

        let path = path.as_ref().to_path_buf();
        let environment = Self::environment_from_path(&path);
        let muffled = self.environment_muffled(&environment);

        let sound = StreamingSoundData::from_file(&path)?
            .loop_region(..)
            .fade_in_tween(Tween {
                duration: Duration::from_millis(700),
                ..Default::default()
            });

        self.current_song = Some(if muffled {
            self.muffled_track.play(sound)?
        } else {
            self.clean_track.play(sound)?
        });

        self.current_environment = Some(environment);
        self.current_path = Some(path);
        Ok(())
    }

    /// Returns whether the chosen environment's music uses the low-pass filter.
    pub fn environment_muffled(&self, environment: &str) -> bool {
        self.muffled_environments
            .get(&environment.to_ascii_lowercase())
            .copied()
            .unwrap_or(self.default_muffled)
    }

    /// Changes one environment's filter setting and saves it immediately.
    pub fn set_environment_muffled(&mut self, environment: &str, enabled: bool) {
        let environment = environment.trim().to_ascii_lowercase();
        if environment.is_empty() {
            return;
        }

        self.muffled_environments
            .insert(environment.clone(), enabled);
        self.persist();

        // Update the currently playing environment without restarting others.
        if self.current_environment.as_deref() == Some(environment.as_str()) {
            if let Some(path) = self.current_path.clone() {
                if let Err(error) = self.play(path) {
                    eprintln!("Could not apply the {environment} audio filter: {error}");
                }
            }
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.65
        };
        self.apply_volumes();
        self.persist();
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    /// Global switch for all current and future environmental sound effects.
    pub fn set_sfx_enabled(&mut self, enabled: bool) {
        if self.sfx_enabled == enabled {
            return;
        }
        self.sfx_enabled = enabled;
        self.apply_volumes();
        self.persist();
    }

    pub fn sfx_enabled(&self) -> bool {
        self.sfx_enabled
    }

    /// Plays the crisp glass-break impact used by the hidden Matrix anomaly.
    /// It uses its own unfiltered bus so the sound remains sharp and distinct.
    pub fn play_glassbreak(&mut self) {
        if !self.sfx_enabled {
            return;
        }
        let Some(sound) = self.glassbreak_sound.clone() else {
            return;
        };
        if let Err(error) = self.impact_track.play(sound) {
            eprintln!("Could not play glass-break SFX: {error}");
        }
    }

    /// Plays a random distant thunder clip, unless global SFX are disabled.
    pub fn play_thunder(&mut self) {
        if !self.sfx_enabled || self.thunder_sounds.is_empty() {
            return;
        }

        let count = self.thunder_sounds.len();
        let mut rng = rand::rng();
        let index = if count > 1 {
            let previous = self.last_thunder_index.unwrap_or(usize::MAX);
            let mut candidate = rng.random_range(0..count - 1);
            if candidate >= previous {
                candidate += 1;
            }
            candidate
        } else {
            0
        };

        self.last_thunder_index = Some(index);
        if let Err(error) = self.sfx_track.play(self.thunder_sounds[index].clone()) {
            eprintln!("Could not play thunder SFX: {error}");
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut song) = self.current_song.take() {
            song.stop(Tween {
                duration: Duration::from_millis(500),
                ..Default::default()
            });
        }

        self.current_path = None;
        self.current_environment = None;
    }

    /// Stops the active environment soundtrack without a fade.
    /// Used for abrupt narrative events where silence is part of the effect.
    pub fn stop_immediate(&mut self) {
        if let Some(mut song) = self.current_song.take() {
            song.stop(Tween {
                duration: Duration::ZERO,
                ..Default::default()
            });
        }

        self.current_path = None;
        self.current_environment = None;
    }

    /// Starts or instantly switches the hidden 2048 game's stage music.
    /// `stage` is zero-based: 0=Step1 through 5=Step6.
    pub fn sync_2048_music(&mut self, stage: u8) {
        let stage = stage.min(5);
        if self.game_music_stage == Some(stage) {
            return;
        }

        let next_track = self.game_music_active_track.map_or(0, |active| 1 - active);

        // A track may still contain the song from two stage changes ago.
        // Stop it before reusing that mixer lane.
        if let Some(mut stale_song) = self.game_music_songs[next_track].take() {
            stale_song.stop(Tween::default());
        }
        self.game_music_tracks[next_track].set_volume(-60.0_f32, Tween::default());

        let path = Path::new("assets/music/2048").join(format!("Step{}.ogg", stage + 1));
        let sound_data = match StreamingSoundData::from_file(&path) {
            Ok(sound) => sound.loop_region(..),
            Err(error) => {
                self.game_music_stage = Some(stage);
                eprintln!("Could not load 2048 stage music {}: {error}", path.display());
                return;
            }
        };

        let new_song = match self.game_music_tracks[next_track].play(sound_data) {
            Ok(song) => song,
            Err(error) => {
                self.game_music_stage = Some(stage);
                eprintln!("Could not play 2048 stage music {}: {error}", path.display());
                return;
            }
        };

        // Hard cut between stages: stop the previous song immediately and
        // bring the new track to its target level without a fade.
        if let Some(active_track) = self.game_music_active_track {
            if let Some(mut old_song) = self.game_music_songs[active_track].take() {
                old_song.stop(Tween::default());
            }
        }

        self.game_music_tracks[next_track].set_volume(
            to_decibels(self.game_music_volume),
            Tween::default(),
        );
        self.game_music_songs[next_track] = Some(new_song);
        self.game_music_active_track = Some(next_track);
        self.game_music_stage = Some(stage);
    }

    /// Independent volume for the 2048 soundtrack (0.0..=1.0).
    pub fn game_music_volume(&self) -> f32 {
        self.game_music_volume
    }

    pub fn set_game_music_volume(&mut self, volume: f32) {
        self.game_music_volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.65
        };

        if let Some(active_track) = self.game_music_active_track {
            self.game_music_tracks[active_track].set_volume(
                to_decibels(self.game_music_volume),
                Tween {
                    duration: Duration::from_millis(140),
                    ..Default::default()
                },
            );
        }
    }

    /// Smoothly stops only the 2048 soundtrack when leaving the mini-game.
    pub fn stop_2048_music(&mut self) {
        self.game_music_stage = None;
        if let Some(active_track) = self.game_music_active_track {
            if let Some(mut song) = self.game_music_songs[active_track].take() {
                song.stop(Tween {
                    duration: Duration::from_millis(500),
                    ..Default::default()
                });
            }
        }
    }

    // Backward-compatible accessors for any older code still using a global
    // muffled preference. New menu controls should use per-environment methods.
    pub fn muffled(&self) -> bool {
        self.current_environment
            .as_deref()
            .map(|environment| self.environment_muffled(environment))
            .unwrap_or(self.default_muffled)
    }

    pub fn set_muffled(&mut self, enabled: bool) {
        self.default_muffled = enabled;
        self.persist();
        if let Some(environment) = self.current_environment.clone() {
            self.set_environment_muffled(&environment, enabled);
        }
    }
}

fn to_decibels(gain: f32) -> f32 {
    if gain <= 0.001 {
        -60.0
    } else {
        20.0 * gain.log10()
    }
}
