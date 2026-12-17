use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerformancePreset {
    Low,
    Balanced,
    High,
    Custom,
}

impl Default for PerformancePreset {
    fn default() -> Self { Self::High }
}

impl PerformancePreset {
    pub const fn label(self) -> &'static str {
        match self { Self::Low => "LOW", Self::Balanced => "BALANCED", Self::High => "HIGH QUALITY", Self::Custom => "CUSTOM" }
    }
    fn from_str(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "low" => Some(Self::Low), "balanced" => Some(Self::Balanced), "high" | "high quality" => Some(Self::High), "custom" => Some(Self::Custom), _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtmospherePreset {
    Calm,
    Standard,
    Vivid,
}

impl Default for AtmospherePreset {
    fn default() -> Self { Self::Standard }
}

impl AtmospherePreset {
    pub const fn label(self) -> &'static str {
        match self { Self::Calm => "CALM", Self::Standard => "STANDARD", Self::Vivid => "VIVID" }
    }
    pub const fn glow_scale(self) -> f32 {
        match self { Self::Calm => 0.62, Self::Standard => 1.0, Self::Vivid => 1.28 }
    }
    pub const fn color_scale(self) -> f32 {
        match self { Self::Calm => 0.88, Self::Standard => 1.0, Self::Vivid => 1.14 }
    }
    fn from_str(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "calm" => Some(Self::Calm), "standard" => Some(Self::Standard), "vivid" => Some(Self::Vivid), _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    // Existing audio preferences.
    pub volume: f32,
    pub sfx_enabled: bool,
    pub default_muffled: bool,
    pub muffled_environments: BTreeMap<String, bool>,

    // Library and Gallery.
    pub favorites: Vec<String>,
    pub gallery_interval_seconds: u32,
    pub gallery_transition_ms: u32,
    pub gallery_favorites_only: bool,
    pub gallery_audio_crossfade: bool,

    // Performance and visual atmosphere.
    pub performance: PerformancePreset,
    pub fps_limit: u32,
    pub cell_size: f32,
    pub animation_quality: f32,
    pub glow_layers: u8,
    pub background_effects: bool,
    pub atmosphere: AtmospherePreset,

    // Per-environment visual density overrides.
    pub environment_cell_sizes: BTreeMap<String, f32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.65,
            sfx_enabled: true,
            default_muffled: true,
            muffled_environments: BTreeMap::new(),

            favorites: Vec::new(),
            gallery_interval_seconds: 300,
            gallery_transition_ms: 2000,
            gallery_favorites_only: false,
            gallery_audio_crossfade: true,

            performance: PerformancePreset::High,
            fps_limit: 240,
            cell_size: 14.0,
            animation_quality: 1.0,
            glow_layers: 6,
            background_effects: true,
            atmosphere: AtmospherePreset::Standard,

            environment_cell_sizes: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn environment_muffled(&self, environment: &str) -> bool {
        self.muffled_environments.get(&environment.to_ascii_lowercase()).copied().unwrap_or(self.default_muffled)
    }

    pub fn is_favorite(&self, environment: &str) -> bool {
        let key = environment.to_ascii_lowercase();
        self.favorites.iter().any(|entry| entry == &key)
    }

    pub fn toggle_favorite(&mut self, environment: &str) {
        let key = environment.trim().to_ascii_lowercase();
        if !valid_key(&key) { return; }
        if let Some(index) = self.favorites.iter().position(|entry| entry == &key) {
            self.favorites.remove(index);
        } else {
            self.favorites.push(key);
            self.favorites.sort();
        }
        save_visual(self.clone());
    }

    pub fn cell_size_for(&self, environment: &str) -> f32 {
        self.environment_cell_sizes.get(&environment.to_ascii_lowercase()).copied().unwrap_or(self.cell_size).clamp(10.0, 24.0)
    }

    pub fn set_environment_cell_size(&mut self, environment: &str, value: f32) {
        let key = environment.trim().to_ascii_lowercase();
        if valid_key(&key) && value.is_finite() {
            self.environment_cell_sizes.insert(key, value.clamp(10.0, 24.0));
            save_visual(self.clone());
        }
    }

    pub fn apply_performance_preset(&mut self, preset: PerformancePreset) {
        self.performance = preset;
        match preset {
            PerformancePreset::Low => {
                self.fps_limit = 30;
                self.cell_size = 20.0;
                self.animation_quality = 0.40;
                self.glow_layers = 2;
                self.background_effects = false;
            }
            PerformancePreset::Balanced => {
                self.fps_limit = 60;
                self.cell_size = 16.0;
                self.animation_quality = 0.70;
                self.glow_layers = 4;
                self.background_effects = true;
            }
            PerformancePreset::High => {
                self.fps_limit = 240;
                self.cell_size = 14.0;
                self.animation_quality = 1.0;
                self.glow_layers = 6;
                self.background_effects = true;
            }
            PerformancePreset::Custom => {}
        }
        save_visual(self.clone());
    }
}

fn settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("NEXUS").join("settings.txt")
}

pub fn load() -> Settings {
    let mut settings = Settings::default();
    let Ok(contents) = fs::read_to_string(settings_path()) else { return settings };

    for line in contents.lines() {
        let Some((key, value)) = line.trim().split_once('=') else { continue };
        let key = key.trim();
        let value = value.trim();

        match key {
            "volume" => if let Ok(v) = value.parse::<f32>() { if v.is_finite() { settings.volume = v.clamp(0.0, 1.0); } },
            "sfx_enabled" => if let Some(v) = parse_bool(value) { settings.sfx_enabled = v; },
            "muffled" | "default_muffled" => if let Some(v) = parse_bool(value) { settings.default_muffled = v; },
            "favorites" => {
                settings.favorites = value.split(',').map(str::trim).map(str::to_ascii_lowercase).filter(|v| valid_key(v)).collect();
                settings.favorites.sort();
                settings.favorites.dedup();
            }
            "gallery_interval_seconds" => if let Ok(v) = value.parse::<u32>() { settings.gallery_interval_seconds = v.clamp(30, 3600); },
            "gallery_transition_ms" => if let Ok(v) = value.parse::<u32>() { settings.gallery_transition_ms = v.clamp(500, 5000); },
            "gallery_favorites_only" => if let Some(v) = parse_bool(value) { settings.gallery_favorites_only = v; },
            "gallery_audio_crossfade" => if let Some(v) = parse_bool(value) { settings.gallery_audio_crossfade = v; },
            "performance" => if let Some(v) = PerformancePreset::from_str(value) { settings.performance = v; },
            "fps_limit" => if let Ok(v) = value.parse::<u32>() { settings.fps_limit = v.clamp(15, 240); },
            "cell_size" => if let Ok(v) = value.parse::<f32>() { if v.is_finite() { settings.cell_size = v.clamp(10.0, 24.0); } },
            "animation_quality" => if let Ok(v) = value.parse::<f32>() { if v.is_finite() { settings.animation_quality = v.clamp(0.25, 1.0); } },
            "glow_layers" => if let Ok(v) = value.parse::<u8>() { settings.glow_layers = v.min(10); },
            "background_effects" => if let Some(v) = parse_bool(value) { settings.background_effects = v; },
            "atmosphere" => if let Some(v) = AtmospherePreset::from_str(value) { settings.atmosphere = v; },
            _ => {
                if let Some(environment) = key.strip_prefix("muffled.") {
                    if valid_key(environment) { if let Some(v) = parse_bool(value) { settings.muffled_environments.insert(environment.to_ascii_lowercase(), v); } }
                } else if let Some(environment) = key.strip_prefix("cell_size.") {
                    if valid_key(environment) { if let Ok(v) = value.parse::<f32>() { if v.is_finite() { settings.environment_cell_sizes.insert(environment.to_ascii_lowercase(), v.clamp(10.0, 24.0)); } } }
                }
            }
        }
    }
    settings
}

/// Saves library, Gallery and visual preferences while preserving the latest
/// audio values owned by AudioEngine.
pub fn save_visual(mut settings: Settings) {
    let current = load();
    settings.volume = current.volume;
    settings.sfx_enabled = current.sfx_enabled;
    settings.default_muffled = current.default_muffled;
    settings.muffled_environments = current.muffled_environments;
    save(settings);
}

pub fn save(settings: Settings) {
    let path = settings_path();
    let Some(parent) = path.parent() else { return };
    if let Err(error) = fs::create_dir_all(parent) {
        eprintln!("Could not create NEXUS settings directory: {error}");
        return;
    }

    let favorites = settings.favorites.iter().filter(|v| valid_key(v)).cloned().collect::<Vec<_>>().join(",");
    let mut contents = format!(
        "volume={:.4}\nsfx_enabled={}\ndefault_muffled={}\nfavorites={}\ngallery_interval_seconds={}\ngallery_transition_ms={}\ngallery_favorites_only={}\ngallery_audio_crossfade={}\nperformance={}\nfps_limit={}\ncell_size={:.2}\nanimation_quality={:.2}\nglow_layers={}\nbackground_effects={}\natmosphere={}\n",
        settings.volume.clamp(0.0, 1.0),
        settings.sfx_enabled,
        settings.default_muffled,
        favorites,
        settings.gallery_interval_seconds.clamp(30, 3600),
        settings.gallery_transition_ms.clamp(500, 5000),
        settings.gallery_favorites_only,
        settings.gallery_audio_crossfade,
        settings.performance.label().to_ascii_lowercase(),
        settings.fps_limit.clamp(15, 240),
        settings.cell_size.clamp(10.0, 24.0),
        settings.animation_quality.clamp(0.25, 1.0),
        settings.glow_layers.min(10),
        settings.background_effects,
        settings.atmosphere.label().to_ascii_lowercase(),
    );

    for (environment, enabled) in settings.muffled_environments {
        if valid_key(&environment) { contents.push_str(&format!("muffled.{environment}={enabled}\n")); }
    }
    for (environment, cell_size) in settings.environment_cell_sizes {
        if valid_key(&environment) && cell_size.is_finite() {
            contents.push_str(&format!("cell_size.{environment}={:.2}\n", cell_size.clamp(10.0, 24.0)));
        }
    }

    if let Err(error) = fs::write(&path, contents) {
        eprintln!("Could not save NEXUS settings: {error}");
    }
}

fn valid_key(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}