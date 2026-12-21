use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

#[derive(Clone, Copy)]
struct DustParticle {
    x: f32,
    y: f32,
    speed: f32,
    drift: f32,
    phase: f32,
    brightness: f32,
}

/// A windswept, post-industrial desert under slowly moving toxic-green fumes.
pub struct Fallout {
    width: usize,
    height: usize,
    time: f32,
    dust: Vec<DustParticle>,
    glows: Vec<Glow>,
}

impl Fallout {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            dust: Vec::new(),
            glows: Vec::new(),
        }
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if y < frame.len() && x < frame[y].len() {
            frame[y][x] = Some(Cell { character, color });
        }
    }

    fn line(
        frame: &mut Frame,
        start: (f32, f32),
        end: (f32, f32),
        character: char,
        color: [u8; 3],
    ) {
        let (mut x0, mut y0) = (start.0.round() as i32, start.1.round() as i32);
        let (x1, y1) = (end.0.round() as i32, end.1.round() as i32);
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            Self::put(frame, x0, y0, character, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x0 += sx;
            }
            if twice <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn hash(x: i32, y: i32) -> f32 {
        let mut n = x
            .wrapping_mul(374_761_393)
            .wrapping_add(y.wrapping_mul(668_265_263));
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        (n as u32) as f32 / u32::MAX as f32
    }

    fn ridge_y(&self, x: f32) -> f32 {
        let w = self.width.max(1) as f32;
        let h = self.height as f32;
        let nx = x / w;
        h * (0.79 + 0.045 * (nx * 9.0 + 0.6).sin() + 0.018 * (nx * 23.0).sin())
    }

    fn create_dust(&mut self) {
        let mut rng = rand::rng();
        let count = (self.width.saturating_mul(self.height) / 34).clamp(24, 180);
        self.dust = (0..count)
            .map(|_| DustParticle {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.25..0.98) * self.height.max(1) as f32,
                speed: rng.random_range(1.2..5.5),
                drift: rng.random_range(-0.45..0.45),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                brightness: rng.random_range(0.25..0.85),
            })
            .collect();
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }
        let w = self.width as f32;
        let h = self.height as f32;
        self.glows.push(Glow {
            x: w * (0.38 + (self.time * 0.07).sin() * 0.025),
            y: h * 0.48,
            radius: (w * 0.24).max(7.0),
            color: [112, 220, 65],
            intensity: 0.18,
        });
        self.glows.push(Glow {
            x: w * 0.70,
            y: h * 0.40,
            radius: (w * 0.17).max(6.0),
            color: [72, 174, 48],
            intensity: 0.12,
        });
        self.glows.push(Glow {
            x: w * 0.19,
            y: h * 0.28,
            radius: (w * 0.10).max(4.0),
            color: [222, 155, 83],
            intensity: 0.08,
        });
    }

    fn draw_sky(&self, frame: &mut Frame) {
        let h = self.height as f32;
        let w = self.width as f32;
        for y in 0..self.height {
            let t = y as f32 / h.max(1.0);
            let color = Self::mix([28, 31, 31], [91, 77, 54], (t * 1.35).clamp(0.0, 1.0));
            for x in (0..self.width).step_by(2) {
                let noise = Self::hash(x as i32 / 2, y as i32);
                if noise > 0.70 {
                    Self::put(frame, x as i32, y as i32, if noise > 0.91 { ':' } else { '.' }, color);
                }
            }
        }

        // A dim, dusty sun gives the horizon its faded amber colour.
        let sun_x = w * 0.17;
        let sun_y = h * 0.27;
        let radius_x = (w * 0.075).max(3.0);
        let radius_y = (h * 0.12).max(2.0);
        for y in (sun_y - radius_y) as i32..=(sun_y + radius_y) as i32 {
            for x in (sun_x - radius_x) as i32..=(sun_x + radius_x) as i32 {
                let dx = (x as f32 - sun_x) / radius_x;
                let dy = (y as f32 - sun_y) / radius_y;
                let distance = dx * dx + dy * dy;
                if distance <= 1.0 {
                    let color = if distance > 0.78 { [177, 115, 64] } else { [207, 151, 88] };
                    let ch = if distance > 0.78 { '.' } else if distance > 0.43 { 'o' } else { 'O' };
                    Self::put(frame, x, y, ch, color);
                }
            }
        }
    }

    fn draw_toxic_fumes(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 2.0 || h < 2.0 {
            return;
        }

        // Several warped vertical plumes overlap to form a broad, slowly rolling cloud.
        for y in 0..self.height {
            let ny = y as f32 / h;
            if !(0.12..0.77).contains(&ny) {
                continue;
            }
            for x in 0..self.width {
                let nx = x as f32 / w;
                let wave_a = (ny * 10.0 + self.time * 0.27).sin() * 0.055;
                let wave_b = (ny * 17.0 - self.time * 0.19).cos() * 0.026;
                let ridge = 0.39 + wave_a + wave_b;
                let ridge_2 = 0.70 - (ny * 7.5 + self.time * 0.16).sin() * 0.045;
                let width_a = 0.105 + ny * 0.055;
                let width_b = 0.085 + ny * 0.035;
                let plume_a = (-((nx - ridge) / width_a).powi(2) * 1.35).exp();
                let plume_b = (-((nx - ridge_2) / width_b).powi(2) * 1.5).exp() * 0.82;
                let vertical = ((ny - 0.14) / 0.20).clamp(0.0, 1.0)
                    * ((0.79 - ny) / 0.18).clamp(0.0, 1.0);
                let turbulence = ((nx * 35.0 + ny * 18.0 - self.time * 0.75).sin()
                    + (nx * 17.0 - ny * 27.0 + self.time * 0.48).cos() * 0.55)
                    * 0.12;
                let grain = (Self::hash(x as i32 / 2, y as i32 / 2) - 0.5) * 0.12;
                let density = ((plume_a + plume_b) * vertical + turbulence + grain).clamp(0.0, 1.0);
                if density > 0.17 {
                    let glow = ((density - 0.17) / 0.83).clamp(0.0, 1.0);
                    let color = Self::mix([47, 76, 43], [151, 218, 75], glow);
                    let character = if density > 0.76 {
                        if (x + y) % 4 == 0 { '@' } else { '#' }
                    } else if density > 0.55 {
                        if (x + y) % 3 == 0 { '*' } else { '+' }
                    } else if density > 0.34 {
                        if (x + y) % 2 == 0 { ':' } else { '~' }
                    } else {
                        '.'
                    };
                    Self::put(frame, x as i32, y as i32, character, color);
                }
            }
        }
    }

    fn draw_distant_ridge(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for x in 0..self.width {
            let ridge = (h * (0.71 + 0.035 * (x as f32 / w.max(1.0) * 7.0).sin())) as i32;
            for y in ridge..(h * 0.91) as i32 {
                let shade = 0.55 + (y as f32 / h) * 0.35;
                let base = [81, 69, 48];
                let color = [
                    (base[0] as f32 * shade) as u8,
                    (base[1] as f32 * shade) as u8,
                    (base[2] as f32 * shade) as u8,
                ];
                let ch = if y == ridge { '_' } else if (x + y as usize) % 11 == 0 { ':' } else { '.' };
                Self::put(frame, x as i32, y, ch, color);
            }
        }

        // Far-off broken structures sit inside the haze.
        let base_y = (h * 0.77) as i32;
        let towers = [
            (w * 0.51, h * 0.19, [75, 74, 55]),
            (w * 0.59, h * 0.13, [67, 69, 53]),
            (w * 0.83, h * 0.16, [77, 68, 51]),
        ];
        for (center_x, height, color) in towers {
            let x = center_x.round() as i32;
            let top = base_y - height.round() as i32;
            Self::line(frame, (x as f32 - 3.0, base_y as f32), (x as f32 - 2.0, top as f32), '|', color);
            Self::line(frame, (x as f32 + 3.0, base_y as f32), (x as f32 + 2.0, top as f32 + 5.0), '|', color);
            Self::line(frame, (x as f32 - 2.0, top as f32 + 4.0), (x as f32 + 2.0, top as f32 + 4.0), '-', color);
            Self::line(frame, (x as f32 - 2.0, top as f32), (x as f32 - 6.0, top as f32 + 5.0), '/', color);
            Self::put(frame, x, top - 1, '*', [110, 125, 68]);
        }
    }

    fn draw_factory(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let base = (h * 0.83) as i32;
        let left = (w * 0.56) as i32;
        let right = (w * 0.83) as i32;
        let top = (h * 0.53) as i32;
        let wall = [47, 49, 42];
        let edge = [104, 91, 63];

        // A low, broken industrial facility, partly swallowed by the green haze.
        for y in top..base {
            for x in left..right {
                let roofline = if x < left + 6 {
                    top + 5
                } else if x > right - 7 {
                    top + 2
                } else {
                    top
                };
                if y >= roofline {
                    let edge_cell = x == left || x == right - 1 || y == base - 1;
                    let ch = if edge_cell { '#' } else if (x + y) % 9 == 0 { ':' } else { '.' };
                    Self::put(frame, x, y, ch, if edge_cell { edge } else { wall });
                }
            }
        }

        // A collapsed roof section and two damaged vent stacks.
        Self::line(frame, (left as f32, top as f32 + 5.0), (left as f32 + 8.0, top as f32 + 1.0), '/', edge);
        Self::line(frame, (left as f32 + 8.0, top as f32 + 1.0), (left as f32 + 14.0, top as f32 + 5.0), '\\', edge);
        for (x, height) in [(left + 17, 15), (right - 7, 22)] {
            Self::line(frame, (x as f32, (base - 1) as f32), (x as f32, (base - height) as f32), '|', edge);
            Self::line(frame, (x as f32 - 2.0, (base - height) as f32), (x as f32 + 2.0, (base - height) as f32), '-', edge);
            Self::put(frame, x, base - height - 1, if (self.time * 1.1 + x as f32).sin() > 0.0 { '~' } else { '^' }, [121, 186, 73]);
        }

        // Dim window openings and a broken loading bay.
        for (x, y) in [(left + 5, top + 11), (left + 12, top + 11), (left + 21, top + 13), (right - 5, top + 11)] {
            Self::put(frame, x, y, '[', [113, 100, 68]);
            Self::put(frame, x + 1, y, ']', [113, 100, 68]);
        }
        Self::line(
            frame,
            ((left + 3) as f32, (base - 1) as f32),
            ((left + 3) as f32, (base - 8) as f32),
            '|',
            [119, 89, 57],
        );
        Self::line(
            frame,
            ((left + 3) as f32, (base - 8) as f32),
            ((left + 10) as f32, (base - 8) as f32),
            '_',
            [119, 89, 57],
        );
    }

    fn draw_dead_tree(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let x = (w * 0.12) as i32;
        let base = (h * 0.88) as i32;
        let crown = (h * 0.51) as i32;
        let color = [48, 47, 38];
        Self::line(frame, (x as f32, base as f32), (x as f32 + 1.0, crown as f32), '|', color);
        Self::line(frame, (x as f32 + 1.0, crown as f32 + 10.0), (x as f32 - 8.0, crown as f32 - 2.0), '/', color);
        Self::line(frame, (x as f32 + 1.0, crown as f32 + 7.0), (x as f32 + 8.0, crown as f32 - 7.0), '\\', color);
        Self::line(frame, (x as f32, crown as f32 + 4.0), (x as f32 - 3.0, crown as f32 - 10.0), '/', color);
        Self::line(frame, (x as f32 + 4.0, crown as f32 + 1.0), (x as f32 + 12.0, crown as f32 - 5.0), '\\', color);
        Self::line(frame, (x as f32 - 1.0, base as f32 - 4.0), (x as f32 - 7.0, base as f32), '/', color);
        Self::line(frame, (x as f32 + 1.0, base as f32 - 3.0), (x as f32 + 7.0, base as f32), '\\', color);
    }

    fn draw_warning_sign(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let x = (w * 0.91) as i32;
        let y = (h * 0.65) as i32;
        let frame_color = [176, 150, 88];
        let green = [177, 218, 84];
        Self::line(frame, (x as f32, y as f32 + 5.0), (x as f32, h * 0.88), '|', [65, 60, 45]);
        Self::line(frame, (x as f32 - 6.0, y as f32 - 4.0), (x as f32 + 6.0, y as f32 - 4.0), '-', frame_color);
        Self::line(frame, (x as f32 - 6.0, y as f32 + 5.0), (x as f32 + 6.0, y as f32 + 5.0), '-', frame_color);
        Self::line(frame, (x as f32 - 6.0, y as f32 - 4.0), (x as f32 - 6.0, y as f32 + 5.0), '|', frame_color);
        Self::line(frame, (x as f32 + 6.0, y as f32 - 4.0), (x as f32 + 6.0, y as f32 + 5.0), '|', frame_color);
        Self::put(frame, x, y - 1, '@', green);
        Self::put(frame, x - 3, y + 3, '!', [220, 186, 104]);
    }

    fn draw_ground(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for x in 0..self.width {
            let ridge = self.ridge_y(x as f32).round() as i32;
            for y in ridge.max(0)..self.height as i32 {
                let depth = (y as f32 / h).clamp(0.0, 1.0);
                let color = Self::mix([93, 73, 47], [35, 38, 31], ((depth - 0.78) * 5.0).clamp(0.0, 1.0));
                let grit = Self::hash(x as i32, y);
                let character = if y == ridge {
                    if x % 9 == 0 { '^' } else { '_' }
                } else if grit > 0.86 {
                    ':'
                } else if grit > 0.63 {
                    '.'
                } else {
                    ' '
                };
                if character != ' ' {
                    Self::put(frame, x as i32, y, character, color);
                }
            }
        }

        // A cracked strip of old road disappears into the foreground dust.
        let road_y = h * 0.93;
        Self::line(frame, (w * 0.32, road_y), (w * 0.65, road_y - 1.0), '=', [91, 83, 64]);
        Self::line(frame, (w * 0.43, road_y + 2.0), (w * 0.45, h), '/', [74, 68, 54]);
        Self::line(frame, (w * 0.57, road_y + 1.0), (w * 0.54, h), '\\', [74, 68, 54]);
    }

    fn draw_dust(&mut self, frame: &mut Frame, delta: f32) {
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        for particle in &mut self.dust {
            particle.phase += delta * (0.8 + particle.speed * 0.15);
            particle.x += (particle.speed + particle.drift) * delta;
            particle.y += particle.phase.sin() * delta * 0.9;
            if particle.x >= w {
                particle.x = 0.0;
                particle.y = h * (0.35 + (particle.phase.sin() * 0.5 + 0.5) * 0.58);
            }
            if particle.y < h * 0.25 {
                particle.y = h * 0.25;
            }
            let glow = (particle.brightness * (0.72 + particle.phase.sin().abs() * 0.28)).clamp(0.0, 1.0);
            let color = [
                (116.0 + glow * 72.0) as u8,
                (96.0 + glow * 58.0) as u8,
                (61.0 + glow * 35.0) as u8,
            ];
            let ch = if particle.speed > 4.0 { '-' } else if particle.speed > 2.2 { '.' } else { '.' };
            Self::put(frame, particle.x as i32, particle.y as i32, ch, color);
        }
    }
}

impl Animation for Fallout {
    fn resize(&mut self, width: usize, height: usize) {
        if self.width != width || self.height != height {
            self.width = width;
            self.height = height;
            self.create_dust();
            self.update_glows();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.max(0.0);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        self.draw_sky(&mut frame);
        self.draw_toxic_fumes(&mut frame);
        self.draw_distant_ridge(&mut frame);
        self.draw_factory(&mut frame);
        self.draw_dead_tree(&mut frame);
        self.draw_ground(&mut frame);
        self.draw_warning_sign(&mut frame);
        self.draw_dust(&mut frame, delta.max(0.0));
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn music_path_override(&self) -> Option<&'static str> {
        // The slow, ominous Eclipse soundtrack fits the abandoned wasteland.
        Some("assets/music/eclipse/eclipse.ogg")
    }
}
