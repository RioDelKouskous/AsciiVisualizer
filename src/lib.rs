pub mod app;
pub mod animations;
pub mod engine;
pub mod audio;
pub mod settings;

#[cfg(target_os = "windows")]
pub mod updater;

#[cfg(target_os = "android")]
mod android_asset_index {
    include!(concat!(env!("OUT_DIR"), "/android_assets.rs"));
}

/// Desktop entry point. The Windows executable delegates to this shared app.
#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result {
    #[cfg(target_os = "windows")]
    let renderer = eframe::Renderer::Wgpu;
    #[cfg(not(target_os = "windows"))]
    let renderer = eframe::Renderer::Glow;

    // Be explicit about the Windows WGPU backend. In particular, do not let
    // DX12 auto-select an arbitrary dxcompiler.dll from PATH: unrelated SDKs
    // can install a compiler without the matching dxil.dll, which may cause
    // the D3D12 device to be lost during the very first window frame.
    #[cfg(target_os = "windows")]
    let wgpu_options = {
        use eframe::egui_wgpu::wgpu;
        let mut configuration = eframe::egui_wgpu::WgpuConfiguration::default();
        if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) =
            &mut configuration.wgpu_setup
        {
            setup.instance_descriptor.backends = wgpu::Backends::DX12;
            setup.instance_descriptor.backend_options.dx12.shader_compiler =
                wgpu::Dx12Compiler::Fxc;
        }
        configuration
    };
    #[cfg(not(target_os = "windows"))]
    let wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default();

    let options = eframe::NativeOptions {
        renderer,
        wgpu_options,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "NEXUS",
        options,
        Box::new(|_cc| Ok(Box::new(app::Visualizer::new()))),
    )
}

/// Copy APK assets to the app-private filesystem. The shared audio engine
/// reads paths such as `assets/music/matrix/matrix.ogg`, which cannot be opened
/// directly from inside an APK with std::fs or Kira's from_file helpers.
#[cfg(target_os = "android")]
fn prepare_android_assets(
    android_app: &winit::platform::android::activity::AndroidApp,
    app_data_dir: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::ffi::CString;
    use std::fs;
    use std::io;

    fs::create_dir_all(app_data_dir)?;

    let stamp_path = app_data_dir.join(".android-assets-revision");
    let expected_revision = format!(
        "{}:{}",
        env!("CARGO_PKG_VERSION"),
        android_asset_index::ANDROID_ASSET_REVISION
    );
    let installed_revision = fs::read_to_string(&stamp_path).unwrap_or_default();
    let refresh_all = installed_revision.trim() != expected_revision;

    let asset_manager = android_app.asset_manager();
    let destination_root = app_data_dir.join("assets");

    for relative_path in android_asset_index::ANDROID_ASSETS {
        let asset_name = CString::new(*relative_path)?;
        let mut source = asset_manager.open(&asset_name).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("APK asset was not packaged: {relative_path}"),
            )
        })?;

        let expected_size = source.length() as u64;
        let destination = destination_root.join(relative_path);
        let already_current = !refresh_all
            && fs::metadata(&destination)
                .map(|metadata| metadata.len() == expected_size)
                .unwrap_or(false);

        if already_current {
            continue;
        }

        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut output = fs::File::create(&destination)?;
        let copied = io::copy(&mut source, &mut output)?;
        if copied != expected_size {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("Incomplete Android asset copy: {relative_path}"),
            )
            .into());
        }
    }

    fs::write(stamp_path, expected_revision)?;
    log::info!("NEXUS Android assets are ready in {}", app_data_dir.display());
    Ok(())
}

/// Android NativeActivity entry point, following eframe's hello_android example.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    if let Some(data_dir) = android_app.internal_data_path() {
        settings::set_android_user_data_dir(data_dir.clone());

        // The Windows version launches beside its assets. Recreate that same
        // relative-path layout inside Android's private app storage.
        let nexus_dir = data_dir.join("NEXUS");
        if let Err(error) = prepare_android_assets(&android_app, &nexus_dir) {
            log::error!("Could not prepare NEXUS Android assets: {error}");
        }
        if let Err(error) = std::env::set_current_dir(&nexus_dir) {
            log::error!("Could not set NEXUS Android working directory: {error}");
        }
    } else {
        log::error!("Android did not provide an internal data directory");
    }

    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };

    eframe::run_native(
        "NEXUS",
        options,
        Box::new(|_cc| Ok(Box::new(app::Visualizer::new()))),
    )
    .expect("NEXUS Android application failed");
}
