//! Windows self-updater for the portable NEXUS release package.
//!
//! The app only checks public GitHub release metadata at startup. Installation
//! requires an explicit user click, a SHA-256 digest match, and a valid package
//! containing NEXUS.exe plus the assets directory. User data lives separately
//! in AppData and is never part of the update archive.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/RioDelKouskous/AsciiVisualizer/releases/latest";
const WINDOWS_ASSET_NAME: &str = "NEXUS-Windows-x64.zip";
const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
const MAX_EXTRACTED_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct UpdateAsset {
    pub download_url: String,
    pub sha256: String,
}

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub tag_name: String,
    pub name: String,
    pub notes: String,
    pub asset: Option<UpdateAsset>,
}

#[derive(Debug)]
pub struct PreparedUpdate {
    pub staging_dir: PathBuf,
    pub install_dir: PathBuf,
    pub executable: PathBuf,
}

fn version_tuple(input: &str) -> Option<(u64, u64, u64)> {
    // Supports conventional tags (v1.2.0) and the project's older style
    // (V.1.1_MobileReleaseBeta). Numbers are read only from the tag prefix.
    let first_digit = input.find(|ch: char| ch.is_ascii_digit())?;
    let mut values = Vec::new();
    let mut current = String::new();
    for ch in input[first_digit..].chars() {
        if ch.is_ascii_digit() {
            current.push(ch);
        } else if ch == '.' && !current.is_empty() {
            values.push(current.parse::<u64>().ok()?);
            current.clear();
            if values.len() == 3 {
                break;
            }
        } else {
            break;
        }
    }
    if !current.is_empty() && values.len() < 3 {
        values.push(current.parse::<u64>().ok()?);
    }
    match values.as_slice() {
        [major, minor, patch] => Some((*major, *minor, *patch)),
        [major, minor] => Some((*major, *minor, 0)),
        _ => None,
    }
}

pub fn check_for_update() -> Result<Option<UpdateInfo>, String> {
    let response = ureq::get(LATEST_RELEASE_API)
        .set("User-Agent", "NEXUS-Updater")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("Could not check GitHub releases: {error}"))?;
    let mut body = String::new();
    response
        .into_reader()
        .read_to_string(&mut body)
        .map_err(|error| format!("Could not read GitHub release information: {error}"))?;
    let release: Value = serde_json::from_str(&body)
        .map_err(|error| format!("GitHub returned invalid release information: {error}"))?;

    if release.get("draft").and_then(Value::as_bool).unwrap_or(true)
        || release.get("prerelease").and_then(Value::as_bool).unwrap_or(true)
    {
        return Ok(None);
    }

    let tag_name = release
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| "The latest GitHub release has no tag name.".to_owned())?;
    let latest_version = version_tuple(tag_name)
        .ok_or_else(|| format!("Could not read a version number from release tag '{tag_name}'."))?;
    let current_version = version_tuple(env!("CARGO_PKG_VERSION"))
        .ok_or_else(|| "NEXUS was built without a valid application version.".to_owned())?;

    if latest_version <= current_version {
        return Ok(None);
    }

    let asset = release
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| assets.iter().find(|asset| {
            asset.get("name").and_then(Value::as_str) == Some(WINDOWS_ASSET_NAME)
        }))
        .and_then(|asset| {
            let url = asset.get("browser_download_url")?.as_str()?.to_owned();
            let digest = asset.get("digest")?.as_str()?;
            let sha256 = digest.strip_prefix("sha256:")?.to_ascii_lowercase();
            if !url.starts_with("https://github.com/RioDelKouskous/AsciiVisualizer/releases/download/")
                || sha256.len() != 64
                || !sha256.chars().all(|ch| ch.is_ascii_hexdigit())
            {
                return None;
            }
            Some(UpdateAsset { download_url: url, sha256 })
        });

    let version = format!("{}.{}.{}", latest_version.0, latest_version.1, latest_version.2);
    Ok(Some(UpdateInfo {
        version,
        tag_name: tag_name.to_owned(),
        name: release.get("name").and_then(Value::as_str).unwrap_or("New NEXUS release").to_owned(),
        notes: release.get("body").and_then(Value::as_str).unwrap_or("").to_owned(),
        asset,
    }))
}

pub fn prepare_update(info: &UpdateInfo) -> Result<PreparedUpdate, String> {
    let asset = info.asset.as_ref()
        .ok_or_else(|| "This release does not include the Windows update package yet.".to_owned())?;
    let executable = std::env::current_exe()
        .map_err(|error| format!("Could not locate the running NEXUS executable: {error}"))?;
    let install_dir = executable.parent()
        .ok_or_else(|| "Could not locate the NEXUS installation folder.".to_owned())?
        .to_path_buf();

    // Fail before downloading if the portable install folder cannot be written.
    let write_probe = install_dir.join(format!(".nexus-update-check-{}.tmp", std::process::id()));
    File::create(&write_probe)
        .and_then(|_| fs::remove_file(&write_probe))
        .map_err(|error| format!("NEXUS cannot update this folder. Move it somewhere writable and try again: {error}"))?;

    let safe_version = info.version.replace(|ch: char| !ch.is_ascii_alphanumeric() && ch != '.', "_");
    let staging_dir = std::env::temp_dir().join(format!("NEXUS-update-{}-{safe_version}", std::process::id()));
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)
            .map_err(|error| format!("Could not clear previous update staging files: {error}"))?;
    }
    fs::create_dir_all(&staging_dir)
        .map_err(|error| format!("Could not create update staging folder: {error}"))?;

    let archive_path = staging_dir.join("package.zip");
    let response = ureq::get(&asset.download_url)
        .set("User-Agent", "NEXUS-Updater")
        .call()
        .map_err(|error| format!("Could not download NEXUS {}: {error}", info.version))?;
    let mut reader = response.into_reader();
    let mut archive_file = File::create(&archive_path)
        .map_err(|error| format!("Could not create the update archive: {error}"))?;
    let mut hasher = Sha256::new();
    let mut total_downloaded = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = reader.read(&mut buffer)
            .map_err(|error| format!("Download interrupted: {error}"))?;
        if count == 0 { break; }
        total_downloaded += count as u64;
        if total_downloaded > MAX_DOWNLOAD_BYTES {
            return Err("The update archive is unexpectedly large; installation was cancelled.".to_owned());
        }
        hasher.update(&buffer[..count]);
        archive_file.write_all(&buffer[..count])
            .map_err(|error| format!("Could not save the update archive: {error}"))?;
    }
    archive_file.flush().map_err(|error| format!("Could not finish saving the update: {error}"))?;
    let actual_digest = format!("{:x}", hasher.finalize());
    if actual_digest != asset.sha256 {
        return Err("The downloaded update failed its SHA-256 integrity check. Nothing was installed.".to_owned());
    }

    extract_package(&archive_path, &staging_dir)?;
    let _ = fs::remove_file(&archive_path);
    if !staging_dir.join("NEXUS.exe").is_file()
        || !staging_dir.join("assets").join("music").is_dir()
        || !staging_dir.join("assets").join("sfx").is_dir()
    {
        return Err("The Windows package is incomplete. It must contain NEXUS.exe and assets/music + assets/sfx.".to_owned());
    }

    Ok(PreparedUpdate { staging_dir, install_dir, executable })
}

fn extract_package(archive_path: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("Could not open the downloaded package: {error}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| format!("The Windows update package is not a valid ZIP: {error}"))?;
    let mut total_uncompressed = 0_u64;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)
            .map_err(|error| format!("Could not read package entry {index}: {error}"))?;
        let Some(relative_path) = entry.enclosed_name() else {
            return Err("The update package contains an unsafe file path.".to_owned());
        };
        let relative_path = relative_path.to_path_buf();
        let is_executable = relative_path == Path::new("NEXUS.exe");
        let is_assets = relative_path.components().next()
            .is_some_and(|component| component.as_os_str() == std::ffi::OsStr::new("assets"));
        if !is_executable && !is_assets {
            continue;
        }
        total_uncompressed = total_uncompressed.saturating_add(entry.size());
        if total_uncompressed > MAX_EXTRACTED_BYTES {
            return Err("The update package expands to an unexpectedly large size.".to_owned());
        }
        let output = destination.join(&relative_path);
        if entry.is_dir() {
            fs::create_dir_all(&output)
                .map_err(|error| format!("Could not create package folder: {error}"))?;
        } else {
            if let Some(parent) = output.parent() {
                fs::create_dir_all(parent)
                    .map_err(|error| format!("Could not create package folder: {error}"))?;
            }
            let mut output_file = File::create(&output)
                .map_err(|error| format!("Could not create package file: {error}"))?;
            std::io::copy(&mut entry, &mut output_file)
                .map_err(|error| format!("Could not extract package file: {error}"))?;
        }
    }
    Ok(())
}

pub fn launch_apply_script(prepared: PreparedUpdate, parent_pid: u32) -> Result<(), String> {
    let script_path = std::env::temp_dir().join(format!("NEXUS-apply-update-{}.ps1", parent_pid));
    fs::write(&script_path, APPLY_UPDATE_SCRIPT)
        .map_err(|error| format!("Could not prepare the update installer: {error}"))?;

    let result = Command::new("powershell.exe")
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-WindowStyle")
        .arg("Hidden")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(&script_path)
        .arg("-ParentPid").arg(parent_pid.to_string())
        .arg("-InstallDir").arg(&prepared.install_dir)
        .arg("-StageDir").arg(&prepared.staging_dir)
        .arg("-TargetExe").arg(&prepared.executable)
        .arg("-ScriptPath").arg(&script_path)
        .spawn();

    match result {
        Ok(_) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&script_path);
            Err(format!("Could not start the Windows update installer: {error}"))
        }
    }
}

const APPLY_UPDATE_SCRIPT: &str = r#"
param(
    [Parameter(Mandatory=$true)][int]$ParentPid,
    [Parameter(Mandatory=$true)][string]$InstallDir,
    [Parameter(Mandatory=$true)][string]$StageDir,
    [Parameter(Mandatory=$true)][string]$TargetExe,
    [Parameter(Mandatory=$true)][string]$ScriptPath
)
$ErrorActionPreference = 'Stop'
$backupDir = Join-Path $InstallDir ('.nexus-update-backup-' + [guid]::NewGuid().ToString('N'))
$backupExe = Join-Path $backupDir 'previous.exe'
$backupAssets = Join-Path $backupDir 'assets'
$targetAssets = Join-Path $InstallDir 'assets'
$stageExe = Join-Path $StageDir 'NEXUS.exe'
$stageAssets = Join-Path $StageDir 'assets'
$hadExe = Test-Path -LiteralPath $TargetExe
$hadAssets = Test-Path -LiteralPath $targetAssets

try {
    try { Wait-Process -Id $ParentPid -ErrorAction SilentlyContinue } catch {}
    Start-Sleep -Milliseconds 500
    if (!(Test-Path -LiteralPath $stageExe) -or !(Test-Path -LiteralPath $stageAssets)) {
        throw 'The staged update is incomplete.'
    }
    New-Item -ItemType Directory -Path $backupDir -Force | Out-Null
    if ($hadExe) { Move-Item -LiteralPath $TargetExe -Destination $backupExe -Force }
    if ($hadAssets) { Move-Item -LiteralPath $targetAssets -Destination $backupAssets -Force }
    Copy-Item -LiteralPath $stageExe -Destination $TargetExe -Force
    Copy-Item -LiteralPath $stageAssets -Destination $targetAssets -Recurse -Force

    # Keep the optional user-local Fairy Fountain clip when refreshing shipped assets.
    $localOnlyVideo = Join-Path $backupAssets 'pictures/PowerOfAHaircut.mp4'
    if (Test-Path -LiteralPath $localOnlyVideo -PathType Leaf) {
        $targetPictures = Join-Path $targetAssets 'pictures'
        New-Item -ItemType Directory -Path $targetPictures -Force | Out-Null
        Copy-Item -LiteralPath $localOnlyVideo -Destination (Join-Path $targetPictures 'PowerOfAHaircut.mp4') -Force
        Write-Host 'Preserved the local-only Fairy Fountain video.'
    }

    $newProcess = Start-Process -FilePath $TargetExe -WorkingDirectory $InstallDir -PassThru
    Start-Sleep -Seconds 3
    $newProcess.Refresh()
    if ($newProcess.HasExited) { throw 'The updated NEXUS process did not stay open. The previous version will be restored.' }

    Remove-Item -LiteralPath $backupDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $StageDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $ScriptPath -Force -ErrorAction SilentlyContinue
}
catch {
    $failureLog = Join-Path $env:TEMP 'NEXUS-update-error.log'
    $_.Exception.Message | Set-Content -LiteralPath $failureLog -Encoding UTF8
    if (Test-Path -LiteralPath $TargetExe) { Remove-Item -LiteralPath $TargetExe -Force -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $targetAssets) { Remove-Item -LiteralPath $targetAssets -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $backupExe) { Move-Item -LiteralPath $backupExe -Destination $TargetExe -Force -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $backupAssets) { Move-Item -LiteralPath $backupAssets -Destination $targetAssets -Force -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $TargetExe) {
        try { Start-Process -FilePath $TargetExe -WorkingDirectory $InstallDir } catch {}
    }
    try {
        Add-Type -AssemblyName System.Windows.Forms
        [System.Windows.Forms.MessageBox]::Show(
            "NEXUS could not finish the update. The previous version was restored when possible.`nDetails: $failureLog",
            'NEXUS updater',
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Warning
        ) | Out-Null
    } catch {}
    Remove-Item -LiteralPath $StageDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $ScriptPath -Force -ErrorAction SilentlyContinue
}
"#;
