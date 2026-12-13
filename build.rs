fn main() {
    let mut res = winres::WindowsResource::new();

    res.set_icon("assets/pictures/logo.ico");

    res.compile().expect("Failed to embed NEXUS icon");
}