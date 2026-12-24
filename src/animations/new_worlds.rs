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
        let base_y = (height as f32 * 0.82) as usize;

        // Deep water and moving caustics establish an underwater atmosphere.
        for y in 0..height {
            let ny = y as f32 / height as f32;
            for x in 0..width {
                let nx = x as f32 / width as f32;
                let caustic_a = (nx * 23.0 + (ny * 13.0 - self.time * 0.42).sin() * 2.4).sin();
                let caustic_b = (ny * 29.0 + self.time * 0.31 + (nx * 9.0).cos()).cos();
                let caustic = (caustic_a * caustic_b).max(0.0);
                let deep = mix([2, 9, 27], [5, 37, 57], ny);
                let color = mix(deep, [25, 115, 139], caustic * 0.19);
                let character = if caustic > 0.76 && y < height / 2 { '.' } else { ' ' };
                frame[y][x] = Some(Cell { character, color });
            }
        }

        // Cold shafts from the surface pass behind the ruined fortress.
        for beam in 0..5 {
            let origin = width as f32 * (0.08 + beam as f32 * 0.21);
            let drift = (self.time * 0.23 + beam as f32 * 1.7).sin() * width as f32 * 0.025;
            for y in 0..(height * 3 / 4) {
                let depth = y as f32 / height as f32;
                let beam_x = origin + drift + (depth * 8.0 + self.time * 0.18).sin() * depth * 2.3;
                let half = 0.5 + depth * 3.2;
                for dx in -(half as isize)..=(half as isize) {
                    if hash((beam_x as i32 + dx as i32) / 2, (y / 3) as i32) % 4 == 0 {
                        put(&mut frame, beam_x as isize + dx, y as isize, '.', [27, 104, 139]);
                    }
                }
            }
        }

        // Distant broken turrets behind the main castle create real scale.
        stone_block(
            &mut frame,
            (width as f32 * 0.02) as isize,
            (height as f32 * 0.43) as isize,
            (width as f32 * 0.14) as isize,
            base_y as isize,
            [8, 48, 65],
            [25, 106, 126],
        );
        stone_spire(
            &mut frame,
            (width as f32 * 0.08) as isize,
            (height as f32 * 0.28) as isize,
            (height as f32 * 0.44) as isize,
            (width as f32 * 0.065).max(2.0) as isize,
        );
        stone_block(
            &mut frame,
            (width as f32 * 0.86) as isize,
            (height as f32 * 0.47) as isize,
            (width as f32 * 0.98) as isize,
            base_y as isize,
            [7, 43, 61],
            [24, 99, 119],
        );
        stone_spire(
            &mut frame,
            (width as f32 * 0.92) as isize,
            (height as f32 * 0.32) as isize,
            (height as f32 * 0.48) as isize,
            (width as f32 * 0.06).max(2.0) as isize,
        );

        // A huge outer curtain wall anchors the whole structure.
        let wall_top = (height as f32 * 0.57) as isize;
        let wall_bottom = (height as f32 * 0.82) as isize;
        let wall_left = (width as f32 * 0.10) as isize;
        let wall_right = (width as f32 * 0.90) as isize;
        stone_block(
            &mut frame,
            wall_left,
            wall_top,
            wall_right,
            wall_bottom,
            [13, 74, 91],
            [47, 150, 161],
        );
        for x in (wall_left..=wall_right).step_by(3) {
            if (x - wall_left) % 6 == 0 {
                put(&mut frame, x, wall_top - 1, '#', [49, 153, 166]);
                put(&mut frame, x + 1, wall_top - 1, '#', [35, 124, 145]);
            }
        }

        // Central keep: broad, tall, and visibly higher than the curtain wall.
        let keep_left = (cx - width as f32 * 0.16) as isize;
        let keep_right = (cx + width as f32 * 0.16) as isize;
        let keep_top = (height as f32 * 0.27) as isize;
        let keep_bottom = (height as f32 * 0.73) as isize;
        stone_block(
            &mut frame,
            keep_left,
            keep_top,
            keep_right,
            keep_bottom,
            [18, 91, 108],
            [69, 178, 181],
        );
        stone_spire(
            &mut frame,
            cx as isize,
            (height as f32 * 0.09) as isize,
            keep_top,
            (width as f32 * 0.17).max(5.0) as isize,
        );
        // A smaller lantern turret crowns the main roof.
        let lantern_top = (height as f32 * 0.19) as isize;
        let lantern_bottom = keep_top + 2;
        stone_block(
            &mut frame,
            cx as isize - (width as f32 * 0.045) as isize,
            lantern_top,
            cx as isize + (width as f32 * 0.045) as isize,
            lantern_bottom,
            [20, 105, 121],
            [76, 182, 188],
        );
        stone_spire(
            &mut frame,
            cx as isize,
            (height as f32 * 0.11) as isize,
            lantern_top,
            (width as f32 * 0.055).max(2.0) as isize,
        );

        // Two enormous gate towers, with crenellated parapets and pointed roofs.
        let tower_centers = [
            (width as f32 * 0.25) as isize,
            (width as f32 * 0.75) as isize,
        ];
        for (index, tower_x) in tower_centers.into_iter().enumerate() {
            let half = (width as f32 * 0.075).max(4.0) as isize;
            let top = (height as f32 * (0.32 + index as f32 * 0.025)) as isize;
            let bottom = wall_bottom;
            stone_block(
                &mut frame,
                tower_x - half,
                top,
                tower_x + half,
                bottom,
                [15, 83, 101],
                [61, 164, 174],
            );
            stone_spire(
                &mut frame,
                tower_x,
                top - (height as f32 * 0.17) as isize,
                top,
                half + 2,
            );
            for row in 0..3 {
                let wy = top + (height as f32 * (0.14 + row as f32 * 0.10)) as isize;
                put(&mut frame, tower_x - 2, wy, '[', [82, 189, 190]);
                put(&mut frame, tower_x - 1, wy, '|', [26, 142, 165]);
                put(&mut frame, tower_x + 1, wy, '|', [26, 142, 165]);
                put(&mut frame, tower_x + 2, wy, ']', [82, 189, 190]);
                put(&mut frame, tower_x, wy, if (self.time * 0.7 + row as f32).sin() > 0.75 { '*' } else { '.' }, [129, 231, 211]);
            }
            for dx in (-half..=half).step_by(3) {
                put(&mut frame, tower_x + dx, top - 1, '#', [68, 173, 180]);
            }
        }

        // Smaller corner turrets connect the great towers into a full fortress.
        for x in [
            (width as f32 * 0.13) as isize,
            (width as f32 * 0.87) as isize,
        ] {
            let top = (height as f32 * 0.45) as isize;
            stone_block(
                &mut frame,
                x - 3,
                top,
                x + 3,
                wall_bottom,
                [10, 62, 78],
                [39, 132, 145],
            );
            stone_spire(
                &mut frame,
                x,
                top - (height as f32 * 0.10) as isize,
                top,
                5,
            );
        }

        // The gate is a dark recessed arch with broad stairs leading into it.
        let gate_top = (height as f32 * 0.61) as isize;
        let gate_bottom = wall_bottom;
        let gate_half = (width as f32 * 0.055).max(3.0) as isize;
        for y in gate_top..=gate_bottom {
            let progress = (y - gate_top) as f32 / (gate_bottom - gate_top).max(1) as f32;
            let arch_half = (gate_half as f32 * (0.62 + progress * 0.38)) as isize;
            for dx in -arch_half..=arch_half {
                put(&mut frame, cx as isize + dx, y, if y == gate_top { '_' } else { ' ' }, [3, 23, 40]);
            }
        }
        put(&mut frame, cx as isize, gate_top + 3, '*', [84, 212, 204]);
        for step in 0..5 {
            let half = gate_half + step * 2;
            let y = gate_bottom + step;
            for x in cx as isize - half..=cx as isize + half {
                put(&mut frame, x, y, if (x - cx as isize).abs() % 3 == 0 { '=' } else { '-' }, [36, 118, 135]);
            }
        }

        // Stone buttresses and narrow illuminated windows break up blank walls.
        for side in [-1.0_f32, 1.0] {
            for buttress in 0..3 {
                let x = (cx + side * width as f32 * (0.22 + buttress as f32 * 0.075)) as isize;
                for y in (height as f32 * 0.54) as isize..wall_bottom {
                    let flare = ((y as f32 / height as f32 - 0.54) * 3.0).max(0.0) as isize;
                    put(&mut frame, x - flare, y, '/', [38, 133, 149]);
                    put(&mut frame, x + flare, y, '\\', [38, 133, 149]);
                }
            }
        }
        for y in [
            (height as f32 * 0.42) as isize,
            (height as f32 * 0.50) as isize,
            (height as f32 * 0.67) as isize,
        ] {
            for x in [
                (width as f32 * 0.43) as isize,
                (width as f32 * 0.57) as isize,
            ] {
                put(&mut frame, x - 1, y, '[', [111, 201, 191]);
                put(&mut frame, x, y, '|', [39, 146, 162]);
                put(&mut frame, x + 1, y, ']', [111, 201, 191]);
            }
        }

        // The submerged causeway disappears into the foreground silt.
        let road_y = (height as f32 * 0.84) as isize;
        for y in road_y..height as isize {
            let depth = (y - road_y) as f32 / height.max(1) as f32;
            let half = (width as f32 * (0.06 + depth * 0.12)) as isize;
            for x in cx as isize - half..=cx as isize + half {
                if (x + y) % 4 == 0 {
                    put(&mut frame, x, y, '=', [21, 90, 111]);
                } else {
                    put(&mut frame, x, y, '.', [12, 59, 78]);
                }
            }
        }

        // Bubbles and small fish drift in front of the castle, preserving scale.
        for bubble in &mut self.bubbles {
            bubble.y -= bubble.speed * dt;
            bubble.phase += dt;
            if bubble.y < 0.0 {
                bubble.y = height as f32;
                bubble.x = rand::rng().random_range(0.0..width as f32);
            }
            let x = (bubble.x + (bubble.phase * 1.7).sin() * 1.8) as isize;
            put(
                &mut frame,
                x,
                bubble.y as isize,
                if bubble.speed > 5.5 { 'o' } else { '.' },
                [82, 194, 206],
            );
        }

        for fish in 0..5 {
            let y = (height as f32 * (0.22 + fish as f32 * 0.13)
                + (self.fish_phase * 1.1 + fish as f32).sin() * 2.0) as isize;
            let travel = (self.fish_phase * (6.0 + fish as f32)
                + fish as f32 * 17.0) % (width as f32 + 24.0);
            let x = travel as isize - 12;
            let ch = if fish % 2 == 0 { '>' } else { '<' };
            let tint = [
                75 + fish as u8 * 10,
                164 + fish as u8 * 8,
                184 + fish as u8 * 7,
            ];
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
