fn main() {
    // The Windows icon resource must not be compiled when cross-compiling the
    // same package for Android (or any other non-Windows target).
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    println!("cargo:rerun-if-changed=assets/pictures/logo.ico");

    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/pictures/logo.ico");
    res.compile().expect("Failed to embed NEXUS icon");
}
