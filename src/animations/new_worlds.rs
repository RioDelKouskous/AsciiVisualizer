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
    lean: f32,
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
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            drops: Vec::new(),
        };
        scene.seed_drops();
        scene
    }

    fn seed_drops(&mut self) {
        let mut rng = rand::rng();
        self.drops = (0..280)
            .map(|_| RainDrop {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.0..self.height.max(1) as f32),
                speed: rng.random_range(19.0..43.0),
                length: rng.random_range(1..5),
                lean: rng.random_range(0.25..0.8),
                brightness: rng.random_range(0.22..0.95),
            })
            .collect();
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
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let horizon = (height * 2 / 3).min(height.saturating_sub(1));
        let center = width as f32 * 0.5;
        let mut rng = rand::rng();

        // Storm-lit sky: rolling cloud bands move independently above the city.
        for y in 0..horizon {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let xf = x as f32;
                let cloud_a = (xf * 0.055 + ny * 7.0 + self.time * 0.19).sin();
                let cloud_b = (xf * 0.021 - ny * 11.0 - self.time * 0.11).cos();
                let cloud = (cloud_a * 0.55 + cloud_b * 0.45).max(0.0);
                let glow = ((1.0 - (ny - 0.43).abs() * 2.2).max(0.0)) * 0.16;
                let base = mix([4, 8, 22], [15, 33, 54], (ny * 1.18).clamp(0.0, 1.0));
                let color = mix(base, [34, 79, 111], (cloud * 0.18 + glow).clamp(0.0, 0.25));
                let character = if cloud > 0.78 && hash((x / 4) as i32, (y / 3) as i32) % 4 == 0 {
                    ':'
                } else {
                    ' '
                };
                frame[y][x] = Some(Cell { character, color });
            }
        }

        // A layered high-rise skyline. Different block widths and roof heights
        // keep the silhouette from repeating as a wall of identical buildings.
        let mut block = 0_i32;
        let mut block_left = 0_usize;
        while block_left < width {
            let seed = hash(block, 71);
            let block_width = (5 + (seed as usize % 9)).max(4);
            let block_right = (block_left + block_width).min(width);
            let variation = ((seed >> 9) % 1000) as f32 / 1000.0;
            let top = ((height as f32 * (0.22 + variation * 0.25)) as usize)
                .min(horizon.saturating_sub(2));
            for x in block_left..block_right {
                let local_x = x - block_left;
                let edge = local_x == 0 || x + 1 == block_right;
                for y in top..horizon {
                    let rel_y = y.saturating_sub(top);
                    let window_row = rel_y >= 2 && rel_y % 4 == 0;
                    let window_col = local_x % 3 == 1;
                    let window_hash = hash((x / 2) as i32, (y / 2) as i32);
                    let lit = window_hash % 13 < 4;
                    let mut cell = Cell {
                        character: if edge { '|' } else if rel_y == 0 { '_' } else { ' ' },
                        color: if edge { [21, 49, 69] } else { [8, 19, 34] },
                    };
                    if window_row && window_col && lit {
                        let warm = window_hash % 5 == 0;
                        cell.character = if window_hash % 3 == 0 { '+' } else { '.' };
                        cell.color = if warm { [255, 174, 104] } else { [79, 190, 225] };
                    }
                    if rel_y > 5 && (x as i32 + block) % 11 == 0 && rel_y % 7 == 0 {
                        cell.character = '=';
                        cell.color = [39, 101, 133];
                    }
                    frame[y][x] = Some(cell);
                }
            }
            if top > 3 && seed % 3 == 0 {
                let antenna_x = (block_left + block_width / 2).min(width - 1);
                put(&mut frame, antenna_x as isize, top as isize - 1, '|', [90, 151, 177]);
                put(&mut frame, antenna_x as isize, top as isize - 2, '.', [148, 208, 229]);
            }
            block_left = block_right;
            block += 1;
        }

        // A much taller broadcast tower and its blinking crown give the skyline
        // one unmistakable landmark instead of a uniform row of rooftops.
        let tower_center = (width as f32 * 0.69) as isize;
        let tower_half = (width as f32 * 0.065).max(3.0) as isize;
        let tower_top = (height as f32 * 0.13) as isize;
        for y in tower_top..horizon as isize {
            for dx in -tower_half..=tower_half {
                let x = tower_center + dx;
                let edge = dx.abs() == tower_half;
                let course = (y - tower_top) % 5 == 0;
                let mut ch = if edge { '|' } else if course { '-' } else { ' ' };
                let mut color = if edge { [35, 83, 112] } else { [9, 24, 42] };
                if !edge && !course && dx % 3 == 0 && (y - tower_top) % 4 == 2
                    && hash(x as i32, y as i32) % 4 == 0
                {
                    ch = '.';
                    color = [99, 215, 239];
                }
                put(&mut frame, x, y, ch, color);
            }
        }
        put(&mut frame, tower_center, tower_top - 1, '|', [83, 159, 190]);
        let beacon = (self.time * 2.1).sin() > 0.15;
        if beacon {
            put(&mut frame, tower_center, tower_top - 2, '*', [255, 112, 115]);
            put(&mut frame, tower_center - 1, tower_top - 2, '.', [255, 172, 137]);
            put(&mut frame, tower_center + 1, tower_top - 2, '.', [255, 172, 137]);
        }

        // Elevated rail line cuts across the distant buildings.
        if horizon > 5 {
            let rail_y = horizon as isize - 3;
            for x in 0..width {
                put(&mut frame, x as isize, rail_y, '=', [42, 94, 122]);
                if x % 9 == 0 {
                    put(&mut frame, x as isize, rail_y + 1, '|', [28, 62, 82]);
                }
            }
            for x in (0..width).step_by(13) {
                put(&mut frame, x as isize, rail_y - 1, '.', [118, 209, 229]);
            }
        }

        // Water is a perspective plane, not a row-based repeating stripe.
        // Each light source gets its own broken reflection column; the waves
        // continuously distort and split those columns as they approach camera.
        let reflections = [
            (0.15_f32, [54, 158, 230]),
            (0.34_f32, [66, 207, 235]),
            (0.57_f32, [255, 157, 109]),
            (0.70_f32, [79, 167, 229]),
            (0.88_f32, [224, 120, 139]),
        ];
        for y in horizon..height {
            let depth = (y - horizon) as f32 / (height - horizon).max(1) as f32;
            for x in 0..width {
                let xf = x as f32;
                let wave_a = (xf * 0.29 + self.time * 2.2 + depth * 8.0).sin();
                let wave_b = (xf * 0.11 - self.time * 1.37 + depth * 17.0).cos();
                let cross_wave = (xf * 0.045 + depth * 25.0 + self.time * 0.62).sin();
                let shimmer = (wave_a * 0.43 + wave_b * 0.36 + cross_wave * 0.21) * 0.5 + 0.5;
                let grain = hash((x / 3) as i32, (y / 2) as i32) % 100;
                let base = mix([3, 10, 25], [7, 27, 47], depth * 0.9);
                let mut character = if shimmer > 0.80 && grain < 48 {
                    if depth > 0.75 { '=' } else { '-' }
                } else if shimmer < 0.16 && grain < 20 {
                    '~'
                } else {
                    ' '
                };
                let mut color = base;
                if character != ' ' {
                    color = mix(base, [34, 103, 140], shimmer * (0.25 + depth * 0.28));
                }

                for (source_x, tint) in reflections {
                    let anchor = center + (source_x * width as f32 - center) * (0.12 + depth * 0.92);
                    let wobble = (depth * 14.0 + self.time * 1.4 + source_x * 19.0).sin()
                        * (0.8 + depth * 2.4);
                    let distance = (xf - anchor - wobble).abs();
                    let band = 0.7 + depth * (2.5 + shimmer * 2.2);
                    let broken = hash((x / 2) as i32, (y / 2) as i32) % 100;
                    let flash = (shimmer + (self.time * 2.8 + xf * 0.19 + depth * 9.0).sin() * 0.18)
                        .clamp(0.0, 1.0);
                    if distance < band && broken < (38.0 + depth * 47.0) as u32 && flash > 0.34 {
                        character = if depth > 0.66 { '=' } else if flash > 0.72 { '|' } else { '-' };
                        color = mix(base, tint, (flash * (0.42 + depth * 0.48)).clamp(0.0, 0.92));
                        break;
                    }
                }
                frame[y][x] = Some(Cell { character, color });
            }
        }

        // The curb catches a thin blue-white line; it breaks and pulses rather
        // than drawing a perfectly straight, unchanging border.
        if horizon < height {
            for x in 0..width {
                let pulse = (x as f32 * 0.21 + self.time * 2.4).sin();
                if pulse > 0.12 {
                    put(&mut frame, x as isize, horizon as isize, '.', [35, 117, 153]);
                }
            }
        }

        // Rain streaks are independent moving particles with varying slant and length.
        for drop in &mut self.drops {
            drop.y += drop.speed * dt;
            drop.x -= drop.speed * drop.lean * 0.04 * dt;
            if drop.y >= height as f32 {
                drop.y = -rng.random_range(0.0..(height as f32 * 0.3).max(1.0));
                drop.x = rng.random_range(0.0..width as f32);
                drop.speed = rng.random_range(19.0..43.0);
                drop.length = rng.random_range(1..5);
            }
            let brightness = drop.brightness;
            for trail in 0..drop.length {
                let x = (drop.x - trail as f32 * drop.lean) as isize;
                let y = drop.y as isize - trail as isize;
                let color = [
                    (42.0 + brightness * 73.0) as u8,
                    (104.0 + brightness * 112.0) as u8,
                    (146.0 + brightness * 106.0) as u8,
                ];
                put(&mut frame, x, y, if trail == 0 { '/' } else { '.' }, color);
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
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            bubbles: Vec::new(),
            fish_phase: 0.0,
        };
        scene.seed_bubbles();
        scene
    }

    fn seed_bubbles(&mut self) {
        let mut rng = rand::rng();
        self.bubbles = (0..58)
            .map(|_| Bubble {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.0..self.height.max(1) as f32),
                speed: rng.random_range(2.0..8.5),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
            })
            .collect();
    }
}

fn stone_block(
    frame: &mut Frame,
    left: isize,
    top: isize,
    right: isize,
    bottom: isize,
    stone: [u8; 3],
    edge: [u8; 3],
) {
    if frame.is_empty() || frame[0].is_empty() {
        return;
    }
    let max_x = frame[0].len() as isize - 1;
    let max_y = frame.len() as isize - 1;
    let left = left.max(0);
    let right = right.min(max_x);
    let top = top.max(0);
    let bottom = bottom.min(max_y);
    if left > right || top > bottom {
        return;
    }

    for y in top..=bottom {
        for x in left..=right {
            let border = x == left || x == right || y == top || y == bottom;
            let course = (y - top) % 4 == 0;
            let joint = (x - left) % 7 == 0;
            let variation = hash((x / 3) as i32, (y / 2) as i32) % 7;
            let character = if border {
                if y == top { '_' } else { '|' }
            } else if course {
                '-'
            } else if joint {
                ':'
            } else if variation == 0 {
                '+'
            } else {
                '#'
            };
            let color = if border {
                edge
            } else if course {
                mix(stone, [83, 160, 169], 0.23)
            } else {
                mix(stone, [2, 20, 34], variation as f32 * 0.035)
            };
            put(frame, x, y, character, color);
        }
    }
}

fn stone_spire(frame: &mut Frame, center_x: isize, peak_y: isize, base_y: isize, half_width: isize) {
    if base_y <= peak_y || half_width <= 0 {
        return;
    }
    for y in peak_y..=base_y {
        let progress = (y - peak_y) as f32 / (base_y - peak_y).max(1) as f32;
        let half = (progress * half_width as f32).round() as isize;
        for dx in -half..=half {
            let edge = dx.abs() == half;
            let character = if edge {
                if dx < 0 { '/' } else { '\\' }
            } else if (dx + y) % 4 == 0 {
                '-'
            } else {
                '#'
            };
            let color = if edge { [60, 153, 169] } else { [18, 83, 105] };
            put(frame, center_x + dx, y, character, color);
        }
    }
}


fn ruin_wall(
    frame: &mut Frame,
    left: isize,
    top: isize,
    right: isize,
    bottom: isize,
    stone: [u8; 3],
) {
    if frame.is_empty() || frame[0].is_empty() || right < left || bottom < top {
        return;
    }
    let max_x = frame[0].len() as isize - 1;
    let max_y = frame.len() as isize - 1;
    for x in left.max(0)..=right.min(max_x) {
        let chips = (hash(x as i32, 419) % 7) as isize;
        let broken_top = top + chips;
        for y in broken_top.max(0)..=bottom.min(max_y) {
            let course = (y - broken_top) % 5 == 0;
            let joint = (x - left) % 8 == 0;
            let wear = hash((x / 2) as i32, (y / 2) as i32) % 9;
            let character = if y == broken_top {
                if wear % 2 == 0 { '^' } else { '_' }
            } else if course {
                '-'
            } else if joint {
                ':'
            } else if wear == 0 {
                '+'
            } else {
                '#'
            };
            let shade = if y == broken_top {
                mix(stone, [105, 174, 166], 0.34)
            } else {
                mix(stone, [1, 16, 29], wear as f32 * 0.025)
            };
            put(frame, x, y, character, shade);
        }
    }
}

fn reef_branch(
    frame: &mut Frame,
    base_x: isize,
    base_y: isize,
    height: isize,
    spread: isize,
    color: [u8; 3],
    phase: f32,
) {
    if height <= 0 {
        return;
    }
    for rise in 0..height {
        let sway = ((rise as f32 * 0.34 + phase).sin() * 1.2) as isize;
        let x = base_x + sway;
        let y = base_y - rise;
        let branch_color = mix(color, [112, 208, 190], rise as f32 / height.max(1) as f32 * 0.22);
        put(frame, x, y, if rise % 3 == 0 { 'Y' } else { '|' }, branch_color);
        if rise > height / 5 && rise % 3 == 1 {
            let reach = (spread * (rise as f32 / height as f32 * 0.9)).round() as isize;
            for side in [-1_isize, 1_isize] {
                for step in 1..=reach.max(1) {
                    let branch_x = x + side * step;
                    let branch_y = y - step / 2;
                    let ch = if step == reach.max(1) { '*' } else if side < 0 { '/' } else { '\\' };
                    put(frame, branch_x, branch_y, ch, mix(branch_color, [167, 224, 193], step as f32 / (spread.max(1) as f32) * 0.28));
                }
            }
        }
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
        self.fish_phase += dt * 0.42;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let cx = width as f32 * 0.5;
        let floor_y = (height as f32 * 0.82) as isize;
        let mut rng = rand::rng();

        // Deep, open water with soft caustics and suspended particles.
        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let caustic_a = (nx * 19.0 + self.time * 0.16 + (ny * 11.0).sin() * 1.8).sin();
                let caustic_b = (ny * 27.0 - self.time * 0.24 + (nx * 8.0).cos()).cos();
                let caustic = (caustic_a * caustic_b).max(0.0);
                let deep = mix([1, 8, 24], [4, 39, 54], ny * 0.92);
                let water = mix(deep, [18, 83, 91], caustic * 0.15);
                let motes = hash((x / 3) as i32, (y / 2) as i32) % 137 == 0;
                let character = if motes && (self.time * 0.7 + nx * 8.0 + ny * 5.0).sin() > -0.15 {
                    '.'
                } else {
                    ' '
                };
                frame[y][x] = Some(Cell { character, color: water });
            }
        }

        // Sunbeams taper through the water and shimmer across the broken stone.
        for beam in 0..6 {
            let origin = width as f32 * (0.07 + beam as f32 * 0.17);
            let drift = (self.time * 0.19 + beam as f32 * 1.6).sin() * width as f32 * 0.025;
            for y in 0..(height * 3 / 4) {
                let depth = y as f32 / height as f32;
                let beam_x = origin + drift + (depth * 7.0 + self.time * 0.11).sin() * depth * 2.8;
                let half = 0.5 + depth * 2.7;
                for dx in -(half as isize)..=(half as isize) {
                    if hash((beam_x as i32 + dx as i32) / 2, (y / 3) as i32) % 5 == 0 {
                        put(
                            &mut frame,
                            beam_x as isize + dx,
                            y as isize,
                            '.',
                            [24, 91, 106],
                        );
                    }
                }
            }
        }

        // Distant fragments of an ancient settlement sit behind the main ruin.
        ruin_wall(
            &mut frame,
            (width as f32 * 0.03) as isize,
            (height as f32 * 0.49) as isize,
            (width as f32 * 0.25) as isize,
            floor_y,
            [8, 49, 62],
        );
        ruin_wall(
            &mut frame,
            (width as f32 * 0.75) as isize,
            (height as f32 * 0.47) as isize,
            (width as f32 * 0.97) as isize,
            floor_y,
            [7, 45, 59],
        );
        for x in [
            (width as f32 * 0.11) as isize,
            (width as f32 * 0.89) as isize,
        ] {
            for y in (height as f32 * 0.35) as isize..floor_y {
                let chip = hash(x as i32, y as i32) % 8;
                if chip > 1 {
                    put(
                        &mut frame,
                        x + ((y as f32 * 0.11).sin() * 1.5) as isize,
                        y,
                        if chip % 3 == 0 { ':' } else { '|' },
                        [30, 104, 112],
                    );
                }
            }
        }

        // The central structure is a collapsed sanctuary, not an intact castle:
        // broken arch stones, snapped pillars, missing roof sections and open water.
        let arch_left = width as f32 * 0.23;
        let arch_right = width as f32 * 0.77;
        let arch_span = (arch_right - arch_left).max(1.0);
        for x in arch_left as isize..=arch_right as isize {
            let t = (x as f32 - arch_left) / arch_span;
            let arch_y = height as f32 * 0.39 - (t * std::f32::consts::PI).sin() * height as f32 * 0.19;
            let noise = hash(x as i32, 283) % 100;
            if noise > 17 {
                for thickness in 0..3 {
                    let y = arch_y as isize + thickness;
                    let ch = if noise % 4 == 0 { '+' } else if thickness == 0 { '_' } else { '#' };
                    put(&mut frame, x, y, ch, [39, 119, 124]);
                }
            }
        }

        // Some arch stones have fallen; the rubble below is deliberately uneven.
        for rubble in 0..21 {
            let seed = hash(rubble, 811);
            let x = (width as f32 * (0.18 + (seed % 640) as f32 / 1000.0)) as isize;
            let y = (height as f32 * (0.60 + ((seed >> 8) % 170) as f32 / 1000.0)) as isize;
            let size = 1 + (seed % 3) as isize;
            for dy in 0..size {
                for dx in 0..=size {
                    put(&mut frame, x + dx, y + dy, if dy == 0 { '^' } else { '#' }, [23, 86, 96]);
                }
            }
        }

        // Four weather-worn columns hold only fragments of the ancient facade.
        let pillars = [
            (width as f32 * 0.31, height as f32 * 0.33),
            (width as f32 * 0.43, height as f32 * 0.42),
            (width as f32 * 0.57, height as f32 * 0.39),
            (width as f32 * 0.69, height as f32 * 0.31),
        ];
        for (index, (px, top)) in pillars.into_iter().enumerate() {
            let x = px as isize;
            let top_y = (top * height as f32) as isize;
            let bottom = floor_y - 1;
            let half = if index == 0 || index == 3 { 2 } else { 1 };
            for y in top_y..bottom {
                let weather = hash(x as i32, y as i32) % 7;
                for dx in -half..=half {
                    let edge = dx.abs() == half;
                    let ch = if edge { '|' } else if (y - top_y) % 6 == 0 { '-' } else if weather == 0 { ':' } else { '#' };
                    let tint = if edge { [62, 150, 151] } else { [20, 77, 89] };
                    put(&mut frame, x + dx, y, ch, tint);
                }
            }
            // Capitals and fractured ledges make the pillars read as carved stone.
            for dx in -(half + 2)..=(half + 2) {
                put(&mut frame, x + dx, top_y, '_', [83, 164, 157]);
                if index % 2 == 0 {
                    put(&mut frame, x + dx, top_y + 1, '-', [43, 119, 128]);
                }
            }
        }

        // A low broken wall remains between the columns, leaving the sanctuary open.
        ruin_wall(
            &mut frame,
            (width as f32 * 0.36) as isize,
            (height as f32 * 0.57) as isize,
            (width as f32 * 0.64) as isize,
            floor_y - 1,
            [13, 66, 77],
        );
        // Carved openings in the surviving wall reveal the dark water behind it.
        for x in [
            (width as f32 * 0.45) as isize,
            (width as f32 * 0.55) as isize,
        ] {
            for y in (height as f32 * 0.62) as isize..floor_y {
                put(&mut frame, x - 1, y, '[', [69, 157, 151]);
                put(&mut frame, x, y, ' ', [3, 25, 38]);
                put(&mut frame, x + 1, y, ']', [69, 157, 151]);
            }
        }

        // Tilted columns and hanging kelp emphasize how long the site has slept.
        for lean in 0..2 {
            let start_x = width as f32 * if lean == 0 { 0.20 } else { 0.80 };
            let start_y = height as f32 * 0.45;
            for step in 0..(height as f32 * 0.30) as isize {
                let t = step as f32 / (height as f32 * 0.30).max(1.0);
                let x = start_x + (if lean == 0 { 1.0 } else { -1.0 }) * t * width as f32 * 0.045;
                let y = start_y + step as f32;
                put(&mut frame, x as isize, y as isize, if step % 4 == 0 { '/' } else { '|' }, [38, 125, 131]);
                if step % 5 == 0 {
                    put(&mut frame, x as isize + 1, y as isize, '#', [24, 79, 91]);
                }
            }
        }

        // Reef growth frames the ruins on both sides: branching coral, sea fans,
        // sponges and bright polyps rise out of the rocky seabed.
        let reef_colors = [
            [43, 166, 157],
            [189, 113, 111],
            [218, 147, 91],
            [109, 172, 119],
            [103, 153, 195],
        ];
        let reef_sites = [
            (width as f32 * 0.045, 0.26_f32, 0.12_f32, 1.0_f32),
            (width as f32 * 0.14, 0.19, 0.09, 2.0),
            (width as f32 * 0.87, 0.23, 0.11, 3.0),
            (width as f32 * 0.96, 0.30, 0.13, 4.0),
            (width as f32 * 0.24, 0.10, 0.09, 5.0),
            (width as f32 * 0.77, 0.11, 0.09, 6.0),
        ];
        for (index, (site_x, relative_height, spread, phase)) in reef_sites.into_iter().enumerate() {
            let base_x = site_x as isize;
            let coral_height = (height as f32 * relative_height).max(3.0) as isize;
            let base = floor_y + (index as isize % 3);
            reef_branch(
                &mut frame,
                base_x,
                base,
                coral_height,
                (width as f32 * spread).max(2.0) as isize,
                reef_colors[index % reef_colors.len()],
                self.time * 0.22 + phase,
            );
            if index < 4 {
                reef_branch(
                    &mut frame,
                    base_x + if index % 2 == 0 { 3 } else { -3 },
                    base,
                    (coral_height as f32 * 0.68) as isize,
                    (width as f32 * spread * 0.55).max(2.0) as isize,
                    reef_colors[(index + 2) % reef_colors.len()],
                    self.time * 0.18 + phase * 1.7,
                );
            }
        }

        // Soft anemones and sponge clusters add a little colour at the seabed.
        for colony in 0..14 {
            let seed = hash(colony, 1207);
            let x = (width as f32 * (0.04 + (seed % 920) as f32 / 1000.0)) as isize;
            let y = floor_y + 1 + ((seed >> 10) % 4) as isize;
            let tint = reef_colors[(seed as usize) % reef_colors.len()];
            let pulse = (self.time * 1.1 + colony as f32).sin() > 0.25;
            for dx in -2..=2 {
                put(
                    &mut frame,
                    x + dx,
                    y,
                    if pulse && dx.abs() == 2 { '*' } else { 'o' },
                    mix(tint, [184, 218, 165], 0.22),
                );
            }
        }

        // Seagrass and small rocks break up the foreground sand.
        for tuft in 0..(width / 3).max(1) {
            let seed = hash(tuft as i32, 1901);
            let x = (seed as usize % width) as isize;
            let base = floor_y + 2 + ((seed >> 9) % 5) as isize;
            let blades = 2 + (seed % 3) as isize;
            for blade in 0..blades {
                let sway = (self.time * 0.8 + tuft as f32 * 0.9 + blade as f32).sin() * 1.6;
                let bx = x + blade - blades / 2;
                let height_blade = 2 + ((seed >> (blade as u32 + 3)) % 5) as isize;
                for rise in 0..height_blade {
                    put(
                        &mut frame,
                        bx + (sway * rise as f32 / height_blade.max(1) as f32) as isize,
                        base - rise,
                        if rise == height_blade - 1 { '^' } else { '/' },
                        [44, 131, 105],
                    );
                }
            }
        }

        // Fine silt drifts slowly through the open water in front of the ruins.
        for mote in 0..34 {
            let seed = hash(mote, 2311);
            let x = (seed as usize % width) as isize;
            let phase = self.time * (0.35 + (seed % 7) as f32 * 0.04) + mote as f32;
            let y = ((seed >> 9) as f32 % height as f32 + phase.sin() * 1.6).rem_euclid(height as f32) as isize;
            put(&mut frame, x, y, '.', [68, 143, 148]);
        }

        // Bubbles rise past the coral while tiny schools of fish cross the ruin.
        for bubble in &mut self.bubbles {
            bubble.y -= bubble.speed * dt;
            bubble.phase += dt;
            if bubble.y < 0.0 {
                bubble.y = height as f32;
                bubble.x = rng.random_range(0.0..width as f32);
            }
            let x = (bubble.x + (bubble.phase * 1.5).sin() * 1.5) as isize;
            put(
                &mut frame,
                x,
                bubble.y as isize,
                if bubble.speed > 5.5 { 'o' } else { '.' },
                [91, 197, 200],
            );
        }

        for fish in 0..6 {
            let y = (height as f32 * (0.24 + fish as f32 * 0.105)
                + (self.fish_phase * 1.15 + fish as f32).sin() * 1.5) as isize;
            let travel = (self.fish_phase * (5.0 + fish as f32)
                + fish as f32 * 15.0) % (width as f32 + 24.0);
            let x = travel as isize - 12;
            let facing = if fish % 2 == 0 { '>' } else { '<' };
            let tint = [
                83 + fish as u8 * 8,
                171 + fish as u8 * 7,
                178 + fish as u8 * 9,
            ];
            put(&mut frame, x, y, facing, tint);
            put(&mut frame, x + if facing == '>' { -1 } else { 1 }, y, '.', tint);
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
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            embers: Vec::new(),
        };
        scene.seed_embers();
        scene
    }

    fn seed_embers(&mut self) {
        let mut rng = rand::rng();
        self.embers = (0..190)
            .map(|_| Ember {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.0..self.height.max(1) as f32),
                rise: rng.random_range(4.0..16.0),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
            })
            .collect();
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
        let center = width as f32 * 0.53;
        let base_y = height as f32 * 0.86;
        let crater_y = height as f32 * 0.21;
        let crater_half = (width as f32 * 0.055).max(2.0);
        let mountain_half = width as f32 * 0.47;

        // A bruised dusk sky, brightening at the horizon from the volcano's glow.
        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let ash_band = (nx * 8.0 + ny * 13.0 + self.time * 0.08).sin();
                let sky = mix([7, 8, 19], [73, 24, 23], (ny * 0.92).clamp(0.0, 1.0));
                let horizon_glow = ((1.0 - (ny - 0.66).abs() * 3.0).max(0.0)) * 0.20;
                let color = mix(sky, [144, 43, 22], (horizon_glow + ash_band.max(0.0) * 0.035).clamp(0.0, 0.24));
                frame[y][x] = Some(Cell { character: ' ', color });
            }
        }

        // Distant caldera ridges frame the main volcano.
        for x in 0..width {
            let nx = x as f32 / width as f32;
            let far_left = height as f32 * (0.66 + (nx * 17.0).sin() * 0.045 + (nx * 31.0).cos() * 0.018);
            if (x as f32) < center - mountain_half * 0.55 && (height as f32) > far_left {
                for y in far_left as usize..height {
                    put(&mut frame, x as isize, y as isize, if y as f32 - far_left < 1.5 { '^' } else { '#' }, [29, 22, 30]);
                }
            }
            let far_right = height as f32 * (0.70 + (nx * 13.0).cos() * 0.04 + (nx * 27.0).sin() * 0.018);
            if (x as f32) > center + mountain_half * 0.55 && (height as f32) > far_right {
                for y in far_right as usize..height {
                    put(&mut frame, x as isize, y as isize, if y as f32 - far_right < 1.5 { '^' } else { '#' }, [35, 22, 29]);
                }
            }
        }

        // The central stratovolcano has a broad sloping cone and a visibly
        // recessed caldera instead of a generic saw-tooth mountain range.
        for x in 0..width {
            let dx = (x as f32 - center).abs();
            if dx > mountain_half {
                continue;
            }
            let surface_y = if dx <= crater_half {
                crater_y + (1.0 - dx / crater_half) * height as f32 * 0.065
            } else {
                let slope = ((dx - crater_half) / (mountain_half - crater_half).max(1.0)).clamp(0.0, 1.0);
                crater_y + slope * (base_y - crater_y)
            };
            let wobble = (x as f32 * 0.18 + self.time * 0.12).sin() * 0.8;
            let surface = (surface_y + wobble).max(0.0) as usize;
            for y in surface..height {
                let progress = (y as f32 - surface as f32) / (base_y - surface as f32).max(1.0);
                let fractured = hash((x / 2) as i32, (y / 3) as i32) % 11;
                let char = if y == surface {
                    '^'
                } else if fractured < 2 {
                    ':'
                } else if fractured < 5 {
                    '#'
                } else {
                    '%'
                };
                let color = if y == surface {
                    [104, 51, 40]
                } else {
                    mix([42, 28, 32], [15, 13, 23], progress * 0.55)
                };
                put(&mut frame, x as isize, y as isize, char, color);
            }
        }

        // The caldera rim glows through cracks around a dark, sunken crater.
        for side in [-1.0_f32, 1.0] {
            let rim_x = center + side * crater_half;
            for offset in 0..=(crater_half as isize + 2) {
                let x = (rim_x + side * offset as f32 * 0.22) as isize;
                put(&mut frame, x, crater_y as isize, if offset % 2 == 0 { '=' } else { '^' }, [255, 137, 55]);
            }
        }
        let crater_floor = (crater_y + height as f32 * 0.065) as isize;
        for x in (center - crater_half * 0.72) as isize..=(center + crater_half * 0.72) as isize {
            let pulse = (x as f32 * 0.6 - self.time * 2.5).sin() * 0.5 + 0.5;
            put(
                &mut frame,
                x,
                crater_floor,
                if pulse > 0.72 { '*' } else { '~' },
                mix([175, 35, 19], [255, 214, 100], pulse),
            );
        }

        // Two branching lava falls pour from the rim down the volcano's flanks.
        for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            for y in crater_y as usize..height {
                let progress = (y as f32 - crater_y) / (base_y - crater_y).max(1.0);
                let drift = (progress * 8.0 + self.time * 0.55 + index as f32 * 2.1).sin()
                    * (1.0 + progress * 2.8);
                let x_center = center + side * (crater_half * 0.78 + progress * mountain_half * 0.69) + drift;
                let stream_half = 0.8 + progress * 1.5;
                for offset in -(stream_half as isize)..=(stream_half as isize) {
                    let edge = offset.abs() as f32 / stream_half.max(1.0);
                    let pulse = (y as f32 * 0.27 - self.time * 3.1 + offset as f32 * 0.7).sin() * 0.5 + 0.5;
                    let ch = if edge > 0.75 { ':' } else if pulse > 0.82 { '*' } else if edge < 0.28 { '=' } else { '~' };
                    let color = if edge > 0.75 {
                        [139, 51, 28]
                    } else {
                        mix([255, 226, 124], [211, 51, 16], edge * 0.72 + (1.0 - pulse) * 0.12)
                    };
                    put(&mut frame, x_center as isize + offset, y as isize, ch, color);
                }
            }
        }

        // A turbulent smoke column rises from the crater and bends in the wind.
        for y in 0..(crater_y as usize).min(height) {
            let progress = 1.0 - y as f32 / crater_y.max(1.0);
            let plume_center = center + (self.time * 0.34 + progress * 3.0).sin() * width as f32 * 0.035;
            let plume_half = 1.0 + progress * width as f32 * 0.10;
            for x in (plume_center - plume_half) as isize..=(plume_center + plume_half) as isize {
                let density = (x as f32 - plume_center).abs() / plume_half.max(1.0);
                let grain = hash((x / 2) as i32, (y / 2) as i32) % 100;
                if density < 1.0 && grain < (46.0 - density * 20.0) as u32 {
                    let shade = (62.0 - progress * 23.0 + (grain % 11) as f32) as u8;
                    put(&mut frame, x, y as isize, if grain % 3 == 0 { 'o' } else { '~' }, [shade, shade - 5, shade + 7]);
                }
            }
        }

        // Glowing fissures split the basalt apron in the foreground.
        for fissure in 0..5 {
            let start_x = width as f32 * (0.12 + fissure as f32 * 0.18);
            for y in (height as f32 * 0.82) as usize..height {
                let progress = (y as f32 / height as f32 - 0.82) / 0.18;
                let x = start_x + (progress * 5.0 + self.time * 0.08 + fissure as f32).sin() * 3.0;
                put(&mut frame, x as isize, y as isize, if progress > 0.55 { '=' } else { ':' }, [186, 58, 25]);
            }
        }

        // Ash and incandescent fragments spiral upward; every particle has its
        // own drift, speed and flicker rather than sharing a single loop.
        for ember in &mut self.embers {
            ember.y -= ember.rise * dt;
            ember.x += (ember.phase + self.time * 0.9).sin() * dt * 3.8;
            ember.phase += dt * (0.8 + ember.rise * 0.04);
            if ember.y < 0.0 {
                ember.y = height as f32;
                ember.x = rand::rng().random_range(0.0..width as f32);
            }
            let glow = (ember.phase * 2.4).sin() * 0.5 + 0.5;
            let bright = ember.rise > 11.0 && glow > 0.72;
            let color = if bright {
                [255, (151.0 + glow * 90.0) as u8, (48.0 + glow * 50.0) as u8]
            } else {
                [128, (55.0 + glow * 70.0) as u8, (35.0 + glow * 34.0) as u8]
            };
            put(&mut frame, ember.x as isize, ember.y as isize, if bright { '*' } else { '.' }, color);
        }

        frame
    }
}


#[derive(Clone, Copy)]
struct FallingLeaf {
    x: f32,
    y: f32,
    speed: f32,
    drift: f32,
    phase: f32,
    tint: u8,
}

fn canopy_patch(
    frame: &mut Frame,
    center_x: isize,
    center_y: isize,
    radius_x: isize,
    radius_y: isize,
    color: [u8; 3],
    seed: i32,
    time: f32,
) {
    if radius_x <= 0 || radius_y <= 0 {
        return;
    }
    for y in (center_y - radius_y).max(0)..=(center_y + radius_y).min(frame.len() as isize - 1) {
        for x in (center_x - radius_x).max(0)..=(center_x + radius_x).min(frame[0].len() as isize - 1) {
            let nx = (x - center_x) as f32 / radius_x as f32;
            let ny = (y - center_y) as f32 / radius_y as f32;
            let edge = nx * nx + ny * ny;
            let noise = hash(x as i32 + seed, y as i32 - seed);
            if edge < 1.0 + (noise % 13) as f32 * 0.012 && noise % 100 > 13 {
                let flutter = (time * 0.18 + x as f32 * 0.035 + y as f32 * 0.08).sin() * 0.06;
                let shade = ((noise >> 8) % 100) as f32 / 100.0;
                let tint = mix(color, [92, 139, 83], shade * 0.24 + flutter.abs());
                let ch = match noise % 9 {
                    0 => '*',
                    1 | 2 => ',',
                    3 => '+',
                    _ => '~',
                };
                put(frame, x, y, ch, tint);
            }
        }
    }
}

fn forest_trunk(
    frame: &mut Frame,
    top_x: f32,
    top_y: isize,
    base_x: f32,
    base_y: isize,
    thickness: isize,
    color: [u8; 3],
) {
    if base_y <= top_y {
        return;
    }
    for y in top_y..=base_y {
        let t = (y - top_y) as f32 / (base_y - top_y).max(1) as f32;
        let center_x = top_x + (base_x - top_x) * t;
        let half = (thickness as f32 * (0.35 + t * 0.65)).round() as isize;
        for dx in -half..=half {
            let ch = if dx.abs() == half { '|' } else if (y + dx) % 6 == 0 { ':' } else { '#' };
            put(frame, center_x as isize + dx, y, ch, mix(color, [17, 29, 22], dx.abs() as f32 * 0.06));
        }
    }
}

pub struct WhisperingWoods {
    width: usize,
    height: usize,
    time: f32,
    leaves: Vec<FallingLeaf>,
}

impl WhisperingWoods {
    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self {
            width: width.max(1),
            height: height.max(1),
            time: 0.0,
            leaves: Vec::new(),
        };
        scene.seed_leaves();
        scene
    }

    fn seed_leaves(&mut self) {
        let mut rng = rand::rng();
        self.leaves = (0..46)
            .map(|_| FallingLeaf {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(0.0..self.height.max(1) as f32),
                speed: rng.random_range(2.0..6.5),
                drift: rng.random_range(-1.7..1.7),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                tint: rng.random_range(0..5),
            })
            .collect();
    }
}

impl Animation for WhisperingWoods {
    fn resize(&mut self, width: usize, height: usize) {
        if self.width != width || self.height != height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.seed_leaves();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let mut rng = rand::rng();

        // Gentle late-afternoon light fades into the cool shade beneath the trees.
        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let sun_haze = ((1.0 - (nx - 0.58).abs() * 2.2).max(0.0)
                    * (1.0 - (ny - 0.28).abs() * 2.8).max(0.0)) * 0.22;
                let base = mix([13, 29, 35], [91, 126, 91], (1.0 - ny) * 0.30 + 0.12);
                let light = mix(base, [190, 177, 119], sun_haze);
                frame[y][x] = Some(Cell { character: ' ', color: light });
            }
        }

        // Misty distant treeline and rolling woodland floor.
        for x in 0..width {
            let nx = x as f32 / width as f32;
            let ridge = height as f32 * (0.39
                + (nx * 11.0).sin() * 0.035
                + (nx * 23.0).cos() * 0.018);
            for y in ridge.max(0.0) as usize..height {
                let texture = hash((x / 2) as i32, (y / 2) as i32) % 11;
                let ground = mix([31, 65, 50], [17, 40, 35], (y as f32 / height as f32) * 0.72);
                let ch = if texture == 0 && y < height * 3 / 4 { ',' } else { ' ' };
                put(&mut frame, x as isize, y as isize, ch, ground);
            }
        }

        // Faraway tree silhouettes build depth without crowding the river opening.
        for index in 0..11 {
            let x = (width as f32 * (0.04 + index as f32 * 0.092)) as isize;
            let top = (height as f32 * (0.18 + (index as f32 * 1.7).sin().abs() * 0.10)) as isize;
            let base = (height as f32 * 0.67) as isize;
            let spread = (width as f32 * 0.055).max(2.0) as isize;
            canopy_patch(&mut frame, x, top + 2, spread, (height as f32 * 0.10).max(2.0) as isize,
                [27, 73, 55], index * 19, self.time);
            forest_trunk(&mut frame, x as f32, top + 4, x as f32, base, 1, [47, 74, 52]);
        }

        // Large framing trees: broad crowns, thick trunks and crooked branches.
        let foreground_trees = [
            (width as f32 * 0.015, 0.08_f32, 0.15_f32, 5_isize),
            (width as f32 * 0.19, 0.13, 0.115, 3),
            (width as f32 * 0.82, 0.12, 0.12, 3),
            (width as f32 * 0.985, 0.07, 0.16, 5),
        ];
        for (index, (x, top_ratio, spread_ratio, trunk_width)) in foreground_trees.into_iter().enumerate() {
            let top = (height as f32 * top_ratio) as isize;
            let canopy_y = (height as f32 * (top_ratio + 0.09)) as isize;
            let spread = (width as f32 * spread_ratio).max(3.0) as isize;
            canopy_patch(&mut frame, x as isize, canopy_y, spread, (height as f32 * 0.16).max(3.0) as isize,
                [27, 83, 56], 101 + index as i32 * 31, self.time);
            canopy_patch(&mut frame, x as isize - spread / 2, canopy_y + 2, spread * 2 / 3,
                (height as f32 * 0.105).max(2.0) as isize, [42, 103, 66], 211 + index as i32 * 17, self.time);
            forest_trunk(&mut frame, x as f32, top + 5, x as f32 + (index as f32 - 1.5) * 1.4,
                (height as f32 * 0.95) as isize, trunk_width, [78, 70, 47]);

            let branch_y = top + (height as f32 * 0.25) as isize;
            let branch_len = (width as f32 * 0.075).max(3.0) as isize;
            for side in [-1_isize, 1_isize] {
                for step in 0..branch_len {
                    let bx = x as isize + side * step;
                    let by = branch_y - step / 3;
                    put(&mut frame, bx, by, if side < 0 { '/' } else { '\\' }, [76, 80, 52]);
                    if step % 3 == 0 {
                        put(&mut frame, bx, by - 1, '~', [48, 101, 63]);
                    }
                }
            }
        }

        // A few fern-like plants and mossy banks line the lower clearing.
        for patch in 0..18 {
            let seed = hash(patch, 3029);
            let x = (seed as usize % width) as isize;
            let base_y = (height as f32 * (0.76 + (seed % 18) as f32 / 100.0)) as isize;
            for blade in 0..4 {
                let lean = ((patch as f32 * 0.7 + blade as f32).sin() * 2.2) as isize;
                for rise in 0..(2 + (seed % 4) as isize) {
                    put(&mut frame, x + lean + blade - 2, base_y - rise,
                        if rise == 0 { ',' } else { '/' }, [73, 127, 75]);
                }
            }
        }

        // The narrow stream meanders out of the forest and widens toward the viewer.
        for y in (height as f32 * 0.36) as usize..height {
            let depth = (y as f32 / height as f32 - 0.36) / 0.64;
            let curve = (depth * 5.3 + self.time * 0.08).sin() * width as f32 * 0.075;
            let center = width as f32 * 0.53 + curve - depth * width as f32 * 0.035;
            let half = width as f32 * (0.012 + depth * 0.205);
            for x in 0..width {
                let distance = (x as f32 - center).abs();
                if distance <= half {
                    let across = distance / half.max(1.0);
                    let ripple = (x as f32 * 0.32 + y as f32 * 0.14 - self.time * 1.9
                        + (depth * 8.0).sin()).sin();
                    let sparkle = (ripple * 0.5 + 0.5) * (1.0 - across * 0.55);
                    let color = mix([16, 59, 66], [91, 157, 151], sparkle * 0.72);
                    let ch = if sparkle > 0.81 && hash(x as i32, y as i32) % 3 == 0 { '=' }
                        else if ripple > 0.78 { '~' } else { ' ' };
                    put(&mut frame, x as isize, y as isize, ch, color);
                } else if distance <= half + 1.2 {
                    let bank = if (x + y) % 3 == 0 { ':' } else { '.' };
                    put(&mut frame, x as isize, y as isize, bank, [67, 103, 70]);
                }
            }
        }

        // Stones catch a little light along the stream bends.
        for rock in 0..13 {
            let seed = hash(rock, 4211);
            let y = (height as f32 * (0.49 + (seed % 43) as f32 / 100.0)) as isize;
            let depth = (y as f32 / height as f32 - 0.36).clamp(0.0, 1.0);
            let curve = (depth * 5.3 + self.time * 0.08).sin() * width as f32 * 0.075;
            let center = width as f32 * 0.53 + curve - depth * width as f32 * 0.035;
            let half = width as f32 * (0.012 + depth * 0.205);
            let side = if rock % 2 == 0 { -1.0_f32 } else { 1.0 };
            let x = (center + side * (half + 1.0 + (seed % 4) as f32)) as isize;
            put(&mut frame, x, y, if rock % 3 == 0 { 'o' } else { 'O' }, [107, 111, 77]);
            put(&mut frame, x + 1, y, '.', [133, 139, 99]);
        }

        // Slow leaves tumble through the light; a few tiny fireflies hover near the bank.
        let leaf_colors = [
            [190, 144, 76],
            [211, 171, 91],
            [147, 133, 76],
            [194, 111, 66],
            [130, 157, 88],
        ];
        for leaf in &mut self.leaves {
            leaf.y += leaf.speed * dt;
            leaf.x += (leaf.drift + (leaf.phase + self.time * 1.25).sin() * 1.7) * dt;
            leaf.phase += dt * (0.65 + leaf.speed * 0.08);
            if leaf.y > height as f32 + 1.0 {
                leaf.y = -rng.random_range(0.0..(height as f32 * 0.25).max(1.0));
                leaf.x = rng.random_range(0.0..width as f32);
                leaf.speed = rng.random_range(2.0..6.5);
                leaf.drift = rng.random_range(-1.7..1.7);
                leaf.tint = rng.random_range(0..5);
            }
            if leaf.x < -1.0 {
                leaf.x = width as f32;
            } else if leaf.x > width as f32 {
                leaf.x = 0.0;
            }
            let color = leaf_colors[(leaf.tint as usize) % leaf_colors.len()];
            let glyph = if leaf.phase.sin() > 0.35 { '*' } else { ',' };
            put(&mut frame, leaf.x as isize, leaf.y as isize, glyph, color);
        }

        for firefly in 0..9 {
            let seed = hash(firefly, 5147);
            let x = (seed as usize % width) as isize;
            let base_y = (height as f32 * (0.57 + (seed % 28) as f32 / 100.0)) as isize;
            let y = base_y + ((self.time * 0.7 + firefly as f32).sin() * 1.6) as isize;
            if (self.time * 1.3 + firefly as f32 * 1.9).sin() > 0.28 {
                put(&mut frame, x, y, '.', [186, 190, 118]);
            }
        }

        frame
    }
}
