use crate::engine::{Animation, Cell, Frame, Glow};
use rand::Rng;

#[derive(Clone, Copy)]
struct Star {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
    brightness: f32,
}

/// THE ORIGIN — a hidden celestial environment unlocked by completing the
/// NEXUS 2048 final frontier. Quiet, luminous and deliberately spacious.
pub struct Origin {
    width: usize,
    height: usize,
    time: f32,
    stars: Vec<Star>,
    frame: Frame,
    glows: Vec<Glow>,
}

impl Origin {
    pub fn new() -> Self {
        let mut origin = Self {
            width: 80,
            height: 40,
            time: 0.0,
            stars: Vec::new(),
            frame: Vec::new(),
            glows: Vec::new(),
        };
        origin.resize(80, 40);
        origin
    }

    fn put(&mut self, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        self.frame[y as usize][x as usize] = Some(Cell { character, color });
    }

    fn put_text(&mut self, center_x: i32, y: i32, text: &str, color: [u8; 3]) {
        let start = center_x - text.chars().count() as i32 / 2;
        for (offset, character) in text.chars().enumerate() {
            self.put(start + offset as i32, y, character, color);
        }
    }

    fn draw_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rotation: f32, steps: usize, color: [u8; 3], glyph: char, wobble: f32) {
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

    fn draw(&mut self) {
        self.frame = vec![vec![None; self.width]; self.height];
        self.glows.clear();
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let cy = h * 0.49;
        let short = w.min(h * 2.0);
        let breath = 0.5 + 0.5 * (self.time * 0.42).sin();

        // The surrounding void is scattered with slow, softly-twinkling stars.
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
            self.frame[py.clamp(0, self.height as i32 - 1) as usize][px.clamp(0, self.width as i32 - 1) as usize] = Some(Cell { character: glyph, color });
        }

        // Pale-gold horizon, reflected in a quiet lower field.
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

        // The celestial gate is built from several slowly precessing rings.
        let gate_rx = (w * 0.165).clamp(7.0, 17.0);
        let gate_ry = (h * 0.275).clamp(6.0, 12.0);
        self.draw_ellipse(cx, cy, gate_rx * 1.44, gate_ry * 1.18, self.time * 0.025, 136, [108, 132, 153], '·', 0.32);
        self.draw_ellipse(cx, cy, gate_rx * 1.18, gate_ry * 1.05, -self.time * 0.036, 120, [192, 166, 119], '○', 0.22);
        self.draw_ellipse(cx, cy, gate_rx, gate_ry, self.time * 0.018, 108, [255, 225, 171], '◇', 0.17);
        self.draw_ellipse(cx, cy, gate_rx * 0.79, gate_ry * 0.86, -self.time * 0.045, 92, [116, 190, 204], '·', 0.12);

        // Four architectural pylons give the portal a monumental scale.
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

        // A luminous central star, with a quiet axial beam.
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

        // Detached relics revolve at different distances and speeds.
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

        // Faint radial threads converge on the central source.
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
        self.put_text(cx as i32, (h * 0.94) as i32, "YOU FOUND THE FIRST LIGHT", [184, 164, 128]);

        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: gate_rx * (1.0 + breath * 0.35),
            color: [244, 211, 157],
            intensity: 0.24 + core_pulse * 0.14,
        });
        self.glows.push(Glow {
            x: cx - gate_rx * 0.72,
            y: cy - gate_ry * 0.26,
            radius: gate_rx * 0.62,
            color: [127, 188, 208],
            intensity: 0.12 + breath * 0.07,
        });
        self.glows.push(Glow {
            x: cx + gate_rx * 0.74,
            y: cy + gate_ry * 0.25,
            radius: gate_rx * 0.58,
            color: [255, 226, 181],
            intensity: 0.13 + breath * 0.08,
        });
    }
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
        self.time += delta.clamp(0.0, 0.05);
        self.draw();
        self.frame.clone()
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn music_path_override(&self) -> Option<&'static str> {
        // Starfall's spacious, celestial track is the closest existing fit.
        Some("assets/music/starfall/starfall.ogg")
    }
}
