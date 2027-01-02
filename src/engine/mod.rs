pub mod paint;
pub mod renderer;
pub mod sketch;

#[derive(Clone, Copy)]
pub struct Cell {
    pub character: char,
    pub color: [u8; 3],
}

pub type Frame = Vec<Vec<Option<Cell>>>;

/// Mouse input mapped into the animation's character-cell coordinate space.
/// `cursor` is None whenever the pointer is outside the animation viewport.
#[derive(Clone, Copy, Default)]
pub struct Interaction {
    pub cursor: Option<[f32; 2]>,
    pub cursor_delta: [f32; 2],
    pub primary_down: bool,
    pub primary_pressed: bool,
    pub secondary_pressed: bool,
    pub secondary_down: bool,
}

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
    /// Solid shapes drawn behind the character frame.
    fn underpaint(&self) -> Option<&paint::Paint> {
        None
    }

    /// Scenes drawn as vector art return it here and are painted instead of
    /// their character frame.
    fn sketch(&self) -> Option<&sketch::Sketch> {
        None
    }

    fn resize(&mut self, width: usize, height: usize);
    fn update(&mut self, delta: f32) -> Frame;

    /// Write a frame into an existing allocation when an animation can reuse it.
    /// The default preserves compatibility with animations that return fresh frames.
    fn update_into(&mut self, delta: f32, frame: &mut Frame) {
        *frame = self.update(delta);
    }

    /// Some dense, real-time animations should drop stale simulation backlog
    /// instead of rendering several expensive catch-up frames in one UI frame.
    fn discard_catch_up_updates(&self) -> bool {
        false
    }

    /// Optionally calculate an animation frame using the desktop WGPU device.
    /// Returning false keeps the existing CPU update path as the fallback.
    #[cfg(not(target_os = "android"))]
    fn update_with_gpu(
        &mut self,
        _delta: f32,
        _frame: &mut Frame,
        _render_state: &eframe::egui_wgpu::RenderState,
    ) -> bool {
        false
    }

    /// Add a native WGPU paint callback for animations that render directly
    /// into egui's render pass instead of returning CPU-side character cells.
    #[cfg(not(target_os = "android"))]
    fn paint_with_gpu(
        &self,
        _ui: &mut eframe::egui::Ui,
        _render_state: &eframe::egui_wgpu::RenderState,
        _cell_width_points: f32,
        _cell_height_points: f32,
        _color_scale: f32,
    ) -> bool {
        false
    }

    /// Per-environment character-size multiplier. Dense showcase scenes can
    /// request a finer grid without changing the defaults for other worlds.
    fn cell_size_scale(&self) -> f32 {
        1.0
    }

    /// Optional flat canvas colour painted beneath ASCII cells.
    /// Existing environments retain the renderer's default background.
    fn background_color(&self) -> Option<[u8; 3]> {
        None
    }

    /// Receive mouse interaction once per UI frame. Animations opt in by
    /// overriding this method; all existing environments remain unaffected.
    fn set_cell_aspect(&mut self, _aspect: f32) {}

    fn handle_interaction(&mut self, _input: Interaction) {}

    /// Whether this animation temporarily owns the player screen's keyboard input.
    fn blocks_escape(&self) -> bool {
        false
    }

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
    // Most environments use assets/music/<folder>/<folder>.ogg.
    fn music_path_override(&self) -> Option<&'static str> {
        None
    }

    /// Optional one-shot request to stop the active soundtrack immediately.
    fn take_audio_stop_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to unlock the local classified archive.
    fn take_hack_unlock_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to unlock the Origin testimony in the archive.
    fn take_origin_knowledge_unlock_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to unlock the CITYFALL returning-tower dossier.
    fn take_cityfall_record_unlock_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to unlock the THE HOLLOW dossier.
    fn take_hollow_record_unlock_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to unlock the Singularity dossier.
    fn take_singularity_record_unlock_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to begin the Train Station interruption sequence.
    fn take_midnight_sequence_request(&mut self) -> bool {
        false
    }

    /// Optional one-shot request to replace the current environment soundtrack.
    fn take_music_request(&mut self) -> Option<&'static str> {
        None
    }

    /// Optional one-shot request to return to the NEXUS library.
    /// `Some(true)` revokes the one-time Origin unlock; `Some(false)` keeps it.
    fn take_exit_to_library(&mut self) -> Option<bool> {
        None
    }
}
