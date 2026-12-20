use crate::engine::{Animation, Cell, Frame, Glow, Interaction};
use rand::Rng;

const SKY_TOP: [u8; 3] = [5, 11, 23];
const SKY_HORIZON: [u8; 3] = [18, 31, 48];
const GLASS: [u8; 3] = [23, 39, 58];
const TEXT: [u8; 3] = [154, 183, 207];
const WARM: [u8; 3] = [255, 190, 122];

#[derive(Clone, Copy, PartialEq, Eq)]
enum BuildingPhase {
    Idle,
    Flash,
    Collapse,
    Resting,
    Rebuilding,
}

struct Building {
    x: usize,
    top: usize,
    width: usize,
    base: usize,
    seed: u32,
    style: u8,
    /// 0 = far skyline, 1 = middle distance, 2 = foreground.
    layer: u8,
    depth: f32,
    phase: BuildingPhase,
    timer: f32,
}

struct Debris {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    size: usize,
    glyph: char,
    color: [u8; 3],
    spin: f32,
}

struct DustParticle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    glyph: char,
    color: [u8; 3],
}

struct Blast {
    x: f32,
    y: f32,
    age: f32,
    seed: u32,
}

struct RainDrop {
    x: f32,
    y: f32,
    speed: f32,
    length: u8,
    slant: f32,
    brightness: u8,
    depth: u8,
}

struct PendingExplosion {
    index: usize,
    delay: f32,
}

pub struct Cityfall {
    width: usize,
    height: usize,
    time: f32,
    backdrop: Frame,
    buildings: Vec<Building>,
    rain: Vec<RainDrop>,
    pending_explosions: Vec<PendingExplosion>,
    debris: Vec<Debris>,
    dust: Vec<DustParticle>,
    blasts: Vec<Blast>,
    glows: Vec<Glow>,
    cursor: Option<[f32; 2]>,
    hovered_building: Option<usize>,
    screen_flash: f32,
    shake_age: f32,
    shake_strength: f32,
    shake_offset: [f32; 2],
    total_impacts: u32,
}

impl Cityfall {
    pub fn new() -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            time: 0.0,
            backdrop: Vec::new(),
            buildings: Vec::new(),
            rain: Vec::new(),
            pending_explosions: Vec::new(),
            debris: Vec::new(),
            dust: Vec::new(),
            blasts: Vec::new(),
            glows: Vec::with_capacity(36),
            cursor: None,
            hovered_building: None,
            screen_flash: 0.0,
            shake_age: 10.0,
            shake_strength: 0.0,
            shake_offset: [0.0, 0.0],
            total_impacts: 0,
        };
        this.resize(80, 40);
        this
    }

    fn hash(seed: u32, x: u32, y: u32) -> u32 {
        let mut value = seed ^ x.wrapping_mul(0x9E37_79B9) ^ y.wrapping_mul(0x85EB_CA6B);
        value ^= value >> 16;
        value = value.wrapping_mul(0x7FEB_352D);
        value ^= value >> 15;
        value = value.wrapping_mul(0x846C_A68B);
        value ^ (value >> 16)
    }

    fn put(frame: &mut Frame, x: isize, y: isize, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    fn blend(a: [u8; 3], b: [u8; 3], amount: f32) -> [u8; 3] {
        let t = amount.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn scale(color: [u8; 3], amount: f32) -> [u8; 3] {
        [
            (color[0] as f32 * amount).clamp(0.0, 255.0) as u8,
            (color[1] as f32 * amount).clamp(0.0, 255.0) as u8,
            (color[2] as f32 * amount).clamp(0.0, 255.0) as u8,
        ]
    }

    fn line_h(frame: &mut Frame, x0: usize, x1: usize, y: usize, glyph: char, color: [u8; 3]) {
        for x in x0..=x1.min(frame.first().map_or(0, |row| row.len()).saturating_sub(1)) {
            Self::put(frame, x as isize, y as isize, glyph, color);
        }
    }

    fn line_v(frame: &mut Frame, x: usize, y0: usize, y1: usize, glyph: char, color: [u8; 3]) {
        for y in y0..=y1.min(frame.len().saturating_sub(1)) {
            Self::put(frame, x as isize, y as isize, glyph, color);
        }
    }

    fn text(frame: &mut Frame, x: usize, y: usize, value: &str, color: [u8; 3]) {
        for (index, character) in value.chars().enumerate() {
            Self::put(frame, (x + index) as isize, y as isize, character, color);
        }
    }

    fn build_backdrop(width: usize, height: usize) -> Frame {
        let mut frame = vec![vec![None; width]; height];
        let w = width as f32;
        let h = height as f32;

        // A low-contrast night gradient, brighter near the distant horizon.
        for y in 0..height {
            let vertical = y as f32 / height.max(1) as f32;
            let horizon = ((vertical - 0.64) / 0.36).clamp(0.0, 1.0);
            let row_color = Self::blend(SKY_TOP, SKY_HORIZON, horizon * 0.92);
            for x in 0..width {
                let edge = (x as f32 / w.max(1.0) - 0.5).abs() * 2.0;
                let color = Self::scale(row_color, 1.0 - edge * 0.19);
                Self::put(&mut frame, x as isize, y as isize, ' ', color);
            }
        }

        // Sparse distant stars and aircraft beacons, placed deterministically.
        let star_count = (width * height / 78).clamp(24, 180);
        for i in 0..star_count {
            let seed = Self::hash(0x51A7_2026, i as u32, 13);
            let x = (seed as usize) % width.max(1);
            let star_height = (height.max(1) * 46 / 100).max(1);
            let y = ((seed.rotate_left(11) as usize) % star_height).min(height.saturating_sub(1));
            let twinkle = 62 + (seed % 92) as u8;
            Self::put(&mut frame, x as isize, y as isize, if i % 7 == 0 { '+' } else { '.' }, [twinkle / 2, twinkle, twinkle.saturating_add(18)]);
        }

        // Distant city layer: thin, low-contrast towers behind the clickable skyline.
        let count = (width / 5).clamp(14, 34);
        for i in 0..count {
            let seed = Self::hash(0xD157_AA7A, i as u32, 91);
            let bw = (3 + seed as usize % (width / 19 + 3).max(4)).clamp(3, 10);
            let x = (seed.rotate_left(7) as usize) % width.max(1);
            let base = (h * 0.705) as usize;
            let bh = (h * (0.13 + (seed % 24) as f32 / 100.0)).max(4.0) as usize;
            let top = base.saturating_sub(bh);
            for yy in top..base {
                for xx in x..(x + bw).min(width) {
                    let edge = xx == x || xx + 1 == x + bw;
                    let wall = if edge { [18, 31, 47] } else { [10, 19, 32] };
                    Self::put(&mut frame, xx as isize, yy as isize, if edge { '|' } else { ' ' }, wall);
                    if (yy - top) % 3 == 1 && (xx - x) % 2 == 1 {
                        let lit = Self::hash(seed, xx as u32, yy as u32) % 11 == 0;
                        if lit {
                            let win = if seed % 4 == 0 { [113, 143, 166] } else { [139, 143, 134] };
                            Self::put(&mut frame, xx as isize, yy as isize, '.', win);
                        }
                    }
                }
            }
            if seed % 5 == 0 && top > 1 {
                Self::line_v(&mut frame, x + bw / 2, top.saturating_sub(3), top, '|', [24, 43, 61]);
            }
        }

        // A hazy belt of reflected city light at the horizon.
        let haze_y = (h * 0.775) as usize;
        if haze_y < height {
            for x in 0..width {
                let n = Self::hash(0xB1A2_E5, x as u32, haze_y as u32) % 7;
                if n == 0 {
                    Self::put(&mut frame, x as isize, haze_y as isize, '.', [35, 57, 78]);
                }
            }
        }

        frame
    }

    fn make_buildings(width: usize, height: usize) -> Vec<Building> {
        let mut buildings = Vec::with_capacity(24);
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let max_base = height.saturating_sub(4).max(1) as f32;

        // Far layer: narrow, low-contrast towers sitting closer to the horizon.
        // Their smaller footprint and higher base line establish depth immediately.
        let far_centers = [0.035_f32, 0.135, 0.245, 0.355, 0.465, 0.575, 0.685, 0.795, 0.905, 0.975];
        for (index, center) in far_centers.iter().enumerate() {
            let seed = Self::hash(0xFA12_2026, index as u32, (width + height) as u32);
            let bw = (w * (0.045 + (seed % 35) as f32 / 1000.0)).clamp(3.0, 7.0) as usize;
            let jitter = ((seed.rotate_left(9) % 9) as f32 - 4.0) * 0.45;
            let x_center = (w * center + jitter).clamp(0.0, (w - 1.0).max(0.0)) as usize;
            let x = x_center.saturating_sub(bw / 2).min(width.saturating_sub(bw));
            let base = (h * (0.695 + (seed % 36) as f32 / 1000.0)).min(max_base) as usize;
            let bh = (h * (0.14 + (seed.rotate_left(5) % 12) as f32 / 100.0)).max(4.0) as usize;
            let top = base.saturating_sub(bh).max(2);
            buildings.push(Building {
                x,
                top,
                width: bw.min(width.saturating_sub(x)).max(1),
                base,
                seed,
                style: (seed % 4) as u8,
                layer: 0,
                depth: 0.55,
                phase: BuildingPhase::Idle,
                timer: 0.0,
            });
        }

        // Mid layer: the primary skyline. These are medium-sized and overlap
        // the far towers, but still leave clear silhouettes between buildings.
        let mid_centers = [0.075_f32, 0.19, 0.315, 0.445, 0.575, 0.705, 0.835, 0.95];
        for (index, center) in mid_centers.iter().enumerate() {
            let seed = Self::hash(0xC17F_A11, index as u32, (width + height) as u32);
            let bw = (w * (0.075 + (seed % 35) as f32 / 1000.0)).clamp(5.0, 12.0) as usize;
            let jitter = ((seed.rotate_left(7) % 7) as f32 - 3.0) * 0.38;
            let x_center = (w * center + jitter).clamp(0.0, (w - 1.0).max(0.0)) as usize;
            let x = x_center.saturating_sub(bw / 2).min(width.saturating_sub(bw));
            let base = (h * (0.755 + (seed % 30) as f32 / 1000.0)).min(max_base) as usize;
            let bh = (h * (0.25 + (seed.rotate_left(11) % 18) as f32 / 100.0)).clamp(6.0, (h * 0.52).max(6.0)) as usize;
            let top = base.saturating_sub(bh).max(2);
            buildings.push(Building {
                x,
                top,
                width: bw.min(width.saturating_sub(x)).max(1),
                base,
                seed,
                style: (index % 4) as u8,
                layer: 1,
                depth: 0.78,
                phase: BuildingPhase::Idle,
                timer: 0.0,
            });
        }

        // Near layer: a handful of broad towers closer to the viewer. They sit
        // lower in the window, have brighter edges and cast the largest debris.
        let near_centers = [0.12_f32, 0.315, 0.515, 0.72, 0.91];
        for (index, center) in near_centers.iter().enumerate() {
            let seed = Self::hash(0xB17D_1A6, index as u32, (width + height) as u32);
            let bw = (w * (0.105 + (seed % 36) as f32 / 1000.0)).clamp(7.0, 17.0) as usize;
            let jitter = ((seed.rotate_left(13) % 7) as f32 - 3.0) * 0.34;
            let x_center = (w * center + jitter).clamp(0.0, (w - 1.0).max(0.0)) as usize;
            let x = x_center.saturating_sub(bw / 2).min(width.saturating_sub(bw));
            let base = (h * (0.815 + (seed % 25) as f32 / 1000.0)).min(max_base) as usize;
            let bh = (h * (0.36 + (seed.rotate_left(3) % 22) as f32 / 100.0)).clamp(8.0, (h * 0.66).max(8.0)) as usize;
            let top = base.saturating_sub(bh).max(2);
            buildings.push(Building {
                x,
                top,
                width: bw.min(width.saturating_sub(x)).max(1),
                base,
                seed,
                style: ((index + 1) % 4) as u8,
                layer: 2,
                depth: 1.0,
                phase: BuildingPhase::Idle,
                timer: 0.0,
            });
        }

        buildings
    }

    fn make_rain(width: usize, height: usize) -> Vec<RainDrop> {
        let mut rng = rand::rng();
        let left = width as f32 * 0.04;
        let right = width as f32 * 0.96;
        let top = height as f32 * 0.06;
        let bottom = height as f32 * 0.87;
        let count = (width.saturating_mul(height) / 18).clamp(100, 420);
        (0..count)
            .map(|_| RainDrop {
                x: rng.random_range(left..right.max(left + 1.0)),
                y: rng.random_range(top..bottom.max(top + 1.0)),
                speed: rng.random_range(10.0..27.0),
                length: rng.random_range(1..=3),
                slant: rng.random_range(-0.18..0.34),
                brightness: rng.random_range(35..105),
                depth: rng.random_range(0..3),
            })
            .collect()
    }

    fn update_rain(&mut self, dt: f32) {
        let mut rng = rand::rng();
        let left = self.width as f32 * 0.04;
        let right = self.width as f32 * 0.96;
        let top = self.height as f32 * 0.06;
        let bottom = self.height as f32 * 0.87;
        for drop in &mut self.rain {
            drop.y += drop.speed * dt;
            drop.x += drop.slant * drop.speed * dt;
            if drop.y > bottom || drop.x < left - 1.0 || drop.x > right + 1.0 {
                drop.x = rng.random_range(left..right.max(left + 1.0));
                drop.y = rng.random_range((top - 4.0).max(0.0)..top.max(1.0));
                drop.speed = rng.random_range(10.0..27.0);
                drop.length = rng.random_range(1..=3);
                drop.slant = rng.random_range(-0.18..0.34);
                drop.brightness = rng.random_range(35..105);
                drop.depth = rng.random_range(0..3);
            }
        }
    }

    fn draw_rain(frame: &mut Frame, rain: &[RainDrop]) {
        let height = frame.len();
        let width = frame.first().map_or(0, |row| row.len());
        let left = (width as f32 * 0.04) as usize;
        let right = (width as f32 * 0.96) as usize;
        let top = (height as f32 * 0.06) as usize;
        let bottom = (height as f32 * 0.87) as usize;
        for drop in rain {
            let x = drop.x.round() as isize;
            let y = drop.y.round() as isize;
            let brightness = drop.brightness;
            let color = match drop.depth {
                0 => [brightness / 3, brightness / 2, brightness],
                1 => [brightness / 2, brightness * 2 / 3, brightness.saturating_add(12)],
                _ => [brightness * 2 / 3, brightness.saturating_add(8), brightness.saturating_add(20)],
            };
            for length in 0..drop.length {
                let xx = x + (drop.slant * length as f32).round() as isize;
                let yy = y - length as isize;
                if xx >= left as isize && xx <= right as isize && yy >= top as isize && yy <= bottom as isize {
                    let glyph = if drop.slant.abs() > 0.15 { '/' } else { '|' };
                    Self::put(frame, xx, yy, glyph, if length == 0 { color } else { Self::scale(color, 0.68) });
                }
            }
        }
    }

    fn draw_building(frame: &mut Frame, building: &Building, hover: bool, rebuild: f32) {
        let (color, normal_edge, window_dim, window_warm) = match building.layer {
            0 => ([13, 24, 38], [31, 49, 68], [48, 73, 94], [115, 105, 88]),
            1 => ([23, 38, 55], [53, 76, 98], [75, 105, 132], [166, 143, 111]),
            _ => ([34, 49, 65], [77, 103, 126], [111, 139, 162], [202, 169, 125]),
        };
        let edge = if hover { [174, 222, 245] } else { normal_edge };
        let h = building.base.saturating_sub(building.top).max(1);
        let rebuild = rebuild.clamp(0.0, 1.0);

        for local_y in 0..h {
            let y = building.top + local_y;
            let vertical_progress = (local_y + 1) as f32 / h as f32;
            if rebuild > 0.0 && vertical_progress < 1.0 - rebuild {
                continue;
            }
            for local_x in 0..building.width {
                let x = building.x + local_x;
                let is_edge = local_x == 0 || local_x + 1 == building.width;
                let is_roof = local_y == 0;
                let floor_line = local_y % 4 == 0 && local_y > 0;
                let window_cell = local_y % 3 == 1 && local_x % 2 == 1;
                let lit = Self::hash(building.seed, local_x as u32, local_y as u32) % 7 <= 2;

                let mut cell_color = if is_edge || is_roof { edge } else { color };
                if floor_line {
                    cell_color = [35, 52, 70];
                }
                let mut glyph = if is_edge { '|' } else if floor_line { '-' } else { ' ' };

                if window_cell && lit && !is_edge && !floor_line {
                    let warm = Self::hash(building.seed ^ 0xA11CE, local_x as u32, local_y as u32) % 5 == 0;
                    glyph = if local_x % 4 == 1 { ':' } else { '.' };
                    cell_color = if warm { window_warm } else { window_dim };
                    if hover {
                        cell_color = Self::blend(cell_color, [198, 228, 245], 0.22);
                    }
                }

                if rebuild > 0.0 {
                    let construction = [112, 160, 181];
                    cell_color = Self::blend(cell_color, construction, (1.0 - rebuild) * 0.62);
                    if local_x % 3 == 0 || local_y % 4 == 0 {
                        glyph = '+';
                    }
                }

                Self::put(frame, x as isize, y as isize, glyph, cell_color);
            }
        }

        // Different rooflines keep the skyline from feeling procedurally cloned.
        let mid = building.x + building.width / 2;
        match building.style {
            0 => {
                if building.top > 2 {
                    Self::line_v(frame, mid, building.top.saturating_sub(3), building.top, '|', edge);
                }
            }
            1 => {
                if building.width >= 5 {
                    Self::put(frame, building.x as isize, building.top as isize, '/', edge);
                    Self::put(frame, (building.x + building.width - 1) as isize, building.top as isize, '\\', edge);
                }
            }
            2 => {
                for x in building.x + 1..building.x + building.width.saturating_sub(1) {
                    if (x + building.seed as usize) % 3 == 0 {
                        Self::put(frame, x as isize, building.top as isize, '#', edge);
                    }
                }
                if building.top > 4 {
                    Self::line_v(frame, mid, building.top.saturating_sub(5), building.top, '|', edge);
                }
            }
            _ => {
                Self::line_h(frame, building.x, building.x + building.width.saturating_sub(1), building.top, '=', edge);
                if building.top > 1 {
                    Self::line_v(frame, mid, building.top.saturating_sub(2), building.top, '|', edge);
                }
            }
        }

        if rebuild > 0.0 && rebuild < 0.78 {
            // Faint scaffolding appears around the growing structure.
            let scaffold = [80, 125, 150];
            Self::line_v(frame, building.x.saturating_sub(1), building.top, building.base, ':', scaffold);
            Self::line_v(frame, building.x + building.width, building.top, building.base, ':', scaffold);
            for y in (building.top..building.base).step_by(4) {
                Self::line_h(frame, building.x.saturating_sub(1), building.x + building.width, y, '-', scaffold);
            }
        }
    }

    fn draw_distant_glow(frame: &mut Frame, width: usize, height: usize) {
        let horizon = (height as f32 * 0.72) as usize;
        for offset in 0..5 {
            let y = horizon + offset;
            if y >= height { break; }
            for x in 0..width {
                if (x + offset * 3) % 5 == 0 {
                    Self::put(frame, x as isize, y as isize, '.', [22 + offset as u8 * 2, 39 + offset as u8 * 3, 58 + offset as u8 * 4]);
                }
            }
        }
    }

    fn draw_window_and_office(frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, |row| row.len());
        if width < 8 || height < 8 { return; }

        let left = (width as f32 * 0.035) as usize;
        let right = (width as f32 * 0.965) as usize;
        let top = (height as f32 * 0.055) as usize;
        let bottom = (height as f32 * 0.875) as usize;
        let frame_color = [19, 31, 47];
        let edge_light = [48, 68, 87];

        // Floor-to-ceiling glazing with broad vertical mullions.
        Self::line_h(frame, left, right, top, '=', frame_color);
        Self::line_h(frame, left, right, bottom, '=', frame_color);
        Self::line_v(frame, left, top, bottom, '|', edge_light);
        Self::line_v(frame, right, top, bottom, '|', edge_light);
        for fraction in [0.255_f32, 0.50, 0.745] {
            let x = (width as f32 * fraction) as usize;
            Self::line_v(frame, x, top, bottom, '|', frame_color);
            Self::line_v(frame, x + 1, top, bottom, ':', [30, 45, 61]);
        }
        let crossbar = (height as f32 * 0.47) as usize;
        Self::line_h(frame, left, right, crossbar, '-', [16, 29, 45]);
        Self::line_h(frame, left, right, crossbar + 1, '-', [27, 42, 59]);

        // Cool glass reflections. They stay very faint until a flash lights the room.
        for step in 0..(width / 5).max(2) {
            let x = left + 3 + step * 5;
            let y = top + 2 + (step * 3 % (height / 5).max(1));
            if x < right.saturating_sub(2) && y < crossbar.saturating_sub(1) {
                Self::put(frame, x as isize, y as isize, '/', [25, 42, 59]);
            }
        }

        // Office ceiling and side returns frame the view without stealing it.
        Self::line_h(frame, 0, width - 1, 0, '=', [10, 16, 26]);
        Self::line_h(frame, 0, width - 1, 1, '-', [14, 23, 35]);
        Self::line_v(frame, 0, 0, bottom, '|', [11, 19, 30]);
        Self::line_v(frame, width - 1, 0, bottom, '|', [11, 19, 30]);

        // A dark floor, with a few stretched reflections from the skyline.
        let floor_start = bottom.saturating_add(1).min(height - 1);
        for y in floor_start..height {
            let t = (y - floor_start) as f32 / (height - floor_start).max(1) as f32;
            let shade = [
                (8.0 + t * 5.0) as u8,
                (14.0 + t * 7.0) as u8,
                (23.0 + t * 11.0) as u8,
            ];
            for x in 0..width {
                Self::put(frame, x as isize, y as isize, ' ', shade);
            }
        }
        let floor_line = floor_start + 1;
        if floor_line < height {
            Self::line_h(frame, 0, width - 1, floor_line, '-', [23, 35, 50]);
        }
        for x in (width / 9..width).step_by((width / 13).max(3)) {
            let end = (x + width / 10).min(width - 1);
            Self::line_h(frame, x, end, (height as f32 * 0.94) as usize, '.', [24, 43, 60]);
        }

        // Minimal office furniture: a chair on the left and a heavy desk to the right.
        let chair_x = (width as f32 * 0.075) as usize;
        let chair_y = (height as f32 * 0.82) as usize;
        let chair = [17, 26, 38];
        Self::line_v(frame, chair_x, chair_y.saturating_sub(5), chair_y + 1, '|', chair);
        Self::line_h(frame, chair_x, chair_x + (width / 18).max(3), chair_y.saturating_sub(5), '_', chair);
        Self::line_h(frame, chair_x, chair_x + (width / 16).max(4), chair_y, '=', chair);
        Self::line_v(frame, chair_x + 2, chair_y + 1, (height - 2).min(chair_y + 5), '|', chair);
        Self::line_v(frame, chair_x + (width / 18).max(3), chair_y + 1, (height - 2).min(chair_y + 5), '|', chair);

        let desk_left = (width as f32 * 0.755) as usize;
        let desk_top = (height as f32 * 0.835) as usize;
        Self::line_h(frame, desk_left, width.saturating_sub(2), desk_top, '=', [27, 39, 54]);
        Self::line_h(frame, desk_left + 2, width.saturating_sub(3), desk_top + 1, '_', [14, 24, 37]);
        Self::line_v(frame, desk_left + 3, desk_top + 1, height.saturating_sub(2), '|', [12, 20, 32]);
        Self::line_v(frame, width.saturating_sub(4), desk_top + 1, height.saturating_sub(2), '|', [12, 20, 32]);

        // Small, dim monitor silhouette on the desk.
        let monitor_x = desk_left + 5;
        let monitor_y = desk_top.saturating_sub(7);
        Self::line_h(frame, monitor_x, (monitor_x + width / 9).min(width - 1), monitor_y, '-', [24, 42, 58]);
        Self::line_v(frame, monitor_x, monitor_y, desk_top.saturating_sub(2), '|', [24, 42, 58]);
        Self::line_v(frame, (monitor_x + width / 9).min(width - 1), monitor_y, desk_top.saturating_sub(2), '|', [24, 42, 58]);
    }

    fn draw_target_brackets(frame: &mut Frame, building: &Building, width: usize, height: usize) {
        let accent = [145, 211, 239];
        let x0 = building.x.saturating_sub(2);
        let x1 = (building.x + building.width + 1).min(width.saturating_sub(1));
        let y0 = building.top.saturating_sub(1);
        let y1 = building.base.min(height.saturating_sub(1));
        let arm = (building.width / 4).clamp(2, 5);
        for (x, y, sx, sy) in [(x0, y0, 1_isize, 1_isize), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)] {
            for i in 0..arm {
                Self::put(frame, x as isize + sx * i as isize, y as isize, '-', accent);
                Self::put(frame, x as isize, y as isize + sy * i as isize, '|', accent);
            }
        }
    }

    fn spawn_explosion(&mut self, index: usize, impact: [f32; 2], allow_chain: bool) {
        if index >= self.buildings.len() || self.buildings[index].phase != BuildingPhase::Idle {
            return;
        }

        let (x, y, base_x, base_y, bw, bh, seed, depth, layer) = {
            let building = &self.buildings[index];
            if building.phase != BuildingPhase::Idle {
                return;
            }
            (
                impact[0].clamp(building.x as f32, (building.x + building.width.saturating_sub(1)) as f32),
                impact[1].clamp(building.top as f32, building.base as f32),
                building.x as f32,
                building.top as f32,
                building.width,
                building.base.saturating_sub(building.top),
                building.seed,
                building.depth,
                building.layer,
            )
        };
        self.buildings[index].phase = BuildingPhase::Flash;
        self.buildings[index].timer = 0.0;
        self.total_impacts = self.total_impacts.saturating_add(1);

        self.blasts.push(Blast { x, y, age: 0.0, seed });
        self.screen_flash = if allow_chain { 1.42 } else { 1.18 };
        self.shake_age = 0.0;
        self.shake_strength = (30.0 + depth * 17.0 + bw as f32 * 0.48).clamp(34.0, 58.0);

        let mut rng = rand::rng();
        // Break the facade into many independently moving pieces. Velocity is
        // biased away from the actual cursor impact point, not the tower centre.
        let fragment_count = ((bw * bh) / 2).clamp(55, 190);
        for _ in 0..fragment_count {
            let fx = base_x + rng.random_range(0.0..bw.max(1) as f32);
            let fy = base_y + rng.random_range(0.0..bh.max(1) as f32);
            let dx = fx - x;
            let dy = fy - y;
            let distance = (dx * dx + dy * dy).sqrt().max(1.0);
            let speed = rng.random_range(7.0..(16.0 + depth * 10.0));
            let radial_x = dx / distance * speed;
            let radial_y = dy / distance * speed;
            let material = match rng.random_range(0..6_u32) {
                0 => [111, 128, 143],
                1 => [72, 91, 109],
                2 => [48, 67, 87],
                _ => [31, 52, 72],
            };
            self.debris.push(Debris {
                x: fx,
                y: fy,
                vx: radial_x + rng.random_range(-5.0..5.0),
                vy: radial_y - rng.random_range(3.0..11.0),
                life: rng.random_range(1.5..3.0),
                max_life: 3.0,
                size: if layer == 2 { rng.random_range(1..=3) } else { rng.random_range(1..=2) },
                glyph: ['#', '=', '/', '\\', '+', '*'][rng.random_range(0..6)],
                color: material,
                spin: rng.random_range(-7.0..7.0),
            });
        }

        // Hot fragments and dust expand from the cursor point like a pressure wave.
        let dust_count = (bw * 5).clamp(65, 155);
        for _ in 0..dust_count {
            let spark = rng.random_range(0..3_u32) == 0;
            let angle = rng.random_range(0.0..std::f32::consts::TAU);
            let speed = rng.random_range(4.0..(18.0 + depth * 11.0));
            self.dust.push(DustParticle {
                x: x + rng.random_range(-(bw as f32)..bw as f32) * 0.24,
                y: y + rng.random_range(-(bh as f32)..bh as f32) * 0.22,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - rng.random_range(0.0..7.0),
                life: rng.random_range(0.9..3.1),
                max_life: 3.1,
                glyph: if spark { '*' } else { ['.', ',', ':', '+'][rng.random_range(0..4)] },
                color: if spark { [255, 218, 164] } else { [105, 124, 142] },
            });
        }

        // Occasionally one impact jumps to nearby towers. The follow-up blasts
        // have independent flashes and shake, but cannot recursively chain.
        if allow_chain && rng.random_range(0..4_u32) == 0 {
            let mut candidates: Vec<usize> = (0..self.buildings.len())
                .filter(|&candidate| {
                    candidate != index
                        && self.buildings[candidate].phase == BuildingPhase::Idle
                        && !self.pending_explosions.iter().any(|pending| pending.index == candidate)
                })
                .collect();
            if !candidates.is_empty() {
                let extra_count = if candidates.len() > 1 && rng.random_range(0..3_u32) == 0 { 2 } else { 1 };
                for order in 0..extra_count.min(candidates.len()) {
                    let chosen = rng.random_range(0..candidates.len());
                    let target = candidates.swap_remove(chosen);
                    self.pending_explosions.push(PendingExplosion {
                        index: target,
                        delay: 0.22 + order as f32 * rng.random_range(0.18..0.34),
                    });
                }
            }
        }
    }

    fn update_effects(&mut self, dt: f32) {
        let mut triggered = Vec::new();
        for pending in &mut self.pending_explosions {
            pending.delay -= dt;
            if pending.delay <= 0.0 {
                triggered.push(pending.index);
            }
        }
        self.pending_explosions.retain(|pending| pending.delay > 0.0);
        let mut chain_impacts = Vec::new();
        let mut rng = rand::rng();
        for index in triggered {
            if let Some(building) = self.buildings.get(index) {
                let impact = [
                    rng.random_range(building.x as f32..(building.x + building.width).max(building.x + 1) as f32),
                    rng.random_range(building.top as f32..building.base.max(building.top + 1) as f32),
                ];
                chain_impacts.push((index, impact));
            }
        }
        for (index, impact) in chain_impacts {
            self.spawn_explosion(index, impact, false);
        }

        for building in &mut self.buildings {
            if building.phase == BuildingPhase::Idle { continue; }
            building.timer += dt;
            match building.phase {
                BuildingPhase::Idle => {}
                BuildingPhase::Flash if building.timer >= 0.16 => {
                    building.phase = BuildingPhase::Collapse;
                    building.timer = 0.0;
                }
                BuildingPhase::Collapse if building.timer >= 1.55 => {
                    building.phase = BuildingPhase::Resting;
                    building.timer = 0.0;
                }
                BuildingPhase::Resting if building.timer >= 3.25 => {
                    building.phase = BuildingPhase::Rebuilding;
                    building.timer = 0.0;
                }
                BuildingPhase::Rebuilding if building.timer >= 2.55 => {
                    building.phase = BuildingPhase::Idle;
                    building.timer = 0.0;
                }
                _ => {}
            }
        }

        for fragment in &mut self.debris {
            fragment.x += fragment.vx * dt;
            fragment.y += fragment.vy * dt;
            fragment.vy += 26.0 * dt;
            fragment.vx *= (1.0 - dt * 0.22).max(0.0);
            fragment.life -= dt;
        }
        self.debris.retain(|fragment| fragment.life > 0.0);

        for particle in &mut self.dust {
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
            particle.vy += 5.5 * dt;
            particle.vx *= (1.0 - dt * 0.34).max(0.0);
            particle.life -= dt;
        }
        self.dust.retain(|particle| particle.life > 0.0);

        for blast in &mut self.blasts {
            blast.age += dt;
        }
        self.blasts.retain(|blast| blast.age < 1.1);

        self.screen_flash = (self.screen_flash - dt * 8.6).max(0.0);
        self.shake_age += dt;
        let shake_fade = (1.0 - self.shake_age / 0.92).clamp(0.0, 1.0);
        let strength = self.shake_strength * shake_fade;
        let impact_rattle = (1.0 - self.shake_age / 0.24).clamp(0.0, 1.0);
        let rattle = 0.72 + impact_rattle * 0.68;
        self.shake_offset = [
            ((self.time * 91.0).sin() * 0.58 + (self.time * 57.0 + 1.2).cos() * 0.42) * strength * rattle,
            ((self.time * 73.0 + 0.7).sin() * 0.55 + (self.time * 119.0).cos() * 0.45) * strength * 0.82 * rattle,
        ];
    }

    fn draw_debris(&self, frame: &mut Frame) {
        for fragment in &self.debris {
            let fade = (fragment.life / fragment.max_life).clamp(0.0, 1.0);
            let color = Self::scale(fragment.color, 0.35 + fade * 0.72);
            let x = fragment.x.round() as isize;
            let y = fragment.y.round() as isize;
            let glyph = if fragment.spin.abs() > 2.0 {
                if fragment.spin > 0.0 { '/' } else { '\\' }
            } else {
                fragment.glyph
            };
            for dx in 0..fragment.size {
                Self::put(frame, x + dx as isize, y, if dx == 0 { glyph } else { '#' }, color);
            }
        }

        for particle in &self.dust {
            let fade = (particle.life / particle.max_life).clamp(0.0, 1.0);
            let mut color = Self::scale(particle.color, 0.18 + fade * 0.82);
            if particle.glyph == '*' { color = Self::blend(color, [255, 235, 205], fade * 0.5); }
            Self::put(frame, particle.x.round() as isize, particle.y.round() as isize, particle.glyph, color);
        }
    }

    fn draw_blasts(&self, frame: &mut Frame) {
        for blast in &self.blasts {
            let age = blast.age;
            let ring_radius = 2.0 + age * 31.0;
            let alpha = (1.0 - age / 1.1).clamp(0.0, 1.0);
            let steps = 58;
            for step in 0..steps {
                let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
                let wobble = 1.0 + ((blast.seed.wrapping_add(step as u32 * 13) % 11) as f32 - 5.0) * 0.018;
                let x = blast.x + angle.cos() * ring_radius * wobble;
                let y = blast.y + angle.sin() * ring_radius * 0.48 * wobble;
                let color = if age < 0.34 {
                    Self::blend([255, 248, 229], [255, 154, 82], age / 0.34)
                } else {
                    Self::scale([255, 105, 55], alpha * 0.76)
                };
                Self::put(frame, x.round() as isize, y.round() as isize, if step % 3 == 0 { 'o' } else { '.' }, color);
            }

            if age < 0.54 {
                let radius = (3.0 + age * 16.0).round() as isize;
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        let distance = ((dx * dx + dy * dy) as f32).sqrt();
                        if distance <= radius as f32 && (dx + dy + blast.seed as isize) % 2 == 0 {
                            let color = if distance < radius as f32 * 0.32 { [255, 250, 235] } else { [255, 179, 105] };
                            Self::put(frame, blast.x.round() as isize + dx, blast.y.round() as isize + dy, if distance < 2.0 { '*' } else { '+' }, color);
                        }
                    }
                }
            }
        }
    }

    fn rebuild_glows(&mut self) {
        self.glows.clear();
        for blast in &self.blasts {
            let fade = (1.0 - blast.age / 0.9).clamp(0.0, 1.0);
            if fade > 0.01 {
                self.glows.push(Glow {
                    x: blast.x,
                    y: blast.y,
                    radius: 5.5 + blast.age * 14.0,
                    color: [255, 224, 185],
                    intensity: fade * 2.5,
                });
                self.glows.push(Glow {
                    x: blast.x,
                    y: blast.y,
                    radius: 11.0 + blast.age * 18.0,
                    color: [255, 111, 58],
                    intensity: fade * 1.1,
                });
            }
        }

        for particle in self.dust.iter().filter(|particle| particle.glyph == '*').take(14) {
            let fade = (particle.life / particle.max_life).clamp(0.0, 1.0);
            self.glows.push(Glow {
                x: particle.x,
                y: particle.y,
                radius: 2.0,
                color: [255, 160, 88],
                intensity: fade * 0.42,
            });
        }

        if self.screen_flash > 0.02 {
            for blast in &self.blasts {
                self.glows.push(Glow {
                    x: blast.x,
                    y: blast.y,
                    radius: 30.0,
                    color: [255, 242, 222],
                    intensity: self.screen_flash * 0.7,
                });
            }
        }
    }

    fn apply_screen_flash(frame: &mut Frame, amount: f32) {
        if amount <= 0.001 { return; }
        let normalized = amount.clamp(0.0, 1.0);
        let strength = normalized * 0.99;
        let full_whiteout = amount > 0.62;
        for row in frame {
            for cell in row {
                if let Some(cell) = cell {
                    if full_whiteout {
                        // Solid block glyphs create a true full-viewport flash
                        // in the character renderer, not merely brighter text.
                        cell.character = '█';
                        cell.color = Self::blend([255, 255, 252], [255, 250, 239], (1.0 - normalized) * 0.12);
                    } else {
                        cell.color = Self::blend(cell.color, [255, 250, 239], strength);
                    }
                }
            }
        }
    }

    fn draw_status(&self, frame: &mut Frame) {
        let width = frame.first().map_or(0, |row| row.len());
        let height = frame.len();
        if width < 24 || height < 8 { return; }
        let color = [105, 142, 171];
        Self::text(frame, 3, 2, "NEXUS / CITYFALL", [137, 176, 202]);
        Self::text(frame, 3, 3, "NIGHT OFFICE // SKYLINE OBSERVATION", [65, 98, 125]);
        let footer = "CLICK A BUILDING TO TRIGGER THE LIGHTFALL";
        let x = width.saturating_sub(footer.len() + 4);
        Self::text(frame, x, height.saturating_sub(3), footer, color);
        let count = format!("IMPACTS {:03}", self.total_impacts % 1000);
        Self::text(frame, 3, height.saturating_sub(3), &count, [99, 132, 157]);

        if let Some(index) = self.hovered_building {
            let status = format!("TARGET {:02} // READY", index + 1);
            Self::text(frame, 3, 5, &status, [172, 212, 233]);
        } else if self.buildings.iter().any(|building| building.phase == BuildingPhase::Rebuilding) {
            Self::text(frame, 3, 5, "STRUCTURAL RECONSTRUCTION IN PROGRESS", [203, 160, 111]);
        } else {
            Self::text(frame, 3, 5, "SELECT A TOWER // WINDOW INTERFACE ONLINE", [69, 105, 132]);
        }
    }
}

impl Animation for Cityfall {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.backdrop = Self::build_backdrop(self.width, self.height);
        self.buildings = Self::make_buildings(self.width, self.height);
        self.rain = Self::make_rain(self.width, self.height);
        self.pending_explosions.clear();
        self.debris.clear();
        self.dust.clear();
        self.blasts.clear();
        self.glows.clear();
        self.cursor = None;
        self.hovered_building = None;
        self.screen_flash = 0.0;
        self.shake_age = 10.0;
        self.shake_strength = 0.0;
        self.shake_offset = [0.0, 0.0];
    }

    fn handle_interaction(&mut self, input: Interaction) {
        self.cursor = input.cursor;
        self.hovered_building = input.cursor.and_then(|[x, y]| {
            self.buildings.iter().enumerate().rev().find_map(|(index, building)| {
                let inside = x >= building.x as f32
                    && x < (building.x + building.width) as f32
                    && y >= building.top as f32
                    && y <= building.base as f32;
                (inside && building.phase == BuildingPhase::Idle).then_some(index)
            })
        });

        if input.primary_pressed {
            if let (Some(index), Some(cursor)) = (self.hovered_building, input.cursor) {
                // The blast starts exactly where the user clicked on the facade.
                self.spawn_explosion(index, cursor, true);
                self.hovered_building = None;
            }
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.06);
        self.time += dt;
        self.update_rain(dt);
        self.update_effects(dt);
        self.rebuild_glows();

        let mut frame = self.backdrop.clone();
        Self::draw_distant_glow(&mut frame, self.width, self.height);

        // The target skyline is rendered between the distant city and the room's glass frame.
        for (index, building) in self.buildings.iter().enumerate() {
            match building.phase {
                BuildingPhase::Idle | BuildingPhase::Flash => {
                    Self::draw_building(&mut frame, building, self.hovered_building == Some(index), 0.0);
                }
                BuildingPhase::Rebuilding => {
                    let progress = (building.timer / 2.55).clamp(0.0, 1.0);
                    Self::draw_building(&mut frame, building, false, progress);
                }
                BuildingPhase::Collapse | BuildingPhase::Resting => {}
            }
        }

        // Rain sits in front of the skyline but behind the window frame and room.
        Self::draw_rain(&mut frame, &self.rain);
        self.draw_debris(&mut frame);
        self.draw_blasts(&mut frame);
        Self::draw_window_and_office(&mut frame);

        if let Some(index) = self.hovered_building {
            if let Some(building) = self.buildings.get(index) {
                Self::draw_target_brackets(&mut frame, building, self.width, self.height);
            }
        }

        self.draw_status(&mut frame);
        Self::apply_screen_flash(&mut frame, self.screen_flash);
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn viewport_offset(&self) -> [f32; 2] {
        self.shake_offset
    }

    fn music_path_override(&self) -> Option<&'static str> {
        Some("assets/music/cityfall/cityfall.ogg")
    }
}
