pub mod app;
pub mod animations;
pub mod engine;
pub mod audio;
pub mod settings;

#[cfg(target_os = "windows")]
pub mod updater;

/// Desktop entry point. The Windows executable delegates to this shared app.
#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result {
    let options = eframe::NativeOptions {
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

/// Android NativeActivity entry point, following eframe's hello_android example.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    if let Some(data_dir) = android_app.internal_data_path() {
        settings::set_android_user_data_dir(data_dir);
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
