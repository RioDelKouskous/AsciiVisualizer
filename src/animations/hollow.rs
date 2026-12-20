use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};

struct Tree {
    x: f32,
    height: f32,
    lean: f32,
    depth: f32,
    seed: f32,
}

struct GroundDetail {
    x: f32,
    offset_y: f32,
    kind: u8,
    seed: f32,
    depth: f32,
}

struct Mote {
    x: f32,
    y: f32,
    phase: f32,
    speed: f32,
}

struct MoonFragment {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    character: char,
}

pub struct Hollow {
    width: usize,
    height: usize,
    time: f32,
    trees: Vec<Tree>,
    ground_details: Vec<GroundDetail>,
    motes: Vec<Mote>,
    glows: Vec<Glow>,

    // The crescent requires four deliberate clicks: three to destabilize it,
    // then one final contact to shatter the seal.
    moon_clicks: u8,
    moon_shake_time: f32,
    moon_shattered: bool,
    moon_shatter_elapsed: f32,
    moon_fragments: Vec<MoonFragment>,
    hollow_record_unlock_request: bool,
}

impl Hollow {
    pub fn new(width: usize, height: usize) -> Self {
        let mut hollow = Self {
            width,
            height,
            time: 0.0,
            trees: Vec::new(),
            ground_details: Vec::new(),
            motes: Vec::new(),
            glows: Vec::new(),
            moon_clicks: 0,
            moon_shake_time: 0.0,
            moon_shattered: false,
            moon_shatter_elapsed: 0.0,
            moon_fragments: Vec::new(),
            hollow_record_unlock_request: false,
        };

        hollow.generate_forest();
        hollow
    }

    fn put_cell(
        frame: &mut Frame,
        x: isize,
        y: isize,
        width: usize,
        height: usize,
        character: char,
        color: [u8; 3],
    ) {
        if x < 0 || y < 0 || x >= width as isize || y >= height as isize {
            return;
        }

        frame[y as usize][x as usize] = Some(Cell { character, color });
    }

    fn generate_forest(&mut self) {
        self.trees.clear();
        self.ground_details.clear();
        self.motes.clear();

        if self.width == 0 || self.height == 0 {
            return;
        }

        let mut rng = rand::rng();
        let width = self.width as f32;
        let height = self.height as f32;
        let center = width * 0.5;
        let opening = (width * 0.17).max(3.0);

        // The edges are crowded with trunks, leaving a narrow, uneasy opening
        // around the crescent moon rather than a clean, empty clearing.
        let mut x = -3.0_f32;
        while x < width + 3.0 {
            let distance = (x - center).abs();
            let depth = rng.random_range(0.12_f32..1.0);

            if distance > opening || rng.random_bool(0.10) {
                let height_factor = if depth > 0.76 {
                    rng.random_range(0.72_f32..1.13)
                } else {
                    rng.random_range(0.34_f32..0.82)
                };

                self.trees.push(Tree {
                    x,
                    height: height * height_factor * (0.70 + depth * 0.30),
                    lean: rng.random_range(-0.25_f32..0.25),
                    depth,
                    seed: rng.random_range(0.0_f32..1000.0),
                });
            }

            x += rng.random_range(1.7_f32..3.8);
        }

        // Thin, distant silhouettes break up the moon opening and establish depth.
        let distant_count = (self.width / 10).max(3);
        for _ in 0..distant_count {
            let x = rng.random_range(
                (center - opening * 0.94).max(0.0)..(center + opening * 0.94).min(width).max(0.1),
            );

            self.trees.push(Tree {
                x,
                height: height * rng.random_range(0.18_f32..0.39),
                lean: rng.random_range(-0.17_f32..0.17),
                depth: rng.random_range(0.05_f32..0.24),
                seed: rng.random_range(0.0_f32..1000.0),
            });
        }

        // Small, persistent pieces of dead forest floor detail.
        let detail_count = (self.width / 2).max(8);
        for _ in 0..detail_count {
            self.ground_details.push(GroundDetail {
                x: rng.random_range(0.0_f32..width),
                offset_y: rng.random_range(-2.2_f32..1.8),
                kind: rng.random_range(0_u8..5_u8),
                seed: rng.random_range(0.0_f32..1000.0),
                depth: rng.random_range(0.15_f32..1.0),
            });
        }

        // Almost invisible drifting flecks: dust, not fireflies or bright particles.
        let mote_count = (self.width / 5).max(5);
        for _ in 0..mote_count {
            self.motes.push(Mote {
                x: rng.random_range(0.0_f32..width),
                y: rng.random_range(height * 0.34..height * 0.84),
                phase: rng.random_range(0.0_f32..6.28),
                speed: rng.random_range(0.18_f32..0.48),
            });
        }
    }

    fn draw_line(
        frame: &mut Frame,
        width: usize,
        height: usize,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        character: char,
        color: [u8; 3],
    ) {
        let steps = ((x2 - x1).abs().max((y2 - y1).abs()) * 2.0)
            .ceil()
            .max(1.0) as usize;

        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = (x1 + (x2 - x1) * t).round() as isize;
            let y = (y1 + (y2 - y1) * t).round() as isize;

            Self::put_cell(frame, x, y, width, height, character, color);
        }
    }

    fn draw_tree(frame: &mut Frame, width: usize, height: usize, tree: &Tree) {
        let base_y = height as f32 - 1.0;
        let depth = tree.depth.clamp(0.0, 1.0);

        // Distant trees are swallowed by the darkness; foreground trees have
        // just enough contrast to reveal their twisted shapes and bark.
        let brightness = 0.34 + depth * 0.66;
        let trunk_color = [
            (8.0 + brightness * 11.0) as u8,
            (11.0 + brightness * 13.0) as u8,
            (17.0 + brightness * 17.0) as u8,
        ];
        let branch_color = [
            trunk_color[0].saturating_add(2),
            trunk_color[1].saturating_add(2),
            trunk_color[2].saturating_add(3),
        ];

        let trunk_width = if depth > 0.78 { 1.0 } else { 0.0 };
        let segments = 7;
        let mut previous_x = tree.x;
        let mut previous_y = base_y;

        // A segmented trunk bends more than a clean straight line.
        for segment in 1..=segments {
            let t = segment as f32 / segments as f32;
            let y = base_y - tree.height * t;
            let bend = (tree.seed * 0.071 + t * 7.3).sin() * tree.height * 0.018 * t;
            let x = tree.x + tree.lean * tree.height * t + bend;

            Self::draw_line(
                frame,
                width,
                height,
                previous_x,
                previous_y,
                x,
                y,
                if segment % 3 == 0 { '!' } else { '|' },
                trunk_color,
            );

            if trunk_width > 0.0 {
                Self::draw_line(
                    frame,
                    width,
                    height,
                    previous_x + trunk_width,
                    previous_y,
                    x + trunk_width,
                    y,
                    '|',
                    [
                        trunk_color[0].saturating_add(2),
                        trunk_color[1].saturating_add(2),
                        trunk_color[2].saturating_add(3),
                    ],
                );
            }

            previous_x = x;
            previous_y = y;
        }

        // Branches are longer, more uneven and increasingly claw-like near the crown.
        let branch_count = (tree.height / 3.0).clamp(3.0, 13.0) as usize;
        for i in 0..branch_count {
            let t = (i as f32 + 1.0) / (branch_count as f32 + 1.0);
            let branch_y = base_y - tree.height * t;
            let gnarl = (tree.seed * 0.13 + t * 9.0).sin() * tree.height * 0.018;
            let branch_x = tree.x + tree.lean * (base_y - branch_y) + gnarl;
            let side = if ((i as u32) + tree.seed as u32) % 2 == 0 {
                -1.0
            } else {
                1.0
            };
            let irregularity = 0.72 + ((tree.seed + i as f32 * 17.0).sin().abs() * 0.52);
            let length = tree.height * (0.12 + 0.17 * (1.0 - t)) * irregularity;
            let end_x = branch_x + side * length;
            let end_y = branch_y - length * (0.34 + 0.18 * (tree.seed * 0.03 + i as f32).sin().abs());
            let branch_char = if side < 0.0 { '/' } else { '\\' };

            Self::draw_line(
                frame,
                width,
                height,
                branch_x,
                branch_y,
                end_x,
                end_y,
                branch_char,
                branch_color,
            );

            // Forked tips make the silhouette look dead and splintered.
            let fork_side = if (tree.seed + i as f32 * 3.1).sin() > 0.0 {
                side
            } else {
                -side
            };
            let fork_length = length * (0.24 + 0.10 * (tree.seed + i as f32).cos().abs());
            Self::draw_line(
                frame,
                width,
                height,
                end_x,
                end_y,
                end_x + fork_side * fork_length,
                end_y - fork_length * 0.62,
                if fork_side < 0.0 { '/' } else { '\\' },
                branch_color,
            );

            // Occasional short upward spikes create broken, thorny crowns.
            if i % 3 == 0 {
                Self::draw_line(
                    frame,
                    width,
                    height,
                    end_x,
                    end_y,
                    end_x + side * length * 0.10,
                    end_y - length * 0.22,
                    '^',
                    branch_color,
                );
            }
        }

        // Knotted bark marks break up the long vertical trunk.
        if depth > 0.42 {
            let bark_steps = (tree.height / 5.5).max(1.0) as usize;
            for i in 0..bark_steps {
                let t = (i as f32 + 0.5) / bark_steps as f32;
                let y = base_y - tree.height * t;
                let x = tree.x + tree.lean * tree.height * t
                    + (tree.seed * 0.071 + t * 7.3).sin() * tree.height * 0.018 * t;
                let mark = if (tree.seed as usize + i) % 2 == 0 { ':' } else { '\'' };
                Self::put_cell(
                    frame,
                    x.round() as isize + 1,
                    y.round() as isize,
                    width,
                    height,
                    mark,
                    branch_color,
                );
            }
        }

        // Roots stretch over the forest floor instead of ending neatly at the soil.
        let root_length = tree.height * (0.07 + depth * 0.035);
        for side in [-1.0_f32, 1.0] {
            let root_mid_x = tree.x + side * root_length * 0.48;
            let root_mid_y = base_y - 0.55;
            let root_end_x = tree.x + side * root_length;

            Self::draw_line(
                frame,
                width,
                height,
                tree.x,
                base_y,
                root_mid_x,
                root_mid_y,
                if side < 0.0 { '/' } else { '\\' },
                trunk_color,
            );
            Self::draw_line(
                frame,
                width,
                height,
                root_mid_x,
                root_mid_y,
                root_end_x,
                base_y,
                '_',
                trunk_color,
            );
        }

        // A few foreground trees have a second, smaller root curling away from the trunk.
        if depth > 0.72 {
            let curl = tree.seed.sin();
            Self::draw_line(
                frame,
                width,
                height,
                tree.x,
                base_y,
                tree.x + curl * root_length * 0.45,
                base_y - 1.2,
                if curl < 0.0 { '/' } else { '\\' },
                trunk_color,
            );
        }

    }

    fn moon_scale(&self) -> f32 {
        match self.moon_clicks {
            0 => 1.0,
            1 => 1.13,
            2 => 1.27,
            _ => 1.40,
        }
    }

    fn moon_position(&self) -> [f32; 2] {
        [self.width as f32 * 0.5, self.height as f32 * 0.13]
    }

    fn cursor_hits_moon(&self, x: f32, y: f32) -> bool {
        if self.width < 18 || self.height < 12 || self.moon_shattered {
            return false;
        }

        let [cx, cy] = self.moon_position();
        let scale = self.moon_scale();
        let px = x - cx;
        let py = y - cy;
        let rx = 7.0 * scale;
        let ry = 4.5 * scale;
        let outer = (px * px) / (rx * rx) + (py * py) / (ry * ry);
        let ix = px - 3.2 * scale;
        let iy = py + 1.85 * scale;
        let inner = (ix * ix) / (rx * rx) + (iy * iy) / (ry * ry);

        // A little tolerance around the visible crescent makes the small ASCII
        // target comfortable to click without making the whole sky interactive.
        outer <= 1.34 && inner >= 0.68
    }

    fn shatter_moon(&mut self) {
        if self.moon_shattered {
            return;
        }

        self.moon_shattered = true;
        self.moon_shatter_elapsed = 0.0;
        self.hollow_record_unlock_request = true;

        let [cx, cy] = self.moon_position();
        let mut rng = rand::rng();
        self.moon_fragments.clear();

        for _ in 0..28 {
            let angle = rng.random_range(0.0_f32..std::f32::consts::TAU);
            let radius = rng.random_range(2.5_f32..8.2);
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius * 0.58;
            let speed = rng.random_range(3.0_f32..8.0);
            let character = match rng.random_range(0_u8..5_u8) {
                0 => '*',
                1 => '/',
                2 => '\\',
                3 => '+',
                _ => '.',
            };

            self.moon_fragments.push(MoonFragment {
                x,
                y,
                vx: angle.cos() * speed + rng.random_range(-1.0_f32..1.0),
                vy: angle.sin() * speed * 0.55 - rng.random_range(0.8_f32..3.2),
                life: rng.random_range(0.95_f32..1.75),
                max_life: 1.75,
                character,
            });
        }
    }

    fn draw_moon(
        frame: &mut Frame,
        width: usize,
        height: usize,
        time: f32,
        scale: f32,
        shake: [f32; 2],
    ) {
        if width < 18 || height < 12 {
            return;
        }

        let cx = width as f32 * 0.5 + shake[0];
        let cy = height as f32 * 0.13 + shake[1];
        let radius_x = 7.0_f32 * scale;
        let radius_y = 4.5_f32 * scale;
        let pulse = 0.96 + time.sin() * 0.025;
        let inner_dx = 3.2_f32 * scale;
        let inner_dy = -1.85_f32 * scale;
        let extent_x = (10.0 * scale).ceil() as isize;
        let extent_y = (7.0 * scale).ceil() as isize;

        for oy in -extent_y..=extent_y {
            for ox in -extent_x..=extent_x {
                let px = ox as f32;
                let py = oy as f32;
                let outer = (px * px) / (radius_x * radius_x)
                    + (py * py) / (radius_y * radius_y);
                let ix = px - inner_dx;
                let iy = py - inner_dy;
                let inner = (ix * ix) / (radius_x * radius_x)
                    + (iy * iy) / (radius_y * radius_y);

                if outer > 1.0 || inner < 1.0 {
                    continue;
                }

                let edge = (1.0 - outer.sqrt()).clamp(0.0, 1.0);
                let brightness = (0.70 + edge * 0.30) * pulse;
                // Restore the warm golden crescent from the original Hollow.
                let color = [
                    (255.0 * brightness) as u8,
                    (218.0 * brightness) as u8,
                    (135.0 * brightness) as u8,
                ];
                let character = if edge < 0.25 { '*' } else { '@' };

                Self::put_cell(
                    frame,
                    (cx + ox as f32).round() as isize,
                    (cy + oy as f32).round() as isize,
                    width,
                    height,
                    character,
                    color,
                );
            }
        }
    }

    fn update_moon_fragments(&mut self, delta: f32) {
        for fragment in &mut self.moon_fragments {
            fragment.x += fragment.vx * delta;
            fragment.y += fragment.vy * delta;
            fragment.vy += 4.2 * delta;
            fragment.vx *= 0.992;
            fragment.life -= delta;
        }
        let width = self.width as f32;
        let height = self.height as f32;
        self.moon_fragments.retain(|fragment| {
            fragment.life > 0.0
                && fragment.x > -3.0
                && fragment.x < width + 3.0
                && fragment.y > -3.0
                && fragment.y < height + 3.0
        });
    }

    fn draw_moon_fragments(&self, frame: &mut Frame) {
        for fragment in &self.moon_fragments {
            let fade = (fragment.life / fragment.max_life).clamp(0.0, 1.0);
            let brightness = (fade * 255.0) as u8;
            let color = [brightness, (brightness as f32 * 0.79) as u8, (brightness as f32 * 0.43) as u8];
            Self::put_cell(
                frame,
                fragment.x.round() as isize,
                fragment.y.round() as isize,
                self.width,
                self.height,
                fragment.character,
                color,
            );
        }
    }

    fn apply_post_shatter_darkness(&self, frame: &mut Frame) {
        if !self.moon_shattered {
            return;
        }

        let fade = (self.moon_shatter_elapsed / 0.9).clamp(0.0, 1.0);
        let eased = fade * fade * (3.0 - 2.0 * fade);
        // Once the crescent is gone, almost all ambient visibility disappears.
        let brightness = 1.0 - eased * 0.92;

        for row in frame.iter_mut() {
            for cell in row.iter_mut().flatten() {
                cell.color = [
                    (cell.color[0] as f32 * brightness) as u8,
                    (cell.color[1] as f32 * brightness) as u8,
                    (cell.color[2] as f32 * brightness) as u8,
                ];
            }
        }
    }

    fn draw_forest_floor(&self, frame: &mut Frame) {
        if self.width == 0 || self.height == 0 {
            return;
        }

        let width = self.width;
        let height = self.height;
        let base = height as f32 - 2.0;

        // An uneven, nearly black ground line gives the trees somewhere to stand.
        for x in 0..width {
            let xf = x as f32;
            let contour = (xf * 0.075).sin() * 1.05
                + (xf * 0.027 + 1.7).cos() * 0.72;
            let y = (base + contour).round() as isize;
            let variation = (xf * 0.31).sin().abs();
            let character = if variation > 0.78 {
                '_'
            } else if variation > 0.46 {
                '.'
            } else {
                ' '
            };

            if character != ' ' {
                Self::put_cell(
                    frame,
                    x as isize,
                    y,
                    width,
                    height,
                    character,
                    [17, 22, 29],
                );
            }
        }

        // Fallen twigs, stones, dead grass, roots and the occasional pale fungus.
        for detail in &self.ground_details {
            let x = detail.x.round() as isize;
            let y = (base + detail.offset_y).round() as isize;
            let shade = detail.depth.clamp(0.0, 1.0);
            let color = [
                (15.0 + shade * 10.0) as u8,
                (19.0 + shade * 12.0) as u8,
                (26.0 + shade * 15.0) as u8,
            ];

            match detail.kind {
                0 => {
                    Self::put_cell(frame, x, y, width, height, 'o', color);
                    if detail.depth > 0.70 {
                        Self::put_cell(frame, x + 1, y, width, height, '.', color);
                    }
                }
                1 => {
                    let side = if detail.seed.sin() < 0.0 { -1 } else { 1 };
                    Self::put_cell(frame, x, y, width, height, '/', color);
                    Self::put_cell(frame, x + side, y - 1, width, height, '\\', color);
                    Self::put_cell(frame, x + side * 2, y - 1, width, height, '.', color);
                }
                2 => {
                    Self::put_cell(frame, x, y, width, height, ';', color);
                    if detail.depth > 0.48 {
                        Self::put_cell(frame, x - 1, y, width, height, '\'', color);
                    }
                }
                3 => {
                    Self::put_cell(frame, x, y, width, height, '|', color);
                    Self::put_cell(frame, x - 1, y - 1, width, height, '_', color);
                    Self::put_cell(frame, x, y - 1, width, height, '_', color);
                    Self::put_cell(frame, x + 1, y - 1, width, height, '_', color);
                }
                _ => {
                    let fungus_color = [
                        color[0].saturating_add(15),
                        color[1].saturating_add(18),
                        color[2].saturating_add(20),
                    ];
                    Self::put_cell(frame, x, y, width, height, '.', fungus_color);
                    if detail.seed.cos() > 0.25 {
                        Self::put_cell(frame, x, y - 1, width, height, '\'', fungus_color);
                    }
                }
            }
        }
    }

    fn draw_motes(&self, frame: &mut Frame) {
        for mote in &self.motes {
            let drift = self.time * mote.speed + mote.phase;
            let x = (mote.x + drift.sin() * 1.4).round() as isize;
            let y = (mote.y + (drift * 0.7).cos() * 0.7).round() as isize;

            // Only a few motes are visible at once, and they stay very dim.
            if (drift * 1.3).sin() > 0.28 {
                Self::put_cell(
                    frame,
                    x,
                    y,
                    self.width,
                    self.height,
                    '.',
                    [42, 54, 68],
                );
            }
        }
    }

    fn draw_fog(frame: &mut Frame, width: usize, height: usize, time: f32) {
        if width == 0 || height == 0 {
            return;
        }

        // Broad, overlapping ground banks. The centre of mass stays low, while
        // the upper edge breaks into wisps between the tree trunks.
        let bands = [
            (0.73_f32, 0.0_f32, 2.7_f32, 0.38_f32, 0.42_f32),
            (0.84_f32, 2.0_f32, 4.0_f32, 0.78_f32, 0.30_f32),
            (0.94_f32, 4.3_f32, 5.2_f32, 1.05_f32, 0.22_f32),
        ];

        let start_y = (height as f32 * 0.61).floor() as usize;
        for y in start_y..height {
            let yf = y as f32 / height as f32;
            for x in 0..width {
                let xf = x as f32;
                let mut density = ((yf - 0.70) / 0.30).clamp(0.0, 1.0) * 0.16;

                for &(level, phase, thickness, strength, speed) in &bands {
                    let drift = time * speed;
                    let broad_wave = (xf * 0.031 + drift + phase).sin() * 2.0;
                    let slow_wave = (xf * 0.014 - drift * 0.63 + phase * 1.7).cos() * 1.7;
                    let centre_y = height as f32 * level + broad_wave + slow_wave;
                    let distance = (y as f32 - centre_y) / thickness;
                    density += (-distance * distance * 0.78).exp() * strength;
                }

                // A moving turbulence pattern makes the banks roll and separate
                // instead of reading as four straight horizontal scanlines.
                let turbulence = (xf * 0.091 + y as f32 * 0.19 + time * 0.42).sin()
                    * (xf * 0.037 - y as f32 * 0.11 - time * 0.28).cos();
                let pockets = (xf * 0.047 + time * 0.17 + (y as f32 * 0.08)).sin();
                density *= 0.78 + (turbulence * 0.5 + 0.5) * 0.42;
                density += pockets.max(0.0) * 0.10;
                density = density.clamp(0.0, 1.25);

                if density < 0.29 {
                    continue;
                }

                let (character, color) = if density > 0.98 {
                    ('~', [61, 72, 84])
                } else if density > 0.76 {
                    (':', [53, 65, 78])
                } else if density > 0.52 {
                    (',', [43, 56, 70])
                } else {
                    ('.', [35, 47, 62])
                };

                Self::put_cell(
                    frame,
                    x as isize,
                    y as isize,
                    width,
                    height,
                    character,
                    color,
                );
            }
        }
    }
}

impl Animation for Hollow {
    fn handle_interaction(&mut self, input: Interaction) {
        if self.moon_shattered || !input.primary_pressed {
            return;
        }

        let Some([x, y]) = input.cursor else {
            return;
        };

        if !self.cursor_hits_moon(x, y) {
            return;
        }

        if self.moon_clicks < 3 {
            self.moon_clicks += 1;
            if self.moon_clicks == 3 {
                self.moon_shake_time = 0.0;
            }
        } else {
            // Fourth contact: the crescent breaks and the forest loses its light.
            self.shatter_moon();
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.generate_forest();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.08);
        self.time += dt;

        if self.moon_clicks >= 3 && !self.moon_shattered {
            self.moon_shake_time += dt;
        }
        if self.moon_shattered {
            self.moon_shatter_elapsed += dt;
            self.update_moon_fragments(dt);
        }

        let mut frame = vec![vec![None; self.width]; self.height];
        self.glows.clear();

        // Draw distant silhouettes first and the twisted foreground trunks last.
        self.trees.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        for tree in &self.trees {
            Self::draw_tree(&mut frame, self.width, self.height, tree);
        }

        self.draw_forest_floor(&mut frame);
        self.draw_motes(&mut frame);

        if !self.moon_shattered {
            let scale = self.moon_scale();
            let shake = if self.moon_clicks >= 3 {
                [
                    (self.moon_shake_time * 39.0).sin() * 1.35,
                    (self.moon_shake_time * 53.0).cos() * 0.72,
                ]
            } else {
                [0.0, 0.0]
            };

            // The growing moon becomes a little brighter at each stage.
            let click_brightness = self.moon_clicks as f32 * 0.045;
            self.glows.push(Glow {
                x: self.width as f32 * 0.5 + shake[0],
                y: self.height as f32 * 0.13 + shake[1],
                radius: 12.0 * scale,
                color: [255, 195, 105],
                intensity: 0.40 + click_brightness + self.time.sin() * 0.025,
            });

            Self::draw_moon(
                &mut frame,
                self.width,
                self.height,
                self.time,
                scale,
                shake,
            );
        }

        // Fog comes last, swallowing roots and the lower trunks in uneven waves.
        Self::draw_fog(&mut frame, self.width, self.height, self.time);

        if self.moon_shattered {
            self.apply_post_shatter_darkness(&mut frame);
            // Brief golden fragments are the final visible trace; no ambient
            // glow remains in the environment after the shatter.
            self.draw_moon_fragments(&mut frame);
        }

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn take_hollow_record_unlock_request(&mut self) -> bool {
        let request = self.hollow_record_unlock_request;
        self.hollow_record_unlock_request = false;
        request
    }
}
