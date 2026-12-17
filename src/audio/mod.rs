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
    thunder_sounds: Vec<StaticSoundData>,
    last_thunder_index: Option<usize>,

    current_song: Option<StreamingSoundHandle<kira::sound::FromFileError>>,
    current_path: Option<PathBuf>,
    current_environment: Option<String>,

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
            thunder_sounds,
            last_thunder_index: None,
            current_song: None,
            current_path: None,
            current_environment: None,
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
        // Update only audio preferences; preserve Gallery, favorites and visual settings.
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
    }

    pub fn play(
        &mut self,
        path: impl AsRef<Path>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.play_with_fade(path, Duration::from_millis(700))
    }

    /// Starts the next soundtrack while fading the previous one out.
    /// Keeping both sounds alive during the tween creates a true overlap.
    pub fn play_with_fade(
        &mut self,
        path: impl AsRef<Path>,
        fade_duration: Duration,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.stop_with_fade(fade_duration);

        let path = path.as_ref().to_path_buf();
        let environment = Self::environment_from_path(&path);
        let muffled = self.environment_muffled(&environment);

        let sound = StreamingSoundData::from_file(&path)?
            .loop_region(..)
            .fade_in_tween(Tween {
                duration: fade_duration,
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
        self.stop_with_fade(Duration::from_millis(500));
    }

    pub fn stop_with_fade(&mut self, fade_duration: Duration) {
        if let Some(mut song) = self.current_song.take() {
            song.stop(Tween {
                duration: fade_duration,
                ..Default::default()
            });
        }

        self.current_path = None;
        self.current_environment = None;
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
