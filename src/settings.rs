#[cfg(target_os = "android")]
static ANDROID_USER_DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn set_android_user_data_dir(path: PathBuf) {
    let _ = ANDROID_USER_DATA_DIR.set(path.join("NEXUS"));
}

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

const KEY_MODE_CODE: &str = "8192KEY";
const LEGACY_KEY_MODE_CODE: &str = "8192_IS_THE_KEY";
const END_SEQUENCE_BINARY_CODE: &str = "01010100 01101000 01100101 01000101 01101110 01100100 01001000 01100001 01110011 01000001 01110010 01110010 01101001 01110110 01100101 01100100";
const END_SEQUENCE_REWARD_CODE: &str = "THEENDHASARRIVED";

/// Persistent, per-user NEXUS preferences and locally redeemed rewards.
/// Nothing in this file is stored inside the project or installation folder.
#[derive(Clone, Debug)]
pub struct Settings {
    pub volume: f32,
    pub ui_scale: f32,
    pub sfx_enabled: bool,
    pub default_muffled: bool,
    pub muffled_environments: BTreeMap<String, bool>,
    pub always_on_top: bool,
    pub borderless: bool,
    pub discord_rpc_enabled: bool,
    pub carmine_eye_gpu_enabled: bool,
    pub live_preview_enabled: bool,
    pub redeemed_codes: BTreeSet<String>,
    pub boosted_spawns_enabled: bool,
    pub starfall_secret_message_enabled: bool,
    pub matrix_red_digit_enabled: bool,
    pub singularity_black_hole_enabled: bool,
    pub train_station_midnight_glitch_enabled: bool,
    pub matrix_hack_unlocked: bool,
    pub matrix_hack_seen: bool,
    pub archive_origin_knowledge_unlocked: bool,
    pub archive_cityfall_record_unlocked: bool,
    pub archive_hollow_record_unlocked: bool,
    pub archive_interruption_record_unlocked: bool,
    pub archive_singularity_record_unlocked: bool,
    pub end_sequence_completed: bool,
    pub nexus_os_unlocked: bool,
    pub nexus_os_icon_seen: bool,
    pub nexus_os_lore_progress: u8,
    /// Per-aura discovery counts, persisted locally in the user's AppData/NEXUS/settings.txt.
    pub rng_aura_counts: [u32; 6],
    pub rng_discoveries: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.65,
            ui_scale: if cfg!(target_os = "android") { 0.82 } else { 1.0 },
            sfx_enabled: true,
            default_muffled: true,
            muffled_environments: BTreeMap::new(),
            always_on_top: false,
            borderless: false,
            discord_rpc_enabled: false,
            carmine_eye_gpu_enabled: true,
            live_preview_enabled: true,
            redeemed_codes: BTreeSet::new(),
            boosted_spawns_enabled: false,
            starfall_secret_message_enabled: false,
            // Matrix's red digit remains a one-time discovery unless re-enabled.
            matrix_red_digit_enabled: false,
            // Preserve the existing Singularity and Train Station interactions by default.
            singularity_black_hole_enabled: true,
            train_station_midnight_glitch_enabled: true,
            matrix_hack_unlocked: false,
            matrix_hack_seen: false,
            archive_origin_knowledge_unlocked: false,
            archive_cityfall_record_unlocked: false,
            archive_hollow_record_unlocked: false,
            archive_interruption_record_unlocked: false,
            archive_singularity_record_unlocked: false,
            end_sequence_completed: false,
            nexus_os_unlocked: false,
            nexus_os_icon_seen: false,
            nexus_os_lore_progress: 0,
            rng_aura_counts: [0; 6],
            rng_discoveries: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaultRedeemResult {
    Redeemed,
    AlreadyRedeemed,
    EndSequenceUnlocked,
    EndSequenceAlreadyUnlocked,
    Invalid,
}

impl Settings {
    pub fn environment_muffled(&self, environment: &str) -> bool {
        self.muffled_environments
            .get(&environment.to_ascii_lowercase())
            .copied()
            .unwrap_or(self.default_muffled)
    }

    pub fn has_redeemed_code(&self, code: &str) -> bool {
        let normalized = code.chars()
            .filter(|character| !character.is_ascii_whitespace())
            .collect::<String>()
            .to_ascii_uppercase();
        self.redeemed_codes.contains(&normalized)
    }

    pub fn end_button_available(&self) -> bool {
        self.has_redeemed_code(END_SEQUENCE_REWARD_CODE) && !self.end_sequence_completed
    }

    /// The reward only takes effect when the key has actually been redeemed.
    pub fn key_mode_enabled(&self) -> bool {
        self.boosted_spawns_enabled && self.has_redeemed_code(KEY_MODE_CODE)
    }
}

/// Returns the per-user NEXUS data directory.
///
/// On Windows this is under AppData, never the current directory or the
/// executable folder. On Linux/macOS it uses the standard user config path.
pub fn user_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    if let Some(path) = ANDROID_USER_DATA_DIR.get() {
        return Some(path.clone());
    }
    fn absolute_env_path(name: &str) -> Option<PathBuf> {
        let path = PathBuf::from(std::env::var_os(name)?);
        path.is_absolute().then_some(path)
    }

    if let Some(path) = absolute_env_path("APPDATA") {
        return Some(path.join("NEXUS"));
    }
    if let Some(path) = absolute_env_path("LOCALAPPDATA") {
        return Some(path.join("NEXUS"));
    }
    if let Some(path) = absolute_env_path("XDG_CONFIG_HOME") {
        return Some(path.join("nexus"));
    }
    absolute_env_path("HOME").map(|home| home.join(".config").join("nexus"))
}

fn settings_path() -> Option<PathBuf> {
    user_data_dir().map(|directory| directory.join("settings.txt"))
}

fn parse_contents(contents: &str) -> Settings {
    let mut settings = Settings::default();
    let mut starfall_setting_seen = false;

    for line in contents.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();

        match key {
            "ui_scale" => {
                if let Ok(scale) = value.parse::<f32>() {
                    if scale.is_finite() {
                        settings.ui_scale = scale.clamp(0.70, 1.15);
                    }
                }
            }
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
            "carmine_eye_gpu_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.carmine_eye_gpu_enabled = enabled;
                }
            }
            "live_preview_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.live_preview_enabled = enabled;
                }
            }
            "boosted_spawns_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.boosted_spawns_enabled = enabled;
                }
            }
            "starfall_secret_message_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.starfall_secret_message_enabled = enabled;
                    starfall_setting_seen = true;
                }
            }
            "matrix_red_digit_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.matrix_red_digit_enabled = enabled;
                }
            }
            "singularity_black_hole_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.singularity_black_hole_enabled = enabled;
                }
            }
            "train_station_midnight_glitch_enabled" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.train_station_midnight_glitch_enabled = enabled;
                }
            }
            "matrix_hack_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.matrix_hack_unlocked = enabled;
                }
            }
            "matrix_hack_seen" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.matrix_hack_seen = enabled;
                }
            }
            "archive_origin_knowledge_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.archive_origin_knowledge_unlocked = enabled;
                }
            }
            "archive_cityfall_record_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.archive_cityfall_record_unlocked = enabled;
                }
            }
            "archive_hollow_record_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.archive_hollow_record_unlocked = enabled;
                }
            }
            "archive_interruption_record_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.archive_interruption_record_unlocked = enabled;
                }
            }
            "archive_singularity_record_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.archive_singularity_record_unlocked = enabled;
                }
            }
            "end_sequence_completed" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.end_sequence_completed = enabled;
                }
            }
            "nexus_os_unlocked" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.nexus_os_unlocked = enabled;
                }
            }
            "nexus_os_icon_seen" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.nexus_os_icon_seen = enabled;
                }
            }
            "nexus_os_lore_progress" => {
                if let Ok(progress) = value.parse::<u8>() {
                    settings.nexus_os_lore_progress = progress.min(2);
                }
            }
            "rng_aura_counts" => {
                for (index, part) in value.split(',').take(6).enumerate() {
                    if let Ok(count) = part.trim().parse::<u32>() {
                        settings.rng_aura_counts[index] = count.min(1_000_000);
                    }
                }
            }
            "rng_discoveries" => {
                if let Ok(discoveries) = value.parse::<u64>() {
                    settings.rng_discoveries = discoveries;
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
                } else if let Some(code) = key.strip_prefix("vault_code.") {
                    if !code.is_empty() && parse_bool(value) == Some(true) {
                        let normalized = code.to_ascii_uppercase();
                        // Preserve the original reward for players who redeemed the old key.
                        if normalized == LEGACY_KEY_MODE_CODE {
                            settings.redeemed_codes.insert(KEY_MODE_CODE.to_owned());
                        } else {
                            settings.redeemed_codes.insert(normalized);
                        }
                    }
                }
            }
        }
    }

    // A settings file cannot grant rewards by itself without the matching key.
    if !settings.has_redeemed_code(KEY_MODE_CODE) {
        settings.boosted_spawns_enabled = false;
        settings.starfall_secret_message_enabled = false;
    } else if !starfall_setting_seen {
        // Existing owners of the original key see the new clue by default once.
        settings.starfall_secret_message_enabled = true;
    }

    settings
}

fn looks_like_nexus_settings(contents: &str) -> bool {
    contents.lines().any(|line| {
        let Some((key, _)) = line.trim().split_once('=') else {
            return false;
        };
        let key = key.trim();
        matches!(
            key,
            "volume"
                | "ui_scale"
                | "sfx_enabled"
                | "muffled"
                | "default_muffled"
                | "always_on_top"
                | "borderless"
                | "discord_rpc_enabled"
                | "carmine_eye_gpu_enabled"
                | "live_preview_enabled"
                | "boosted_spawns_enabled"
                | "starfall_secret_message_enabled"
                | "matrix_red_digit_enabled"
                | "singularity_black_hole_enabled"
                | "train_station_midnight_glitch_enabled"
                | "matrix_hack_unlocked"
                | "matrix_hack_seen"
                | "archive_origin_knowledge_unlocked"
                | "archive_cityfall_record_unlocked"
                | "archive_hollow_record_unlocked"
                | "archive_interruption_record_unlocked"
                | "archive_singularity_record_unlocked"
                | "end_sequence_completed"
                | "nexus_os_unlocked"
                | "nexus_os_icon_seen"
                | "nexus_os_lore_progress"
                | "rng_aura_counts"
                | "rng_discoveries"
        ) || key.starts_with("muffled.")
            || key.starts_with("vault_code.")
    })
}

/// Loads preferences from the user's AppData/config directory.
/// If an older build left settings inside the project/executable folder,
/// migrate it once and remove that project-local copy after the new file is written.
pub fn load() -> Settings {
    // The library, 2048 and several worlds ask for settings while drawing, so
    // serve them from memory. `save` refreshes the copy.
    let mut cache = CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(settings) = cache.as_ref() {
        return settings.clone();
    }
    drop(cache);
    let settings = load_from_disk();
    cache = CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *cache = Some(settings.clone());
    settings
}

static CACHE: std::sync::Mutex<Option<Settings>> = std::sync::Mutex::new(None);

fn load_from_disk() -> Settings {
    let Some(path) = settings_path() else {
        return Settings::default();
    };

    // Only debug/development builds migrate old project-local files. A
    // published release must never import the developer's tracked settings.
    let legacy_paths = {
        #[cfg(debug_assertions)]
        {
            let mut paths = Vec::new();
            if let Ok(directory) = std::env::current_dir() {
                paths.push(directory.join("NEXUS").join("settings.txt"));
                paths.push(directory.join("settings.txt"));
            }
            if let Ok(executable) = std::env::current_exe() {
                if let Some(parent) = executable.parent() {
                    paths.push(parent.join("NEXUS").join("settings.txt"));
                    paths.push(parent.join("settings.txt"));
                }
            }
            paths.sort();
            paths.dedup();
            paths
        }
        #[cfg(not(debug_assertions))]
        {
            Vec::<PathBuf>::new()
        }
    };

    if let Ok(contents) = fs::read_to_string(&path) {
        let loaded = parse_contents(&contents);
        let contains_legacy_key = contents.lines().any(|line| {
            line.trim().starts_with("vault_code.8192_IS_THE_KEY=")
        });
        let missing_starfall_preference = loaded.has_redeemed_code(KEY_MODE_CODE)
            && !contents.lines().any(|line| line.trim().starts_with("starfall_secret_message_enabled="));
        if contains_legacy_key || missing_starfall_preference {
            save(loaded.clone());
        }
        // The per-user copy is authoritative; remove all old in-repo copies.
        for legacy in legacy_paths {
            if legacy != path {
                if let Ok(contents) = fs::read_to_string(&legacy) {
                    if looks_like_nexus_settings(&contents) {
                        let _ = fs::remove_file(legacy);
                    }
                }
            }
        }
        return loaded;
    }

    // One-time migration from the old current-directory/executable fallback.
    for legacy_path in legacy_paths {
        if legacy_path != path {
            if let Ok(contents) = fs::read_to_string(&legacy_path) {
                if !looks_like_nexus_settings(&contents) {
                    continue;
                }
                let migrated = parse_contents(&contents);
                save(migrated.clone());
                if path.is_file() {
                    let _ = fs::remove_file(&legacy_path);
                }
                return migrated;
            }
        }
    }

    Settings::default()
}

/// Saves all preferences to the per-user NEXUS data directory.
pub fn save(settings: Settings) {
    // Forget the cached copy so the next `load` reads back what reached disk.
    // `load_from_disk` may call this while migrating, with the lock released.
    *CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    let Some(path) = settings_path() else {
        eprintln!("Could not locate a per-user NEXUS data directory; preferences were not saved.");
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };

    if let Err(error) = fs::create_dir_all(parent) {
        eprintln!("Could not create NEXUS settings directory: {error}");
        return;
    }

    let mut contents = format!(
        "volume={:.4}\nui_scale={:.3}\nsfx_enabled={}\ndefault_muffled={}\nalways_on_top={}\nborderless={}\ndiscord_rpc_enabled={}\ncarmine_eye_gpu_enabled={}\nlive_preview_enabled={}\nboosted_spawns_enabled={}\nstarfall_secret_message_enabled={}\nmatrix_red_digit_enabled={}\nsingularity_black_hole_enabled={}\ntrain_station_midnight_glitch_enabled={}\nmatrix_hack_unlocked={}\nmatrix_hack_seen={}\narchive_origin_knowledge_unlocked={}\narchive_cityfall_record_unlocked={}\narchive_hollow_record_unlocked={}\narchive_interruption_record_unlocked={}\narchive_singularity_record_unlocked={}\nend_sequence_completed={}\nnexus_os_unlocked={}\nnexus_os_icon_seen={}\nnexus_os_lore_progress={}\n",
        settings.volume.clamp(0.0, 1.0),
        settings.ui_scale.clamp(0.70, 1.15),
        settings.sfx_enabled,
        settings.default_muffled,
        settings.always_on_top,
        settings.borderless,
        settings.discord_rpc_enabled,
        settings.carmine_eye_gpu_enabled,
        settings.live_preview_enabled,
        settings.boosted_spawns_enabled && settings.has_redeemed_code(KEY_MODE_CODE),
        settings.starfall_secret_message_enabled && settings.has_redeemed_code(KEY_MODE_CODE),
        settings.matrix_red_digit_enabled && settings.matrix_hack_unlocked,
        settings.singularity_black_hole_enabled,
        settings.train_station_midnight_glitch_enabled,
        settings.matrix_hack_unlocked,
        settings.matrix_hack_seen && settings.matrix_hack_unlocked,
        settings.archive_origin_knowledge_unlocked,
        settings.archive_cityfall_record_unlocked,
        settings.archive_hollow_record_unlocked,
        settings.archive_interruption_record_unlocked,
        settings.archive_singularity_record_unlocked,
        settings.end_sequence_completed,
        settings.nexus_os_unlocked,
        settings.nexus_os_icon_seen,
        settings.nexus_os_lore_progress.min(2),
    );

    contents.push_str(&format!(
        "rng_aura_counts={},{},{},{},{},{}\nrng_discoveries={}\n",
        settings.rng_aura_counts[0],
        settings.rng_aura_counts[1],
        settings.rng_aura_counts[2],
        settings.rng_aura_counts[3],
        settings.rng_aura_counts[4],
        settings.rng_aura_counts[5],
        settings.rng_discoveries,
    ));

    for (environment, enabled) in settings.muffled_environments {
        if environment
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
        {
            contents.push_str(&format!("muffled.{environment}={enabled}\n"));
        }
    }

    for code in settings.redeemed_codes {
        if code
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
        {
            contents.push_str(&format!("vault_code.{code}=true\n"));
        }
    }

    if let Err(error) = fs::write(&path, contents) {
        eprintln!("Could not save NEXUS settings: {error}");
    }
}

/// Record one completed aura discovery in the local NEXUS datastore.
/// Returns the updated collection snapshot so the UI can stay in sync.
pub fn record_rng_aura(index: usize) -> Option<([u32; 6], u64)> {
    let mut settings = load();
    let count = settings.rng_aura_counts.get_mut(index)?;
    *count = count.saturating_add(1);
    settings.rng_discoveries = settings.rng_discoveries.saturating_add(1);
    let snapshot = (settings.rng_aura_counts, settings.rng_discoveries);
    save(settings);
    Some(snapshot)
}

pub fn redeem_vault_code(code: &str) -> VaultRedeemResult {
    let normalized = code.chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect::<String>()
        .to_ascii_uppercase();
    let end_sequence_key = END_SEQUENCE_BINARY_CODE
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect::<String>();

    if normalized == end_sequence_key {
        let mut settings = load();
        if settings.has_redeemed_code(END_SEQUENCE_REWARD_CODE) {
            return VaultRedeemResult::EndSequenceAlreadyUnlocked;
        }
        settings.redeemed_codes.insert(END_SEQUENCE_REWARD_CODE.to_owned());
        save(settings);
        return VaultRedeemResult::EndSequenceUnlocked;
    }

    if normalized != KEY_MODE_CODE {
        return VaultRedeemResult::Invalid;
    }

    let mut settings = load();
    if settings.has_redeemed_code(KEY_MODE_CODE) {
        return VaultRedeemResult::AlreadyRedeemed;
    }

    settings.redeemed_codes.insert(KEY_MODE_CODE.to_owned());
    // The newly discovered constellation is enabled by default; players can
    // switch it off in System Settings whenever they want a quiet Starfall.
    settings.starfall_secret_message_enabled = true;
    save(settings);
    VaultRedeemResult::Redeemed
}

/// Persist that the final archive sequence has been completed.
pub fn complete_end_sequence() {
    let mut settings = load();
    if !settings.end_sequence_completed {
        settings.end_sequence_completed = true;
        save(settings);
    }
}

/// Persist the nexusOS recovery shell unlock.
pub fn unlock_nexus_os() {
    let mut settings = load();
    if !settings.nexus_os_unlocked {
        settings.nexus_os_unlocked = true;
        save(settings);
    }
}

/// The blue desktop shortcut stops pulsing after the player notices it.
pub fn mark_nexus_os_icon_seen() {
    let mut settings = load();
    if settings.nexus_os_unlocked && !settings.nexus_os_icon_seen {
        settings.nexus_os_icon_seen = true;
        save(settings);
    }
}

/// Preserve recovered nexusOS lore across exits and launches.
pub fn set_nexus_os_lore_progress(progress: u8) {
    let mut settings = load();
    let progress = progress.min(2);
    if progress > settings.nexus_os_lore_progress {
        settings.nexus_os_lore_progress = progress;
        save(settings);
    }
}

/// Persist the Matrix anomaly discovery for this user only.
pub fn unlock_matrix_archive() {
    let mut settings = load();
    if !settings.matrix_hack_unlocked {
        settings.matrix_hack_unlocked = true;
        settings.matrix_hack_seen = false;
        save(settings);
    }
}

/// Persist the dossier earned by hearing the Light's complete Origin transmission.
pub fn unlock_origin_knowledge_record() {
    let mut settings = load();
    if !settings.archive_origin_knowledge_unlocked {
        settings.archive_origin_knowledge_unlocked = true;
        save(settings);
    }
}

/// Persist the CITYFALL returning-tower discovery for this user only.
pub fn unlock_cityfall_record() {
    let mut settings = load();
    if !settings.archive_cityfall_record_unlocked {
        settings.archive_cityfall_record_unlocked = true;
        save(settings);
    }
}

/// Persist the crescent shatter discovery in THE HOLLOW for this user only.
pub fn unlock_hollow_record() {
    let mut settings = load();
    if !settings.archive_hollow_record_unlocked {
        settings.archive_hollow_record_unlocked = true;
        save(settings);
    }
}

/// Persist the Train Station interruption dossier for this user only.
pub fn unlock_interruption_record() {
    let mut settings = load();
    if !settings.archive_interruption_record_unlocked {
        settings.archive_interruption_record_unlocked = true;
        save(settings);
    }
}

/// Persist the Singularity / Record 005 discovery for this user only.
pub fn unlock_singularity_record() {
    let mut settings = load();
    if !settings.archive_singularity_record_unlocked {
        settings.archive_singularity_record_unlocked = true;
        save(settings);
    }
}

/// Mark the archive icon as seen after its first successful open.
pub fn set_matrix_hack_seen(seen: bool) {
    let mut settings = load();
    if settings.matrix_hack_unlocked {
        settings.matrix_hack_seen = seen;
        save(settings);
    }
}

pub fn set_starfall_secret_message_enabled(enabled: bool) {
    let mut settings = load();
    settings.starfall_secret_message_enabled =
        enabled && settings.has_redeemed_code(KEY_MODE_CODE);
    save(settings);
}

pub fn set_matrix_red_digit_enabled(enabled: bool) {
    let mut settings = load();
    settings.matrix_red_digit_enabled = enabled && settings.matrix_hack_unlocked;
    save(settings);
}

pub fn set_singularity_black_hole_enabled(enabled: bool) {
    let mut settings = load();
    settings.singularity_black_hole_enabled = enabled && settings.archive_singularity_record_unlocked;
    save(settings);
}

pub fn set_train_station_midnight_glitch_enabled(enabled: bool) {
    let mut settings = load();
    settings.train_station_midnight_glitch_enabled = enabled && settings.archive_interruption_record_unlocked;
    save(settings);
}

pub fn set_boosted_spawns_enabled(enabled: bool) {
    let mut settings = load();
    settings.boosted_spawns_enabled = enabled && settings.has_redeemed_code(KEY_MODE_CODE);
    save(settings);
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

pub fn set_carmine_eye_gpu_enabled(enabled: bool) {
    let mut settings = load();
    settings.carmine_eye_gpu_enabled = enabled;
    save(settings);
}

pub fn set_live_preview_enabled(enabled: bool) {
    let mut settings = load();
    settings.live_preview_enabled = enabled;
    save(settings);
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}
