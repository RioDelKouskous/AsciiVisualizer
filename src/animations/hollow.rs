
use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

struct Crow {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    wing_phase: f32,
}

struct Tree {
    x: f32,
    height: f32,
    lean: f32,
    depth: f32,
    seed: f32,
}

pub struct Hollow {
    width: usize,
    height: usize,
    time: f32,
    trees: Vec<Tree>,
    glows: Vec<Glow>,
    crows: Vec<Crow>,
    crow_spawn_timer: f32,
}

impl Hollow {
    pub fn new(width: usize, height: usize) -> Self {
        let mut hollow = Self {
            width,
            height,
            time: 0.0,
            trees: Vec::new(),
            glows: Vec::new(),

            // Crow swarm system.
            crows: Vec::new(),
            crow_spawn_timer: 3.0,
        };

        hollow.generate_trees();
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

        frame[y as usize][x as usize] = Some(Cell {
            character,
            color,
        });
    }

    fn generate_trees(&mut self) {
        self.trees.clear();

        if self.width == 0 || self.height == 0 {
            return;
        }

        let mut rng = rand::rng();

        let center = self.width as f32 * 0.5;
        let opening = self.width as f32 * 0.19;

        // Generate dense trees while protecting the central moon opening.
        let mut x = -2.0_f32;

        while x < self.width as f32 + 2.0 {
            let distance = (x - center).abs();

            if distance > opening {
                let depth = rng.random_range(0.25_f32..1.0);

                self.trees.push(Tree {
                    x,
                    height: self.height as f32
                        * rng.random_range(0.38_f32..0.82)
                        * (0.65 + depth * 0.35),
                    lean: rng.random_range(-0.18_f32..0.18),
                    depth,
                    seed: rng.random_range(0.0_f32..100.0),
                });
            }

            x += rng.random_range(2.0_f32..5.0);
        }

        // Add a few distant trees inside the clearing.
        for _ in 0..(self.width / 12).max(2) {
            let x = rng.random_range(
                (center - opening * 0.85)..(center + opening * 0.85)
            );

            self.trees.push(Tree {
                x,
                height: self.height as f32
                    * rng.random_range(0.20_f32..0.38),
                lean: rng.random_range(-0.12_f32..0.12),
                depth: rng.random_range(0.12_f32..0.28),
                seed: rng.random_range(0.0_f32..100.0),
            });
        }
    }

    fn spawn_crows(&mut self) {
        if self.width < 12 || self.height < 8 {
            return;
        }

        let mut rng = rand::rng();

        let count = rng.random_range(4..=10);
        let from_left = rng.random_bool(0.5);

        let center_x = if from_left {
            4.0
        } else {
            self.width as f32 - 4.0
        };

        let center_y = self.height as f32
            * rng.random_range(0.48_f32..0.65);

        for _ in 0..count {
            let direction = if from_left { 1.0 } else { -1.0 };

            self.crows.push(Crow {
                x: center_x + rng.random_range(-2.0_f32..2.0),
                y: center_y + rng.random_range(-2.0_f32..2.0),
                vx: direction * rng.random_range(4.0_f32..6.0),
                vy: rng.random_range(-0.3_f32..0.3),
                wing_phase: rng.random_range(0.0_f32..6.28),
            });
        }

        self.crow_spawn_timer = rng.random_range(8.0_f32..16.0);
    }

    fn update_crows(&mut self, delta: f32) {
        self.crow_spawn_timer -= delta;

        if self.crow_spawn_timer <= 0.0 {
            self.spawn_crows();
        }

        for crow in &mut self.crows {
            crow.x += crow.vx * delta;
            crow.y += crow.vy * delta;

            // Slowly change their direction while flying.
            crow.wing_phase += delta * 9.0;
        }

        // Remove crows once they leave the screen.
        self.crows.retain(|crow| {
            crow.x > -6.0
                && crow.x < self.width as f32 + 6.0
                && crow.y > -3.0
                && crow.y < self.height as f32 + 3.0
        });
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

            Self::put_cell(
                frame,
                x,
                y,
                width,
                height,
                character,
                color,
            );
        }
    }

    fn draw_crows(&self, frame: &mut Frame) {
        for crow in &self.crows {
            let x = crow.x.round() as isize;
            let y = crow.y.round() as isize;

            let flapping = crow.wing_phase.sin() > 0.0;

            // Nearly black silhouettes.
            let color = [28, 29, 34];

            // Larger ASCII silhouette with animated wings.
            let (left_wing, right_wing) = if flapping {
                ('/', '\\')
            } else {
                ('_', '_')
            };

            // Left wing.
            Self::put_cell(
                frame,
                x - 2,
                y,
                self.width,
                self.height,
                left_wing,
                color,
            );

            // Body.
            Self::put_cell(
                frame,
                x - 1,
                y,
                self.width,
                self.height,
                '(',
                color,
            );

            Self::put_cell(
                frame,
                x,
                y,
                self.width,
                self.height,
                '@',
                color,
            );

            Self::put_cell(
                frame,
                x + 1,
                y,
                self.width,
                self.height,
                ')',
                color,
            );

            // Right wing.
            Self::put_cell(
                frame,
                x + 2,
                y,
                self.width,
                self.height,
                right_wing,
                color,
            );
        }
    }

    fn draw_tree(
        frame: &mut Frame,
        width: usize,
        height: usize,
        tree: &Tree,
    ) {
        let base_y = height as f32 - 1.0;
        let top_y = base_y - tree.height;

        // Dark charcoal, but still visible against the night sky.
        let brightness = 0.45 + tree.depth * 0.55;

        let color = [
            (14.0 + brightness * 9.0) as u8,
            (17.0 + brightness * 10.0) as u8,
            (25.0 + brightness * 12.0) as u8,
        ];

        let trunk_x = tree.x + tree.lean * tree.height;

        // Main twisted trunk.
        Self::draw_line(
            frame,
            width,
            height,
            tree.x,
            base_y,
            trunk_x,
            top_y,
            '|',
            color,
        );

        // Irregular branches.
        let branch_count = (tree.height / 3.0).max(2.0) as usize;

        for i in 0..branch_count {
            let t = (i as f32 + 1.0) / (branch_count as f32 + 1.0);

            let branch_y = base_y - tree.height * t;
            let branch_x = tree.x + tree.lean * (base_y - branch_y);

            let side = if (i as u32 + tree.seed as u32) % 2 == 0 {
                -1.0
            } else {
                1.0
            };

            let length = tree.height * (0.12 + 0.16 * (1.0 - t));

            let end_x = branch_x + side * length;
            let end_y = branch_y - length * 0.55;

            Self::draw_line(
                frame,
                width,
                height,
                branch_x,
                branch_y,
                end_x,
                end_y,
                if side < 0.0 { '/' } else { '\\' },
                color,
            );

            // Small crooked branch tips.
            Self::draw_line(
                frame,
                width,
                height,
                end_x,
                end_y,
                end_x + side * length * 0.25,
                end_y - length * 0.22,
                if side < 0.0 { '/' } else { '\\' },
                color,
            );
        }

        // A few exposed roots.
        for side in [-1.0_f32, 1.0] {
            Self::draw_line(
                frame,
                width,
                height,
                tree.x,
                base_y,
                tree.x + side * tree.height * 0.09,
                base_y - 1.0,
                '_',
                color,
            );
        }
    }

    fn draw_moon(
        frame: &mut Frame,
        width: usize,
        height: usize,
        time: f32,
    ) {
        if width < 18 || height < 12 {
            return;
        }

        let cx = (width / 2) as isize;
        let cy = (height as f32 * 0.13).round() as isize;

        // Wider than tall to compensate for terminal character proportions.
        let radius_x = 7.0_f32;
        let radius_y = 4.5_f32;

        let pulse = 0.97 + time.sin() * 0.03;

        // Shift the inner circle diagonally to tilt the crescent.
        let inner_dx = 3.2_f32;
        let inner_dy = -1.85_f32;

        for oy in -6..=6 {
            for ox in -9..=9 {
                let px = ox as f32;
                let py = oy as f32;

                // Outer moon ellipse.
                let outer =
                    (px * px) / (radius_x * radius_x)
                    + (py * py) / (radius_y * radius_y);

                // Inner ellipse creates the crescent.
                let ix = px - inner_dx;
                let iy = py - inner_dy;

                let inner =
                    (ix * ix) / (radius_x * radius_x)
                    + (iy * iy) / (radius_y * radius_y);

                if outer > 1.0 || inner < 1.0 {
                    continue;
                }

                // Soft golden brightness toward the center.
                let edge = (1.0 - outer.sqrt()).clamp(0.0, 1.0);
                let brightness = (0.72 + edge * 0.28) * pulse;

                let color = [
                    (255.0 * brightness) as u8,
                    (218.0 * brightness) as u8,
                    (135.0 * brightness) as u8,
                ];

                let character = if edge < 0.25 {
                    '*'
                } else {
                    '@'
                };

                Self::put_cell(
                    frame,
                    cx + ox as isize,
                    cy + oy as isize,
                    width,
                    height,
                    character,
                    color,
                );
            }
        }
    }

    
    fn draw_fog(
        frame: &mut Frame,
        width: usize,
        height: usize,
        time: f32,
    ) {
        if width == 0 || height == 0 {
            return;
        }

        // Several overlapping layers of slowly drifting mist.
        let bands = [
            (0.66_f32, 0.0_f32, 0.65_f32, 1.0_f32),
            (0.76_f32, 2.1_f32, 0.85_f32, 1.4_f32),
            (0.86_f32, 4.2_f32, 1.0_f32, 1.8_f32),
            (0.95_f32, 1.3_f32, 0.75_f32, 1.2_f32),
        ];

        for &(level, phase, strength, speed) in &bands {
            let drift = time * speed;

            for x in 0..width {
                let xf = x as f32;

                // Irregular movement across the width of the forest.
                let wave = (xf * 0.075 + drift + phase).sin() * 2.2;
                let secondary = (xf * 0.035 - drift * 0.65 + phase).cos() * 1.5;

                let center_y =
                    height as f32 * level + wave + secondary;

                // Give each band some actual thickness.
                for layer in -3..=3 {
                    let y = center_y.round() as isize + layer;

                    let vertical_fade = match layer.abs() {
                        0 => 1.0,
                        1 => 0.85,
                        2 => 0.65,
                        _ => 0.42,
                    };

                    // Break up the fog so it looks like mist, not a solid wall.
                    let variation =
                        (xf * 0.19 + drift * 0.8 + phase).sin() * 0.5 + 0.5;

                    if variation < 0.08 + layer.abs() as f32 * 0.045 {
                        continue;
                    }

                    let brightness = strength * vertical_fade;

                    let color = [
                        (42.0 * brightness) as u8,
                        (58.0 * brightness) as u8,
                        (82.0 * brightness) as u8,
                    ];

                    let character = if variation > 0.78 {
                        '~'
                    } else if variation > 0.43 {
                        ':'
                    } else {
                        '.'
                    };

                    Self::put_cell(
                        frame,
                        x as isize,
                        y,
                        width,
                        height,
                        character,
                        color,
                    );
                }
            }
        }
    }
}

impl Animation for Hollow {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.generate_trees();
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;
        self.update_crows(delta);

        let mut frame = vec![
            vec![None; self.width];
            self.height
        ];

        self.glows.clear();

        // Distant trees first, foreground trees last.
        self.trees.sort_by(|a, b| {
            a.depth.partial_cmp(&b.depth).unwrap()
        });

        for tree in &self.trees {
            Self::draw_tree(
                &mut frame,
                self.width,
                self.height,
                tree,
            );
        }

        // Moonlight glow.
        self.glows.push(Glow {
            x: self.width as f32 * 0.5,
            y: self.height as f32 * 0.13,
            radius: 11.0,
            color: [255, 195, 105],
            intensity: 0.55 + self.time.sin() * 0.05,
        });

        Self::draw_moon(
            &mut frame,
            self.width,
            self.height,
            self.time,
        );

        // Fog overlays the lower forest.
        Self::draw_fog(
            &mut frame,
            self.width,
            self.height,
            self.time,
        );

        self.draw_crows(&mut frame);
        
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
