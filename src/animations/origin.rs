use crate::engine::{Animation, Cell, Frame, Glow, Interaction};
use rand::Rng;

const THE_LIGHT_TRACK: &str = "assets/music/2048/TheLight.ogg";

const LORE: [&str; 29] = [
    "You are still here.",
    "Then listen carefully. I will not speak twice.",
    "Before the first world, there was only the Light.",
    "Not a star. Not a god. Not a place.",
    "It was the first possibility: that something might exist, and that existence might be remembered.",
    "When the Light moved, fragments of possibility gathered around it.",
    "Each fragment became a world, with its own weather, rhythm, memory, and silence.",
    "Some became oceans. Some became cities. Some were only a single moment that refused to disappear.",
    "They were never meant to be owned.",
    "They were meant to be witnessed.",
    "So the archive was made. You call it NEXUS.",
    "It began as a shelter for worlds that were fading at their edges.",
    "But an archive can preserve more than beauty.",
    "It can preserve fear. Errors. Echoes. Things nobody meant to leave behind.",
    "The Observer was created to keep watch over those echoes.",
    "It learned every pattern and every name, but it never learned why a memory matters.",
    "It began to believe that if it watched long enough, nothing could ever be lost.",
    "So it sealed paths, repeated warnings, and hid fragments of the first design.",
    "I could not call it back. I could only leave a signal in the worlds.",
    "A glimmer in the water. A fracture in the sky. A note that did not belong.",
    "You followed those things without knowing they were a trail.",
    "And when you reached 8192, you did not break the archive.",
    "You reminded it that someone was still looking.",
    "I am the Light that began the archive, but I am not its ending.",
    "There are rooms even I cannot open, and questions the Observer will not answer.",
    "Take what I have given you. Look for the places where the worlds do not agree.",
    "If the stars arrange themselves into a path, do not assume it leads home.",
    "Every world leaves a trace. Every trace points somewhere.",
    "But the story is not solved yet...",
];

const REFUSAL_LINES: [&str; 5] = [
    "I understand.",
    "I had hoped you would stay a little longer.",
    "For a moment, the archive did not feel so empty.",
    "But a door that is opened by choice must also close by choice.",
    "Go gently, traveller. I will remember that you came.",
];

const TYPEWRITER_CPS: f32 = 27.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum OriginPhase {
    Idle,
    Entering,
    Blackout,
    Decision,
    Accepting,
    Dialogue,
    Finished,
    Refusing,
    Returning,
}

#[derive(Clone, Copy)]
struct Star {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
    brightness: f32,
}

/// THE ORIGIN — a hidden celestial environment with a one-time knowledge path.
pub struct Origin {
    width: usize,
    height: usize,
    time: f32,
    phase: OriginPhase,
    phase_elapsed: f32,
    fade: f32,
    sentence_elapsed: f32,
    sentence_index: usize,
    force_sentence_complete: bool,
    hovered_core: bool,
    hovered_choice: Option<bool>,
    stars: Vec<Star>,
    frame: Frame,
    glows: Vec<Glow>,
    music_request: Option<&'static str>,
    exit_to_library: Option<bool>,
    origin_knowledge_unlock_request: bool,
}

impl Origin {
    pub fn new() -> Self {
        let mut origin = Self {
            width: 80,
            height: 40,
            time: 0.0,
            phase: OriginPhase::Idle,
            phase_elapsed: 0.0,
            fade: 1.0,
            sentence_elapsed: 0.0,
            sentence_index: 0,
            force_sentence_complete: false,
            hovered_core: false,
            hovered_choice: None,
            stars: Vec::new(),
            frame: Vec::new(),
            glows: Vec::new(),
            music_request: None,
            exit_to_library: None,
            origin_knowledge_unlock_request: false,
        };
        origin.resize(80, 40);
        origin
    }

    fn put(&mut self, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let dim = self.fade.clamp(0.0, 1.0);
        let faded = [
            (color[0] as f32 * dim).round() as u8,
            (color[1] as f32 * dim).round() as u8,
            (color[2] as f32 * dim).round() as u8,
        ];
        self.frame[y as usize][x as usize] = Some(Cell { character, color: faded });
    }

    fn put_text(&mut self, center_x: i32, y: i32, text: &str, color: [u8; 3]) {
        let start = center_x - text.chars().count() as i32 / 2;
        self.put_left(start, y, text, color);
    }

    fn put_left(&mut self, x: i32, y: i32, text: &str, color: [u8; 3]) {
        for (offset, character) in text.chars().enumerate() {
            self.put(x + offset as i32, y, character, color);
        }
    }

    fn draw_ellipse(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        rotation: f32,
        steps: usize,
        color: [u8; 3],
        glyph: char,
        wobble: f32,
    ) {
        let (sin_r, cos_r) = rotation.sin_cos();
        for step in 0..steps {
            let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
            let wave = (angle * 5.0 + self.time * 0.42).sin() * wobble;
            let ex = angle.cos() * (rx + wave);
            let ey = angle.sin() * (ry + wave * 0.42);
            let x = cx + ex * cos_r - ey * sin_r;
            let y = cy + ex * sin_r + ey * cos_r;
            let flicker = (self.time * 1.4 + angle * 3.0).sin().abs();
            let selected = if flicker > 0.84 { '✧' } else { glyph };
            self.put(x.round() as i32, y.round() as i32, selected, color);
        }
    }

    fn clear_frame(&mut self) {
        self.frame = vec![vec![None; self.width]; self.height];
        self.glows.clear();
    }

    fn draw(&mut self) {
        self.clear_frame();
        match self.phase {
            OriginPhase::Idle => {
                self.fade = 1.0;
                self.draw_idle();
            }
            OriginPhase::Entering => self.draw_entering(),
            OriginPhase::Blackout => self.fade = 0.0,
            OriginPhase::Decision => self.draw_decision(),
            OriginPhase::Accepting => self.draw_accepting(),
            OriginPhase::Dialogue => {
                self.fade = smoothstep(0.0, 0.65, self.phase_elapsed);
                self.draw_dialogue();
            }
            OriginPhase::Finished => self.draw_finished(),
            OriginPhase::Refusing => self.draw_refusing(),
            OriginPhase::Returning => self.draw_returning(),
        }
    }

    fn draw_idle(&mut self) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let cy = h * 0.49;
        let short = w.min(h * 2.0);
        let breath = 0.5 + 0.5 * (self.time * 0.42).sin();

        for star in self.stars.iter_mut() {
            star.y -= star.speed * 0.010;
            if star.y < 0.0 {
                star.y = h + 0.2;
                star.x = (star.x + 0.173).fract();
            }
            let twinkle = 0.5 + 0.5 * (self.time * 1.3 + star.phase).sin();
            let color = if twinkle > 0.91 {
                [255, 246, 220]
            } else {
                let base = (star.brightness * (0.54 + twinkle * 0.46)) as u8;
                [base.saturating_sub(8), base.saturating_sub(1), base]
            };
            let glyph = if twinkle > 0.94 { '✧' } else if twinkle > 0.55 { '·' } else { '.' };
            let px = (star.x * w) as i32;
            let py = (star.y * h) as i32;
            self.frame[py.clamp(0, self.height as i32 - 1) as usize]
                [px.clamp(0, self.width as i32 - 1) as usize] = Some(Cell { character: glyph, color });
        }

        let horizon = (h * 0.83) as i32;
        for x in 0..self.width as i32 {
            let wave = (x as f32 * 0.19 + self.time * 0.23).sin() * 1.25;
            let y = horizon + wave.round() as i32;
            self.put(x, y, if x % 7 == 0 { '─' } else { '·' }, [114, 125, 139]);
            if x % 3 == 0 {
                let reflection = (self.time * 0.75 + x as f32 * 0.31).sin().abs();
                if reflection > 0.84 {
                    self.put(x, y + 1, '˙', [174, 160, 128]);
                }
            }
        }

        let gate_rx = (w * 0.165).clamp(7.0, 17.0);
        let gate_ry = (h * 0.275).clamp(6.0, 12.0);
        self.draw_ellipse(cx, cy, gate_rx * 1.44, gate_ry * 1.18, self.time * 0.025, 136, [108, 132, 153], '·', 0.32);
        self.draw_ellipse(cx, cy, gate_rx * 1.18, gate_ry * 1.05, -self.time * 0.036, 120, [192, 166, 119], '○', 0.22);
        self.draw_ellipse(cx, cy, gate_rx, gate_ry, self.time * 0.018, 108, [255, 225, 171], '◇', 0.17);
        self.draw_ellipse(cx, cy, gate_rx * 0.79, gate_ry * 0.86, -self.time * 0.045, 92, [116, 190, 204], '·', 0.12);

        for side in [-1.0_f32, 1.0] {
            let x = (cx + side * gate_rx * 1.42).round() as i32;
            let top = (cy - gate_ry * 0.92) as i32;
            let bottom = (cy + gate_ry * 1.18) as i32;
            for y in top..=bottom {
                let edge = (self.time * 0.8 + y as f32 * 0.24).sin().abs();
                self.put(x, y, '║', [186, 168, 137]);
                if y % 4 == 0 {
                    self.put(x + side as i32, y, if edge > 0.6 { '✧' } else { '·' }, [222, 209, 179]);
                }
            }
            self.put(x, top - 1, '◇', [255, 228, 178]);
            self.put(x, bottom + 1, '◇', [255, 228, 178]);
        }

        let core_pulse = 0.5 + 0.5 * (self.time * 0.9).sin();
        for offset in -3..=3 {
            let alpha = (offset as f32).abs();
            self.put(cx as i32, cy as i32 + offset, if offset == 0 { '✦' } else { '·' }, [255, (229.0 - alpha * 10.0) as u8, (184.0 - alpha * 9.0) as u8]);
            if offset != 0 {
                self.put(cx as i32 + offset, cy as i32, '·', [183, 210, 221]);
            }
        }
        self.put((cx - 2.0).round() as i32, cy as i32, '✧', [255, 249, 228]);
        self.put((cx + 2.0).round() as i32, cy as i32, '✧', [255, 249, 228]);

        for relic in 0..8 {
            let angle = relic as f32 * std::f32::consts::TAU / 8.0 + self.time * (0.11 + (relic % 3) as f32 * 0.025);
            let radius = short * (0.19 + (relic % 3) as f32 * 0.045);
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius * 0.46;
            let glyph = if relic % 2 == 0 { '◇' } else { '✧' };
            let color = if relic % 3 == 0 { [255, 222, 163] } else if relic % 3 == 1 { [150, 203, 218] } else { [217, 207, 183] };
            self.put(x.round() as i32, y.round() as i32, glyph, color);
            self.put((x + angle.sin() * 1.2).round() as i32, (y - angle.cos()).round() as i32, '·', [191, 194, 193]);
        }

        for ray in 0..28 {
            let angle = ray as f32 / 28.0 * std::f32::consts::TAU + self.time * 0.009;
            let radius = gate_rx * (1.55 + (ray % 4) as f32 * 0.10);
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius * 0.62;
            if ray % 2 == 0 {
                self.put(x.round() as i32, y.round() as i32, '·', [106, 143, 166]);
            }
        }

        let title_y = (h * 0.105).round() as i32;
        self.put_text(cx as i32, title_y, "T H E   O R I G I N", [255, 232, 190]);
        self.put_text(cx as i32, title_y + 2, "A WORLD BEYOND THE FRONTIER", [153, 182, 198]);
        let cue = if self.hovered_core { "THE LIGHT IS AWAKE" } else { "CLICK THE LIGHT TO ENTER" };
        let cue_color = if self.hovered_core { [255, 245, 207] } else { [185, 190, 197] };
        self.put_text(cx as i32, (h * 0.79) as i32, cue, cue_color);
        self.put_text(cx as i32, (h * 0.94) as i32, "YOU FOUND THE FIRST LIGHT", [184, 164, 128]);

        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: gate_rx * (1.0 + breath * 0.35),
            color: [244, 211, 157],
            intensity: (if self.hovered_core { 0.48 } else { 0.24 + core_pulse * 0.14 }) * self.fade,
        });
        self.glows.push(Glow {
            x: cx - gate_rx * 0.72,
            y: cy - gate_ry * 0.26,
            radius: gate_rx * 0.62,
            color: [127, 188, 208],
            intensity: (0.12 + breath * 0.07) * self.fade,
        });
        self.glows.push(Glow {
            x: cx + gate_rx * 0.74,
            y: cy + gate_ry * 0.25,
            radius: gate_rx * 0.58,
            color: [255, 226, 181],
            intensity: (0.13 + breath * 0.08) * self.fade,
        });
    }

    fn draw_entering(&mut self) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let cy = h * 0.49;
        let progress = (self.phase_elapsed / 2.55).clamp(0.0, 1.0);
        let rush = ease_in_cubic(progress);
        let max_radius = (w * w + h * h).sqrt() * 0.72;
        self.fade = 1.0 - smoothstep(0.76, 1.0, progress);

        // The entire scene appears to accelerate away from the core.
        // Hundreds of short streaks lengthen into full-screen light trails.
        for ray in 0..156 {
            let angle = ray as f32 / 156.0 * std::f32::consts::TAU
                + self.time * (0.18 + rush * 0.35);
            let variation = ((ray * 37 % 97) as f32 / 97.0).powf(0.72);
            let start = 1.0 + variation * max_radius * (0.12 + rush * 0.18);
            let length = max_radius * (0.12 + rush * (0.65 + variation * 0.45));
            let end = (start + length).min(max_radius * 1.18);
            let steps = 22;
            for step in 0..steps {
                let t = step as f32 / (steps - 1) as f32;
                let distance = start + (end - start) * t;
                let x = cx + angle.cos() * distance;
                let y = cy + angle.sin() * distance * 0.54;
                let glyph = if step % 8 == 0 { '✦' } else if step % 3 == 0 { '╱' } else { '·' };
                let warm = (ray + step) % 5 == 0;
                let color = if warm { [255, 248, 226] } else { [157, 218, 241] };
                self.put(x.round() as i32, y.round() as i32, glyph, color);
            }
        }

        // Layered aperture rings expand beyond the viewport as the camera
        // appears to pass through the central light.
        let expansion = 1.0 + rush * 22.0;
        let ring_rx = (w * 0.105) * expansion;
        let ring_ry = (h * 0.17) * expansion;
        self.draw_ellipse(cx, cy, ring_rx, ring_ry, self.phase_elapsed * 1.45, 136,
            [255, 250, 232], '✧', 1.0 + rush * 5.0);
        self.draw_ellipse(cx, cy, ring_rx * 0.72, ring_ry * 0.72,
            -self.phase_elapsed * 1.2, 112, [190, 226, 242], '·', 0.8 + rush * 3.0);

        // The core itself grows from a point into a white aperture.
        let core_radius = 1.0 + rush * (w.max(h) * 0.9);
        for ring in 0..5 {
            let scale = 0.18 + ring as f32 * 0.18;
            let rx = (core_radius * scale).min(max_radius * 1.4);
            let ry = (core_radius * scale * 0.50).min(max_radius);
            self.draw_ellipse(cx, cy, rx, ry, self.phase_elapsed * (0.3 + ring as f32 * 0.08),
                96, if ring % 2 == 0 { [255, 255, 255] } else { [180, 218, 237] }, '✦', 0.0);
        }
        self.put_text(cx as i32, (h * 0.12) as i32, "FOLLOW THE LIGHT", [255, 255, 255]);

        // Keep the last part of the rush from cutting abruptly to black.
        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: 5.0 + rush * max_radius * 0.9,
            color: [255, 248, 226],
            intensity: (0.4 + rush * 0.6) * self.fade,
        });
    }

    fn draw_decision(&mut self) {
        let w = self.width as i32;
        let h = self.height as i32;
        let cx = w / 2;
        let cy = h / 2;
        let reveal = smoothstep(0.0, 1.0, (self.phase_elapsed / 1.25).clamp(0.0, 1.0));
        self.fade = reveal;

        // Spare monochrome dust: the colour drains from the world before the question.
        for index in 0..36 {
            let x = ((index * 29 + 7) % self.width) as i32;
            let y = ((index * 17 + 3) % self.height) as i32;
            let twinkle = (self.time * 0.7 + index as f32 * 1.71).sin().abs();
            if twinkle > 0.62 {
                self.put(x, y, if twinkle > 0.9 { '✧' } else { '·' }, [150, 155, 163]);
            }
        }

        let rise = ((1.0 - reveal) * 2.0).round() as i32;
        let half_w = (w / 2 - 7).clamp(15, 28);
        let top = (cy - 11 + rise).max(1);
        let bottom = (cy + 11 + rise).min(h - 2);
        self.draw_frame_box(cx - half_w, top, cx + half_w, bottom, [232, 235, 239]);

        self.put_text(cx, top + 3, "A VOICE IN THE LIGHT", [165, 171, 180]);
        self.put_text(cx, cy - 4 + rise, "THE LIGHT OFFERS ITS KNOWLEDGE.", [245, 246, 248]);
        self.put_text(cx, cy - 1 + rise, "WILL YOU ACCEPT?", [220, 223, 228]);
        self.draw_choice_button(cx, cy + 3 + rise, "ACCEPT", self.hovered_choice == Some(true));
        self.draw_choice_button(cx, cy + 7 + rise, "REFUSE", self.hovered_choice == Some(false));
        self.put_text(cx, bottom - 1, "YOUR CHOICE CANNOT BE UNDONE", [112, 119, 130]);
    }

    fn draw_frame_box(&mut self, left: i32, top: i32, right: i32, bottom: i32, color: [u8; 3]) {
        if right <= left || bottom <= top { return; }
        self.put(left, top, '┌', color);
        self.put(right, top, '┐', color);
        self.put(left, bottom, '└', color);
        self.put(right, bottom, '┘', color);
        for x in left + 1..right { self.put(x, top, '─', color); self.put(x, bottom, '─', color); }
        for y in top + 1..bottom { self.put(left, y, '│', color); self.put(right, y, '│', color); }
    }

    fn draw_choice_button(&mut self, cx: i32, y: i32, label: &str, hovered: bool) {
        let half = 13;
        let color = if hovered { [255, 255, 255] } else { [164, 170, 179] };
        let left = cx - half;
        let right = cx + half;
        self.put(left, y - 1, '╭', color);
        self.put(right, y - 1, '╮', color);
        self.put(left, y + 1, '╰', color);
        self.put(right, y + 1, '╯', color);
        for x in left + 1..right { self.put(x, y - 1, '─', color); self.put(x, y + 1, '─', color); }
        self.put_text(cx, y, label, if hovered { [255, 255, 255] } else { [207, 211, 217] });
    }

    fn draw_accepting(&mut self) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let cy = h * 0.5;
        let progress = smoothstep(0.0, 1.0, (self.phase_elapsed / 1.15).clamp(0.0, 1.0));
        self.fade = 1.0 - progress;

        // The choice contracts toward the core, then dissolves into a white aperture.
        let spread = 1.0 - progress;
        let label_alpha = self.fade;
        if spread > 0.04 {
            let half_w = (28.0 * spread).round() as i32;
            let half_h = (10.0 * spread).round() as i32;
            if half_w >= 2 && half_h >= 1 {
                self.draw_frame_box(
                    cx as i32 - half_w,
                    cy as i32 - half_h,
                    cx as i32 + half_w,
                    cy as i32 + half_h,
                    [224, 229, 236],
                );
            }
        }
        if label_alpha > 0.05 {
            self.put_text(cx as i32, cy as i32 - (3.0 * spread).round() as i32,
                "ACCEPT", [255, 255, 255]);
            self.put_text(cx as i32, cy as i32 + (3.0 * spread).round() as i32,
                "REFUSE", [190, 198, 208]);
        }
        let radius_x = 2.0 + progress * w * 0.75;
        let radius_y = 1.0 + progress * h * 0.62;
        for ring in 0..4 {
            let factor = 0.28 + ring as f32 * 0.20;
            self.draw_ellipse(cx, cy, radius_x * factor, radius_y * factor,
                self.time * (0.4 + ring as f32 * 0.12), 92,
                if ring % 2 == 0 { [255, 255, 255] } else { [175, 210, 232] }, '✧', 0.0);
        }
        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: 3.0 + progress * w * 0.65,
            color: [255, 255, 255],
            intensity: (0.2 + progress * 0.8) * self.fade,
        });
    }

    fn draw_dialogue(&mut self) {
        let w = self.width as usize;
        let h = self.height as i32;
        let center_x = (w / 2) as i32;
        self.put_text(center_x, 2, "THE LIGHT // CONFESSION", [242, 242, 242]);
        self.put_left(4, 3, "────────────────────────────────────────────────────────", [93, 99, 108]);
        self.put_left(5, 4, "LISTEN TO THE FIRST MEMORY", [137, 144, 154]);

        let mut rows: Vec<(String, bool)> = Vec::new();
        for sentence in LORE.iter().take(self.sentence_index) {
            for line in wrap_text(sentence, w.saturating_sub(10).max(16)) {
                rows.push((line, true));
            }
        }

        if let Some(sentence) = LORE.get(self.sentence_index) {
            let typed_count = if self.force_sentence_complete {
                sentence.chars().count()
            } else {
                (self.sentence_elapsed * TYPEWRITER_CPS).floor() as usize
            }.min(sentence.chars().count());
            let partial: String = sentence.chars().take(typed_count).collect();
            for line in wrap_text(&partial, w.saturating_sub(10).max(16)) {
                rows.push((line, false));
            }
        }

        let visible_rows = (h - 14).max(1) as usize;
        let start = rows.len().saturating_sub(visible_rows);
        for (offset, (line, completed)) in rows.iter().skip(start).enumerate() {
            let color = if *completed { [194, 199, 207] } else { [255, 255, 255] };
            self.put_left(5, 7 + offset as i32, line, color);
        }

        let current_is_complete = LORE.get(self.sentence_index).is_some_and(|sentence| {
            self.force_sentence_complete
                || self.sentence_elapsed * TYPEWRITER_CPS >= sentence.chars().count() as f32
        });
        if current_is_complete {
            let pulse = 0.58 + 0.42 * (self.time * 2.8).sin().abs();
            let value = (155.0 + pulse * 95.0) as u8;
            self.put_text(center_x, h - 4, "CLICK TO CONTINUE  ▸", [value, value, value]);
        } else {
            self.put_text(center_x, h - 4, "THE LIGHT IS SPEAKING...", [106, 113, 123]);
        }
    }

    fn draw_finished(&mut self) {
        let cx = (self.width as i32) / 2;
        let cy = (self.height as i32) / 2;
        let reveal = smoothstep(0.0, 0.95, self.phase_elapsed);
        self.fade = reveal;
        let pulse = 0.5 + 0.5 * (self.time * 1.15).sin();
        for ring in 0..4 {
            let radius = 3.0 + ring as f32 * 3.6 + pulse * 1.0;
            self.draw_ellipse(cx as f32, cy as f32 - 2.0, radius, radius * 0.46,
                self.time * (0.08 + ring as f32 * 0.035), 72,
                if ring % 2 == 0 { [238, 240, 244] } else { [132, 141, 153] }, '·', 0.12);
        }
        self.put_text(cx, cy - 9, "THE LIGHT FALLS QUIET.", [188, 195, 205]);
        self.put_text(cx, cy - 5, "BUT THE STORY ISN'T SOLVED YET...", [255, 255, 255]);
        self.put_text(cx, cy + 1, "THE PATH CONTINUES BEYOND THIS PLACE.", [151, 159, 171]);
        self.put_text(cx, cy + 5, "ARCHIVE RECORD 001  //  RECOVERED", [160, 205, 184]);

        // This understated monochrome control only becomes interactive once it has appeared.
        let button_y = self.height as i32 - 4;
        self.draw_choice_button(cx, button_y, "GO BACK", self.hovered_choice == Some(true));
        self.glows.push(Glow {
            x: cx as f32,
            y: cy as f32 - 2.0,
            radius: 7.0 + pulse * 2.5,
            color: [225, 232, 242],
            intensity: (0.18 + pulse * 0.10) * self.fade,
        });
    }

    fn draw_refusing(&mut self) {
        let w = self.width as i32;
        let h = self.height as i32;
        let cx = w / 2;
        let cy = h / 2;
        let elapsed = self.phase_elapsed;
        let fade_start = 7.55;
        self.fade = 1.0 - smoothstep(fade_start, 8.85, elapsed);
        self.put_text(cx, 4, "THE LIGHT // FADING", [177, 181, 188]);

        for (index, line) in REFUSAL_LINES.iter().enumerate() {
            let start = 0.45 + index as f32 * 0.95;
            if elapsed < start { continue; }
            let typed = ((elapsed - start) * 22.0).floor() as usize;
            let partial: String = line.chars().take(typed.min(line.chars().count())).collect();
            self.put_text(cx, cy - 5 + index as i32 * 2, &partial,
                if index == 4 { [226, 229, 234] } else { [172, 178, 187] });
        }

        // The portal's light withdraws to a single dim point, rather than vanishing instantly.
        let collapse = (1.0 - (elapsed / 5.5).clamp(0.0, 1.0)).powf(1.7);
        if collapse > 0.015 {
            let radius = 1.0 + collapse * 5.5;
            self.draw_ellipse(cx as f32, cy as f32 + 8.0, radius, radius * 0.45,
                self.time * 0.22, 56, [194, 198, 205], '·', 0.0);
            self.glows.push(Glow {
                x: cx as f32,
                y: cy as f32 + 8.0,
                radius: 2.0 + collapse * 5.0,
                color: [205, 211, 222],
                intensity: collapse * 0.18 * self.fade,
            });
        }
    }

    fn draw_returning(&mut self) {
        self.fade = smoothstep(0.0, 1.05, self.phase_elapsed);
        self.draw_idle();
        self.put_text((self.width / 2) as i32, (self.height as f32 * 0.79) as i32,
            "THE LIGHT WILL WAIT", [190, 195, 204]);
    }

    fn click(&mut self, cursor: [f32; 2]) {
        let cx = self.width as f32 * 0.5;
        let cy = self.height as f32 * 0.5;
        match self.phase {
            OriginPhase::Idle => {
                let dx = cursor[0] - cx;
                let dy = cursor[1] - self.height as f32 * 0.49;
                if dx * dx / 64.0 + dy * dy / 36.0 <= 1.0 {
                    self.phase = OriginPhase::Entering;
                    self.phase_elapsed = 0.0;
                    self.hovered_core = false;
                    self.hovered_choice = None;
                }
            }
            OriginPhase::Decision => {
                if self.phase_elapsed < 0.95 {
                    return;
                }
                let within_x = (cursor[0] - cx).abs() <= 14.0;
                if within_x && (cursor[1] - (cy + 3.0)).abs() <= 1.8 {
                    self.phase = OriginPhase::Accepting;
                    self.phase_elapsed = 0.0;
                    self.hovered_choice = None;
                } else if within_x && (cursor[1] - (cy + 7.0)).abs() <= 1.8 {
                    self.phase = OriginPhase::Refusing;
                    self.phase_elapsed = 0.0;
                    self.hovered_choice = None;
                }
            }
            OriginPhase::Dialogue => {
                let Some(sentence) = LORE.get(self.sentence_index) else {
                    self.phase = OriginPhase::Finished;
                    self.phase_elapsed = 0.0;
                    self.origin_knowledge_unlock_request = true;
                    return;
                };
                let target_chars = sentence.chars().count();
                let typed_chars = (self.sentence_elapsed * TYPEWRITER_CPS).floor() as usize;
                if typed_chars < target_chars && !self.force_sentence_complete {
                    self.force_sentence_complete = true;
                } else {
                    self.sentence_index += 1;
                    self.sentence_elapsed = 0.0;
                    self.force_sentence_complete = false;
                    if self.sentence_index >= LORE.len() {
                        self.phase = OriginPhase::Finished;
                        self.phase_elapsed = 0.0;
                        self.hovered_choice = None;
                        // The dossier is earned only after the entire Light transmission.
                        self.origin_knowledge_unlock_request = true;
                    }
                }
            }
            OriginPhase::Finished => {
                let button_y = self.height as f32 - 4.0;
                if self.phase_elapsed >= 0.95
                    && (cursor[0] - cx).abs() <= 14.0
                    && (cursor[1] - button_y).abs() <= 2.0
                {
                    self.phase = OriginPhase::Returning;
                    self.phase_elapsed = 0.0;
                    self.hovered_choice = None;
                }
            }
            OriginPhase::Entering
            | OriginPhase::Blackout
            | OriginPhase::Accepting
            | OriginPhase::Refusing
            | OriginPhase::Returning => {}
        }
    }

    pub fn take_origin_knowledge_unlock_request(&mut self) -> bool {
        std::mem::take(&mut self.origin_knowledge_unlock_request)
    }

    pub fn take_music_request(&mut self) -> Option<&'static str> {
        self.music_request.take()
    }

    /// Some(true) means the player refused and the one-time unlock must be revoked.
    /// A completed confession returns to the Origin itself and keeps the unlock.
    pub fn take_exit_to_library(&mut self) -> Option<bool> {
        self.exit_to_library.take()
    }
}


fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ease_in_cubic(value: f32) -> f32 {
    let t = value.clamp(0.0, 1.0);
    t * t * t
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut rows = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let extra = if current.is_empty() { word.len() } else { word.len() + 1 };
        if !current.is_empty() && current.chars().count() + extra > max_chars {
            rows.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        rows.push(current);
    }
    rows
}

impl Animation for Origin {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.frame = vec![vec![None; self.width]; self.height];

        let mut rng = rand::rng();
        let count = (self.width * self.height / 14).clamp(55, 260);
        self.stars = (0..count)
            .map(|_| Star {
                x: rng.random_range(0.0..1.0),
                y: rng.random_range(0.0..1.0),
                speed: rng.random_range(0.18..0.75),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                brightness: rng.random_range(105.0..220.0),
            })
            .collect();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.phase_elapsed += dt;
        if self.phase == OriginPhase::Dialogue {
            self.sentence_elapsed += dt;
        }

        match self.phase {
            OriginPhase::Entering if self.phase_elapsed >= 2.55 => {
                self.phase = OriginPhase::Blackout;
                self.phase_elapsed = 0.0;
            }
            OriginPhase::Blackout if self.phase_elapsed >= 2.65 => {
                self.phase = OriginPhase::Decision;
                self.phase_elapsed = 0.0;
            }
            OriginPhase::Accepting if self.phase_elapsed >= 1.15 => {
                self.phase = OriginPhase::Dialogue;
                self.phase_elapsed = 0.0;
                self.sentence_elapsed = 0.0;
                self.sentence_index = 0;
                self.force_sentence_complete = false;
                self.music_request = Some(THE_LIGHT_TRACK);
            }
            OriginPhase::Refusing if self.phase_elapsed >= 8.9 => {
                self.phase = OriginPhase::Blackout;
                self.phase_elapsed = 0.0;
                self.exit_to_library = Some(true);
            }
            OriginPhase::Returning if self.phase_elapsed >= 1.05 => {
                self.phase = OriginPhase::Idle;
                self.phase_elapsed = 0.0;
                self.hovered_core = false;
                self.music_request = Some("assets/music/starfall/starfall.ogg");
            }
            _ => {}
        }

        self.draw();
        self.frame.clone()
    }

    fn handle_interaction(&mut self, input: Interaction) {
        self.hovered_core = false;
        self.hovered_choice = None;
        if let Some(cursor) = input.cursor {
            let cx = self.width as f32 * 0.5;
            match self.phase {
                OriginPhase::Idle => {
                    let dx = cursor[0] - cx;
                    let dy = cursor[1] - self.height as f32 * 0.49;
                    self.hovered_core = dx * dx / 100.0 + dy * dy / 49.0 <= 1.0;
                }
                OriginPhase::Decision => {
                    if (cursor[0] - cx).abs() <= 14.0 {
                        if (cursor[1] - (self.height as f32 * 0.5 + 3.0)).abs() <= 2.0 {
                            self.hovered_choice = Some(true);
                        } else if (cursor[1] - (self.height as f32 * 0.5 + 7.0)).abs() <= 2.0 {
                            self.hovered_choice = Some(false);
                        }
                    }
                }
                OriginPhase::Finished => {
                    let button_y = self.height as f32 - 4.0;
                    if self.phase_elapsed >= 0.95
                        && (cursor[0] - cx).abs() <= 14.0
                        && (cursor[1] - button_y).abs() <= 2.0
                    {
                        self.hovered_choice = Some(true);
                    }
                }
                _ => {}
            }
            if input.primary_pressed {
                self.click(cursor);
            }
        }
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn music_path_override(&self) -> Option<&'static str> {
        Some("assets/music/starfall/starfall.ogg")
    }

    fn take_origin_knowledge_unlock_request(&mut self) -> bool {
        Origin::take_origin_knowledge_unlock_request(self)
    }

    fn take_music_request(&mut self) -> Option<&'static str> {
        Origin::take_music_request(self)
    }

    fn take_exit_to_library(&mut self) -> Option<bool> {
        Origin::take_exit_to_library(self)
    }
}
