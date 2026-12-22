use kira::{
    AudioManager, AudioManagerSettings, DefaultBackend,
    effect::filter::FilterBuilder,
    sound::{
        static_sound::{StaticSoundData, StaticSoundHandle},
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
    // Separate bus for the scripted Train Station interruption sequence.
    cinematic_track: TrackHandle,
    // The final music excerpt follows the music volume, not the SFX mute switch.
    interruption_music_track: TrackHandle,
    cinematic_song: Option<StreamingSoundHandle<kira::sound::FromFileError>>,
    cinematic_static_song: Option<StaticSoundHandle>,
    end_sequence_song: Option<StreamingSoundHandle<kira::sound::FromFileError>>,
    glitch_sound: Option<StaticSoundData>,
    glassbreak_sound: Option<StaticSoundData>,
    os_sounds: BTreeMap<String, StaticSoundData>,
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
        let cinematic_track = manager.add_sub_track(TrackBuilder::new())?;
        let interruption_music_track = manager.add_sub_track(TrackBuilder::new())?;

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

        // Load the bundled Windows XP sound set once so desktop interactions
        // never perform disk I/O while the user is clicking around nexusOS.
        let mut os_sounds = BTreeMap::new();
        if let Ok(entries) = std::fs::read_dir("assets/sfx/OS") {
            for entry in entries.flatten() {
                let path = entry.path();
                let is_wav = path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .map(|extension| extension.eq_ignore_ascii_case("wav"))
                    .unwrap_or(false);
                if !is_wav {
                    continue;
                }
                let Some(filename) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                match StaticSoundData::from_file(&path) {
                    Ok(sound) => {
                        os_sounds.insert(filename.to_owned(), sound);
                    }
                    Err(error) => {
                        eprintln!("Could not load nexusOS sound {}: {error}", path.display());
                    }
                }
            }
        }
        if os_sounds.is_empty() {
            eprintln!("No Windows XP WAV sounds could be loaded from assets/sfx/OS.");
        }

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
            cinematic_track,
            interruption_music_track,
            cinematic_song: None,
            cinematic_static_song: None,
            end_sequence_song: None,
            glitch_sound: None,
            glassbreak_sound,
            os_sounds,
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
        let cinematic_gain = if self.sfx_enabled { self.volume * 0.92 } else { 0.0 };
        self.cinematic_track
            .set_volume(to_decibels(cinematic_gain), Tween::default());

        // Treat the final musical sting as music, not as an SFX. It remains
        // audible when environmental SFX are disabled, while still respecting
        // the user's master/music volume setting.
        self.interruption_music_track
            .set_volume(to_decibels(self.volume), Tween::default());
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

    /// Plays one of the bundled Windows XP-style sounds used by nexusOS.
    /// All clips are preloaded into memory and routed through the normal SFX bus.
    pub fn play_os_sound(&mut self, filename: &str) {
        if !self.sfx_enabled {
            return;
        }
        let Some(sound) = self.os_sounds.get(filename).cloned() else {
            return;
        };
        if let Err(error) = self.impact_track.play(sound) {
            eprintln!("Could not play nexusOS sound {filename}: {error}");
        }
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

    /// Starts Static.mp3 and end.mp3 together for the end sequence.
    /// The boosted finale is deliberately capped below full-scale output.
    pub fn play_end_sequence_loops(&mut self, boosted: bool) {
        self.stop_cinematic_immediate();

        let playback_rate = if boosted { 2.0 } else { 1.0 };
        let gain_scale = if boosted { 1.12 } else { 0.90 };
        // The static layer is part of the cinematic soundtrack, so it remains
        // audible even when ordinary environmental SFX are muted. Both layers
        // stay below unity gain, including the short boosted finale.
        let static_gain = (self.volume * 0.92 * gain_scale).min(0.95);
        let end_gain = (self.volume * gain_scale).min(0.95);

        self.cinematic_track
            .set_volume(to_decibels(static_gain), Tween::default());
        self.interruption_music_track
            .set_volume(to_decibels(end_gain), Tween::default());

        let static_path = Path::new("assets/sfx/Static.mp3");
        match StreamingSoundData::from_file(static_path) {
            Ok(sound) => {
                let looped = sound.loop_region(..).playback_rate(playback_rate);
                match self.cinematic_track.play(looped) {
                    Ok(handle) => self.cinematic_song = Some(handle),
                    Err(error) => eprintln!("Could not start end-sequence static {}: {error}", static_path.display()),
                }
            }
            Err(error) => eprintln!("Could not load end-sequence static {}: {error}", static_path.display()),
        }

        let end_path = Path::new("assets/sfx/end.mp3");
        match StreamingSoundData::from_file(end_path) {
            Ok(sound) => {
                let looped = sound.loop_region(..).playback_rate(playback_rate);
                match self.interruption_music_track.play(looped) {
                    Ok(handle) => self.end_sequence_song = Some(handle),
                    Err(error) => eprintln!("Could not start end-sequence music {}: {error}", end_path.display()),
                }
            }
            Err(error) => eprintln!("Could not load end-sequence music {}: {error}", end_path.display()),
        }
    }

    /// Starts Glitch.mp3 and returns its decoded duration in seconds.
    /// A fallback duration keeps the narrative sequence moving if the asset is missing.
    pub fn play_interruption_glitch(&mut self) -> f32 {
        self.stop_cinematic_immediate();
        let path = Path::new("assets/sfx/Glitch.mp3");
        if self.glitch_sound.is_none() {
            match StaticSoundData::from_file(path) {
                Ok(sound) => self.glitch_sound = Some(sound),
                Err(error) => {
                    eprintln!("Could not load interruption glitch {}: {error}", path.display());
                    return 3.5;
                }
            }
        }
        let Some(sound) = self.glitch_sound.clone() else {
            return 3.5;
        };
        let duration = sound.duration().as_secs_f32().max(0.25);
        match self.cinematic_track.play(sound) {
            Ok(handle) => self.cinematic_static_song = Some(handle),
            Err(error) => eprintln!("Could not play interruption glitch {}: {error}", path.display()),
        }
        duration
    }

    /// Starts Static.mp3 on an independent looping cinematic bus.
    pub fn play_interruption_static_loop(&mut self) -> bool {
        self.stop_cinematic_immediate();
        let path = Path::new("assets/sfx/Static.mp3");
        let sound = match StreamingSoundData::from_file(path) {
            Ok(sound) => sound.loop_region(..),
            Err(error) => {
                eprintln!("Could not load interruption static {}: {error}", path.display());
                return false;
            }
        };
        match self.cinematic_track.play(sound) {
            Ok(handle) => {
                self.cinematic_song = Some(handle);
                true
            }
            Err(error) => {
                eprintln!("Could not play interruption static {}: {error}", path.display());
                false
            }
        }
    }

    /// Plays a random, audible moment from a random supported file under assets/music,
    /// sped up to 1.5x. The caller stops it after the intended 1.5-second sting.
    ///
    /// The candidate windows are sampled for RMS loudness first, avoiding silent
    /// intros/outros and quiet gaps. The final sting uses its own music-level bus,
    /// so the global SFX mute switch cannot accidentally silence it.
    pub fn play_random_music_sting(&mut self) -> bool {
        self.stop_cinematic_immediate();

        let mut files = Vec::new();
        let roots = music_asset_roots();
        for root in &roots {
            collect_music_files(root, &mut files);
        }
        files.sort();
        files.dedup();

        if files.is_empty() {
            eprintln!(
                "No playable music files were found. Checked: {}",
                roots.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join("; ")
            );
            return false;
        }

        let mut rng = rand::rng();
        // Try each candidate at most once. The scan is recursive, so files such
        // as assets/music/amethyst/amethyst.ogg are included automatically.
        while !files.is_empty() {
            let index = rng.random_range(0..files.len());
            let path = files.swap_remove(index);
            let sound = match StaticSoundData::from_file(&path) {
                Ok(sound) => sound,
                Err(error) => {
                    eprintln!("Could not decode random music file {}: {error}", path.display());
                    continue;
                }
            };

            let source_duration = sound.duration().as_secs_f64();
            if !source_duration.is_finite() || source_duration <= 0.05 {
                eprintln!("Skipping empty/invalid music file: {}", path.display());
                continue;
            }

            // We want 2.25 source seconds; at 1.5x this produces the 1.5-second
            // sting. Very short files are still allowed and will end naturally.
            let source_span = source_duration.min(2.25);
            let latest_start = (source_duration - source_span).max(0.0);

            // Randomly sample possible windows, then choose from the more audible
            // quarter. This preserves randomness without repeatedly landing in
            // silence or a near-silent intro.
            let mut candidates: Vec<(f64, f32)> = Vec::with_capacity(36);
            let candidate_count = if latest_start > 0.05 { 36 } else { 1 };
            for _ in 0..candidate_count {
                let start = if latest_start > 0.05 {
                    rng.random_range(0.0..=latest_start)
                } else {
                    0.0
                };
                let rms = sample_segment_rms(&sound, start, source_span);
                candidates.push((start, rms));
            }

            candidates.sort_by(|a, b| {
                b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
            });

            let preferred_count = (candidates.len() / 4).max(1).min(9);
            let chosen_index = rng.random_range(0..preferred_count);
            let (start, rms) = candidates[chosen_index];
            let end = (start + source_span).min(source_duration);

            // A direct slice is short and starts immediately; its playback rate
            // raises both speed and pitch to 1.5x, exactly as intended.
            let clip = sound.slice(start..end).playback_rate(1.5);

            match self.interruption_music_track.play(clip) {
                Ok(handle) => {
                    self.cinematic_static_song = Some(handle);
                    eprintln!(
                        "Started interruption sting: {} | offset={:.2}s | source={:.2}s | rms={:.4} | rate=1.50x | bus=music-volume",
                        path.display(), start, source_span, rms
                    );
                    return true;
                }
                Err(error) => {
                    eprintln!("Could not start random music sting {}: {error}", path.display());
                }
            }
        }

        eprintln!("Music files were found, but none could be decoded and played.");
        false
    }

    /// Immediately stops only the scripted cinematic sound, leaving other audio buses alone.
    pub fn stop_cinematic_immediate(&mut self) {
        if let Some(mut sound) = self.cinematic_song.take() {
            sound.stop(Tween { duration: Duration::ZERO, ..Default::default() });
        }
        if let Some(mut sound) = self.cinematic_static_song.take() {
            sound.stop(Tween { duration: Duration::ZERO, ..Default::default() });
        }
        if let Some(mut sound) = self.end_sequence_song.take() {
            sound.stop(Tween { duration: Duration::ZERO, ..Default::default() });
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

/// Estimate the RMS loudness of a time window by sampling decoded frames.
/// Sampling every ~25 ms is enough to reject silent gaps without scanning every
/// audio frame in long tracks.
fn sample_segment_rms(sound: &StaticSoundData, start_seconds: f64, span_seconds: f64) -> f32 {
    let sample_rate = sound.sample_rate.max(1) as f64;
    let first_frame = (start_seconds.max(0.0) * sample_rate).floor() as usize;
    let last_frame = ((start_seconds.max(0.0) + span_seconds.max(0.0)) * sample_rate)
        .ceil() as usize;
    let last_frame = last_frame.min(sound.num_frames());
    if first_frame >= last_frame {
        return 0.0;
    }

    let stride = (sound.sample_rate as usize / 40).max(1);
    let mut sum_squared = 0.0_f64;
    let mut samples = 0_u64;

    for index in (first_frame..last_frame).step_by(stride) {
        if let Some(frame) = sound.frame_at_index(index) {
            let left = frame.left as f64;
            let right = frame.right as f64;
            sum_squared += (left * left + right * right) * 0.5;
            samples += 1;
        }
    }

    if samples == 0 {
        0.0
    } else {
        (sum_squared / samples as f64).sqrt() as f32
    }
}

fn music_asset_roots() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    // Cargo's manifest directory is reliable even when the process working
    // directory is changed by a launcher or shortcut.
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/music"));

    if let Ok(current_dir) = std::env::current_dir() {
        candidates.push(current_dir.join("assets/music"));
    }

    // Published builds may be launched from beside the executable, while
    // Cargo-built binaries usually live under target/debug or target/release.
    if let Ok(executable) = std::env::current_exe() {
        if let Some(mut directory) = executable.parent().map(Path::to_path_buf) {
            for _ in 0..4 {
                candidates.push(directory.join("assets/music"));
                let Some(parent) = directory.parent() else { break };
                directory = parent.to_path_buf();
            }
        }
    }

    let mut roots = Vec::new();
    for candidate in candidates {
        if !candidate.is_dir() {
            continue;
        }
        let normalized = std::fs::canonicalize(&candidate).unwrap_or(candidate);
        if !roots.contains(&normalized) {
            roots.push(normalized);
        }
    }
    roots
}

fn collect_music_files(directory: &Path, output: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            collect_music_files(&path, output);
            continue;
        }
        if !file_type.is_file() {
            continue;
        }

        let supported = path.extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| {
                matches!(
                    extension.to_ascii_lowercase().as_str(),
                    "ogg" | "mp3" | "wav" | "flac" | "m4a" | "aiff"
                )
            })
            .unwrap_or(false);

        if supported {
            output.push(std::fs::canonicalize(&path).unwrap_or(path));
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
