
use kira::{
    AudioManager, AudioManagerSettings, DefaultBackend,
    sound::streaming::{StreamingSoundData, StreamingSoundHandle},
    track::{TrackBuilder, TrackHandle},
    effect::filter::FilterBuilder,
    Tween,
};

use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct AudioEngine {
    manager: AudioManager<DefaultBackend>,

    // Two tracks: one filtered, one clean.
    muffled_track: TrackHandle,
    clean_track: TrackHandle,

    current_song: Option<StreamingSoundHandle<kira::sound::FromFileError>>,
    current_path: Option<PathBuf>,

    volume: f32,
    muffled: bool,
}

impl AudioEngine {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut manager =
            AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())?;

        let muffled_track = manager.add_sub_track(
            TrackBuilder::new()
                .with_effect(FilterBuilder::new().cutoff(350.0)),
        )?;

        let clean_track = manager.add_sub_track(TrackBuilder::new())?;

        let mut engine = Self {
            manager,
            muffled_track,
            clean_track,
            current_song: None,
            current_path: None,
            volume: 0.65,
            muffled: true,
        };

        engine.set_volume(0.65);

        Ok(engine)
    }

    pub fn play(
        &mut self,
        path: impl AsRef<Path>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.stop();

        let path = path.as_ref().to_path_buf();

        let sound = StreamingSoundData::from_file(&path)?
            .loop_region(..)
            .fade_in_tween(Tween {
                duration: Duration::from_millis(700),
                ..Default::default()
            });

        self.current_song = Some(if self.muffled {
            self.muffled_track.play(sound)?
        } else {
            self.clean_track.play(sound)?
        });

        self.current_path = Some(path);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut song) = self.current_song.take() {
            song.stop(Tween {
                duration: Duration::from_millis(500),
                ..Default::default()
            });
        }

        self.current_path = None;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);

        let decibels = if self.volume <= 0.001 {
            -60.0
        } else {
            20.0 * self.volume.log10()
        };

        self.muffled_track.set_volume(decibels, Tween::default());
        self.clean_track.set_volume(decibels, Tween::default());
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_muffled(&mut self, enabled: bool) {
        if self.muffled == enabled {
            return;
        }

        self.muffled = enabled;

        // Restart the current song using the newly selected track.
        if let Some(path) = self.current_path.clone() {
            if let Err(error) = self.play(path) {
                eprintln!("Could not switch audio filter: {error}");
            }
        }
    }

    pub fn muffled(&self) -> bool {
        self.muffled
    }
}
