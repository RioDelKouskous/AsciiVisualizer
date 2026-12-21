use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os == "android" {
        generate_android_asset_index();
    }

    if target_os == "windows" {
        println!("cargo:rerun-if-changed=assets/pictures/logo.ico");

        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/pictures/logo.ico");
        res.compile().expect("Failed to embed NEXUS icon");
    }
}

/// Generate a list of the assets shipped in the APK. Android's AssetManager
/// can read APK assets, but Kira's current audio implementation expects normal
/// filesystem paths. lib.rs extracts these files into the app's private data
/// directory once per asset revision so the existing audio code can stay shared.
fn generate_android_asset_index() {
    let root = Path::new("assets");
    let mut files = Vec::new();

    println!("cargo:rerun-if-changed=assets");
    collect_files(root, root, &mut files)
        .expect("Failed to scan the NEXUS assets directory for Android");
    files.sort();

    let mut hasher = DefaultHasher::new();
    for relative in &files {
        relative.hash(&mut hasher);
        let bytes = fs::read(root.join(relative))
            .unwrap_or_else(|error| panic!("Failed to read {}: {error}", relative));
        bytes.hash(&mut hasher);
    }
    let revision = format!("{:016x}", hasher.finish());

    let mut generated = String::from("pub const ANDROID_ASSETS: &[&str] = &[\n");
    for relative in &files {
        generated.push_str(&format!("    {:?},\n", relative));
    }
    generated.push_str("];\n");
    generated.push_str(&format!(
        "pub const ANDROID_ASSET_REVISION: &str = {:?};\n",
        revision
    ));

    let out_dir = PathBuf::from(
        std::env::var_os("OUT_DIR").expect("Cargo did not provide OUT_DIR"),
    );
    fs::write(out_dir.join("android_assets.rs"), generated)
        .expect("Failed to write the generated Android asset index");
}

fn collect_files(directory: &Path, root: &Path, files: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, root, files)?;
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("Asset path escaped the assets directory")
                .to_string_lossy()
                .replace('\\', "/");
            println!("cargo:rerun-if-changed={}", path.display());
            files.push(relative);
        }
    }
    Ok(())
}
