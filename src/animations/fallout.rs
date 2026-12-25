use crate::engine::{Animation, Cell, Frame, Glow};

pub struct Fallout {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
}

impl Fallout {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            glows: Vec::with_capacity(6),
        }
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 { return; }
        if let Some(cell) = frame.get_mut(y as usize).and_then(|row| row.get_mut(x as usize)) {
            *cell = Some(Cell { character, color });
        }
    }

    fn line(frame: &mut Frame, start: (f32, f32), end: (f32, f32), ch: char, color: [u8; 3]) {
        let (mut x0, mut y0) = (start.0.round() as i32, start.1.round() as i32);
        let (x1, y1) = (end.0.round() as i32, end.1.round() as i32);
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            Self::put(frame, x0, y0, ch, color);
            if x0 == x1 && y0 == y1 { break; }
            let twice = 2 * err;
            if twice >= dy { err += dy; x0 += sx; }
            if twice <= dx { err += dx; y0 += sy; }
        }
    }

    fn hash(x: i32, y: i32) -> u32 {
        let mut n = (x as u32).wrapping_mul(0x9E37_79B9)
            ^ (y as u32).wrapping_mul(0x85EB_CA6B)
            ^ 0xC2B2_AE35;
        n ^= n >> 16;
        n = n.wrapping_mul(0x7FEB_352D);
        n ^ (n >> 15)
    }

    fn noise(x: f32, y: f32) -> f32 {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;
        let fx = x - x.floor();
        let fy = y - y.floor();
        let s = |v: f32| v * v * (3.0 - 2.0 * v);
        let sample = |px: i32, py: i32| {
            Self::hash(px, py) as f32 / u32::MAX as f32
        };
        let a = sample(ix, iy);
        let b = sample(ix + 1, iy);
        let c = sample(ix, iy + 1);
        let d = sample(ix + 1, iy + 1);
        let top = a + (b - a) * s(fx);
        let bottom = c + (d - c) * s(fx);
        top + (bottom - top) * s(fy)
    }

    fn smooth(a: f32, b: f32, v: f32) -> f32 {
        let t = ((v - a) / (b - a).max(0.0001)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn ground_y(&self, x: f32) -> f32 {
        let w = self.width.max(1) as f32;
        let h = self.height as f32;
        let nx = x / w;
        h * (0.735
            + 0.020 * (nx * 7.0 + 0.8).sin()
            + 0.012 * (nx * 17.0 - 1.2).sin()
            + 0.006 * (nx * 31.0).sin())
    }

    fn draw_sky_and_plume(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 1.0 || h < 1.0 { return; }
        let horizon = 0.68;
        let plume_center = 0.665;
        let wind = self.time * 0.012;

        for y in 0..self.height {
            let ny = y as f32 / h;
            let sky_t = Self::smooth(0.0, horizon, ny);
            let sky = Self::mix([7, 11, 20], [48, 47, 39], sky_t);
            for x in 0..self.width {
                let nx = x as f32 / w;
                let grain = Self::noise(x as f32 * 0.055, y as f32 * 0.075);
                let mut color = sky;
                let mut glyph = ' ';

                if ny < 0.70 {
                    let cloud_scroll = self.time * 0.018;
                    let cloud = Self::noise(nx * 6.0 + cloud_scroll, ny * 11.0 + 4.0);
                    if cloud > 0.63 {
                        let amount = ((cloud - 0.63) * 1.7).clamp(0.0, 0.55);
                        color = Self::mix(color, [57, 65, 53], amount);
                        glyph = if cloud > 0.77 && grain > 0.55 { ':' } else { ' ' };
                    }
                }

                // A broad, unmistakably radioactive plume anchored to the main reactor.
                if ny > 0.18 && ny < 0.73 {
                    let vertical = Self::smooth(0.73, 0.42, ny);
                    let vertical = vertical * Self::smooth(0.14, 0.24, ny);
                    let center = plume_center - ny * 0.23 + (ny * 10.0 + self.time * 0.16).sin() * 0.018 - wind;
                    let spread = 0.035 + (0.73 - ny) * 0.32;
                    let dx = (nx - center) / spread.max(0.025);
                    let cloud_noise = Self::noise(nx * 17.0 + self.time * 0.022, ny * 21.0 - self.time * 0.012);
                    let inner = (-dx * dx * (1.35 + cloud_noise * 0.65)).exp();
                    let lobes = (-(dx + (ny * 8.0).sin() * 0.28).powi(2) * 3.2).exp()
                        + (-(dx - 0.38).powi(2) * 5.0).exp() * 0.42;
                    let density = ((inner * 0.86 + lobes * 0.24) * vertical
                        * (0.62 + cloud_noise * 0.58)).clamp(0.0, 0.95);
                    if density > 0.12 {
                        let shade = Self::smooth(0.12, 0.84, density);
                        color = Self::mix(color, [55, 102, 43], shade * 0.86);
                        color = Self::mix(color, [156, 210, 77], Self::smooth(0.56, 0.92, density) * 0.80);
                        glyph = if density > 0.76 {
                            if (x + y) % 4 == 0 { '@' } else { '%' }
                        } else if density > 0.53 {
                            if (x + y) % 3 == 0 { '#' } else { ':' }
                        } else if density > 0.28 {
                            '.'
                        } else {
                            ' '
                        };
                    }
                }

                // Fine ash in the air; kept sparse so the plume remains the focus.
                let mote = Self::hash((x / 2) as i32 + (self.time * 3.0) as i32, (y / 2) as i32);
                if glyph == ' ' && mote % 149 == 0 && ny < 0.72 {
                    glyph = '.';
                    color = [102, 111, 92];
                }
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }

        // Dead red sun, partly swallowed by the ash.
        let sun_x = w * 0.19;
        let sun_y = h * 0.255;
        let rx = (w * 0.065).max(3.0);
        let ry = (h * 0.115).max(2.0);
        for y in (sun_y - ry * 1.65) as i32..=(sun_y + ry * 1.65) as i32 {
            for x in (sun_x - rx * 1.65) as i32..=(sun_x + rx * 1.65) as i32 {
                let dx = (x as f32 - sun_x) / rx;
                let dy = (y as f32 - sun_y) / ry;
                let d = (dx * dx + dy * dy).sqrt();
                if d < 1.65 {
                    let halo = (1.0 - d / 1.65).clamp(0.0, 1.0);
                    let color = Self::mix([46, 26, 29], [216, 112, 66], halo * 0.75);
                    Self::put(frame, x, y, if d < 1.0 { if (x + y) % 5 == 0 { '=' } else { '-' } } else { '.' }, color);
                }
            }
        }
    }

    fn draw_reactor_complex(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if self.width < 24 || self.height < 14 { return; }
        let base = (h * 0.755) as i32;
        let cx = (w * 0.67) as i32;
        let concrete = [50, 55, 48];
        let edge = [104, 104, 78];

        // Cooling tower pair, with the plume rising from the right-hand stack.
        for (tower_x, tower_w, tower_h) in [(cx - 12, 13, (h * 0.25) as i32), (cx + 8, 15, (h * 0.31) as i32)] {
            let top = base - tower_h;
            for y in top..base {
                let t = (y - top) as f32 / tower_h.max(1) as f32;
                let half = tower_w as f32 * (0.68 + t * 0.32);
                let left = tower_x as f32 - half;
                let right = tower_x as f32 + half;
                let lx = left.round() as i32;
                let rx = right.round() as i32;
                for x in lx..=rx {
                    let boundary = x == lx || x == rx || y == top || y == base - 1;
                    let grit = Self::hash(x, y);
                    let ch = if boundary { '#' } else if grit % 13 == 0 { ':' } else { ' ' };
                    Self::put(frame, x, y, ch, if boundary { edge } else { concrete });
                }
            }
            Self::line(frame, (tower_x as f32 - tower_w as f32 * 0.68, top as f32),
                (tower_x as f32 + tower_w as f32 * 0.68, top as f32), '-', edge);
            Self::line(frame, (tower_x as f32 - tower_w as f32 * 0.68, base as f32),
                (tower_x as f32 + tower_w as f32 * 0.68, base as f32), '_', edge);
        }

        // Tall reactor stack, catwalks, broken pipes and warning lights.
        let stack_x = (w * 0.72) as i32;
        let stack_top = (h * 0.30) as i32;
        Self::line(frame, (stack_x as f32 - 3.0, base as f32), (stack_x as f32 - 1.0, stack_top as f32), '|', edge);
        Self::line(frame, (stack_x as f32 + 3.0, base as f32), (stack_x as f32 + 1.0, stack_top as f32), '|', edge);
        Self::line(frame, (stack_x as f32 - 1.0, stack_top as f32), (stack_x as f32 + 1.0, stack_top as f32), '=', edge);
        for fy in [0.46_f32, 0.58, 0.69] {
            let y = h * fy;
            Self::line(frame, (stack_x as f32 - 5.0, y), (stack_x as f32 + 5.0, y), '-', [77, 82, 65]);
        }
        Self::put(frame, stack_x, stack_top - 2, if (self.time * 0.8).sin() > 0.0 { '*' } else { '.' }, [214, 174, 76]);

        // Low blocks, pipework and a half-collapsed transmission gantry.
        for (left, top, right, bottom) in [
            ((w * 0.49) as i32, (h * 0.64) as i32, (w * 0.58) as i32, base),
            ((w * 0.76) as i32, (h * 0.66) as i32, (w * 0.86) as i32, base),
        ] {
            for y in top..bottom {
                for x in left..right {
                    let border = x == left || x == right - 1 || y == top || y == bottom - 1;
                    Self::put(frame, x, y, if border { '#' } else { ' ' }, if border { edge } else { concrete });
                }
            }
        }
        Self::line(frame, (w * 0.50, h * 0.62), (w * 0.88, h * 0.60), '-', edge);
        Self::line(frame, (w * 0.54, h * 0.60), (w * 0.54, h * 0.77), '|', edge);
        Self::line(frame, (w * 0.84, h * 0.60), (w * 0.84, h * 0.77), '|', edge);
        Self::put(frame, (w * 0.53) as i32, (h * 0.70) as i32, '!', [173, 180, 90]);
    }

    fn draw_horizon(&self, frame: &mut Frame) {
        let h = self.height as f32;
        let w = self.width as f32;
        for x in 0..self.width {
            let xf = x as f32;
            let ridge = (h * (0.715 + 0.025 * (xf * 0.027).sin() + 0.012 * (xf * 0.069).sin())) as i32;
            for y in ridge.max(0)..(h * 0.94) as i32 {
                let depth = (y as f32 / h).clamp(0.0, 1.0);
                let shade = Self::smooth(0.71, 0.98, depth);
                let base = Self::mix([65, 60, 48], [28, 29, 28], shade);
                let grit = Self::hash(x as i32 / 2, y);
                let glyph = if y == ridge { if grit & 1 == 0 { '_' } else { '^' } }
                    else if grit % 127 == 0 { ':' }
                    else if grit % 83 == 0 { '.' }
                    else { ' ' };
                Self::put(frame, x as i32, y, glyph, base);
            }
        }

        // A low ash bank cuts across the distant exclusion zone.
        for x in 0..self.width {
            let y = (h * (0.79 + (x as f32 * 0.031).sin() * 0.009)) as i32;
            Self::put(frame, x as i32, y, '_', [82, 73, 58]);
        }
        let _ = w;
    }

    fn draw_dead_tree_and_fence(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if self.width < 20 || self.height < 14 { return; }
        let tx = (w * 0.13) as i32;
        let base = (h * 0.90) as i32;
        let crown = (h * 0.58) as i32;
        let wood = [56, 49, 39];
        Self::line(frame, (tx as f32, base as f32), (tx as f32 + 1.0, crown as f32), '|', wood);
        Self::line(frame, (tx as f32 + 1.0, crown as f32 + 9.0), (tx as f32 - 10.0, crown as f32 - 2.0), '/', wood);
        Self::line(frame, (tx as f32 + 1.0, crown as f32 + 5.0), (tx as f32 + 9.0, crown as f32 - 8.0), '\\', wood);
        Self::line(frame, (tx as f32, crown as f32 + 4.0), (tx as f32 - 3.0, crown as f32 - 11.0), '/', wood);
        Self::line(frame, (tx as f32 + 4.0, crown as f32 + 1.0), (tx as f32 + 13.0, crown as f32 - 4.0), '\\', wood);

        let fence_y = h * 0.835;
        for x in [w * 0.39, w * 0.46, w * 0.53, w * 0.60] {
            Self::line(frame, (x, fence_y - 10.0), (x, fence_y + 5.0), '|', [70, 67, 55]);
            Self::line(frame, (x - 2.0, fence_y - 8.0), (x + 2.0, fence_y - 8.0), '-', [90, 81, 62]);
        }
        Self::line(frame, (w * 0.39, fence_y - 4.0), (w * 0.60, fence_y - 1.0), '-', [73, 69, 57]);
        Self::line(frame, (w * 0.39, fence_y + 1.0), (w * 0.60, fence_y + 3.0), '-', [73, 69, 57]);
    }

    fn draw_toxic_pools(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for (index, (cx, cy, rx, ry)) in [
            (w * 0.31, h * 0.91, w * 0.09, h * 0.025),
            (w * 0.74, h * 0.88, w * 0.065, h * 0.020),
        ].into_iter().enumerate() {
            for y in (cy - ry * 2.0) as i32..=(cy + ry * 2.0) as i32 {
                for x in (cx - rx) as i32..=(cx + rx) as i32 {
                    let dx = (x as f32 - cx) / rx.max(1.0);
                    let dy = (y as f32 - cy) / ry.max(1.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < 1.0 {
                        let ripple = (x as f32 * 0.23 + self.time * (0.8 + index as f32 * 0.2)).sin();
                        let glow = (1.0 - d) * (0.72 + ripple.abs() * 0.28);
                        let color = Self::mix([28, 60, 31], [155, 219, 71], glow);
                        Self::put(frame, x, y, if glow > 0.72 { '~' } else if glow > 0.38 { ':' } else { '.' }, color);
                    }
                }
            }
            let glint_x = cx + (self.time * (1.7 + index as f32)).sin() * rx * 0.30;
            Self::put(frame, glint_x as i32, cy as i32, '*', [197, 235, 105]);
        }
    }

    fn draw_ash(&self, frame: &mut Frame) {
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        for i in 0..(self.width / 2).max(16) {
            let seed = Self::hash(i as i32 * 17 + 3, 71);
            let speed = 0.35 + (seed % 1000) as f32 / 1000.0 * 1.1;
            let phase = (seed as f32 / u32::MAX as f32) * w;
            let x = (phase + self.time * speed * 7.0).rem_euclid(w);
            let y = h * (0.34 + Self::noise(i as f32 * 0.23, 8.7) * 0.54)
                + (self.time * 0.55 + i as f32).sin() * 1.25;
            Self::put(frame, x as i32, y as i32, if i % 4 == 0 { ':' } else { '.' }, [127, 120, 92]);
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = 0.5 + 0.5 * (self.time * 0.42).sin();
        self.glows.push(Glow {
            x: w * 0.67,
            y: h * 0.41,
            radius: (w * 0.19).max(8.0),
            color: [136, 217, 75],
            intensity: 0.14 + pulse * 0.12,
        });
        self.glows.push(Glow {
            x: w * 0.31,
            y: h * 0.91,
            radius: (w * 0.12).max(5.0),
            color: [137, 219, 68],
            intensity: 0.14,
        });
        self.glows.push(Glow {
            x: w * 0.74,
            y: h * 0.88,
            radius: (w * 0.09).max(4.0),
            color: [153, 230, 81],
            intensity: 0.12,
        });
        self.glows.push(Glow {
            x: w * 0.19,
            y: h * 0.255,
            radius: (w * 0.12).max(5.0),
            color: [220, 118, 74],
            intensity: 0.065,
        });
    }
}

impl Animation for Fallout {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 { return frame; }
        self.draw_sky_and_plume(&mut frame);
        self.draw_horizon(&mut frame);
        self.draw_reactor_complex(&mut frame);
        self.draw_dead_tree_and_fence(&mut frame);
        self.draw_toxic_pools(&mut frame);
        self.draw_ash(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] { &self.glows }
}

