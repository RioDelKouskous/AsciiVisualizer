use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

#[derive(Clone)]
struct WindowLight {
    dx: usize,
    dy: usize,
    color: [u8; 3],
    phase: f32,
}

struct CityBuilding {
    x: i32,
    base_y: i32,
    width: usize,
    height: usize,
    wall_color: [u8; 3],
    side_color: [u8; 3],
    roof_color: [u8; 3],
    windows: Vec<WindowLight>,
    antenna: bool,
    rooftop_detail: bool,
}

struct CityLight {
    x: usize,
    y: usize,
    character: char,
    color: [u8; 3],
    phase: f32,
    speed: f32,
}

struct CityRoad {
    y: f32,
    slope: f32,
    curve: f32,
    phase: f32,
    width: f32,
    major: bool,
}

struct Traffic {
    road: usize,
    progress: f32,
    speed: f32,
    direction: f32,
    lane_offset: f32,
    color: [u8; 3],
}

#[derive(Clone, Copy)]
enum AircraftKind {
    Airplane,
    Helicopter,
}

struct Aircraft {
    progress: f32,
    y: f32,
    speed: f32,
    direction: f32,
    kind: AircraftKind,
    blink_phase: f32,
}

pub struct Metropolis {
    width: usize,
    height: usize,
    time: f32,
    buildings: Vec<CityBuilding>,
    lights: Vec<CityLight>,
    roads: Vec<CityRoad>,
    traffic: Vec<Traffic>,
    aircraft: Vec<Aircraft>,
    glows: Vec<Glow>,
}

impl Metropolis {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            buildings: Vec::new(),
            lights: Vec::new(),
            roads: Vec::new(),
            traffic: Vec::new(),
            aircraft: Vec::new(),
            glows: Vec::new(),
        }
    }

    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }

        let x = x as usize;
        let y = y as usize;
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
        let mut x0 = start.0.round() as i32;
        let mut y0 = start.1.round() as i32;
        let x1 = end.0.round() as i32;
        let y1 = end.1.round() as i32;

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

            let doubled_error = 2 * error;
            if doubled_error >= dy {
                error += dy;
                x0 += sx;
            }
            if doubled_error <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn fill_polygon(frame: &mut Frame, points: &[(f32, f32)], character: char, color: [u8; 3]) {
        if points.len() < 3 || frame.is_empty() || frame[0].is_empty() {
            return;
        }

        let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min).floor() as i32;
        let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
        let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min).floor() as i32;
        let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;

        let start_x = min_x.max(0);
        let end_x = max_x.min(frame[0].len() as i32 - 1);
        let start_y = min_y.max(0);
        let end_y = max_y.min(frame.len() as i32 - 1);
        if start_x > end_x || start_y > end_y {
            return;
        }

        for y in start_y..=end_y {
            for x in start_x..=end_x {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let mut inside = false;
                let mut previous = points.len() - 1;

                for current in 0..points.len() {
                    let a = points[current];
                    let b = points[previous];
                    if (a.1 > py) != (b.1 > py) {
                        let crossing_x = (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0;
                        if px < crossing_x {
                            inside = !inside;
                        }
                    }
                    previous = current;
                }

                if inside {
                    Self::put(frame, x, y, character, color);
                }
            }
        }
    }

    fn scale_color(color: [u8; 3], amount: f32) -> [u8; 3] {
        [
            (color[0] as f32 * amount).clamp(0.0, 255.0) as u8,
            (color[1] as f32 * amount).clamp(0.0, 255.0) as u8,
            (color[2] as f32 * amount).clamp(0.0, 255.0) as u8,
        ]
    }

    fn choose_light_color(rng: &mut impl Rng) -> [u8; 3] {
        match rng.random_range(0..100) {
            0..=43 => [255, 190, 112],
            44..=70 => [255, 224, 177],
            71..=86 => [190, 216, 245],
            87..=95 => [255, 151, 83],
            _ => [245, 241, 220],
        }
    }

    fn make_building(
        rng: &mut impl Rng,
        x: i32,
        base_y: i32,
        width: usize,
        height: usize,
        depth: f32,
    ) -> CityBuilding {
        let mut windows = Vec::new();

        // Window rows and columns are deliberately aligned to make each facade readable.
        if width >= 4 && height >= 4 {
            for dy in (2..height.saturating_sub(1)).step_by(2) {
                for dx in (1..width.saturating_sub(1)).step_by(2) {
                    if rng.random_range(0..100) < 76 {
                        windows.push(WindowLight {
                            dx,
                            dy,
                            color: Self::choose_light_color(rng),
                            phase: rng.random_range(0.0..6.28),
                        });
                    }
                }
            }
        }

        let wall_brightness = 0.62 + depth * 0.48;
        let roof_brightness = 0.70 + depth * 0.45;

        CityBuilding {
            x,
            base_y,
            width,
            height,
            wall_color: Self::scale_color([29, 38, 51], wall_brightness),
            side_color: Self::scale_color([14, 21, 31], wall_brightness),
            roof_color: Self::scale_color([58, 68, 82], roof_brightness),
            windows,
            antenna: height >= 7 && rng.random_range(0..100) < 20,
            rooftop_detail: width >= 5 && rng.random_range(0..100) < 40,
        }
    }

    fn generate_city(&mut self) {
        self.buildings.clear();
        self.lights.clear();
        self.roads.clear();
        self.traffic.clear();
        self.aircraft.clear();

        if self.width == 0 || self.height == 0 {
            return;
        }

        let mut rng = rand::rng();
        let w = self.width as f32;
        let h = self.height as f32;

        // Fewer, much larger rows give the city a readable architectural silhouette.
        const BANDS: usize = 9;
        for band in 0..BANDS {
            let depth = band as f32 / (BANDS - 1) as f32;
            let base_y = h * (0.365 + depth * 0.605);

            let (min_width, max_width) = if depth < 0.25 {
                (2, 4)
            } else if depth < 0.65 {
                (3, 7)
            } else {
                (5, 11)
            };
            let min_height = if depth < 0.25 { 3 } else if depth < 0.65 { 4 } else { 5 };
            let max_height = (3.5 + depth * 10.5).round() as usize;

            let starting_offset = rng.random_range(0..=max_width) as i32;
            let mut cursor = -starting_offset;
            while cursor < self.width as i32 {
                let building_width = rng.random_range(min_width..=max_width);
                let building_height = rng.random_range(min_height..=max_height.max(min_height));
                let y_jitter = rng.random_range(-0.45_f32..0.45_f32);
                let building_y = (base_y + y_jitter).round() as i32;

                self.buildings.push(Self::make_building(
                    &mut rng,
                    cursor,
                    building_y,
                    building_width,
                    building_height,
                    depth,
                ));

                let gap = if depth < 0.25 {
                    rng.random_range(1..=2)
                } else {
                    rng.random_range(1..=2)
                };
                cursor += (building_width + gap) as i32;
            }
        }

        // A broad downtown cluster with taller towers and unmistakable silhouettes.
        let downtown_base = (h * 0.805).round() as i32;
        let towers: [(f32, usize, usize); 9] = [
            (0.285, 4, 10),
            (0.345, 5, 13),
            (0.405, 4, 11),
            (0.465, 6, 16),
            (0.535, 5, 14),
            (0.595, 4, 12),
            (0.655, 5, 15),
            (0.715, 4, 11),
            (0.765, 3, 9),
        ];

        for (index, (center, tower_width, tower_height)) in towers.into_iter().enumerate() {
            let x = (w * center).round() as i32 - (tower_width as i32 / 2);
            let base_y = downtown_base + rng.random_range(-1..=1);
            let mut tower = Self::make_building(
                &mut rng,
                x,
                base_y,
                tower_width,
                tower_height.min((self.height * 2 / 3).max(4)),
                0.92,
            );
            // Make the central towers more recognisable at a glance.
            tower.antenna = index == 3 || index == 6 || (index == 1 && rng.random_range(0..100) < 45);
            tower.rooftop_detail = index % 2 == 0;
            self.buildings.push(tower);
        }

        // A restrained number of distant lights fills gaps without becoming visual noise.
        let distant_light_count = self.width * self.height * 5 / 1000;
        for _ in 0..distant_light_count {
            let x = rng.random_range(0..self.width);
            let y_min = (h * 0.385).round() as usize;
            let y_max = (h * 0.67).round().max(y_min as f32 + 1.0) as usize;
            let y = rng.random_range(y_min..y_max).min(self.height - 1);
            self.lights.push(CityLight {
                x,
                y,
                character: if rng.random_range(0..100) < 88 { '.' } else { ':' },
                color: Self::scale_color(Self::choose_light_color(&mut rng), 0.52),
                phase: rng.random_range(0.0..6.28),
                speed: rng.random_range(0.45..0.9),
            });
        }

        // Three broad avenues, with the closest one deliberately the most prominent.
        for (index, position) in [0.595_f32, 0.755, 0.895].into_iter().enumerate() {
            self.roads.push(CityRoad {
                y: h * position,
                slope: rng.random_range(-h * 0.018..h * 0.018),
                curve: rng.random_range(0.35..0.85),
                phase: rng.random_range(0.0..6.28),
                width: if index == 1 { 2.0 } else { 1.45 },
                major: index != 2,
            });
        }

        // Traffic stays sparse enough to read as moving vehicles, not more city lights.
        for index in 0..17 {
            let road = if index % 3 == 0 { 0 } else { 1 };
            let direction = if index % 2 == 0 { 1.0 } else { -1.0 };
            self.traffic.push(Traffic {
                road,
                progress: rng.random_range(0.0..1.0),
                speed: rng.random_range(0.012..0.026),
                direction,
                lane_offset: if direction > 0.0 { -0.75 } else { 0.75 },
                color: if index % 4 == 0 {
                    [255, 105, 78]
                } else {
                    [255, 218, 157]
                },
            });
        }

        // Aircraft cross the open sky slowly, like distant traffic above the valley.
        self.aircraft.push(Aircraft {
            progress: 0.08,
            y: 0.205,
            speed: 0.018,
            direction: 1.0,
            kind: AircraftKind::Airplane,
            blink_phase: rng.random_range(0.0..6.28),
        });
        self.aircraft.push(Aircraft {
            progress: 0.88,
            y: 0.285,
            speed: 0.011,
            direction: -1.0,
            kind: AircraftKind::Helicopter,
            blink_phase: rng.random_range(0.0..6.28),
        });
    }

    fn draw_sky(&self, frame: &mut Frame) {
        if self.width == 0 || self.height == 0 {
            return;
        }

        let sky_height = (self.height as f32 * 0.25).round().max(1.0) as usize;
        for y in 0..sky_height {
            for x in (0..self.width).step_by(3) {
                let hash = (x as u32).wrapping_mul(374_761_393)
                    ^ (y as u32).wrapping_mul(668_265_263)
                    ^ 0x5f31_a2d7;
                if hash % 127 == 0 {
                    Self::put(frame, x as i32, y as i32, '.', [90, 106, 133]);
                } else if hash % 311 == 0 {
                    Self::put(frame, x as i32, y as i32, '+', [122, 138, 165]);
                }
            }
        }

        let moon_x = self.width as f32 * 0.82;
        let moon_y = self.height as f32 * 0.115;
        let radius = (self.height as f32 * 0.052).max(2.0);
        for y in (moon_y - radius * 1.8).floor() as i32..=(moon_y + radius * 1.8).ceil() as i32 {
            for x in (moon_x - radius * 1.8).floor() as i32..=(moon_x + radius * 1.8).ceil() as i32 {
                let distance = ((x as f32 - moon_x).powi(2) + (y as f32 - moon_y).powi(2)).sqrt();
                if distance <= radius {
                    let edge = (distance / radius).clamp(0.0, 1.0);
                    let color = [
                        (174.0 - edge * 20.0) as u8,
                        (190.0 - edge * 17.0) as u8,
                        (218.0 - edge * 12.0) as u8,
                    ];
                    Self::put(frame, x, y, if edge > 0.78 { 'o' } else if edge > 0.42 { ':' } else { '.' }, color);
                } else if distance < radius * 1.8 && (x + y).rem_euclid(5) == 0 {
                    Self::put(frame, x, y, '.', [43, 54, 74]);
                }
            }
        }

        for band in 0..3 {
            let y = (sky_height as f32 * (0.28 + band as f32 * 0.24)).round() as i32;
            let start = (band * 19 + self.width / 8) % self.width;
            let length = (self.width / 4).max(3);
            for step in 0..length {
                if step % 9 == 0 {
                    let x = (start + step) % self.width;
                    Self::put(frame, x as i32, y, '~', [43, 48, 57]);
                }
            }
        }
    }

    fn draw_mountains(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;

        let far_ridge = vec![
            (0.0, h * 0.275),
            (w * 0.08, h * 0.215),
            (w * 0.17, h * 0.245),
            (w * 0.28, h * 0.175),
            (w * 0.39, h * 0.225),
            (w * 0.51, h * 0.205),
            (w * 0.63, h * 0.16),
            (w * 0.75, h * 0.225),
            (w * 0.87, h * 0.185),
            (w, h * 0.245),
            (w, h * 0.385),
            (0.0, h * 0.385),
        ];
        Self::fill_polygon(frame, &far_ridge, '.', [20, 25, 34]);

        let nearer_ridge = vec![
            (0.0, h * 0.315),
            (w * 0.12, h * 0.285),
            (w * 0.23, h * 0.305),
            (w * 0.36, h * 0.265),
            (w * 0.49, h * 0.315),
            (w * 0.61, h * 0.275),
            (w * 0.75, h * 0.32),
            (w * 0.88, h * 0.285),
            (w, h * 0.305),
            (w, h * 0.405),
            (0.0, h * 0.405),
        ];
        Self::fill_polygon(frame, &nearer_ridge, '.', [12, 17, 25]);

        let ridge_points = [
            (0.0, h * 0.275),
            (w * 0.08, h * 0.215),
            (w * 0.17, h * 0.245),
            (w * 0.28, h * 0.175),
            (w * 0.39, h * 0.225),
            (w * 0.51, h * 0.205),
            (w * 0.63, h * 0.16),
            (w * 0.75, h * 0.225),
            (w * 0.87, h * 0.185),
            (w, h * 0.245),
        ];
        for pair in ridge_points.windows(2) {
            Self::line(frame, pair[0], pair[1], '_', [37, 43, 53]);
        }
    }

    fn draw_distant_skyline(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let towers: [(f32, f32, f32); 8] = [
            (0.045, 0.12, 0.034), (0.16, 0.19, 0.030), (0.29, 0.145, 0.040),
            (0.43, 0.22, 0.032), (0.59, 0.16, 0.036), (0.72, 0.205, 0.030),
            (0.86, 0.135, 0.040), (0.965, 0.18, 0.032),
        ];
        for (index, (center, height, width)) in towers.into_iter().enumerate() {
            let cx = (w * center).round() as i32;
            let tower_w = (w * width).round().max(2.0) as i32;
            let top = (h * (0.48 - height)).round() as i32;
            let base = (h * 0.49).round() as i32;
            let left = cx - tower_w / 2;
            let right = left + tower_w - 1;
            let shade = 0.78 + (index as f32 % 3.0) * 0.08;
            let wall = Self::scale_color([31, 40, 53], shade);
            for y in top..base {
                let inset = if y < top + 2 && index % 2 == 0 { 1 } else { 0 };
                for x in (left + inset)..=(right - inset).max(left + inset) {
                    let edge = x == left + inset || x == right - inset;
                    Self::put(frame, x, y, if edge { '|' } else if y == top { '=' } else { '#' }, wall);
                }
            }
            if index % 2 == 0 {
                Self::line(frame, (cx as f32, (top - 4) as f32), (cx as f32, top as f32), '|', [45, 56, 71]);
                Self::put(frame, cx, top - 5, '.', [73, 83, 97]);
            }
            for row in (top + 3..base).step_by(4) {
                if index % 3 == 0 { Self::put(frame, cx, row, '.', [57, 72, 82]); }
            }
        }
    }

    fn apply_distant_haze(&self, frame: &mut Frame) {
        let h = self.height as f32;
        let start_y = (h * 0.34) as usize;
        let end_y = (h * 0.68).min(h) as usize;
        for y in start_y..end_y {
            let ny = y as f32 / h.max(1.0);
            let band = (1.0 - ((ny - 0.515) / 0.19).abs()).clamp(0.0, 1.0);
            if band <= 0.0 { continue; }
            for x in 0..self.width {
                let flow = 0.5 + 0.5 * (x as f32 * 0.026 + ny * 9.0 - self.time * 0.075).sin();
                let alpha = band * (0.07 + flow * 0.075);
                if let Some(cell) = frame[y][x].as_mut() {
                    let haze = [86.0, 101.0, 119.0];
                    cell.color = [
                        (cell.color[0] as f32 * (1.0 - alpha) + haze[0] * alpha) as u8,
                        (cell.color[1] as f32 * (1.0 - alpha) + haze[1] * alpha) as u8,
                        (cell.color[2] as f32 * (1.0 - alpha) + haze[2] * alpha) as u8,
                    ];
                }
            }
        }
        // Fill only empty gaps in a second pass so the haze never erases buildings.
        for y in start_y..end_y {
            let ny = y as f32 / h.max(1.0);
            let band = (1.0 - ((ny - 0.515) / 0.19).abs()).clamp(0.0, 1.0);
            if band < 0.45 { continue; }
            for x in (0..self.width).step_by(2) {
                let flow = 0.5 + 0.5 * (x as f32 * 0.026 + ny * 9.0 - self.time * 0.075).sin();
                if flow > 0.84 && frame[y][x].is_none() {
                    Self::put(frame, x as i32, y as i32, '~', [48, 60, 75]);
                }
            }
        }
    }

    fn draw_aircraft(&self, frame: &mut Frame) {
        for aircraft in &self.aircraft {
            let x = if aircraft.direction > 0.0 {
                aircraft.progress * self.width as f32
            } else {
                (1.0 - aircraft.progress) * self.width as f32
            };
            let y = aircraft.y * self.height as f32;
            let dir = if aircraft.direction > 0.0 { 1.0 } else { -1.0 };
            let body = [174, 187, 199];
            let highlight = [215, 224, 230];
            let ix = x.round() as i32;
            let iy = y.round() as i32;

            match aircraft.kind {
                AircraftKind::Airplane => {
                    // A small side-on aircraft: long fuselage, swept wings and tail.
                    for offset in -4..=4 {
                        Self::put(frame, ix + offset * dir as i32, iy, '-', body);
                    }
                    Self::put(frame, ix + (4.0 * dir) as i32, iy, if dir > 0.0 { '>' } else { '<' }, highlight);
                    Self::put(frame, ix - (4.0 * dir) as i32, iy, '|', body);
                    Self::line(
                        frame,
                        (ix as f32 - 1.0 * dir, iy as f32),
                        (ix as f32 + 1.0 * dir, iy as f32 - 2.0),
                        '/',
                        highlight,
                    );
                    Self::line(
                        frame,
                        (ix as f32 - 1.0 * dir, iy as f32),
                        (ix as f32 + 1.0 * dir, iy as f32 + 2.0),
                        '\\',
                        body,
                    );
                    Self::line(
                        frame,
                        (ix as f32 - 3.0 * dir, iy as f32),
                        (ix as f32 - 4.0 * dir, iy as f32 - 1.0),
                        '/',
                        body,
                    );
                }
                AircraftKind::Helicopter => {
                    // Rotor, cabin, tail boom and skids make the second aircraft distinct.
                    Self::line(
                        frame,
                        (ix as f32 - 4.0, iy as f32 - 2.0),
                        (ix as f32 + 4.0, iy as f32 - 2.0),
                        '-',
                        highlight,
                    );
                    Self::put(frame, ix, iy - 1, '|', body);
                    for offset in -2..=2 {
                        Self::put(frame, ix + offset, iy, if offset.abs() == 2 { '[' } else { '#' }, body);
                    }
                    Self::line(
                        frame,
                        (ix as f32 + 2.0 * dir, iy as f32),
                        (ix as f32 + 6.0 * dir, iy as f32 - 1.0),
                        '-',
                        body,
                    );
                    Self::put(frame, ix + (6.0 * dir) as i32, iy - 2, '+', highlight);
                    Self::line(
                        frame,
                        (ix as f32 - 2.0, iy as f32 + 2.0),
                        (ix as f32 + 2.0, iy as f32 + 2.0),
                        '_',
                        body,
                    );
                }
            }

            let blink = (self.time * 2.8 + aircraft.blink_phase).sin() > 0.25;
            if blink {
                Self::put(frame, ix - 2, iy - 1, '*', [255, 76, 70]);
                Self::put(frame, ix + 2, iy - 1, '*', [110, 205, 255]);
            }
        }
    }

    fn draw_lights(&self, frame: &mut Frame) {
        for light in &self.lights {
            let pulse = 0.88 + (self.time * light.speed + light.phase).sin() * 0.08;
            Self::put(
                frame,
                light.x as i32,
                light.y as i32,
                light.character,
                Self::scale_color(light.color, pulse),
            );
        }
    }

    fn draw_buildings(&self, frame: &mut Frame) {
        // Far rows are drawn first; nearer buildings naturally overlap them.
        for building in &self.buildings {
            let top_y = building.base_y - building.height as i32;
            let right_edge = building.x + building.width as i32 - 1;

            for dy in 0..building.height {
                let y = top_y + dy as i32;
                for dx in 0..building.width {
                    let x = building.x + dx as i32;
                    let is_left_edge = dx == 0;
                    let is_right_edge = dx + 1 == building.width;
                    let character = if dy == 0 {
                        if is_left_edge || is_right_edge { '+' } else { '=' }
                    } else if is_left_edge || is_right_edge {
                        '|'
                    } else if is_right_edge || (building.width >= 7 && dx + 2 == building.width) {
                        ':'
                    } else {
                        '#'
                    };

                    let color = if is_right_edge {
                        building.side_color
                    } else if dy == 0 {
                        building.roof_color
                    } else {
                        building.wall_color
                    };
                    Self::put(frame, x, y, character, color);
                }
            }

            // A second roof lip makes wider foreground buildings feel more substantial.
            if building.width >= 6 {
                Self::line(
                    frame,
                    (building.x as f32 + 1.0, (top_y + 1) as f32),
                    (right_edge as f32 - 1.0, (top_y + 1) as f32),
                    '-',
                    building.roof_color,
                );
            }

            // Regular window rows are intentionally brighter than the building walls.
            for window in &building.windows {
                let pulse = 0.91 + (self.time * 0.9 + window.phase).sin() * 0.07;
                let symbol = if window.color[0] > 220 { 'O' } else { 'o' };
                Self::put(
                    frame,
                    building.x + window.dx as i32,
                    top_y + window.dy as i32,
                    symbol,
                    Self::scale_color(window.color, pulse),
                );
            }

            if building.rooftop_detail && building.width >= 5 {
                let rooftop_x = building.x + (building.width / 2) as i32;
                Self::put(frame, rooftop_x, top_y - 1, '[', [93, 111, 130]);
                Self::put(frame, rooftop_x + 1, top_y - 1, ']', [93, 111, 130]);
            }

            if building.antenna {
                let antenna_x = building.x + (building.width / 2) as i32;
                Self::line(
                    frame,
                    (antenna_x as f32, (top_y - 2) as f32),
                    (antenna_x as f32, top_y as f32),
                    '|',
                    [105, 118, 135],
                );
                if (self.time * 1.6 + antenna_x as f32).sin() > 0.1 {
                    Self::put(frame, antenna_x, top_y - 3, '*', [255, 112, 82]);
                }
            }
        }
    }

    fn road_y(&self, road: &CityRoad, x: f32) -> f32 {
        let normalized_x = x / self.width.max(1) as f32;
        road.y
            + (normalized_x - 0.5) * road.slope
            + (normalized_x * 4.0 + road.phase).sin() * road.curve
    }

    fn draw_roads(&self, frame: &mut Frame) {
        for road in &self.roads {
            let half_width = road.width.round() as i32;
            for x in 0..self.width {
                let center_y = self.road_y(road, x as f32).round() as i32;
                if center_y < 2 || center_y >= self.height as i32 - 2 {
                    continue;
                }

                // A dark, continuous asphalt ribbon gives the avenues a clear silhouette.
                for offset in -half_width..=half_width {
                    let y = center_y + offset;
                    let is_edge = offset.abs() == half_width;
                    let character = if is_edge {
                        '_'
                    } else if offset == 0 {
                        if x % 13 < 6 { '=' } else { '.' }
                    } else {
                        '.'
                    };
                    let color = if is_edge {
                        [105, 119, 130]
                    } else if offset == 0 && character == '=' {
                        [190, 176, 145]
                    } else {
                        [20, 29, 39]
                    };
                    Self::put(frame, x as i32, y, character, color);
                }

                // Dashed reflectors on the shoulders make the road width easier to read.
                if road.major && x % 17 == 0 {
                    Self::put(frame, x as i32, center_y - half_width - 1, '.', [125, 139, 145]);
                    Self::put(frame, x as i32, center_y + half_width + 1, '.', [125, 139, 145]);
                }
            }
        }
    }

    fn draw_road_reflections(&self, frame: &mut Frame) {
        for (index, road) in self.roads.iter().enumerate() {
            if !road.major {
                continue;
            }
            for x in (0..self.width).step_by(4) {
                let xf = x as f32;
                let road_y = self.road_y(road, xf);
                let shimmer = (xf * 0.047 + self.time * (0.75 + index as f32 * 0.08)).sin();
                if shimmer > 0.35 {
                    let y = (road_y + 1.0 + shimmer * 1.8) as i32;
                    let color = if index % 2 == 0 { [65, 151, 185] } else { [168, 91, 151] };
                    Self::put(frame, x as i32, y, if shimmer > 0.78 { '=' } else { '.' }, color);
                }
            }
        }
    }

    fn draw_traffic(&self, frame: &mut Frame) {
        for vehicle in &self.traffic {
            let Some(road) = self.roads.get(vehicle.road) else {
                continue;
            };

            let progress = if vehicle.direction > 0.0 {
                vehicle.progress
            } else {
                1.0 - vehicle.progress
            };
            let x = progress * self.width.saturating_sub(1) as f32;
            let y = (self.road_y(road, x) + vehicle.lane_offset).round() as i32;
            if y >= 0 && y < self.height as i32 {
                Self::put(
                    frame,
                    x.round() as i32,
                    y,
                    if vehicle.direction > 0.0 { '>' } else { '<' },
                    vehicle.color,
                );
                let tail_x = x.round() as i32 - if vehicle.direction > 0.0 { 1 } else { -1 };
                Self::put(frame, tail_x, y, '.', [255, 105, 75]);
            }
        }
    }

    fn hill_ridge_y(&self, x: f32) -> f32 {
        let w = self.width.max(1) as f32;
        let h = self.height as f32;
        let t = ((x / w - 0.68) / 0.32).clamp(0.0, 1.0);
        h * (0.985 - 0.235 * t - 0.012 * (t * 8.0).sin())
    }

    fn draw_hill(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let hill = vec![
            (w * 0.68, h * 1.02),
            (w * 0.72, h * 0.955),
            (w * 0.79, h * 0.905),
            (w * 0.86, h * 0.855),
            (w * 0.93, h * 0.79),
            (w, h * 0.745),
            (w, h * 1.02),
        ];
        Self::fill_polygon(frame, &hill, '#', [5, 8, 12]);

        for pair in hill.windows(2) {
            Self::line(frame, pair[0], pair[1], '/', [24, 29, 35]);
        }

        for x in ((w * 0.73) as usize..self.width).step_by(3) {
            let ridge_y = self.hill_ridge_y(x as f32).round() as i32;
            for row in 1..5 {
                if (x + row * 7) % 5 == 0 {
                    Self::put(frame, x as i32, ridge_y + row as i32 * 2, '.', [15, 20, 26]);
                }
            }
        }

        // A small bare tree silhouettes the observation point.
        let tree_x = (w * 0.945).round() as i32;
        let tree_base_y = self.hill_ridge_y(tree_x as f32).round() as i32;
        let tree_color = [2, 4, 7];
        let crown_y = tree_base_y - (self.height as f32 * 0.14).round().max(4.0) as i32;

        Self::line(frame, (tree_x as f32, tree_base_y as f32), ((tree_x - 1) as f32, crown_y as f32), '|', tree_color);
        Self::line(frame, ((tree_x - 1) as f32, crown_y as f32 + 2.0), ((tree_x - 5) as f32, crown_y as f32 - 1.0), '/', tree_color);
        Self::line(frame, ((tree_x - 1) as f32, crown_y as f32 + 3.0), ((tree_x + 3) as f32, crown_y as f32), '\\', tree_color);
        Self::line(frame, ((tree_x - 2) as f32, crown_y as f32 + 1.0), ((tree_x - 3) as f32, crown_y as f32 - 3.0), '/', tree_color);
        Self::line(frame, ((tree_x - 1) as f32, crown_y as f32 + 2.0), ((tree_x + 1) as f32, crown_y as f32 - 2.0), '\\', tree_color);
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }

        let w = self.width as f32;
        let h = self.height as f32;
        self.glows.push(Glow {
            x: w * 0.50,
            y: h * 0.57,
            radius: (w * 0.31).max(9.0),
            color: [150, 164, 184],
            intensity: 0.10,
        });
        self.glows.push(Glow {
            x: w * 0.49,
            y: h * 0.77,
            radius: (w * 0.20).max(7.0),
            color: [255, 177, 105],
            intensity: 0.13,
        });
    }
}

impl Animation for Metropolis {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.generate_city();
        self.update_glows();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        for vehicle in &mut self.traffic {
            vehicle.progress = (vehicle.progress + vehicle.speed * delta).rem_euclid(1.0);
        }
        for aircraft in &mut self.aircraft {
            aircraft.progress = (aircraft.progress + aircraft.speed * delta).rem_euclid(1.0);
        }

        self.draw_sky(&mut frame);
        self.draw_mountains(&mut frame);
        self.draw_distant_skyline(&mut frame);
        self.draw_aircraft(&mut frame);
        self.draw_lights(&mut frame);
        self.draw_buildings(&mut frame);
        self.apply_distant_haze(&mut frame);
        self.draw_roads(&mut frame);
        self.draw_road_reflections(&mut frame);
        self.draw_traffic(&mut frame);
        self.draw_hill(&mut frame);
        self.update_glows();
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
