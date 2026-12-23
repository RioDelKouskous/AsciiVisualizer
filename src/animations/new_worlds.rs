use crate::engine::{Animation, Cell, Frame};
use rand::Rng;

fn put(frame: &mut Frame, x: isize, y: isize, character: char, color: [u8; 3]) {
    if y >= 0 && x >= 0 {
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(slot) = row.get_mut(x as usize) {
                *slot = Some(Cell { character, color });
            }
        }
    }
}

fn hash(x: i32, y: i32) -> u32 {
    let mut value = (x as u32).wrapping_mul(0x9E37_79B9)
        ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7FEB_352D);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846C_A68B);
    value ^ (value >> 16)
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

#[derive(Clone, Copy)]
struct RainDrop {
    x: f32,
    y: f32,
    speed: f32,
    length: u8,
    brightness: f32,
}

pub struct Rainline {
    width: usize,
    height: usize,
    time: f32,
    drops: Vec<RainDrop>,
}

impl Rainline {
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self { width, height, time: 0.0, drops: Vec::new() };
        scene.seed_drops();
        scene
    }

    fn seed_drops(&mut self) {
        let mut rng = rand::rng();
        self.drops = (0..180).map(|_| RainDrop {
            x: rng.random_range(0.0..self.width.max(1) as f32),
            y: rng.random_range(0.0..self.height.max(1) as f32),
            speed: rng.random_range(12.0..34.0),
            length: rng.random_range(1..4),
            brightness: rng.random_range(0.25..0.95),
        }).collect();
    }
}

impl Animation for Rainline {
    fn resize(&mut self, width: usize, height: usize) {
        if self.width != width || self.height != height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.seed_drops();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let horizon = (height as f32 * 0.72) as usize;
        let mut rng = rand::rng();

        // Deep blue-violet sky with a distant electric-blue horizon.
        for y in 0..height {
            let t = y as f32 / height as f32;
            let sky = mix([5, 9, 24], [17, 37, 61], (t * 1.25).clamp(0.0, 1.0));
            for x in 0..width {
                let cloud = ((x as f32 * 0.075 + self.time * 0.12).sin()
                    + (x as f32 * 0.027 - self.time * 0.08).cos()) * 0.5;
                let color = mix(sky, [35, 75, 105], (cloud.max(0.0) * (1.0 - t) * 0.22).clamp(0.0, 1.0));
                if y < horizon {
                    frame[y][x] = Some(Cell { character: if cloud > 0.74 { ':' } else { ' ' }, color });
                }
            }
        }

        // A broken skyline: buildings have independent roofs, antennae and window grids.
        let building_span = (width / 17).max(5);
        for x in 0..width {
            let block = x / building_span;
            let seed = hash(block as i32, 71);
            let variation = ((seed >> 8) % 1000) as f32 / 1000.0;
            let top = (height as f32 * (0.34 + variation * 0.24)) as usize;
            let top = top.min(horizon.saturating_sub(2));
            for y in top..horizon {
                let local_x = x % building_span;
                let edge = local_x == 0 || local_x + 1 == building_span;
                let roof = y == top;
                let window_row = (y.saturating_sub(top + 2)) % 5 == 0;
                let window_col = local_x % 4 == 1;
                let lit = hash((x / 3) as i32, (y / 3) as i32) % 11 < 3;
                let color = if edge { [21, 43, 61] } else { [9, 19, 34] };
                let ch = if roof { '_' } else if edge { '|' } else { ' ' };
                frame[y][x] = Some(Cell { character: ch, color });
                if !roof && window_row && window_col && lit {
                    frame[y][x] = Some(Cell {
                        character: if hash(x as i32, y as i32) % 4 == 0 { '+' } else { '.' },
                        color: if hash(block as i32, y as i32) % 4 == 0 { [255, 183, 104] } else { [90, 191, 224] },
                    });
                }
            }
            if x % (building_span * 3).max(1) == 0 && top > 4 {
                put(&mut frame, x as isize, top as isize - 1, '|', [78, 124, 151]);
                put(&mut frame, x as isize, top as isize - 2, '.', [114, 191, 215]);
            }
        }

        // The wet street catches the city's light as long, shifting reflections.
        for y in horizon..height {
            let depth = (y - horizon) as f32 / (height - horizon).max(1) as f32;
            for x in 0..width {
                let wave = (x as f32 * 0.14 + self.time * 1.7 + depth * 8.0).sin();
                let glimmer = (wave * 0.5 + 0.5) * (0.18 + depth * 0.55);
                let lane = ((x as f32 / width as f32 * 8.0) + self.time * 0.05).sin().abs();
                if glimmer > 0.42 && lane > 0.38 {
                    let warm = hash((x / 8) as i32, (y / 4) as i32) % 7 == 0;
                    frame[y][x] = Some(Cell {
                        character: if depth > 0.65 { '=' } else { if wave > 0.0 { '-' } else { '.' } },
                        color: if warm { [160, 94, 72] } else { [29, 109, 151] },
                    });
                } else {
                    frame[y][x] = Some(Cell { character: ' ', color: [5, 12, 24] });
                }
            }
        }

        // Slanted rain strokes are sparse enough to keep the skyline legible.
        for drop in &mut self.drops {
            drop.y += drop.speed * delta.clamp(0.0, 0.05);
            drop.x -= drop.speed * 0.045 * delta.clamp(0.0, 0.05);
            if drop.y >= height as f32 {
                drop.y = -rng.random_range(0.0..height.max(1) as f32 * 0.25);
                drop.x = rng.random_range(0.0..width as f32);
                drop.speed = rng.random_range(12.0..34.0);
            }
            let alpha = drop.brightness;
            for trail in 0..drop.length {
                let x = drop.x as isize - trail as isize / 2;
                let y = drop.y as isize - trail as isize;
                put(&mut frame, x, y, if trail == 0 { '/' } else { '.' },
                    [(48.0 + alpha * 75.0) as u8, (112.0 + alpha * 95.0) as u8, (151.0 + alpha * 100.0) as u8]);
            }
        }

        frame
    }
}

#[derive(Clone, Copy)]
struct Bubble {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
}

pub struct SunkenCathedral {
    width: usize,
    height: usize,
    time: f32,
    bubbles: Vec<Bubble>,
    fish_phase: f32,
}

impl SunkenCathedral {
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self { width, height, time: 0.0, bubbles: Vec::new(), fish_phase: 0.0 };
        scene.seed_bubbles();
        scene
    }

    fn seed_bubbles(&mut self) {
        let mut rng = rand::rng();
        self.bubbles = (0..44).map(|_| Bubble {
            x: rng.random_range(0.0..self.width.max(1) as f32),
            y: rng.random_range(0.0..self.height.max(1) as f32),
            speed: rng.random_range(2.0..8.0),
            phase: rng.random_range(0.0..std::f32::consts::TAU),
        }).collect();
    }
}

impl Animation for SunkenCathedral {
    fn resize(&mut self, width: usize, height: usize) {
        if self.width != width || self.height != height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.seed_bubbles();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.fish_phase += dt * 0.38;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let cx = width as f32 * 0.5;
        let scale = height as f32;

        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let caustic = (nx * 26.0 + (ny * 17.0 - self.time * 0.7).sin() * 2.0).sin()
                    * (ny * 23.0 + self.time * 0.45).cos();
                let depth = mix([3, 13, 36], [7, 46, 64], ny);
                let ripple = (caustic.max(0.0) * 0.16).clamp(0.0, 0.16);
                frame[y][x] = Some(Cell {
                    character: if ripple > 0.08 { '.' } else { ' ' },
                    color: mix(depth, [25, 115, 137], ripple),
                });
            }
        }

        // Tall pillars and stacked stone courses.
        for side in [-1.0_f32, 1.0] {
            for pillar in 0..3 {
                let x_center = cx + side * scale * (0.14 + pillar as f32 * 0.15);
                let half = (scale * 0.035).max(1.0);
                let top = (height as f32 * (0.16 + pillar as f32 * 0.045)) as usize;
                for y in top..height {
                    let wobble = ((y as f32 * 0.11 + pillar as f32).sin() * 1.3) as isize;
                    for dx in -(half as isize)..=(half as isize) {
                        let x = x_center as isize + dx + wobble;
                        let edge = dx.abs() == half as isize;
                        let course = y % 6 == 0;
                        put(&mut frame, x, y as isize,
                            if edge { '|' } else if course { '-' } else { ':' },
                            if edge { [28, 118, 137] } else { [13, 72, 93] });
                    }
                }
            }
        }

        // A sequence of pointed arches recedes toward the altar.
        for layer in 0..3 {
            let half = scale * (0.36 - layer as f32 * 0.085);
            let base_y = height as f32 * (0.47 - layer as f32 * 0.075);
            let arch_h = scale * (0.27 - layer as f32 * 0.045);
            for x in 0..width {
                let nx = (x as f32 - cx) / half.max(1.0);
                if nx.abs() <= 1.0 {
                    let curve_y = base_y - (1.0 - nx * nx).sqrt() * arch_h;
                    let iy = curve_y.round() as isize;
                    put(&mut frame, x as isize, iy, if nx.abs() > 0.94 { '+' } else { '/' },
                        if layer == 0 { [69, 197, 194] } else { [28, 120, 146] });
                }
            }
        }

        // Cold shafts of light fall through broken roof openings.
        for beam in 0..4 {
            let center = width as f32 * (0.14 + beam as f32 * 0.24);
            let sway = (self.time * 0.35 + beam as f32).sin() * width as f32 * 0.018;
            for y in 0..(height * 3 / 5) {
                let spread = 1.0 + y as f32 * 0.075;
                let x = center + sway + ((y as f32 * 0.13 + self.time).sin() * 2.0);
                for dx in -(spread as isize)..=(spread as isize) {
                    if hash((x as i32 + dx as i32) / 3, y as i32 / 4) % 3 == 0 {
                        put(&mut frame, x as isize + dx, y as isize, '.',
                            [24, (90.0 + 65.0 * (1.0 - y as f32 / height as f32)) as u8, 133]);
                    }
                }
            }
        }

        // An altar glow at the vanishing point.
        let altar_x = cx as isize;
        let altar_y = (height as f32 * 0.49) as isize;
        for radius in 0..5 {
            put(&mut frame, altar_x, altar_y - radius, if radius == 0 { '*' } else { '.' },
                [91, (188 + radius * 10) as u8, 205]);
        }

        for bubble in &mut self.bubbles {
            bubble.y -= bubble.speed * dt;
            bubble.phase += dt;
            if bubble.y < 0.0 {
                bubble.y = height as f32;
                bubble.x = rand::rng().random_range(0.0..width as f32);
            }
            let x = (bubble.x + (bubble.phase * 1.7).sin() * 1.5) as isize;
            put(&mut frame, x, bubble.y as isize, if bubble.speed > 5.0 { 'o' } else { '.' }, [78, 190, 204]);
        }

        for fish in 0..4 {
            let y = (height as f32 * (0.28 + fish as f32 * 0.14)
                + (self.time * 0.6 + fish as f32).sin() * 2.0) as isize;
            let travel = (self.time * (5.0 + fish as f32) + fish as f32 * 13.0) % (width as f32 + 22.0);
            let x = travel as isize - 11;
            let ch = if fish % 2 == 0 { '>' } else { '<' };
            let tint = [80 + fish as u8 * 12, 171 + fish as u8 * 10, 186 + fish as u8 * 10];
            put(&mut frame, x, y, ch, tint);
            put(&mut frame, x + if ch == '>' { -1 } else { 1 }, y, '.', tint);
        }

        frame
    }
}

#[derive(Clone, Copy)]
struct Ember {
    x: f32,
    y: f32,
    rise: f32,
    phase: f32,
}

pub struct Emberfall {
    width: usize,
    height: usize,
    time: f32,
    embers: Vec<Ember>,
}

impl Emberfall {
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self { width, height, time: 0.0, embers: Vec::new() };
        scene.seed_embers();
        scene
    }

    fn seed_embers(&mut self) {
        let mut rng = rand::rng();
        self.embers = (0..100).map(|_| Ember {
            x: rng.random_range(0.0..self.width.max(1) as f32),
            y: rng.random_range(0.0..self.height.max(1) as f32),
            rise: rng.random_range(3.0..12.0),
            phase: rng.random_range(0.0..std::f32::consts::TAU),
        }).collect();
    }
}

impl Animation for Emberfall {
    fn resize(&mut self, width: usize, height: usize) {
        if self.width != width || self.height != height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.seed_embers();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let center = width as f32 * 0.5;

        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let sky = mix([9, 8, 25], [78, 28, 23], (ny * 0.92).clamp(0.0, 1.0));
                frame[y][x] = Some(Cell { character: ' ', color: sky });

                let mountain = height as f32 * (0.45
                    + (nx * 11.0).sin() * 0.065
                    + (nx * 23.0 + 1.8).cos() * 0.025);
                if y as f32 > mountain {
                    frame[y][x] = Some(Cell { character: if y as f32 - mountain < 1.8 { '^' } else { '#' }, color: [30, 18, 27] });
                }

                // A river of lava narrows toward the volcanic caldera.
                let depth = ((ny - 0.39) / 0.61).clamp(0.0, 1.0);
                let river_center = center + (depth * 12.0 + self.time * 0.2).sin() * width as f32 * 0.045;
                let river_half = (width as f32 * 0.012 + depth * width as f32 * 0.16).max(1.0);
                let distance = (x as f32 - river_center).abs();
                if ny > 0.42 && distance < river_half {
                    let edge = (distance / river_half).clamp(0.0, 1.0);
                    let pulse = (x as f32 * 0.25 - self.time * 1.3 + y as f32 * 0.11).sin() * 0.5 + 0.5;
                    let color = mix([255, 220, 111], [184, 37, 16], edge * 0.82);
                    frame[y][x] = Some(Cell {
                        character: if pulse > 0.82 { '*' } else if edge < 0.25 { '=' } else { '~' },
                        color: mix(color, [255, 119, 30], pulse * 0.28),
                    });
                }

                // Cooling basalt shelves frame the glowing flow.
                if ny > 0.58 && distance >= river_half && distance < river_half + width as f32 * 0.03 {
                    frame[y][x] = Some(Cell { character: if x % 4 == 0 { ':' } else { '#' }, color: [60, 27, 24] });
                }
            }
        }

        for ember in &mut self.embers {
            ember.y -= ember.rise * dt;
            ember.x += (ember.phase + self.time * 0.8).sin() * dt * 2.0;
            ember.phase += dt;
            if ember.y < 0.0 {
                ember.y = height as f32;
                ember.x = rand::rng().random_range(0.0..width as f32);
            }
            let glow = (ember.phase * 3.5).sin() * 0.5 + 0.5;
            put(&mut frame, ember.x as isize, ember.y as isize,
                if glow > 0.7 { '*' } else { '.' },
                [255, (105.0 + glow * 125.0) as u8, (28.0 + glow * 62.0) as u8]);
        }

        frame
    }
}

#[derive(Clone, Copy)]
struct Firefly {
    x: f32,
    y: f32,
    phase: f32,
    speed: f32,
}

pub struct BiolumeGrove {
    width: usize,
    height: usize,
    time: f32,
    fireflies: Vec<Firefly>,
}

impl BiolumeGrove {
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self { width, height, time: 0.0, fireflies: Vec::new() };
        scene.seed_fireflies();
        scene
    }

    fn seed_fireflies(&mut self) {
        let mut rng = rand::rng();
        self.fireflies = (0..70).map(|_| Firefly {
            x: rng.random_range(0.0..self.width.max(1) as f32),
            y: rng.random_range(0.0..self.height.max(1) as f32),
            phase: rng.random_range(0.0..std::f32::consts::TAU),
            speed: rng.random_range(0.25..1.0),
        }).collect();
    }
}

impl Animation for BiolumeGrove {
    fn resize(&mut self, width: usize, height: usize) {
        if self.width != width || self.height != height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.seed_fireflies();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let mut rng = rand::rng();

        for y in 0..height {
            let depth = y as f32 / height as f32;
            for x in 0..width {
                let canopy = (x as f32 * 0.12 + self.time * 0.1).sin()
                    + (x as f32 * 0.035 - self.time * 0.07).cos();
                let leaf = (y as f32) < height as f32 * (0.12 + canopy.abs() * 0.055);
                let color = if leaf { [8, 35, 35] } else { mix([3, 17, 26], [5, 37, 37], depth * 0.75) };
                frame[y][x] = Some(Cell { character: if leaf && hash(x as i32, y as i32) % 5 == 0 { '*' } else { ' ' }, color });
            }
        }

        // Tall trunks with branches that curl into the canopy.
        for tree in 0..9 {
            let x = (width as f32 * (tree as f32 / 8.0)).round() as isize;
            let sway = (self.time * 0.22 + tree as f32).sin() * 1.2;
            let trunk_x = x + sway as isize;
            let base = height as isize - 1;
            let top = (height as f32 * (0.12 + (hash(tree, 9) % 100) as f32 / 1000.0)) as isize;
            for y in top..height as isize {
                let thick = if tree % 3 == 0 { 1 } else { 0 };
                for dx in -thick..=thick {
                    put(&mut frame, trunk_x + dx, y, if dx == 0 { '|' } else { ':' }, [27, 74, 63]);
                }
            }
            for branch in 0..4 {
                let by = top + branch * (height as isize / 8).max(1);
                let direction = if branch % 2 == 0 { -1 } else { 1 };
                for step in 0..(width / 18).max(3) as isize {
                    put(&mut frame, trunk_x + direction * step, by - step / 3, '/', [20, 85, 67]);
                }
            }
        }

        // Glowing mushroom caps and their delicate stems.
        for mushroom in 0..11 {
            let x = (hash(mushroom, 23) as usize % width) as isize;
            let ground_y = height as isize - 2 - (hash(mushroom, 24) % (height.max(2) as u32 / 4 + 1)) as isize;
            let scale = 1 + (mushroom % 3) as isize;
            for dx in -scale..=scale {
                put(&mut frame, x + dx, ground_y, if dx.abs() == scale { '.' } else { '_' }, [91, 214, 172]);
            }
            put(&mut frame, x, ground_y + 1, '|', [81, 171, 146]);
            put(&mut frame, x, ground_y + 2, '|', [64, 139, 128]);
            if mushroom % 3 == 0 {
                put(&mut frame, x + scale + 1, ground_y - 1, '*', [157, 115, 242]);
            }
        }

        for fly in &mut self.fireflies {
            fly.phase += dt * (1.5 + fly.speed);
            fly.x += (fly.phase * 0.8).sin() * dt * 2.0;
            fly.y += (fly.phase * 1.2).cos() * dt * 1.0;
            if fly.x < 0.0 { fly.x = width as f32 - 1.0; }
            if fly.x >= width as f32 { fly.x = 0.0; }
            if fly.y < 0.0 { fly.y = height as f32 - 1.0; }
            if fly.y >= height as f32 { fly.y = 0.0; }
            let glow = fly.phase.sin() * 0.5 + 0.5;
            if glow > 0.48 {
                put(&mut frame, fly.x as isize, fly.y as isize, if glow > 0.86 { '*' } else { '.' },
                    [((78.0 + glow * 90.0) as u8), 255, (166.0 + glow * 80.0) as u8]);
            }
        }

        // A few drifting motes create depth in the negative space.
        for _ in 0..2 {
            if rng.random_range(0..100) < 14 {
                let x = rng.random_range(0..width) as isize;
                let y = rng.random_range(0..height) as isize;
                put(&mut frame, x, y, '.', [64, 129, 128]);
            }
        }

        frame
    }
}
