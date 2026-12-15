use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

#[derive(Clone)]
struct CloudPuff {
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    tone: u8,
    phase: f32,
}

struct RainDrop {
    x: f32,
    y: f32,
    speed: f32,
    slant: f32,
    depth: u8,
}

struct LightningBolt {
    points: Vec<(f32, f32)>,
    branches: Vec<Vec<(f32, f32)>>,
    life: f32,
    duration: f32,
}

struct FlyingDebris {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    kind: u8,
    size: f32,
}

pub struct Tempest {
    width: usize,
    height: usize,
    time: f32,
    wind: f32,
    gust: f32,
    gust_target: f32,
    gust_timer: f32,

    debris_timer: f32,
    debris: Vec<FlyingDebris>,

    shake: f32,
    shake_offset: [f32; 2],
    clouds: Vec<CloudPuff>,
    rain: Vec<RainDrop>,
    lightning: Option<LightningBolt>,
    lightning_timer: f32,
    flash: f32,
    thunder_pending: bool,
    glows: Vec<Glow>,
}

impl Tempest {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            wind: 1.0,
            gust: 0.0,
            gust_target: 0.0,
            gust_timer: 1.2,

            debris_timer: 0.3,
            debris: Vec::new(),

            shake: 0.0,
            shake_offset: [0.0, 0.0],
            clouds: Vec::new(),
            rain: Vec::new(),
            lightning: None,
            lightning_timer: 2.0,
            flash: 0.0,
            thunder_pending: false,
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
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        character: char,
        color: [u8; 3],
    ) {
        let mut x = x0;
        let mut y = y0;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            Self::put(frame, x, y, character, color);
            if x == x1 && y == y1 {
                break;
            }

            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x += sx;
            }
            if twice <= dx {
                error += dx;
                y += sy;
            }
        }
    }

    fn make_clouds(&mut self) {
        self.clouds.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }

        let w = self.width as f32;
        let h = self.height as f32;
        let mut rng = rand::rng();

        // Distant, low cloud banks establish a wide storm front.
        for i in 0..14 {
            let t = i as f32 / 13.0;
            self.clouds.push(CloudPuff {
                x: -w * 0.04 + t * w * 1.08,
                y: h * (0.405 + (t * 13.0).sin() * 0.018),
                rx: w * rng.random_range(0.085_f32..0.135),
                ry: h * rng.random_range(0.075_f32..0.115),
                tone: 0,
                phase: rng.random_range(0.0_f32..8.0),
            });
        }

        // A towering cumulonimbus rises above the centre of the storm.
        for level in 0..7 {
            let t = level as f32 / 6.0;
            let y = h * (0.535 - t * 0.435);
            let spread = w * (0.125 - t * 0.025);
            let rx = w * (0.105 - t * 0.018);
            let ry = h * (0.105 - t * 0.012);

            for offset in -1..=1 {
                let offset = offset as f32;
                self.clouds.push(CloudPuff {
                    x: w * 0.565 + offset * spread + rng.random_range(-w * 0.018..w * 0.018),
                    y: y + rng.random_range(-h * 0.025..h * 0.025),
                    rx: rx * rng.random_range(0.78_f32..1.18),
                    ry: ry * rng.random_range(0.78_f32..1.18),
                    tone: 1,
                    phase: rng.random_range(0.0_f32..12.0),
                });
            }
        }

        // A smaller storm tower gives the cloud shelf depth.
        for level in 0..4 {
            let t = level as f32 / 3.0;
            self.clouds.push(CloudPuff {
                x: w * 0.205 + (level as f32 - 1.5) * w * 0.045,
                y: h * (0.505 - t * 0.225),
                rx: w * (0.105 - t * 0.012),
                ry: h * 0.095,
                tone: 1,
                phase: rng.random_range(0.0_f32..10.0),
            });
        }

        // Dark foreground cloud shelf. These puffs overlap the lower edges
        // of the towers, creating a heavy, layered thunderhead.
        for i in 0..13 {
            let t = i as f32 / 12.0;
            self.clouds.push(CloudPuff {
                x: -w * 0.055 + t * w * 1.11,
                y: h * (0.565 + (t * 17.0).sin() * 0.022),
                rx: w * rng.random_range(0.09_f32..0.15),
                ry: h * rng.random_range(0.075_f32..0.115),
                tone: 2,
                phase: rng.random_range(0.0_f32..12.0),
            });
        }
    }

    fn make_rain(&mut self) {
        self.rain.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }

        let mut rng = rand::rng();
        let count = (self.width * self.height / 18).clamp(70, 260);
        for _ in 0..count {
            self.rain.push(RainDrop {
                x: rng.random_range(0.0_f32..self.width as f32),
                y: rng.random_range(0.0_f32..self.height as f32),
                speed: rng.random_range(13.0_f32..27.0),
                slant: rng.random_range(0.45_f32..1.25),
                depth: if rng.random_range(0..100) < 70 { 0 } else { 1 },
            });
        }
    }

    fn spawn_lightning(&mut self) {
        if self.width == 0 || self.height == 0 {
            return;
        }

        let mut rng = rand::rng();
        let w = self.width as f32;
        let h = self.height as f32;
        let start_x = rng.random_range(w * 0.30..w * 0.79);
        let start_y = rng.random_range(h * 0.285..h * 0.405);
        let end_y = h * rng.random_range(0.735_f32..0.815);
        let segment_count = rng.random_range(9..14);

        let mut points = Vec::with_capacity(segment_count + 1);
        let mut x = start_x;
        points.push((x, start_y));

        for i in 1..=segment_count {
            let t = i as f32 / segment_count as f32;
            x += rng.random_range(-w * 0.055..w * 0.055);
            x = x.clamp(w * 0.08, w * 0.92);
            let y = start_y + (end_y - start_y) * t;
            points.push((x, y));
        }

        let mut branches = Vec::new();
        let branch_count = rng.random_range(1..4);
        for _ in 0..branch_count {
            let start_index = rng.random_range(2..points.len().saturating_sub(2).max(3));
            let (mut bx, mut by) = points[start_index];
            let direction = if rng.random_range(0..2) == 0 { -1.0 } else { 1.0 };
            let mut branch = vec![(bx, by)];
            for _ in 0..rng.random_range(3..6) {
                bx += direction * rng.random_range(w * 0.018..w * 0.045);
                by += rng.random_range(h * 0.018..h * 0.04);
                branch.push((bx.clamp(0.0, w - 1.0), by.min(h - 1.0)));
            }
            branches.push(branch);
        }

        let duration = rng.random_range(0.16_f32..0.27);
        self.lightning = Some(LightningBolt {
            points,
            branches,
            life: duration,
            duration,
        });
        self.flash = 1.0;
        self.shake = 1.0;
        self.thunder_pending = true;
    }

    fn spawn_debris(&mut self, violent: bool) {
        let mut rng = rand::rng();

        let count = if violent {
            rng.random_range(3..7)
        } else {
            rng.random_range(1..4)
        };

        for _ in 0..count {
            let kind = if violent && rng.random_range(0..100) < 14 {
                2 // A whole snapped tree silhouette
            } else if rng.random_range(0..100) < 65 {
                0 // Leaves
            } else {
                1 // Branches
            };

            let size = match kind {
                0 => rng.random_range(1.5_f32..3.0),
                1 => rng.random_range(4.0_f32..8.0),
                _ => rng.random_range(7.0_f32..12.0),
            };

            let speed = rng.random_range(38.0_f32..75.0)
                * (0.65 + self.gust * 0.7);

            let life = rng.random_range(0.55_f32..1.25);

            self.debris.push(FlyingDebris {
                x: rng.random_range(-size..self.width as f32 * 0.45),
                y: rng.random_range(
                    self.height as f32 * 0.60
                        ..self.height as f32 * 0.89,
                ),
                vx: speed,
                vy: rng.random_range(-18.0_f32..12.0)
                    - self.gust * rng.random_range(0.0_f32..12.0),
                life,
                max_life: life,
                kind,
                size,
            });
        }
    }

    fn draw_debris(&self, frame: &mut Frame) {
        for debris in &self.debris {
            let x = debris.x.round() as i32;
            let y = debris.y.round() as i32;

            let fade = (debris.life / debris.max_life).clamp(0.0, 1.0);
            let tint = 0.45 + fade * 0.55;

            let base_color = match debris.kind {
                0 => [35, 49, 35],
                1 => [23, 34, 39],
                _ => [11, 21, 28],
            };

            let color = [
                (base_color[0] as f32 * tint) as u8,
                (base_color[1] as f32 * tint) as u8,
                (base_color[2] as f32 * tint) as u8,
            ];

            // A short streak behind every piece of debris.
            let trail_x = (debris.x - debris.vx * 0.065).round() as i32;
            let trail_y = (debris.y - debris.vy * 0.065).round() as i32;

            Self::line(
                frame,
                trail_x,
                trail_y,
                x,
                y,
                '~',
                [29, 42, 52],
            );

            match debris.kind {
                0 => {
                    // Individual leaves whipping through the wind.
                    let leaf = if debris.vy < 0.0 { '*' } else { ',' };
                    Self::put(frame, x, y, leaf, color);
                    Self::put(frame, x - 1, y + 1, '.', color);
                }

                1 => {
                    // A long, broken branch tumbling through the air.
                    let direction = if debris.vy < 0.0 { '/' } else { '\\' };

                    Self::line(
                        frame,
                        x - debris.size as i32,
                        y + 1,
                        x + 1,
                        y - 1,
                        direction,
                        color,
                    );

                    Self::line(
                        frame,
                        x - 2,
                        y,
                        x - 4,
                        y - 2,
                        '/',
                        color,
                    );
                }

                _ => {
                    // A small tree, snapped loose and hurled sideways.
                    let size = debris.size as i32;

                    Self::line(
                        frame,
                        x - size,
                        y,
                        x + size,
                        y - 1,
                        '-',
                        color,
                    );

                    for branch in 0..4 {
                        let bx = x - size / 2 + branch * (size / 3).max(1);
                        let by = y - 1 - (branch % 2);

                        Self::line(
                            frame,
                            bx,
                            by,
                            bx - size / 3,
                            by - size / 2,
                            '/',
                            color,
                        );

                        Self::line(
                            frame,
                            bx,
                            by,
                            bx + size / 4,
                            by - size / 2,
                            '\\',
                            color,
                        );
                    }

                    Self::put(frame, x - size / 2, y - 2, '*', color);
                }
            }
        }
    }

    fn draw_sky(&self, frame: &mut Frame) {
        // A restrained, uneven horizon haze keeps the storm from floating
        // against a completely empty background.
        let h = self.height as f32;
        let w = self.width as f32;
        let horizon = h * 0.755;

        for x in 0..self.width {
            let xf = x as f32;
            let wave = (xf * 0.045).sin() * h * 0.014
                + (xf * 0.113 + 1.7).sin() * h * 0.008;
            let ridge = (horizon + wave).round() as i32;
            let color = [24, 37, 52];
            Self::put(frame, x as i32, ridge, '_', color);

            if x % 7 == 0 {
                Self::put(frame, x as i32, ridge - 1, '.', [52, 68, 84]);
            }
        }

        // Distant hills below the rain curtain.
        for x in 0..self.width {
            let xf = x as f32;
            let y = (h * 0.815
                + (xf * 0.035).sin() * h * 0.018
                + (xf * 0.091 + 2.2).sin() * h * 0.009)
                .round() as i32;
            Self::put(frame, x as i32, y, '^', [15, 27, 39]);
        }

        // A few tiny, distant lights hint at a far-off settlement without
        // turning the scene into another city animation.
        if w > 35.0 && h > 18.0 {
            for i in 0..(self.width / 13).max(2) {
                let x = ((i * 17 + 9) % self.width) as i32;
                let y = (h * 0.765) as i32 + (i % 3) as i32;
                let pulse = (self.time * 0.8 + i as f32).sin() * 0.5 + 0.5;
                Self::put(
                    frame,
                    x,
                    y,
                    '.',
                    [
                        95 + (pulse * 55.0) as u8,
                        112 + (pulse * 45.0) as u8,
                        125 + (pulse * 35.0) as u8,
                    ],
                );
            }
        }
    }

    fn draw_cloud_puff(frame: &mut Frame, puff: &CloudPuff, flash: f32, time: f32) {
        if puff.rx <= 0.0 || puff.ry <= 0.0 {
            return;
        }

        let min_x = (puff.x - puff.rx - 1.0).floor().max(0.0) as i32;
        let max_x = (puff.x + puff.rx + 1.0).ceil() as i32;
        let min_y = (puff.y - puff.ry - 1.0).floor().max(0.0) as i32;
        let max_y = (puff.y + puff.ry + 1.0).ceil() as i32;

        let palette: ([u8; 3], [u8; 3], [u8; 3]) = match puff.tone {
            0 => ([17, 26, 42], [29, 40, 57], [43, 55, 72]),
            1 => ([23, 31, 47], [37, 48, 65], [54, 66, 83]),
            _ => ([11, 18, 30], [20, 29, 44], [33, 43, 59]),
        };

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let nx = (x as f32 - puff.x) / puff.rx;
                let ny = (y as f32 - puff.y) / puff.ry;
                let distance = nx * nx + ny * ny;
                let turbulence = (x as f32 * 0.31 + y as f32 * 0.19 + puff.phase + time * 0.13).sin() * 0.035
                    + (x as f32 * 0.13 - y as f32 * 0.27 + puff.phase * 1.7).cos() * 0.025;

                if distance > 1.0 + turbulence {
                    continue;
                }

                let texture = (x * 13 + y * 7).rem_euclid(11);
                let (base, character) = if distance > 0.78 {
                    (palette.2, if texture < 5 { '.' } else { ':' })
                } else if distance > 0.48 {
                    (palette.1, if texture < 4 { ':' } else if texture < 8 { '=' } else { '%' })
                } else if distance > 0.20 {
                    (palette.1, if texture < 3 { '=' } else if texture < 8 { '%' } else { '&' })
                } else {
                    (palette.0, if texture < 3 { '%' } else { '#' })
                };

                let shimmer = ((x as f32 * 0.17 + y as f32 * 0.11 + puff.phase).sin() * 0.5 + 0.5) * 7.0;
                let flash_amount = (flash * 0.78).clamp(0.0, 0.82);
                let brighten = |channel: u8, target: u8| -> u8 {
                    let natural = channel.saturating_add(shimmer as u8);
                    (natural as f32 * (1.0 - flash_amount) + target as f32 * flash_amount)
                        .clamp(0.0, 255.0) as u8
                };
                let color = [
                    brighten(base[0], 160),
                    brighten(base[1], 184),
                    brighten(base[2], 213),
                ];
                Self::put(frame, x, y, character, color);
            }
        }
    }

    fn draw_clouds(&self, frame: &mut Frame) {
        for puff in &self.clouds {
            Self::draw_cloud_puff(frame, puff, self.flash, self.time);
        }

        // A ragged, dark underside makes the cloud shelf feel heavy.
        let h = self.height as f32;
        for x in 0..self.width {
            let xf = x as f32;
            let lower_edge = h * 0.645
                + (xf * 0.105).sin() * h * 0.022
                + (xf * 0.037 + 1.2).sin() * h * 0.014;
            let y = lower_edge.round() as i32;
            Self::put(frame, x as i32, y, '~', [20, 29, 44]);
            if x % 3 == 0 {
                Self::put(frame, x as i32, y + 1, '.', [15, 23, 37]);
            }
        }
    }

    fn draw_rain(&self, frame: &mut Frame) {
        for drop in &self.rain {
            let color = if drop.depth == 0 {
                [55, 75, 96]
            } else {
                [94, 119, 144]
            };
            let x = drop.x.round() as i32;
            let y = drop.y.round() as i32;
            let slant = if drop.slant >= 0.8 { '\\' } else { '/'};
            Self::put(frame, x, y, slant, color);
            if drop.depth == 1 && (drop.y as i32) % 3 == 0 {
                Self::put(frame, x + 1, y - 1, '.', [75, 100, 125]);
            }
        }
    }

    fn draw_lightning(&self, frame: &mut Frame) {
        let Some(bolt) = &self.lightning else {
            return;
        };

        let strength = (bolt.life / bolt.duration).clamp(0.0, 1.0);
        let blue = [
            (95.0 + 80.0 * strength) as u8,
            (155.0 + 75.0 * strength) as u8,
            255,
        ];

        let draw_path = |path: &[(f32, f32)], frame: &mut Frame, branch: bool| {
            for pair in path.windows(2) {
                let (x0, y0) = pair[0];
                let (x1, y1) = pair[1];
                let dx = x1 - x0;
                let dy = y1 - y0;
                let character = if dy.abs() > dx.abs() * 1.7 {
                    '|'
                } else if dx * dy >= 0.0 {
                    '\\'
                } else {
                    '/'
                };
                Self::line(
                    frame,
                    x0.round() as i32,
                    y0.round() as i32,
                    x1.round() as i32,
                    y1.round() as i32,
                    character,
                    blue,
                );
                if !branch {
                    Self::line(
                        frame,
                        x0.round() as i32,
                        y0.round() as i32,
                        x1.round() as i32,
                        y1.round() as i32,
                        '*',
                        [220, 239, 255],
                    );
                }
            }
        };

        for branch in &bolt.branches {
            draw_path(branch, frame, true);
        }
        draw_path(&bolt.points, frame, false);
    }

    fn draw_terrain(&self, frame: &mut Frame) {
        let h = self.height as f32;
        let w = self.width as f32;

        // Foreground ridge.
        for x in 0..self.width {
            let xf = x as f32;
            let ridge = h * 0.875
                + (xf * 0.042).sin() * h * 0.018
                + (xf * 0.097 + 0.9).sin() * h * 0.009;

            Self::put(
                frame,
                x as i32,
                ridge.round() as i32,
                if x % 5 == 0 { '^' } else { '_' },
                [12, 22, 32],
            );
        }

        // Trees bending under the increasingly violent gusts.
        if self.width > 35 && self.height > 20 {
            let positions = [0.15_f32, 0.48, 0.86];

            for (i, position) in positions.iter().enumerate() {
                let tx = (w * position) as i32;
                let base_y = (h * 0.875) as i32;

                let tree_height = 5 + (i as i32 % 2) * 3;

                let sway = (
                    self.gust * tree_height as f32 * 0.8
                    + (self.time * 3.0 + i as f32).sin() * 0.8
                ).round() as i32;

                let top_x = tx + sway;
                let top_y = base_y - tree_height;

                let color = [10, 18, 27];

                Self::line(
                    frame,
                    tx,
                    base_y,
                    top_x,
                    top_y,
                    '/',
                    color,
                );

                Self::line(
                    frame,
                    top_x,
                    top_y + 2,
                    top_x - 3,
                    top_y + 5,
                    '/',
                    color,
                );

                Self::line(
                    frame,
                    top_x,
                    top_y + 3,
                    top_x + 3,
                    top_y + 6,
                    '\\',
                    color,
                );

                Self::line(
                    frame,
                    top_x,
                    top_y + 1,
                    top_x - 2,
                    top_y - 2,
                    '/',
                    color,
                );

                Self::line(
                    frame,
                    top_x,
                    top_y + 1,
                    top_x + 2,
                    top_y - 2,
                    '\\',
                    color,
                );
            }
        }
    }

    fn update_glows(&mut self) {
        self.glows.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }

        // Very restrained horizon bounce from the distant landscape.
        self.glows.push(Glow {
            x: self.width as f32 * 0.5,
            y: self.height as f32 * 0.77,
            radius: self.width as f32 * 0.42,
            color: [48, 77, 112],
            intensity: 0.075,
        });

        if self.flash > 0.025 {
            self.glows.push(Glow {
                x: self.width as f32 * 0.55,
                y: self.height as f32 * 0.43,
                radius: self.width as f32 * 0.82,
                color: [145, 185, 245],
                intensity: self.flash * 0.34,
            });

            if let Some(bolt) = &self.lightning {
                if let Some((x, y)) = bolt.points.get(bolt.points.len() / 2) {
                    self.glows.push(Glow {
                        x: *x,
                        y: *y,
                        radius: self.height as f32 * 0.42,
                        color: [150, 195, 255],
                        intensity: self.flash * 0.48,
                    });
                }
            }
        }
    }
}

impl Animation for Tempest {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.make_clouds();
        self.make_rain();
        self.lightning = None;
        self.flash = 0.0;
        self.thunder_pending = false;
        self.lightning_timer = 1.8;
        self.update_glows();
    }

    fn viewport_offset(&self) -> [f32; 2] {
        self.shake_offset
    }

    fn take_thunder_event(&mut self) -> bool {
        std::mem::take(&mut self.thunder_pending)
    }

    fn update(&mut self, delta: f32) -> Frame {
        let mut frame = vec![vec![None; self.width]; self.height];
        if self.width == 0 || self.height == 0 {
            return frame;
        }

        let dt = delta.clamp(0.0, 0.08);
        self.time += dt;
        self.flash = (self.flash - dt * 3.8).max(0.0);
        self.shake = (self.shake - dt * 5.8).max(0.0);

        // Alternate between powerful gusts and brief calmer periods.
        self.gust_timer -= dt;

        if self.gust_timer <= 0.0 {
            let mut rng = rand::rng();
        
            if self.gust_target > 0.25 {
                self.gust_target = 0.0;
                self.gust_timer = rng.random_range(1.2_f32..2.4);
            } else {
                self.gust_target = rng.random_range(0.65_f32..1.0);
                self.gust_timer = rng.random_range(0.8_f32..1.7);
            }
        }

        self.gust += (self.gust_target - self.gust) * (dt * 1.8).min(1.0);

        // Slow, cohesive cloud drift.
        for cloud in &mut self.clouds {
            let drift = match cloud.tone {
                0 => 0.12,
                1 => 0.18,
                _ => 0.22,
            };
            cloud.x += self.wind * drift * (1.0 + self.gust * 4.5) * dt;
            cloud.phase += dt * 0.25;
            if cloud.x - cloud.rx > self.width as f32 {
                cloud.x = -cloud.rx;
            }
        }

        // Wind-driven rain, with slightly faster foreground streaks.
        for drop in &mut self.rain {
            let depth_speed = if drop.depth == 1 { 1.25 } else { 0.85 };

            drop.y += drop.speed * depth_speed * dt;

            drop.x += self.wind
                * (1.0 + self.gust * 17.0)
                * drop.slant
                * dt
                * depth_speed;

            if drop.y > self.height as f32 + 2.0
                || drop.x > self.width as f32 + 2.0
            {
                drop.y = -2.0;
                drop.x = (drop.x - self.width as f32)
                    .rem_euclid(self.width as f32);
            }
        }

        // Move debris across the foreground.
        for piece in &mut self.debris {
            piece.x += piece.vx * dt;
            piece.y += piece.vy * dt;

            // Gravity slightly curves the debris trajectories.
            piece.vy += 8.0 * dt;
            piece.life -= dt;
        }

        self.debris.retain(|piece| {
            piece.life > 0.0
                && piece.x < self.width as f32 + 20.0
                && piece.y > -20.0
                && piece.y < self.height as f32 + 20.0
        });

        // Spawn more debris as the wind gets stronger.
        self.debris_timer -= dt;

        if self.gust > 0.52 && self.debris_timer <= 0.0 {
            let violent = self.gust > 0.86;

            self.spawn_debris(violent);

            let mut rng = rand::rng();

            self.debris_timer = if violent {
                rng.random_range(0.25_f32..0.50)
            } else {
                rng.random_range(0.35_f32..0.65)
            };
        }

        // Lightning arrives irregularly rather than on a fixed rhythm.
        self.lightning_timer -= dt;
        if self.lightning_timer <= 0.0 {
            self.spawn_lightning();
            let mut rng = rand::rng();
            self.lightning_timer = rng.random_range(2.8_f32..6.4);
        }

        let bolt_expired = if let Some(bolt) = &mut self.lightning {
            bolt.life -= dt;
            bolt.life <= 0.0
        } else {
            false
        };
        if bolt_expired {
            self.lightning = None;
        }

        // A short, irregular camera jolt after thunder.
        if self.shake > 0.01 {
            let mut rng = rand::rng();
        
            let amplitude = self.shake * 4.5;
        
            self.shake_offset = [
                rng.random_range(-amplitude..amplitude),
                rng.random_range(-amplitude * 0.55..amplitude * 0.55),
            ];
        } else {
            self.shake_offset = [0.0, 0.0];
        }

        self.draw_sky(&mut frame);
        self.draw_clouds(&mut frame);
        self.draw_rain(&mut frame);
        self.draw_lightning(&mut frame);
        self.draw_terrain(&mut frame);
        self.draw_debris(&mut frame);
        self.update_glows();

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
