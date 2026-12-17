pub mod renderer;

#[derive(Clone, Copy)]
pub struct Cell {
    pub character: char,
    pub color: [u8; 3],
}

pub type Frame = Vec<Vec<Option<Cell>>>;

// A soft graphical glow, independent from the ASCII characters.
#[derive(Clone, Copy)]
pub struct Glow {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub color: [u8; 3],
    pub intensity: f32,
}

pub trait Animation {
    fn resize(&mut self, width: usize, height: usize);
    fn update(&mut self, delta: f32) -> Frame;

    // Animations can optionally provide graphical glow effects.
    fn glows(&self) -> &[Glow] {
        &[]
    }

    fn viewport_offset(&self) -> [f32; 2] {
        [0.0, 0.0]
    }

    // One-shot event consumed by the app after the animation has updated.
    // Most animations do not produce thunder, so the default is false.
    fn take_thunder_event(&mut self) -> bool {
        false
    }

    // Optional soundtrack override for rare variants of an environment.
    // Most animations use the normal assets/music/<folder>/<folder>.ogg path.
    fn music_path_override(&self) -> Option<&'static str> {
        None
    }
}
