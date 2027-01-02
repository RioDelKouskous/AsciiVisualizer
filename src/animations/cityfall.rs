use crate::engine::paint::{Paint, alpha, rgb};
use crate::engine::{Animation, Cell, Frame, Glow, Interaction};
use rand::Rng;

// The central foreground tower is deliberately used for the discovery. The
// previous index pointed to a middle-distance tower hidden behind a nearer
// building, so its signal was effectively obscured and its facade hard to hit.
const RETURNING_TOWER_INDEX: usize = 20;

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
    paint: Paint,
    aspect: f32,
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

    // The Light's clue: the returning tower has a rare chance to emit a short
    // anomalous window signal after each completed reconstruction. The event
    // can recur even after its Archive record has been recovered.
    returning_signal_timer: f32,
    returning_signal_elapsed: f32,
    cityfall_record_unlocked: bool,
    cityfall_record_unlock_request: bool,
    discovery_banner_timer: f32,

    // A cinematic, stylized citywide blast. The skyline is hidden for ten
    // seconds while the mushroom cloud expands, hangs in the rain, and fades.
    nuke_elapsed: Option<f32>,
    nuke_center: [f32; 2],
    // Buildings return through a slow visual dissolve after the cloud clears.
    city_reveal: f32,
}

impl Cityfall {
    pub fn new() -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            time: 0.0,
            paint: Paint::default(),
            aspect: 0.52,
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
            returning_signal_timer: 0.0,
            returning_signal_elapsed: 0.0,
            cityfall_record_unlocked: crate::settings::load().archive_cityfall_record_unlocked,
            cityfall_record_unlock_request: false,
            discovery_banner_timer: 0.0,
            nuke_elapsed: None,
            nuke_center: [40.0, 28.0],
            city_reveal: 1.0,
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

    fn text(frame: &mut Frame, x: usize, y: usize, value: &str, color: [u8; 3]) {
        for (index, character) in value.chars().enumerate() {
            Self::put(frame, (x + index) as isize, y as isize, character, color);
        }
    }

    fn paint_sky(&mut self) {
        let (w, h) = (self.width as f32, self.height as f32);
        let bands = [
            (0.00, [4, 7, 20]),
            (0.34, [14, 24, 58]),
            (0.58, [52, 44, 92]),
            (0.72, [150, 78, 92]),
            (0.80, [214, 128, 86]),
            (1.00, [40, 26, 40]),
        ];
        for pair in bands.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            self.paint.rect(0.0, h * a.0, w, h * (b.0 - a.0), rgb(a.1), rgb(b.1));
        }

        let round = |r: f32, aspect: f32| [r / aspect, r];
        let moon = [w * 0.80, h * 0.20];
        self.paint.ring(moon, round(h * 0.05, self.aspect), round(h * 0.20, self.aspect), alpha([160, 190, 255], 0.22), alpha([160, 190, 255], 0.0));
        self.paint.ring(moon, [0.0, 0.0], round(h * 0.052, self.aspect), rgb([240, 240, 226]), rgb([206, 214, 226]));

        for i in 0..150u32 {
            let seed = Self::hash(0x51A7, i, 13);
            let x = (seed % 1000) as f32 / 1000.0 * w;
            let y = (seed.rotate_left(11) % 1000) as f32 / 1000.0 * h * 0.45;
            let twinkle = 0.25 + 0.75 * ((self.time * 1.3 + i as f32).sin() * 0.5 + 0.5);
            self.paint.rect(x, y, 0.22, 0.22 * self.aspect, alpha([214, 228, 255], twinkle), alpha([214, 228, 255], twinkle));
        }

        // Two rows of distant towers, hazier the farther they are.
        for (layer, (color, reach, count)) in [([62, 52, 92], 0.20, 38u32), ([34, 32, 66], 0.14, 30)].into_iter().enumerate() {
            for i in 0..count {
                let seed = Self::hash(0xD157 + layer as u32, i, 91);
                let bw = w / count as f32 * (0.7 + (seed % 60) as f32 / 100.0);
                let x = i as f32 * w / count as f32;
                let base = h * (0.80 + layer as f32 * 0.035);
                let top = base - h * (0.06 + (seed.rotate_left(7) % 100) as f32 / 100.0 * reach);
                self.paint.rect(x, top, bw, h * 0.9 - top, rgb(color), rgb(Self::scale(color, 0.7)));
                for k in 0..10u32 {
                    let lit = Self::hash(seed, k, 5);
                    if lit % 3 == 0 {
                        let wx = x + (lit % 100) as f32 / 100.0 * (bw - 0.5);
                        let wy = top + 0.6 + (lit.rotate_left(9) % 100) as f32 / 100.0 * (base - top - 1.0);
                        self.paint.rect(wx, wy, 0.45, 0.3, alpha([255, 206, 140], 0.6), alpha([255, 206, 140], 0.6));
                    }
                }
            }
        }
    }

    fn paint_building(paint: &mut Paint, building: &Building, hover: bool, time: f32, opacity: f32) {
        // How much of the tower still stands, and how it tilts on the way down.
        let (standing, lean) = match building.phase {
            BuildingPhase::Idle | BuildingPhase::Flash => (1.0, 0.0),
            BuildingPhase::Collapse => {
                let k = (building.timer / 1.55).clamp(0.0, 1.0);
                let side = if building.seed % 2 == 0 { 1.0 } else { -1.0 };
                (1.0 - k * k, side * k * k * 3.5)
            }
            BuildingPhase::Resting => (0.0, 0.0),
            BuildingPhase::Rebuilding => ((building.timer / 2.55).clamp(0.0, 1.0), 0.0),
        };
        if standing <= 0.001 || opacity <= 0.005 {
            return;
        }
        let (dark, lit_side, edge) = match building.layer {
            0 => ([24, 28, 58], [46, 46, 82], [96, 86, 128]),
            1 => ([15, 20, 42], [34, 40, 70], [104, 108, 156]),
            _ => ([6, 9, 20], [22, 28, 48], [128, 148, 196]),
        };
        let fade = |c: [u8; 3]| alpha(c, opacity);
        let flash = building.phase == BuildingPhase::Flash;
        let (x, bw) = (building.x as f32, building.width as f32);
        let base = building.base as f32 + 1.0;
        let full = base - building.top as f32;
        let top = base - full * standing;
        // Horizontal drift grows toward the top while collapsing.
        let shift = |y: f32| lean * (base - y) / full.max(1.0);

        paint.quad(
            [[x + shift(top), top], [x + bw + shift(top), top], [x + bw, base], [x, base]],
            if flash {
                [rgb([255, 246, 224]); 4]
            } else {
                [fade(lit_side), fade(dark), fade(dark), fade(lit_side)]
            },
        );
        let rim = if hover { [196, 236, 255] } else { edge };
        let thick = if hover { 0.5 } else { 0.22 };
        paint.quad(
            [[x + shift(top), top], [x + thick + shift(top), top], [x + thick, base], [x, base]],
            [fade(rim), fade(rim), fade(dark), fade(dark)],
        );
        paint.rect(x + shift(top), top, bw, 0.18, fade(rim), fade(rim));

        // Roof furniture.
        if standing >= 1.0 {
            let mid = x + bw * 0.5;
            match building.style {
                0 | 2 => {
                    let mast = if building.style == 0 { 3.0 } else { 5.0 };
                    paint.rect(mid, top - mast, 0.25, mast, fade(edge), fade(edge));
                    let blink = if (time * 1.6 + building.seed as f32).sin() > 0.4 { 1.0 } else { 0.15 };
                    paint.ring([mid + 0.12, top - mast], [0.0, 0.0], [0.9, 0.45], alpha([255, 70, 60], blink * opacity), alpha([255, 70, 60], 0.0));
                }
                1 => paint.rect(x + bw * 0.25, top - 1.2, bw * 0.5, 1.2, fade(dark), fade(dark)),
                _ => {
                    paint.rect(x + bw * 0.15, top - 0.8, bw * 0.7, 0.8, fade(lit_side), fade(lit_side));
                    paint.rect(x + bw * 0.35, top - 2.0, bw * 0.3, 1.2, fade(dark), fade(dark));
                }
            }
        }

        // Windows, fixed to the floors so they sink with a collapsing tower.
        let floors = ((full - 1.5) / 1.6).floor().max(0.0) as u32;
        let columns = ((bw - 0.8) / 1.5).floor().max(1.0) as u32;
        let pitch = (bw - 0.8) / columns as f32;
        for floor in 0..floors {
            let y = top + 1.0 + floor as f32 * 1.6;
            if y + 0.8 > base {
                break;
            }
            for column in 0..columns {
                let seed = Self::hash(building.seed, column, floor);
                let wx = x + 0.6 + column as f32 * pitch + shift(y);
                let color = match seed % 9 {
                    0 | 1 => alpha([255, 198, 112], 0.92 * opacity),
                    2 => alpha([168, 214, 255], 0.85 * opacity),
                    3 => alpha([255, 228, 170], 0.55 * opacity),
                    _ => alpha([150, 170, 220], 0.07 * opacity),
                };
                paint.rect(wx, y, pitch * 0.58, 0.8, color, color);
            }
        }
    }

    /// The office we are watching from: glazing bars, floor, desk and chair.
    fn paint_office(&mut self) {
        let (w, h) = (self.width as f32, self.height as f32);
        let aspect = self.aspect;
        let sill = h * 0.875;
        let dark = rgb([3, 4, 9]);
        let edge = alpha([120, 140, 190], 0.35);

        // Floor, with the skyline's glow smeared across it.
        self.paint.rect(0.0, sill, w, h - sill, rgb([16, 14, 26]), rgb([2, 2, 5]));
        for i in 0..26u32 {
            let seed = Self::hash(0xF100, i, 3);
            let x = (seed % 1000) as f32 / 1000.0 * w;
            let color = if seed % 3 == 0 { [150, 190, 255] } else { [255, 170, 110] };
            self.paint.rect(x, sill + 0.4, 0.8 + (seed % 4) as f32 * 0.5, h * 0.07, alpha(color, 0.17), alpha(color, 0.0));
        }

        // Glass sheen.
        for (start, wide) in [(0.10, 0.07), (0.57, 0.04), (0.80, 0.10)] {
            self.paint.quad(
                [[w * (start + 0.12), 0.0], [w * (start + 0.12 + wide), 0.0], [w * (start + wide), sill], [w * start, sill]],
                [alpha([190, 210, 255], 0.07), alpha([190, 210, 255], 0.07), alpha([190, 210, 255], 0.0), alpha([190, 210, 255], 0.0)],
            );
        }

        // Frame and mullions.
        let bar = 0.9 / aspect;
        self.paint.rect(0.0, 0.0, w, h * 0.05, dark, dark);
        self.paint.rect(0.0, sill, w, 0.7, rgb([28, 30, 50]), dark);
        self.paint.rect(0.0, h * 0.05, w, 0.18, edge, edge);
        for fraction in [0.0_f32, 0.265, 0.735, 1.0] {
            let x = (w * fraction - bar * 0.5).clamp(0.0, w - bar);
            self.paint.rect(x, 0.0, bar, sill, dark, dark);
            self.paint.rect(x + bar, h * 0.05, 0.2, sill - h * 0.05, edge, alpha([255, 170, 120], 0.35));
        }

        // Chair on the left, desk and monitor on the right.
        let round = |r: f32| [r / aspect, r];
        let chair = [w * 0.105, h * 0.83];
        self.paint.ring([chair[0], chair[1]], [0.0, 0.0], [round(h * 0.055)[0], h * 0.085], dark, dark);
        self.paint.rect(chair[0] - h * 0.07 / aspect, h * 0.885, h * 0.14 / aspect, h * 0.022, dark, dark);
        self.paint.rect(chair[0] - bar * 0.5, h * 0.9, bar, h * 0.07, dark, dark);
        self.paint.rect(chair[0] - h * 0.06 / aspect, h * 0.968, h * 0.12 / aspect, h * 0.012, dark, dark);

        let desk = w * 0.70;
        self.paint.rect(desk, h * 0.875, w * 0.27, h * 0.022, rgb([9, 10, 18]), dark);
        self.paint.rect(desk, h * 0.873, w * 0.27, 0.15, edge, edge);
        for leg in [0.02_f32, 0.24] {
            self.paint.rect(desk + w * leg, h * 0.897, bar, h * 0.103, dark, dark);
        }
        let screen = w * 0.80;
        self.paint.rect(screen, h * 0.76, w * 0.085, h * 0.095, dark, dark);
        self.paint.rect(screen + 0.5, h * 0.77, w * 0.085 - 1.0, h * 0.075, alpha([70, 140, 190], 0.55), alpha([30, 60, 100], 0.55));
        self.paint.rect(screen + w * 0.040, h * 0.855, bar, h * 0.02, dark, dark);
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

    fn returning_signal_cell(building: &Building) -> (usize, usize) {
        // Place the anomalous light around the middle of the restored facade,
        // on a normal window row rather than on the roof or rebuilding edge.
        let x = building.x + (building.width / 2).clamp(1, building.width.saturating_sub(2).max(1));
        let building_height = building.base.saturating_sub(building.top).max(1);
        let y = building.top + (building_height * 56 / 100).clamp(1, building_height.saturating_sub(1).max(1));
        (x, y)
    }

    fn draw_returning_tower_marker(frame: &mut Frame, building: &Building, time: f32, rebuilding: bool) {
        // A subtle three-window anomaly identifies the correct foreground tower
        // without turning the discovery into an obvious UI waypoint.
        let height = building.base.saturating_sub(building.top).max(1);
        let center_x = building.x + building.width / 2;
        let marker_top = building.top + (height * 28 / 100).clamp(1, height.saturating_sub(3).max(1));
        let pulse = 0.5 + 0.5 * (time * if rebuilding { 4.8 } else { 1.65 }).sin();
        for row in 0..3 {
            let y = marker_top + row * 2;
            let color = if rebuilding {
                Self::blend([91, 157, 184], [232, 247, 255], (pulse + row as f32 * 0.12).fract())
            } else {
                Self::blend([65, 112, 139], [139, 191, 212], pulse * 0.58)
            };
            let glyph = if rebuilding && pulse > 0.68 { '+' } else if row == 1 { 'o' } else { '.' };
            Self::put(frame, center_x as isize, y as isize, glyph, color);
        }
        if rebuilding && pulse > 0.78 {
            Self::put(frame, center_x as isize, marker_top.saturating_sub(1) as isize, '+', [190, 226, 242]);
        }
    }

    fn draw_returning_signal(&self, frame: &mut Frame) {
        if self.returning_signal_timer <= 0.0 || self.nuke_elapsed.is_some() {
            return;
        }
        let Some(building) = self.buildings.get(RETURNING_TOWER_INDEX) else {
            return;
        };
        let (x, y) = Self::returning_signal_cell(building);
        let breath = 0.5 + 0.5 * (self.time * 6.2).sin();
        let shimmer = 0.72 + (self.time * 17.0).sin().abs() * 0.28;
        let color = Self::blend([113, 192, 220], [245, 253, 255], breath * shimmer);

        // A larger, unmistakable beacon. The shimmer is purely visual; the
        // generous hit area remains continuously active for the whole window.
        Self::put(frame, x as isize, y as isize, '*', color);
        Self::put(frame, x.saturating_sub(2) as isize, y as isize, '+', [116, 188, 220]);
        Self::put(frame, (x + 2) as isize, y as isize, '+', [116, 188, 220]);
        Self::put(frame, x as isize, y.saturating_sub(2) as isize, '+', [151, 218, 241]);
        Self::put(frame, x as isize, (y + 2) as isize, '+', [151, 218, 241]);
        Self::put(frame, x.saturating_sub(1) as isize, y.saturating_sub(1) as isize, '.', [197, 235, 250]);
        Self::put(frame, (x + 1) as isize, y.saturating_sub(1) as isize, '.', [197, 235, 250]);
        Self::put(frame, x.saturating_sub(1) as isize, (y + 1) as isize, '.', [197, 235, 250]);
        Self::put(frame, (x + 1) as isize, (y + 1) as isize, '.', [197, 235, 250]);
    }

    fn signal_target_at(&self, cursor: [f32; 2]) -> Option<[f32; 2]> {
        if self.returning_signal_timer <= 0.0 || self.nuke_elapsed.is_some() {
            return None;
        }
        let building = self.buildings.get(RETURNING_TOWER_INDEX)?;
        let (x, y) = Self::returning_signal_cell(building);
        let dx = cursor[0] - x as f32;
        let dy = cursor[1] - y as f32;
        // Extra-forgiving target area: players can click the beacon glow or
        // its surrounding window cluster instead of a single pixel-sized cell.
        (dx.abs() <= 4.5 && dy.abs() <= 3.5).then_some([x as f32, y as f32])
    }

    fn trigger_citywide_nuke(&mut self, impact: [f32; 2]) {
        if self.nuke_elapsed.is_some() {
            return;
        }

        let Some(building) = self.buildings.get(RETURNING_TOWER_INDEX) else {
            return;
        };
        let center_x = impact[0].clamp(building.x as f32, (building.x + building.width.saturating_sub(1)) as f32);
        let ground_y = building.base as f32;

        // Persist the Archive discovery only the first time. Recovering the
        // dossier never disables future returning-tower events.
        if !self.cityfall_record_unlocked {
            self.cityfall_record_unlocked = true;
            self.cityfall_record_unlock_request = true;
        }
        self.returning_signal_timer = 0.0;
        self.returning_signal_elapsed = 0.0;
        self.nuke_elapsed = Some(0.0);
        self.nuke_center = [center_x, ground_y];
        self.city_reveal = 0.0;
        self.discovery_banner_timer = 0.0;

        self.pending_explosions.clear();
        self.debris.clear();
        self.dust.clear();
        self.blasts.clear();
        self.total_impacts = self.total_impacts.saturating_add(1);

        // A brief viewport-wide whiteout and a much longer, low-frequency
        // rumble shake make this feel categorically larger than a normal click.
        self.screen_flash = 2.35;
        self.shake_age = 0.0;
        self.shake_strength = 122.0;
        self.shake_offset = [0.0, 0.0];
    }

    fn draw_nuke_cloud(frame: &mut Frame, center: [f32; 2], elapsed: f32) {
        let height = frame.len();
        let width = frame.first().map_or(0, |row| row.len());
        if width == 0 || height == 0 { return; }

        let w = width as f32;
        let h = height as f32;
        let ground_y = center[1].clamp(1.0, h - 1.0);
        let grow_t = ((elapsed - 0.04) / 2.85).clamp(0.0, 1.0);
        let grow = grow_t * grow_t * (3.0 - 2.0 * grow_t);
        let fade = (1.0 - ((elapsed - 9.05) / 0.95).clamp(0.0, 1.0)).clamp(0.0, 1.0);
        if grow <= 0.001 || fade <= 0.001 { return; }

        let pulse = 0.88 + 0.12 * (elapsed * 3.8).sin().abs();
        let late_smoke = ((elapsed - 3.8) / 5.2).clamp(0.0, 1.0);
        let cap_cx = center[0];
        let cap_cy = ground_y - h * 0.48 * grow;
        let cap_rx = (w * 0.43 * grow).max(2.0);
        let cap_ry = (h * 0.235 * grow).max(1.0);
        let stem_top = cap_cy + cap_ry * 0.17;

        // A hot orange atmosphere takes over the entire skyline before the
        // detailed cloud is layered on top. The pattern is deliberately noisy
        // and stylized rather than a physically accurate blast simulation.
        let haze_top = (h * 0.055).max(0.0) as usize;
        let haze_bottom = ground_y.min(h - 1.0) as usize;
        for y in haze_top..=haze_bottom {
            let vertical = (y as f32 - haze_top as f32)
                / haze_bottom.saturating_sub(haze_top).max(1) as f32;
            for x in 0..width {
                let n = Self::hash(0xF1A5_2026, x as u32, y as u32) % 19;
                if n < 3 { continue; }
                let turbulence = ((x as f32 * 0.17 + elapsed * 1.8).sin()
                    + (y as f32 * 0.31 - elapsed * 1.15).cos()) * 0.5;
                let strength = (0.18 + vertical * 0.30 + (n as f32 / 19.0) * 0.28
                    + turbulence.max(0.0) * 0.12) * grow * fade;
                let base = if late_smoke > 0.45 && n % 4 == 0 {
                    [114, 43, 21]
                } else if n < 8 {
                    [177, 52, 13]
                } else if n < 14 {
                    [229, 83, 15]
                } else {
                    [255, 125, 28]
                };
                let color = Self::scale(base, strength * pulse);
                let glyph = match n % 6 { 0 => '░', 1 => '▒', 2 => '·', 3 => '~', 4 => '▓', _ => '░' };
                Self::put(frame, x as isize, y as isize, glyph, color);
            }
        }

        // Expanding incandescent horizon rings give the event a huge sense of scale.
        for ring in 0..4 {
            let delay = ring as f32 * 0.18;
            let progress = ((elapsed - 0.08 - delay) / (2.65 + ring as f32 * 0.28)).clamp(0.0, 1.0);
            let rx = w * (0.08 + ring as f32 * 0.045 + progress * 0.52);
            let ry = (h * (0.018 + ring as f32 * 0.008 + progress * 0.095)).max(0.6);
            let ring_color = match ring {
                0 => [255, 239, 177],
                1 => [255, 178, 72],
                2 => [255, 111, 32],
                _ => [192, 65, 24],
            };
            let ring_alpha = (1.0 - progress * 0.68) * fade * (1.0 - ring as f32 * 0.12);
            for step in 0..190 {
                let angle = step as f32 / 190.0 * std::f32::consts::TAU;
                let wobble = 1.0 + ((step * 17 + ring * 31) % 13) as f32 * 0.006;
                let x = cap_cx + angle.cos() * rx * wobble;
                let y = ground_y - 1.0 + angle.sin() * ry * wobble;
                let glyph = if step % 7 == 0 { 'O' } else if step % 3 == 0 { 'o' } else { '.' };
                Self::put(frame, x.round() as isize, y.round() as isize, glyph,
                    Self::scale(ring_color, ring_alpha));
            }
        }

        // The stem has a dark turbulent outer rim, orange body and a bright molten core.
        let stem_start = stem_top.max(0.0) as usize;
        let stem_end = ground_y.min(h - 1.0) as usize;
        for y in stem_start..=stem_end {
            let t = (y as f32 - stem_top).max(0.0) / (ground_y - stem_top).max(1.0);
            let half = (w * (0.025 + 0.105 * t.powf(1.22)) * grow).max(1.0);
            let drift = (elapsed * 1.7 + y as f32 * 0.16).sin() * (1.2 + t * 2.8)
                + (elapsed * 0.8 - y as f32 * 0.09).cos() * 1.4;
            let left = (cap_cx + drift - half).floor() as isize;
            let right = (cap_cx + drift + half).ceil() as isize;
            for x in left..=right {
                let nx = (x as f32 - cap_cx - drift).abs() / half.max(1.0);
                let n = Self::hash(0x57E0_2026, x.max(0) as u32, y as u32) % 17;
                if nx > 1.0 || n < 2 { continue; }
                let base = if nx < 0.16 && n > 7 {
                    [255, 231, 154]
                } else if nx < 0.42 {
                    [255, 145, 32]
                } else if nx < 0.76 {
                    [238, 82, 19]
                } else {
                    [128, 39, 18]
                };
                let brightness = (0.62 + (1.0 - nx) * 0.52 + (n as f32 / 17.0) * 0.13)
                    * fade * pulse;
                let glyph = if nx < 0.18 { '█' } else {
                    match n % 5 { 0 => '▓', 1 => '█', 2 => '▒', 3 => '#', _ => '░' }
                };
                Self::put(frame, x, y as isize, glyph, Self::scale(base, brightness));
            }
        }

        // A broad, irregular cap with several rolling lobes. Orange dominates;
        // gold-white pockets pulse inside while the outer edge cools to ember red.
        let top = (cap_cy - cap_ry * 1.28).max(0.0) as usize;
        let bottom = (cap_cy + cap_ry * 0.92).min(h - 1.0) as usize;
        for y in top..=bottom {
            let ny = (y as f32 - cap_cy) / cap_ry.max(1.0);
            let profile = (1.0 - ny * ny).max(0.0).sqrt();
            let rolling = (ny * 8.0 + elapsed * 1.55).sin() * 0.075
                + (ny * 17.0 - elapsed * 1.1).cos() * 0.042
                + (ny * 25.0 + elapsed * 0.6).sin() * 0.025;
            let half = cap_rx * profile * (1.0 + rolling);
            let left = (cap_cx - half).floor() as isize;
            let right = (cap_cx + half).ceil() as isize;
            for x in left..=right {
                let nx = (x as f32 - cap_cx).abs() / half.max(1.0);
                let n = Self::hash(0xB10C_F1A5, x.max(0) as u32, y as u32) % 23;
                let turbulence = ((x as f32 * 0.21 + elapsed * 1.25).sin()
                    + (y as f32 * 0.38 - elapsed * 1.7).cos()) * 0.5;
                let edge = nx > 0.86 || ny.abs() > 0.91;
                let hot_band = (1.0 - nx) * 0.62 + (1.0 - ny.abs()) * 0.38 + turbulence * 0.12;
                let base = if edge {
                    [137, 39, 17]
                } else if hot_band > 0.79 && n > 8 {
                    [255, 224, 135]
                } else if hot_band > 0.60 {
                    [255, 171, 53]
                } else if hot_band > 0.39 {
                    [255, 112, 25]
                } else if n % 3 == 0 {
                    [211, 69, 19]
                } else {
                    [164, 47, 17]
                };
                let smoke_mix = late_smoke * if edge { 0.48 } else { 0.20 };
                let base = Self::blend(base, [88, 39, 26], smoke_mix);
                let brightness = (0.70 + (1.0 - nx) * 0.24 + (1.0 - ny.abs()) * 0.18)
                    * fade * pulse;
                if n == 0 && nx < 0.92 { continue; }
                let glyph = if edge { '~' } else {
                    match n % 7 { 0 => '█', 1 => '▓', 2 => '▒', 3 => '░', 4 => '#', 5 => '%', _ => '@' }
                };
                Self::put(frame, x, y as isize, glyph, Self::scale(base, brightness));
            }
        }

        // Rising ember tongues and turbulent wisps animate the crown instead of
        // leaving a static round cap. They are intentionally irregular per strand.
        for wisp in 0..34 {
            let seed = Self::hash(0xE6B3_2026, wisp as u32, 7);
            let phase = elapsed * (0.75 + (seed % 100) as f32 * 0.006)
                + wisp as f32 * 1.31;
            let side = if wisp % 2 == 0 { -1.0 } else { 1.0 };
            let spread = 0.42 + (seed % 57) as f32 * 0.008;
            let x = cap_cx + side * cap_rx * spread + phase.sin() * (1.0 + (wisp % 5) as f32);
            let y = cap_cy - cap_ry * (0.60 + (seed % 29) as f32 * 0.009)
                + phase.cos() * 2.1;
            let color = match wisp % 4 {
                0 => [255, 218, 125],
                1 => [255, 145, 48],
                2 => [237, 82, 28],
                _ => [160, 53, 26],
            };
            Self::put(frame, x.round() as isize, y.round() as isize,
                if wisp % 4 == 0 { '▲' } else if wisp % 3 == 0 { '≈' } else { '·' },
                Self::scale(color, fade * (0.58 + 0.24 * phase.sin().abs())));
        }

        // Bright central fireball pulses for the opening seconds, then settles
        // into a dark orange ember at the heart of the cloud.
        let core_fade = (1.0 - elapsed / 7.8).clamp(0.28, 1.0) * fade;
        let core_rx = (w * 0.075 * grow * pulse).max(1.0);
        let core_ry = (h * 0.065 * grow * pulse).max(1.0);
        for y in 0..height {
            let dy = (y as f32 - (ground_y - h * 0.18 * grow)) / core_ry;
            if dy.abs() > 1.0 { continue; }
            for x in 0..width {
                let dx = (x as f32 - cap_cx) / core_rx;
                let d = dx * dx + dy * dy;
                if d <= 1.0 {
                    let color = if d < 0.20 { [255, 239, 177] }
                        else if d < 0.52 { [255, 171, 57] }
                        else { [238, 82, 24] };
                    let glyph = if d < 0.28 { '█' } else if d < 0.68 { '▓' } else { '▒' };
                    Self::put(frame, x as isize, y as isize, glyph, Self::scale(color, core_fade));
                }
            }
        }
    }

    fn spawn_explosion(&mut self, index: usize, impact: [f32; 2], allow_chain: bool) {
        if self.nuke_elapsed.is_some() || index >= self.buildings.len() || self.buildings[index].phase != BuildingPhase::Idle {
            return;
        }
        if index == RETURNING_TOWER_INDEX {
            self.returning_signal_timer = 0.0;
            self.returning_signal_elapsed = 0.0;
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
        if let Some(elapsed) = self.nuke_elapsed {
            let next_elapsed = elapsed + dt;
            self.nuke_elapsed = Some(next_elapsed);
            self.screen_flash = (self.screen_flash - dt * 10.5).max(0.0);
            self.shake_age += dt;

            // A brutal opening jolt transitions into a persistent rolling rumble.
            // Low-frequency sway remains visible while the huge cloud occupies the skyline.
            let opening_jolt = (1.0 - next_elapsed / 1.05).clamp(0.0, 1.0);
            let rolling_rumble = (1.0 - ((next_elapsed - 1.0) / 6.4).clamp(0.0, 1.0)) * 0.34;
            let strength = self.shake_strength * (opening_jolt * 0.92 + rolling_rumble);
            let rumble = 0.72 + 0.28 * (self.time * 2.2).sin().abs();
            self.shake_offset = [
                ((self.time * 43.0).sin() * 0.52 + (self.time * 19.0 + 1.2).cos() * 0.48) * strength * rumble,
                ((self.time * 35.0 + 0.7).sin() * 0.54 + (self.time * 51.0).cos() * 0.46) * strength * 0.82 * rumble,
            ];

            if next_elapsed >= 10.0 {
                self.nuke_elapsed = None;
                for building in &mut self.buildings {
                    building.phase = BuildingPhase::Idle;
                    building.timer = 0.0;
                }
                self.shake_strength = 0.0;
                self.shake_age = 10.0;
                self.shake_offset = [0.0, 0.0];
                self.city_reveal = 0.0;
                self.discovery_banner_timer = 7.0;
            }
            return;
        }

        if self.city_reveal < 1.0 {
            self.city_reveal = (self.city_reveal + dt / 2.35).clamp(0.0, 1.0);
        }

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

        for (index, building) in self.buildings.iter_mut().enumerate() {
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
                    if index == RETURNING_TOWER_INDEX {
                        // The anomaly is deliberately withheld until the facade
                        // is fully restored and the special window can be clicked.
                        self.returning_signal_timer = 0.0;
                        self.returning_signal_elapsed = 0.0;
                    }
                }
                BuildingPhase::Rebuilding if building.timer >= 2.55 => {
                    building.phase = BuildingPhase::Idle;
                    building.timer = 0.0;
                    if index == RETURNING_TOWER_INDEX && rng.random_range(0..10_u32) == 0 {
                        // Roughly one signal per ten completed rebuilds. The
                        // six-second window keeps it special without making it
                        // needlessly difficult to notice or intercept.
                        self.returning_signal_timer = 6.0;
                        self.returning_signal_elapsed = 0.0;
                    }
                }
                _ => {}
            }
        }

        if self.returning_signal_timer > 0.0 {
            self.returning_signal_timer = (self.returning_signal_timer - dt).max(0.0);
            self.returning_signal_elapsed += dt;
        }
        self.discovery_banner_timer = (self.discovery_banner_timer - dt).max(0.0);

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

        if self.returning_signal_timer > 0.0 && self.nuke_elapsed.is_none() {
            if let Some(building) = self.buildings.get(RETURNING_TOWER_INDEX) {
                let (x, y) = Self::returning_signal_cell(building);
                let breath = 0.72 + 0.28 * (self.time * 6.2).sin().abs();
                self.glows.push(Glow {
                    x: x as f32,
                    y: y as f32,
                    radius: 4.0 + breath * 1.8,
                    color: [166, 230, 255],
                    intensity: 1.05 * breath,
                });
            }
        }

        if let Some(elapsed) = self.nuke_elapsed {
            let rise = ((elapsed - 0.04) / 2.85).clamp(0.0, 1.0);
            let fade = (1.0 - ((elapsed - 9.05) / 0.95).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            if fade > 0.01 {
                self.glows.push(Glow {
                    x: self.nuke_center[0],
                    y: self.nuke_center[1] - self.height as f32 * 0.35 * rise,
                    radius: (self.width as f32 * 0.27 * rise).max(4.0),
                    color: [255, 105, 28],
                    intensity: fade * 1.65,
                });
                self.glows.push(Glow {
                    x: self.nuke_center[0],
                    y: self.nuke_center[1] - self.height as f32 * 0.11 * rise,
                    radius: (self.width as f32 * 0.12 * rise).max(3.0),
                    color: [255, 186, 72],
                    intensity: fade * 1.05,
                });
                self.glows.push(Glow {
                    x: self.nuke_center[0],
                    y: self.nuke_center[1] - self.height as f32 * 0.19 * rise,
                    radius: (self.width as f32 * 0.065 * rise).max(2.0),
                    color: [255, 226, 142],
                    intensity: fade * 0.82,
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
        // Below the window frame, which covers the top twentieth.
        let head = (height as f32 * 0.05) as usize + 1;
        Self::text(frame, 3, head, "NEXUS / CITYFALL", [137, 176, 202]);
        Self::text(frame, 3, head + 1, "NIGHT OFFICE // SKYLINE OBSERVATION", [65, 98, 125]);
        let footer = if self.nuke_elapsed.is_some() { "CITYWIDE EVENT // PLEASE STAND BY" } else { "CLICK A BUILDING TO TRIGGER THE LIGHTFALL" };
        let x = width.saturating_sub(footer.len() + 4);
        Self::text(frame, x, height.saturating_sub(3), footer, color);
        let count = format!("IMPACTS {:03}", self.total_impacts % 1000);
        Self::text(frame, 3, height.saturating_sub(3), &count, [99, 132, 157]);

        if let Some(elapsed) = self.nuke_elapsed {
            let remaining = (10.0 - elapsed).max(0.0);
            let status = format!("CITYFALL EVENT // SKYLINE OVERRIDDEN // {:02.0}s", remaining.ceil());
            Self::text(frame, 3, head + 3, &status, [225, 218, 205]);
        } else if self.city_reveal < 0.995 {
            Self::text(frame, 3, head + 3, "CITY RESTORATION IN PROGRESS // REACQUIRING SKYLINE", [224, 147, 91]);
        } else if self.discovery_banner_timer > 0.0 {
            Self::text(frame, 3, head + 3, "DATASET RECOVERED // ARCHIVE RECORD 002 AUTHORIZED", [184, 232, 213]);
        } else if self.returning_signal_timer > 0.0 {
            let remaining = self.returning_signal_timer.ceil() as u32;
            let status = format!("ANOMALOUS WINDOW SIGNAL // CLICK TO INTERCEPT // {:02}s", remaining);
            Self::text(frame, 3, head + 3, &status, [162, 222, 244]);
        } else if let Some(index) = self.hovered_building {
            let status = format!("TARGET {:02} // READY", index + 1);
            Self::text(frame, 3, head + 3, &status, [172, 212, 233]);
        } else if self.buildings.iter().any(|building| building.phase == BuildingPhase::Rebuilding) {
            Self::text(frame, 3, head + 3, "STRUCTURAL RECONSTRUCTION IN PROGRESS", [203, 160, 111]);
        } else {
            Self::text(frame, 3, head + 3, "CENTRAL FOREGROUND TOWER // WATCH FOR A RETURNING SIGNAL", [112, 159, 184]);
        }
    }
}

impl Animation for Cityfall {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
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
        self.returning_signal_timer = 0.0;
        self.returning_signal_elapsed = 0.0;
        self.discovery_banner_timer = 0.0;
        self.nuke_elapsed = None;
        self.nuke_center = [self.width as f32 * 0.5, self.height as f32 * 0.72];
        self.city_reveal = 1.0;
    }

    fn handle_interaction(&mut self, input: Interaction) {
        self.cursor = input.cursor;

        // During the citywide event and the gradual skyline reveal, interaction
        // is temporarily disabled. Otherwise the anomalous window has priority.
        if self.nuke_elapsed.is_some() || self.city_reveal < 0.995 {
            self.hovered_building = None;
            return;
        }

        if input.primary_pressed {
            if let Some(cursor) = input.cursor {
                if let Some(signal_point) = self.signal_target_at(cursor) {
                    self.trigger_citywide_nuke(signal_point);
                    self.hovered_building = None;
                    return;
                }
            }
        }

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

        let mut frame = vec![vec![None; self.width]; self.height];
        self.paint.clear();
        self.paint_sky();

        // During the citywide event every tower disappears together. The
        // mushroom cloud owns the skyline; afterward, buildings softly emerge.
        if let Some(elapsed) = self.nuke_elapsed {
            Self::draw_nuke_cloud(&mut frame, self.nuke_center, elapsed);
        } else {
            for (index, building) in self.buildings.iter().enumerate() {
                Self::paint_building(
                    &mut self.paint,
                    building,
                    self.hovered_building == Some(index),
                    self.time,
                    self.city_reveal,
                );
            }
        }
        self.paint_office();

        // Rain sits in front of the skyline/cloud but behind the window frame and room.
        Self::draw_rain(&mut frame, &self.rain);

        // Keep the correct tower identifiable even before the event. During its
        // reconstruction the three unusual windows brighten in sequence; only
        // once the facade is fully restored does the large clickable beacon appear.
        if self.returning_signal_timer <= 0.0 && self.nuke_elapsed.is_none() {
            if let Some(building) = self.buildings.get(RETURNING_TOWER_INDEX) {
                if matches!(building.phase, BuildingPhase::Idle | BuildingPhase::Rebuilding) {
                    Self::draw_returning_tower_marker(
                        &mut frame,
                        building,
                        self.time,
                        building.phase == BuildingPhase::Rebuilding,
                    );
                }
            }
        }
        self.draw_returning_signal(&mut frame);
        self.draw_debris(&mut frame);
        self.draw_blasts(&mut frame);

        if let Some(index) = self.hovered_building {
            if let Some(building) = self.buildings.get(index) {
                Self::draw_target_brackets(&mut frame, building, self.width, self.height);
            }
        }

        // The blast is outside: keep it off the window frame and the room.
        if self.nuke_elapsed.is_some() {
            let (w, h) = (self.width as f32, self.height as f32);
            let bar = 0.9 / self.aspect;
            for (y, row) in frame.iter_mut().enumerate() {
                let y_at = y as f32 + 0.5;
                for (x, cell) in row.iter_mut().enumerate() {
                    let on_bar = [0.0_f32, 0.265, 0.735, 1.0].into_iter().any(|fraction| {
                        let left = (w * fraction - bar * 0.5).clamp(0.0, w - bar);
                        (x as f32 + 0.5 - left - bar * 0.5).abs() < bar * 0.5
                    });
                    if on_bar || y_at < h * 0.05 || y_at > h * 0.875 {
                        *cell = None;
                    }
                }
            }
        }

        self.draw_status(&mut frame);
        self.paint.tint([255, 250, 239], self.screen_flash);
        Self::apply_screen_flash(&mut frame, self.screen_flash);
        frame
    }

    fn underpaint(&self) -> Option<&Paint> {
        Some(&self.paint)
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.aspect = aspect.max(0.1);
    }

    fn cell_size_scale(&self) -> f32 {
        0.75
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

    fn take_cityfall_record_unlock_request(&mut self) -> bool {
        std::mem::take(&mut self.cityfall_record_unlock_request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(city: &mut Cityfall, seconds: f32) {
        for _ in 0..(seconds * 30.0) as usize {
            city.update(1.0 / 30.0);
        }
    }

    fn click(city: &mut Cityfall, cursor: [f32; 2]) {
        city.handle_interaction(Interaction {
            cursor: Some(cursor),
            primary_down: true,
            primary_pressed: true,
            ..Default::default()
        });
    }

    #[test]
    fn a_clicked_tower_falls_and_comes_back() {
        let mut city = Cityfall::new();
        city.resize(200, 80);
        let tower = &city.buildings[RETURNING_TOWER_INDEX];
        let point = [tower.x as f32 + 1.0, tower.base as f32 - 2.0];
        click(&mut city, point);
        assert!(city.buildings[RETURNING_TOWER_INDEX].phase == BuildingPhase::Flash);
        run(&mut city, 9.0);
        assert!(city.buildings[RETURNING_TOWER_INDEX].phase == BuildingPhase::Idle);
    }

    #[test]
    fn the_returning_signal_still_unlocks_the_record() {
        let mut city = Cityfall::new();
        city.resize(200, 80);
        city.cityfall_record_unlocked = false;
        city.returning_signal_timer = 6.0;
        let (x, y) = Cityfall::returning_signal_cell(&city.buildings[RETURNING_TOWER_INDEX]);
        click(&mut city, [x as f32, y as f32]);
        assert!(city.nuke_elapsed.is_some());
        assert!(city.take_cityfall_record_unlock_request());
        run(&mut city, 14.0);
        assert!(city.nuke_elapsed.is_none() && city.city_reveal >= 0.995);
    }
}
