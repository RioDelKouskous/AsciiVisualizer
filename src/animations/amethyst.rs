use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

const VOID: [u8; 3] = [16, 12, 27];
const DEEP_PURPLE: [u8; 3] = [34, 23, 55];
const ROCK_SHADOW: [u8; 3] = [35, 31, 43];
const ROCK_MID: [u8; 3] = [61, 52, 69];
const ROCK_LIT: [u8; 3] = [91, 76, 103];
const WHITE_VIOLET: [u8; 3] = [230, 215, 255];

#[derive(Clone, Copy)]
struct Mote {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
    brightness: f32,
}

#[derive(Clone, Copy)]
struct CrystalPalette {
    shadow: [u8; 3],
    body: [u8; 3],
    light: [u8; 3],
    edge: [u8; 3],
}

pub struct Amethyst {
    width: usize,
    height: usize,
    time: f32,
    motes: Vec<Mote>,
    glows: Vec<Glow>,
}

impl Amethyst {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let motes = (0..46)
            .map(|_| Mote {
                x: rng.random_range(0.27..0.74),
                y: rng.random_range(0.22..0.78),
                speed: rng.random_range(0.012..0.035),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                brightness: rng.random_range(0.35..1.0),
            })
            .collect();

        Self {
            width: 120,
            height: 48,
            time: 0.0,
            motes,
            glows: Vec::new(),
        }
    }

    fn render(&mut self) -> Frame {
        let mut c = Canvas::new(self.width, self.height);
        let pulse = (self.time * 0.58).sin() * 0.5 + 0.5;
        let slow_pulse = (self.time * 0.23).sin() * 0.5 + 0.5;

        // The scene is now a cavern with a deep open chamber, not a hollow oval ring.
        self.draw_depth(&mut c, pulse);
        self.draw_distant_crystals(&mut c, pulse);
        self.draw_cave_rock(&mut c, pulse);
        self.draw_floor(&mut c);
        self.draw_large_crystal_groups(&mut c, pulse);
        self.draw_rock_texture(&mut c, pulse);
        self.draw_motes(&mut c);
        self.draw_sparkles(&mut c, pulse);

        self.glows.clear();
        let short_side = self.width.min(self.height) as f32;
        self.glows.push(Glow {
            x: self.width as f32 * 0.50,
            y: self.height as f32 * 0.48,
            radius: short_side * (0.34 + slow_pulse * 0.025),
            color: [111, 66, 184],
            intensity: 0.23 + pulse * 0.045,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.22,
            y: self.height as f32 * 0.72,
            radius: short_side * 0.25,
            color: [128, 69, 207],
            intensity: 0.34 + pulse * 0.055,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.82,
            y: self.height as f32 * 0.73,
            radius: short_side * 0.24,
            color: [151, 92, 222],
            intensity: 0.30 + pulse * 0.055,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.47,
            y: self.height as f32 * 0.30,
            radius: short_side * 0.17,
            color: [111, 76, 191],
            intensity: 0.12 + pulse * 0.035,
        });

        c.frame
    }

    fn draw_depth(&self, c: &mut Canvas, pulse: f32) {
        for y in 0..self.height {
            let ny = y as f32 / self.height.max(1) as f32;
            for x in 0..self.width {
                let nx = x as f32 / self.width.max(1) as f32;
                let center = 1.0 - ((nx - 0.51).abs() / 0.53).clamp(0.0, 1.0);
                let depth = (1.0 - (ny - 0.42).abs() / 0.70).clamp(0.0, 1.0);
                let haze = (center * depth * (0.12 + pulse * 0.05)).clamp(0.0, 0.20);
                let color = mix_color(VOID, DEEP_PURPLE, haze);
                c.put(x as i32, y as i32, if (x + y * 2) % 7 == 0 { '·' } else { ' ' }, color);
            }
        }

        // A far chamber wall and a narrow mineral seam create distance behind the open floor.
        for i in 0..22 {
            let x = 0.32 + i as f32 * 0.016;
            let y = 0.54 + (i as f32 * 0.61).sin() * 0.014;
            let col = mix_color([62, 43, 91], [111, 73, 157], pulse * 0.30);
            c.put_n(x, y, if i % 4 == 0 { '✧' } else { '·' }, col);
        }
        c.line_n(0.34, 0.58, 0.43, 0.56, '·', [78, 55, 111]);
        c.line_n(0.58, 0.56, 0.68, 0.59, '·', [78, 55, 111]);
    }

    fn draw_distant_crystals(&self, c: &mut Canvas, pulse: f32) {
        let far = CrystalPalette {
            shadow: [44, 32, 77],
            body: [75, 54, 123],
            light: [123, 94, 172],
            edge: [172, 148, 213],
        };

        // Small formations far away in the chamber. They are low and sparse, not a ring of spikes.
        draw_crystal(c, 0.365, 0.682, 0.10, -0.99, 0.105, 0.030, far, pulse * 0.25);
        draw_crystal(c, 0.415, 0.668, -0.06, -1.0, 0.135, 0.036, far, pulse * 0.30);
        draw_crystal(c, 0.655, 0.681, 0.15, -0.99, 0.100, 0.029, far, pulse * 0.22);
        draw_crystal(c, 0.705, 0.696, -0.12, -0.99, 0.082, 0.027, far, pulse * 0.20);
    }

    fn draw_cave_rock(&self, c: &mut Canvas, pulse: f32) {
        // Heavy ceiling ledges. The broken inner edge frames the chamber without enclosing it.
        let ceiling = [
            (0.00, 0.00), (1.00, 0.00), (1.00, 0.18), (0.94, 0.16),
            (0.90, 0.21), (0.84, 0.17), (0.79, 0.23), (0.72, 0.18),
            (0.66, 0.22), (0.60, 0.17), (0.54, 0.21), (0.47, 0.16),
            (0.41, 0.20), (0.34, 0.15), (0.29, 0.21), (0.22, 0.17),
            (0.16, 0.22), (0.10, 0.16), (0.05, 0.19), (0.00, 0.14),
        ];
        c.polygon_n(&ceiling, '▓', ROCK_SHADOW);

        // Uneven side walls leave a broad, unobstructed view into the chamber.
        let left_wall = [
            (0.00, 0.12), (0.09, 0.17), (0.15, 0.24), (0.18, 0.34),
            (0.14, 0.43), (0.20, 0.52), (0.17, 0.64), (0.24, 0.76),
            (0.19, 0.88), (0.00, 0.94),
        ];
        c.polygon_n(&left_wall, '▓', ROCK_MID);

        let right_wall = [
            (1.00, 0.13), (0.92, 0.18), (0.87, 0.27), (0.90, 0.36),
            (0.84, 0.47), (0.89, 0.57), (0.82, 0.69), (0.86, 0.81),
            (0.80, 0.91), (1.00, 0.96),
        ];
        c.polygon_n(&right_wall, '▓', ROCK_MID);

        // A few lighter rock shelves catch reflected crystal light.
        let left_shelf = [
            (0.00, 0.39), (0.10, 0.40), (0.16, 0.46), (0.20, 0.54),
            (0.13, 0.58), (0.08, 0.52), (0.00, 0.51),
        ];
        c.polygon_n(&left_shelf, '▒', mix_color(ROCK_MID, [117, 91, 133], pulse * 0.22));

        let right_shelf = [
            (1.00, 0.42), (0.92, 0.43), (0.86, 0.49), (0.82, 0.57),
            (0.89, 0.61), (0.94, 0.54), (1.00, 0.54),
        ];
        c.polygon_n(&right_shelf, '▒', mix_color(ROCK_MID, [117, 91, 133], pulse * 0.22));

        // A handful of blunt stone teeth hang from the ceiling; the crystals are not used as stalactites.
        let stalactites = [
            (0.12, 0.20, 0.075), (0.25, 0.20, 0.050), (0.70, 0.20, 0.060),
            (0.87, 0.21, 0.085), (0.48, 0.18, 0.035),
        ];
        for (i, (x, y, len)) in stalactites.iter().enumerate() {
            let tip_x = *x + if i % 2 == 0 { 0.012 } else { -0.009 };
            c.line_n(*x, *y, tip_x, *y + *len, '╲', ROCK_SHADOW);
            c.put_n(tip_x, *y + *len, '▪', ROCK_LIT);
        }
    }

    fn draw_floor(&self, c: &mut Canvas) {
        let floor = [
            (0.00, 0.88), (0.11, 0.82), (0.23, 0.78), (0.35, 0.76),
            (0.49, 0.75), (0.63, 0.77), (0.76, 0.80), (0.89, 0.84),
            (1.00, 0.90), (1.00, 1.00), (0.00, 1.00),
        ];
        c.polygon_n(&floor, '▒', [52, 43, 61]);

        // Fine cracks converge towards the back of the cavern to suggest a sloping floor.
        let cracks = [
            (0.08, 0.96, 0.36, 0.79),
            (0.25, 0.99, 0.43, 0.80),
            (0.90, 0.96, 0.66, 0.79),
            (0.73, 0.99, 0.59, 0.80),
            (0.44, 0.99, 0.47, 0.83),
        ];
        for (x0, y0, x1, y1) in cracks {
            c.line_n(x0, y0, x1, y1, '╱', [79, 65, 91]);
        }

        // Loose mineral fragments on the floor, kept small so the crystal formations remain dominant.
        for i in 0..34 {
            let x = 0.04 + (i as f32 * 0.137).rem_euclid(0.92);
            let y = 0.89 + (i as f32 * 0.071).sin().abs() * 0.095;
            let ch = match i % 4 { 0 => '▪', 1 => '·', 2 => '◆', _ => '˙' };
            let col = if i % 3 == 0 { [127, 97, 150] } else { [81, 69, 94] };
            c.put_n(x, y, ch, col);
        }
    }

    fn draw_large_crystal_groups(&self, c: &mut Canvas, pulse: f32) {
        let amethyst = CrystalPalette {
            shadow: [62, 31, 111],
            body: [113, 58, 177],
            light: [180, 130, 229],
            edge: [231, 211, 255],
        };
        let royal = CrystalPalette {
            shadow: [41, 39, 111],
            body: [77, 75, 170],
            light: [146, 150, 231],
            edge: [213, 216, 255],
        };
        let rose = CrystalPalette {
            shadow: [94, 37, 126],
            body: [154, 69, 181],
            light: [216, 131, 224],
            edge: [250, 208, 255],
        };
        let pale = CrystalPalette {
            shadow: [85, 67, 139],
            body: [139, 116, 200],
            light: [205, 190, 245],
            edge: [244, 237, 255],
        };

        // LEFT: a few broad, tall crystals growing from one substantial mineral bed.
        // Their heights and angles vary; this is a cluster, not a repeated row of teeth.
        draw_crystal(c, 0.105, 0.925, 0.04, -1.0, 0.365, 0.092, amethyst, pulse);
        draw_crystal(c, 0.185, 0.944, 0.20, -0.98, 0.285, 0.080, royal, pulse * 0.75);
        draw_crystal(c, 0.245, 0.925, -0.18, -0.98, 0.235, 0.075, rose, pulse * 0.90);
        draw_crystal(c, 0.065, 0.905, -0.18, -0.98, 0.195, 0.067, pale, pulse * 0.65);
        draw_crystal(c, 0.285, 0.925, 0.32, -0.95, 0.160, 0.060, amethyst, pulse * 0.60);

        // RIGHT: a larger central prism with shorter companions, deliberately unlike the left.
        draw_crystal(c, 0.875, 0.925, -0.10, -0.995, 0.390, 0.100, rose, pulse * 0.95);
        draw_crystal(c, 0.805, 0.940, -0.28, -0.96, 0.275, 0.080, amethyst, pulse);
        draw_crystal(c, 0.940, 0.925, 0.08, -1.0, 0.225, 0.074, pale, pulse * 0.70);
        draw_crystal(c, 0.755, 0.925, 0.12, -0.99, 0.185, 0.063, royal, pulse * 0.70);

        // Two isolated large formations grow from the side shelves, not from the ceiling.
        draw_crystal(c, 0.175, 0.665, 0.48, -0.88, 0.225, 0.070, royal, pulse * 0.62);
        draw_crystal(c, 0.845, 0.685, -0.42, -0.91, 0.205, 0.068, amethyst, pulse * 0.68);

        // A small front crystal catches the central reflected light without closing the path.
        draw_crystal(c, 0.565, 0.970, -0.08, -0.997, 0.135, 0.048, pale, pulse * 0.80);
    }

    fn draw_rock_texture(&self, c: &mut Canvas, pulse: f32) {
        // Broken strata follow the cave walls, adding roughness without filling the open chamber.
        let left_lines = [
            (0.015, 0.28, 0.115, 0.31),
            (0.020, 0.34, 0.145, 0.37),
            (0.015, 0.68, 0.155, 0.72),
            (0.035, 0.76, 0.190, 0.79),
        ];
        let right_lines = [
            (0.985, 0.30, 0.895, 0.34),
            (0.990, 0.37, 0.875, 0.41),
            (0.985, 0.68, 0.855, 0.72),
            (0.960, 0.77, 0.825, 0.80),
        ];
        for (x0, y0, x1, y1) in left_lines.into_iter().chain(right_lines) {
            c.line_n(x0, y0, x1, y1, '─', [85, 72, 96]);
        }

        for i in 0..20 {
            let side = if i % 2 == 0 { 0.0 } else { 1.0 };
            let x = if side == 0.0 { 0.035 + (i as f32 * 0.019) } else { 0.965 - (i as f32 * 0.017) };
            let y = 0.24 + (i as f32 * 0.083).rem_euclid(0.53);
            let col = mix_color([89, 73, 103], [143, 111, 159], pulse * 0.28);
            c.put_n(x, y, if i % 5 == 0 { '✧' } else { '·' }, col);
        }
    }

    fn draw_motes(&self, c: &mut Canvas) {
        for (i, mote) in self.motes.iter().enumerate() {
            let drift = (self.time * 0.26 + mote.phase).sin() * 0.014;
            let x = mote.x + drift;
            let y = 0.22 + (mote.y - 0.22 - self.time * mote.speed).rem_euclid(0.57);
            let flicker = (self.time * (1.1 + mote.brightness * 1.7) + mote.phase).sin() * 0.5 + 0.5;
            let ch = if flicker > 0.91 && i % 3 == 0 { '✦' } else if flicker > 0.48 { '·' } else { '˙' };
            let color = if flicker > 0.84 {
                [222, 204, 255]
            } else if i % 3 == 0 {
                [165, 133, 220]
            } else {
                [112, 91, 160]
            };
            c.put_n(x, y, ch, color);
        }
    }

    fn draw_sparkles(&self, c: &mut Canvas, pulse: f32) {
        let points = [
            (0.145, 0.635), (0.220, 0.510), (0.315, 0.385),
            (0.405, 0.290), (0.535, 0.345), (0.665, 0.435),
            (0.780, 0.565), (0.915, 0.625), (0.345, 0.700),
            (0.690, 0.735),
        ];
        for (i, (x, y)) in points.iter().enumerate() {
            let twinkle = (self.time * 1.7 + i as f32 * 1.83).sin();
            if twinkle > 0.30 {
                let amount = (twinkle * 0.45 + pulse * 0.35).clamp(0.0, 1.0);
                let color = mix_color([136, 103, 189], WHITE_VIOLET, amount);
                c.put_n(*x, *y, if twinkle > 0.78 { '✦' } else { '✧' }, color);
            }
        }
    }
}

impl Default for Amethyst {
    fn default() -> Self {
        Self::new()
    }
}

impl Animation for Amethyst {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.max(0.0);
        self.render()
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}

fn draw_crystal(
    c: &mut Canvas,
    base_x: f32,
    base_y: f32,
    dir_x: f32,
    dir_y: f32,
    length: f32,
    width: f32,
    palette: CrystalPalette,
    shimmer: f32,
) {
    let magnitude = (dir_x * dir_x + dir_y * dir_y).sqrt().max(0.0001);
    let ux = dir_x / magnitude;
    let uy = dir_y / magnitude;
    let sx = -uy;
    let sy = ux;

    let tip = (base_x + ux * length, base_y + uy * length);
    let shoulder = (
        base_x + ux * length * 0.62,
        base_y + uy * length * 0.62,
    );
    let left_shoulder = (
        shoulder.0 + sx * width * 0.48,
        shoulder.1 + sy * width * 0.48,
    );
    let right_shoulder = (
        shoulder.0 - sx * width * 0.48,
        shoulder.1 - sy * width * 0.48,
    );
    let left_base = (base_x + sx * width * 0.50, base_y + sy * width * 0.50);
    let right_base = (base_x - sx * width * 0.50, base_y - sy * width * 0.50);
    let center_base = (base_x - ux * length * 0.025, base_y - uy * length * 0.025);

    let silhouette = [tip, left_shoulder, left_base, right_base, right_shoulder];
    c.polygon_n(&silhouette, '▓', palette.body);

    // Broad planar faces make each crystal read as a solid prism rather than a thin spike.
    let lit_face = [tip, left_shoulder, left_base, center_base];
    c.polygon_n(&lit_face, '▒', mix_color(palette.body, palette.light, 0.62 + shimmer * 0.12));

    let dark_face = [tip, center_base, right_base, right_shoulder];
    c.polygon_n(&dark_face, '▓', palette.shadow);

    // One crisp ridge and a restrained highlight catch the cave's violet light.
    c.line_n(tip.0, tip.1, left_base.0, left_base.1, '╱', palette.edge);
    c.line_n(tip.0, tip.1, right_base.0, right_base.1, '╲', palette.shadow);
    c.line_n(left_shoulder.0, left_shoulder.1, center_base.0, center_base.1, '│', palette.light);
    c.line_n(right_shoulder.0, right_shoulder.1, center_base.0, center_base.1, '│', palette.shadow);

    if shimmer > 0.88 {
        c.put_n(tip.0, tip.1, '✦', WHITE_VIOLET);
    }
}

struct Canvas {
    width: usize,
    height: usize,
    frame: Frame,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        Self {
            width,
            height,
            frame: vec![vec![None; width]; height],
        }
    }

    fn nx(&self, x: f32) -> i32 {
        (x.clamp(0.0, 1.0) * self.width.saturating_sub(1) as f32).round() as i32
    }

    fn ny(&self, y: f32) -> i32 {
        (y.clamp(0.0, 1.0) * self.height.saturating_sub(1) as f32).round() as i32
    }

    fn put(&mut self, x: i32, y: i32, ch: char, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        self.frame[y as usize][x as usize] = Some(Cell { character: ch, color });
    }

    fn put_n(&mut self, x: f32, y: f32, ch: char, color: [u8; 3]) {
        self.put(self.nx(x), self.ny(y), ch, color);
    }

    fn line_n(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, ch: char, color: [u8; 3]) {
        self.line(self.nx(x0), self.ny(y0), self.nx(x1), self.ny(y1), ch, color);
    }

    fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, ch: char, color: [u8; 3]) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            self.put(x0, y0, ch, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice_error = 2 * error;
            if twice_error >= dy {
                error += dy;
                x0 += sx;
            }
            if twice_error <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn polygon_n(&mut self, points: &[(f32, f32)], ch: char, color: [u8; 3]) {
        if points.len() < 3 {
            return;
        }
        let pixels: Vec<(i32, i32)> = points
            .iter()
            .map(|(x, y)| (self.nx(*x), self.ny(*y)))
            .collect();
        let min_x = pixels.iter().map(|p| p.0).min().unwrap_or(0).max(0);
        let max_x = pixels.iter().map(|p| p.0).max().unwrap_or(0).min(self.width as i32 - 1);
        let min_y = pixels.iter().map(|p| p.1).min().unwrap_or(0).max(0);
        let max_y = pixels.iter().map(|p| p.1).max().unwrap_or(0).min(self.height as i32 - 1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if point_in_polygon(x as f32 + 0.5, y as f32 + 0.5, &pixels) {
                    self.put(x, y, ch, color);
                }
            }
        }
    }
}

fn point_in_polygon(x: f32, y: f32, points: &[(i32, i32)]) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;

    for i in 0..points.len() {
        let (xi, yi) = (points[i].0 as f32, points[i].1 as f32);
        let (xj, yj) = (points[j].0 as f32, points[j].1 as f32);
        if (yi > y) != (yj > y) {
            let denominator = yj - yi;
            let intersection_x = xi + (y - yi) * (xj - xi) / denominator;
            if x < intersection_x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

fn mix_color(a: [u8; 3], b: [u8; 3], amount: f32) -> [u8; 3] {
    let amount = amount.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * amount) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * amount) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * amount) as u8,
    ]
}
