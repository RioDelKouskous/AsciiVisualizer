use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Persistent NEXUS preferences shared by the UI and audio engine.
#[derive(Clone, Debug)]
pub struct Settings {
    pub volume: f32,
    pub sfx_enabled: bool,
    pub default_muffled: bool,
    pub muffled_environments: BTreeMap<String, bool>,
    pub always_on_top: bool,
    pub borderless: bool,
    pub discord_rpc_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.65,
            sfx_enabled: true,
            default_muffled: true,
            muffled_environments: BTreeMap::new(),
            always_on_top: false,
            borderless: false,
            discord_rpc_enabled: false,
        }
    }
}

impl Settings {
    pub fn environment_muffled(&self, environment: &str) -> bool {
        self.muffled_environments
            .get(&environment.to_ascii_lowercase())
            .copied()
            .unwrap_or(self.default_muffled)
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
    let path = settings_path();
    let Ok(contents) = fs::read_to_string(path) else {
        return settings;
    };

    for line in contents.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();

        match key {
            "volume" => {
                if let Ok(volume) = value.parse::<f32>() {
                    if volume.is_finite() {
                        settings.volume = volume.clamp(0.0, 1.0);
                    }
                }
            }
            "sfx_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.sfx_enabled = enabled;
                }
            }
            "muffled" | "default_muffled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.default_muffled = enabled;
                }
            }
            "always_on_top" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.always_on_top = enabled;
                }
            }
            "borderless" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.borderless = enabled;
                }
            }
            "discord_rpc_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.discord_rpc_enabled = enabled;
                }
            }
            _ => {
                if let Some(environment) = key.strip_prefix("muffled.") {
                    if !environment.is_empty() {
                        if let Some(enabled) = parse_bool(value) {
                            settings
                                .muffled_environments
                                .insert(environment.to_ascii_lowercase(), enabled);
                        }
                    }
                }
            }
        }
    }

    settings
}

/// Saves all preferences to `%APPDATA%\\NEXUS\\settings.txt`.
pub fn save(settings: Settings) {
    let path = settings_path();
    let Some(parent) = path.parent() else {
        return;
    };

    if let Err(error) = fs::create_dir_all(parent) {
        eprintln!("Could not create NEXUS settings directory: {error}");
        return;
    }

    let mut contents = format!(
        "volume={:.4}\nsfx_enabled={}\ndefault_muffled={}\nalways_on_top={}\nborderless={}\ndiscord_rpc_enabled={}\n",
        settings.volume.clamp(0.0, 1.0),
        settings.sfx_enabled,
        settings.default_muffled,
        settings.always_on_top,
        settings.borderless,
        settings.discord_rpc_enabled,
    );

    for (environment, enabled) in settings.muffled_environments {
        if environment
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
        {
            contents.push_str(&format!("muffled.{environment}={enabled}\n"));
        }
    }

    if let Err(error) = fs::write(&path, contents) {
        eprintln!("Could not save NEXUS settings: {error}");
    }
}

pub fn set_always_on_top(enabled: bool) {
    let mut settings = load();
    settings.always_on_top = enabled;
    save(settings);
}

pub fn set_borderless(enabled: bool) {
    let mut settings = load();
    settings.borderless = enabled;
    save(settings);
}

pub fn set_discord_rpc_enabled(enabled: bool) {
    let mut settings = load();
    settings.discord_rpc_enabled = enabled;
    save(settings);
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}
