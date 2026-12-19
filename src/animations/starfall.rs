use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

pub struct Starfall {
    width: usize,
    height: usize,
    time: f32,
    stars: Vec<BackgroundStar>,
    meteors: Vec<Meteor>,
    spawn_timer: f32,

    // Existing meteor effects.
    flashes: Vec<SpawnFlash>,
    glows: Vec<Glow>,

    // The 8192KEY transmission is available only after the Vault code is
    // redeemed and its optional System Settings toggle is enabled.
    secret_enabled: bool,
    secret_event: Option<SecretConstellation>,
}

struct SpawnFlash {
    x: f32,
    y: f32,
    life: f32,
    max_life: f32,
}

struct BackgroundStar {
    x: usize,
    y: usize,
    brightness: f32,
    phase: f32,
}

struct Meteor {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    length: usize,
    large: bool,
}

struct SecretConstellation {
    source_x: f32,
    source_y: f32,
    elapsed: f32,
}

const SECRET_DURATION: f32 = 7.0;
const SECRET_TRAVEL_TIME: f32 = 0.92;
const SECRET_REVEAL_TIME: f32 = 0.95;

// A clear 5x7 constellation alphabet. The digits use conventional silhouettes
// (especially the open-tailed 9 and the angled 2) so the key reads cleanly.
const SECRET_GLYPHS: [[&str; 7]; 7] = [
    ["01110", "10001", "10001", "01110", "10001", "10001", "01110"], // 8
    ["00100", "01100", "00100", "00100", "00100", "00100", "01110"], // 1
    ["01110", "10001", "10001", "01111", "00001", "00010", "11100"], // 9
    ["01110", "10001", "00001", "00010", "00100", "01000", "11111"], // 2
    ["10001", "10010", "10100", "11000", "10100", "10010", "10001"], // K
    ["11111", "10000", "10000", "11110", "10000", "10000", "11111"], // E
    ["10001", "10001", "01010", "00100", "00100", "00100", "00100"], // Y
];

impl Starfall {
    pub fn new(width: usize, height: usize) -> Self {
        let mut animation = Self {
            width,
            height,
            time: 0.0,
            stars: Vec::new(),
            meteors: Vec::new(),
            flashes: Vec::new(),
            glows: Vec::new(),
            spawn_timer: 3.0,
            secret_enabled: {
                let settings = crate::settings::load();
                settings.has_redeemed_code("8192KEY")
                    && settings.starfall_secret_message_enabled
            },
            secret_event: None,
        };

        animation.create_stars();
        animation
    }

    fn create_stars(&mut self) {
        let mut rng = rand::rng();

        self.stars = (0..110)
            .map(|_| BackgroundStar {
                x: rng.random_range(0..self.width.max(1)),
                y: rng.random_range(0..self.height.max(1)),
                brightness: rng.random_range(0.35..0.9),
                phase: rng.random_range(0.0..6.28),
            })
            .collect();
    }

    fn sky_color(y: usize, height: usize, time: f32) -> [u8; 3] {
        let t = y as f32 / height.max(1) as f32;

        // Almost imperceptible atmospheric colour drift.
        let drift = (time * 0.035).sin() * 1.5;

        let top = [2.0, 3.0, 12.0];
        let bottom = [10.0, 16.0, 37.0];

        [
            (top[0] + (bottom[0] - top[0]) * t + drift * 0.2) as u8,
            (top[1] + (bottom[1] - top[1]) * t + drift * 0.5) as u8,
            (top[2] + (bottom[2] - top[2]) * t + drift) as u8,
        ]
    }
    
    
    fn galaxy_glow(
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        time: f32,
    ) -> [u8; 3] {
        let nx = x as f32 / width.max(1) as f32;
        let ny = y as f32 / height.max(1) as f32;

        // Wider, gently curved galactic band.
        let center = 0.64
            - nx * 0.30
            + (nx * 8.0).sin() * 0.018;

        let distance = (ny - center) / 0.24;

        // Wide atmospheric glow and bright inner band.
        let outer = (-distance * distance * 1.35).exp();
        let inner = (-distance * distance * 5.0).exp();

        // Irregular galactic clouds.
        let clouds = (
            0.85
            + 0.10 * (nx * 17.0 + ny * 13.0).sin()
            + 0.08 * (nx * 31.0 - ny * 27.0).sin()
            + 0.06 * (nx * 61.0 + ny * 43.0).sin()
        ).clamp(0.55, 1.10);

        // Subtle dust lane.
        let dust_center = center + (nx * 15.0).sin() * 0.012;
        let dust_distance = (ny - dust_center) / 0.035;
        let dust = 1.0 - 0.18
            * (-dust_distance * dust_distance * 2.0).exp();

        // Slow global breathing.
        let pulse = 0.96 + 0.04 * (time * 0.22).sin();

        let atmosphere = outer * clouds * dust * pulse;
        let bright_band = inner * clouds * dust * pulse;

        // Random-looking localized brightness events.
        // Each time window gets a different position and intensity.
        let cycle = (time / 6.0).floor();

        let seed_a = (cycle * 127.1).sin() * 43758.5453;
        let seed_b = (cycle * 269.5 + 17.0).sin() * 24634.6345;
        let seed_c = (cycle * 93.7 + 41.0).sin() * 56445.234;

        let random_a = seed_a.rem_euclid(1.0);
        let random_b = seed_b.rem_euclid(1.0);
        let random_c = seed_c.rem_euclid(1.0);

        let event_start = cycle * 6.0 + random_a * 3.0;
        let event_progress = (time - event_start) / 1.8;

        let event_pulse = if (0.0..1.0).contains(&event_progress) {
            (event_progress * std::f32::consts::PI).sin().powi(2)
        } else {
            0.0
        };

        // Random location along the central galactic band.
        let event_x = 0.25 + random_b * 0.50;
        let event_y = center + (random_c - 0.5) * 0.12;

        let dx = (nx - event_x) / 0.12;
        let dy = (ny - event_y) / 0.065;

        let event_area = (-(dx * dx + dy * dy) * 1.5).exp();

        let flare = event_pulse * event_area * random_c.mul_add(0.45, 0.55);

        // Main galactic core.
        let core_dx = (nx - 0.64) / 0.22;
        let core_dy = (ny - center) / 0.085;
        let core = (-(core_dx * core_dx + core_dy * core_dy) * 1.3).exp();

        [
            (atmosphere * 17.0
                + bright_band * 18.0
                + core * 15.0
                + flare * 32.0) as u8,

            (atmosphere * 20.0
                + bright_band * 27.0
                + core * 20.0
                + flare * 43.0) as u8,

            (atmosphere * 36.0
                + bright_band * 42.0
                + core * 28.0
                + flare * 60.0) as u8,
        ]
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
        if x >= 0 && y >= 0
            && x < width as isize
            && y < height as isize
        {
            frame[y as usize][x as usize] = Some(Cell {
                character,
                color,
            });
        }
    }

    
    fn draw_meteor(
        frame: &mut Frame,
        width: usize,
        height: usize,
        meteor: &Meteor,
    ) {
        let magnitude = (meteor.vx * meteor.vx + meteor.vy * meteor.vy)
            .sqrt()
            .max(0.001);
    
        let dx = meteor.vx / magnitude;
        let dy = meteor.vy / magnitude;
    
        // Smooth fade-in and extended cinematic fade-out.
        let elapsed = meteor.max_life - meteor.life;
    
        let fade_in = (elapsed / 0.20).clamp(0.0, 1.0);
    
        let fade_out = (meteor.life / 1.35).clamp(0.0, 1.0);
    
        // Smoothstep easing: prevents abrupt brightness changes.
        let fade_out = fade_out * fade_out * (3.0 - 2.0 * fade_out);
    
        let envelope = fade_in * fade_out;
    
        let glow_radius = if meteor.large { 2 } else { 1 };
    
        // Draw the soft glow around the trail.
        for i in 0..meteor.length {
            let trail_fade = 1.0 - i as f32 / meteor.length.max(1) as f32;
        
            let power = trail_fade * envelope;
        
            let px = meteor.x - dx * i as f32;
            let py = meteor.y - dy * i as f32;
        
            for side in -glow_radius..=glow_radius {
                if side == 0 {
                    continue;
                }
            
                let gx = (px - dy * side as f32).round() as isize;
                let gy = (py + dx * side as f32).round() as isize;
            
                let strength = power
                    * if meteor.large { 0.45 } else { 0.25 };
            
                Self::put_cell(
                    frame,
                    gx,
                    gy,
                    width,
                    height,
                    '·',
                    [
                        (strength * 150.0) as u8,
                        (strength * 195.0) as u8,
                        (strength * 255.0) as u8,
                    ],
                );
            }
        }
    
        // Draw the luminous trail.
        for i in 0..meteor.length {
            let trail_fade = 1.0 - i as f32 / meteor.length.max(1) as f32;
        
            let power = trail_fade * envelope;
        
            let x = (meteor.x - dx * i as f32).round() as isize;
            let y = (meteor.y - dy * i as f32).round() as isize;
        
            // Very dim characters disappear naturally near the end.
            let character = if power < 0.08 {
                ' '
            } else if i == 0 {
                if meteor.large { '@' } else { '*' }
            } else if i < 3 {
                '*'
            } else if i < 8 {
                '+'
            } else {
                '.'
            };
        
            Self::put_cell(
                frame,
                x,
                y,
                width,
                height,
                character,
                [
                    (power * 150.0) as u8,
                    (power * 195.0) as u8,
                    (power * 255.0) as u8,
                ],
            );
        }
    
        // Extra halo around large meteor heads.
        if meteor.large {
            let x = meteor.x.round() as isize;
            let y = meteor.y.round() as isize;
        
            for side in -1..=1 {
                if side == 0 {
                    continue;
                }
            
                Self::put_cell(
                    frame,
                    x + side,
                    y,
                    width,
                    height,
                    '+',
                    [
                        (envelope * 115.0) as u8,
                        (envelope * 155.0) as u8,
                        (envelope * 255.0) as u8,
                    ],
                );
            }
        }
    }


    
    fn begin_secret_constellation(&mut self, rng: &mut impl Rng) {
        if !self.secret_enabled || self.secret_event.is_some() || self.stars.is_empty() {
            return;
        }

        // The source is selected from stars that are visibly in their bright,
        // flickering state. If none are currently bright, use the brightest one.
        let candidates: Vec<usize> = self.stars.iter().enumerate()
            .filter_map(|(index, star)| {
                let flicker = star.brightness + star.phase.sin() * 0.045;
                (flicker > 0.78).then_some(index)
            })
            .collect();

        let chosen_index = if candidates.is_empty() {
            self.stars.iter().enumerate()
                .max_by(|(_, a), (_, b)| {
                    let a_level = a.brightness + a.phase.sin() * 0.045;
                    let b_level = b.brightness + b.phase.sin() * 0.045;
                    a_level.partial_cmp(&b_level).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(index, _)| index)
                .unwrap_or(0)
        } else {
            candidates[rng.random_range(0..candidates.len())]
        };

        let source = &self.stars[chosen_index];
        self.secret_event = Some(SecretConstellation {
            source_x: source.x as f32,
            source_y: source.y as f32,
            elapsed: 0.0,
        });
    }

    fn draw_constellation_link(
        frame: &mut Frame,
        width: usize,
        height: usize,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: [u8; 3],
    ) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        let mut x = x0;
        let mut y = y0;
        let diagonal = (x1 - x0) * (y1 - y0);
        let glyph = if y0 == y1 { '─' } else if x0 == x1 { '│' }
            else if diagonal >= 0 { '\\' } else { '/' };

        loop {
            if x != x0 || y != y0 {
                if x != x1 || y != y1 {
                    Self::put_cell(frame, x as isize, y as isize, width, height, glyph, color);
                }
            }
            if x == x1 && y == y1 { break; }
            let twice = 2 * error;
            if twice >= dy { error += dy; x += sx; }
            if twice <= dx { error += dx; y += sy; }
        }
    }

    fn draw_secret_constellation(&mut self, frame: &mut Frame, event: &SecretConstellation) {
        let width = self.width;
        let height = self.height;
        if width < 58 || height < 18 {
            return;
        }

        let center_x = width as f32 * 0.5;
        let center_y = height as f32 * 0.50;
        let travel = (event.elapsed / SECRET_TRAVEL_TIME).clamp(0.0, 1.0);
        let eased_travel = travel * travel * (3.0 - 2.0 * travel);
        let target_x = center_x;
        let target_y = center_y;
        let shot_x = event.source_x + (target_x - event.source_x) * eased_travel;
        let shot_y = event.source_y + (target_y - event.source_y) * eased_travel;

        // The bright, flickering source star breaks loose and rushes toward the
        // centre, leaving a tapered blue-white trail behind it.
        if event.elapsed < SECRET_TRAVEL_TIME {
            let steps = 22_i32;
            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                if t > travel {
                    continue;
                }
                let px = event.source_x + (shot_x - event.source_x) * t;
                let py = event.source_y + (shot_y - event.source_y) * t;
                let tail_strength = (1.0 - t * 0.72).clamp(0.0, 1.0);
                let color = [
                    (160.0 * tail_strength) as u8,
                    (215.0 * tail_strength) as u8,
                    255,
                ];
                Self::put_cell(
                    frame,
                    px.round() as isize,
                    py.round() as isize,
                    width,
                    height,
                    if step == steps { '✦' } else { '·' },
                    color,
                );
            }
            self.glows.push(Glow {
                x: shot_x,
                y: shot_y,
                radius: 2.4 + travel * 3.8,
                color: [190, 225, 255],
                intensity: 1.2 + travel * 1.0,
            });
        }

        // The lettering blooms after the source star arrives, holds clearly,
        // then fades away before the seven-second event ends.
        let reveal = ((event.elapsed - SECRET_TRAVEL_TIME * 0.78) / SECRET_REVEAL_TIME)
            .clamp(0.0, 1.0);
        let reveal = reveal * reveal * (3.0 - 2.0 * reveal);
        let fade = if event.elapsed > 5.85 {
            ((SECRET_DURATION - event.elapsed) / (SECRET_DURATION - 5.85)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let fade = fade * fade * (3.0 - 2.0 * fade);
        let visibility = reveal * fade;
        if visibility <= 0.001 {
            return;
        }

        // Seven 5x7 glyphs with generous two-column gaps. The horizontal
        // spacing is scaled to the viewport, while taller row spacing keeps
        // the constellation letters from looking like compressed symbols.
        let logical_width = 7 * 5 + 6 * 2;
        let x_step = ((width as f32 - 12.0) / logical_width as f32).clamp(1.0, 1.55);
        let y_step = (x_step * 1.10).clamp(1.0, 1.70);
        let total_width = (logical_width - 1) as f32 * x_step;
        let total_height = 6.0 * y_step;
        let start_x = (width as f32 - total_width) * 0.5;
        let start_y = center_y - total_height * 0.5;
        let glyph_advance = 7;

        // Keep both logical grid coordinates and rendered cell coordinates.
        // This lets the links follow the scaled glyphs without broken joins.
        let mut nodes: Vec<(i32, i32, i32, i32)> = Vec::new();
        for (glyph_index, glyph) in SECRET_GLYPHS.iter().enumerate() {
            for row in 0..7 {
                let bytes = glyph[row].as_bytes();
                for col in 0..5 {
                    if bytes[col] == b'1' {
                        let logical_x = glyph_index as i32 * glyph_advance + col as i32;
                        let logical_y = row as i32;
                        let x = (start_x + logical_x as f32 * x_step).round() as i32;
                        let y = (start_y + logical_y as f32 * y_step).round() as i32;
                        nodes.push((logical_x, logical_y, x, y));
                    }
                }
            }
        }

        // Reveal the points from left to right, then top to bottom, as though
        // the shooting star is writing the key into the sky.
        let visible_nodes = ((nodes.len() as f32 * reveal).ceil() as usize).min(nodes.len());
        let line_color = [
            (105.0 * visibility) as u8,
            (175.0 * visibility) as u8,
            (235.0 * visibility) as u8,
        ];
        let star_color = [
            (225.0 * visibility) as u8,
            (242.0 * visibility) as u8,
            (255.0 * visibility) as u8,
        ];

        for index in 0..visible_nodes {
            let (logical_x, logical_y, x, y) = nodes[index];

            // Join horizontal, vertical and diagonal neighbours. Restricting
            // the links to forward directions avoids drawing every edge twice.
            for (next_x, next_y) in [
                (logical_x + 1, logical_y),
                (logical_x, logical_y + 1),
                (logical_x + 1, logical_y + 1),
                (logical_x - 1, logical_y + 1),
            ] {
                if let Some((_, _, nx, ny)) = nodes[..visible_nodes]
                    .iter()
                    .find(|node| node.0 == next_x && node.1 == next_y)
                {
                    Self::draw_constellation_link(
                        frame, width, height, x, y, *nx, *ny, line_color,
                    );
                }
            }

            let twinkle = 0.84
                + 0.16 * (self.time * 2.6 + index as f32 * 0.61).sin().abs();
            let color = [
                (star_color[0] as f32 * twinkle) as u8,
                (star_color[1] as f32 * twinkle) as u8,
                (star_color[2] as f32 * twinkle) as u8,
            ];

            // Bright four-point stars make each stroke junction distinct.
            Self::put_cell(frame, x as isize, y as isize, width, height, '✦', color);
            self.glows.push(Glow {
                x: x as f32,
                y: y as f32,
                radius: 1.7 + twinkle * 0.8,
                color: [165, 215, 255],
                intensity: visibility * 1.05,
            });
        }

        // Emphasise the beginning of each character with a slightly larger
        // glint so the seven glyphs read as separate, unmistakable symbols.
        for glyph_index in 0..7 {
            let logical_x = glyph_index as i32 * glyph_advance;
            if let Some((_, _, x, y)) = nodes[..visible_nodes]
                .iter()
                .find(|node| node.0 >= logical_x && node.0 < logical_x + 5)
            {
                Self::put_cell(frame, *x as isize, *y as isize, width, height, '✧', [255, 255, 255]);
                self.glows.push(Glow {
                    x: *x as f32,
                    y: *y as f32,
                    radius: 2.5,
                    color: [205, 235, 255],
                    intensity: visibility * 1.25,
                });
            }
        }
    }

    fn spawn_meteor(&mut self) {
    let mut rng = rand::rng();

    if self.secret_enabled
        && self.secret_event.is_none()
        && rng.random_range(0..8) == 0
    {
        self.begin_secret_constellation(&mut rng);
    }

    let large = rng.random_range(0..100) < 15;

    let (speed, length, lifetime) = if large {
        (55.0, rng.random_range(20..34), 3.0)
    } else {
        (42.0, rng.random_range(7..13), 2.2)
    };

    let pi = std::f32::consts::PI;

    // Choose a random screen edge.
    let (x, y, angle) = match rng.random_range(0..4) {
        // Left edge: travel right.
        0 => (
            0.0,
            rng.random_range(0.0..self.height.max(1) as f32),
            rng.random_range(-0.45..0.45),
        ),

        // Right edge: travel left.
        1 => (
            self.width as f32 - 1.0,
            rng.random_range(0.0..self.height.max(1) as f32),
            rng.random_range(pi - 0.45..pi + 0.45),
        ),

        // Top edge: travel downwards.
        2 => (
            rng.random_range(0.0..self.width.max(1) as f32),
            0.0,
            rng.random_range(0.35..pi - 0.35),
        ),

        // Bottom edge: travel upwards.
        _ => (
            rng.random_range(0.0..self.width.max(1) as f32),
            self.height as f32 - 1.0,
            rng.random_range(-pi + 0.35..-0.35),
        ),
    };

    self.meteors.push(Meteor {
        x,
        y,
        vx: speed * angle.cos(),
        vy: speed * angle.sin(),
        life: lifetime,
        max_life: lifetime,
        length,
        large,
    });

    // Bright flash at the meteor's entry point.
    self.flashes.push(SpawnFlash {
        x,
        y,
        life: 0.8,
        max_life: 0.8,
    });

    self.spawn_timer = if large {
        rng.random_range(9.0..16.0)
    } else {
        rng.random_range(3.0..7.0)
    };
}

}

impl Animation for Starfall {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;

            self.create_stars();
            self.meteors.clear();
            self.flashes.clear();
            self.glows.clear();
            self.secret_event = None;
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let width = self.width;
        let height = self.height;

        let mut frame = vec![vec![None; width]; height];
        self.glows.clear();

        if width == 0 || height == 0 {
            return frame;
        }


        
        // Midnight sky with visible Milky Way dust and glow.
        for y in 0..height {
            for x in 0..width {
                let sky = Self::sky_color(y, height, self.time);
            
                let galaxy = Self::galaxy_glow(
                    x,
                    y,
                    width,
                    height,
                    self.time,
                );
            
                let color = [
                    sky[0].saturating_add(galaxy[0]),
                    sky[1].saturating_add(galaxy[1]),
                    sky[2].saturating_add(galaxy[2]),
                ];
            
                // Turn the galaxy's brightness into visible dust.
                let strength = galaxy[2];
            
                let character = if strength > 75 {
                    '·'
                } else if strength > 42 {
                    '.'
                } else {
                    ' '
                };
            
                frame[y][x] = Some(Cell {
                    character,
                    color,
                });
            }
        }



        // Stationary background stars with extremely subtle twinkling.
        for star in &mut self.stars {
            star.phase += delta * 0.35;

            let twinkle = star.phase.sin() * 0.045;
            let brightness = (star.brightness + twinkle).clamp(0.0, 1.0);

            let level = (brightness * 255.0) as u8;

            frame[star.y][star.x] = Some(Cell {
                character: if brightness > 0.78 { '*' } else { '.' },
                color: [
                    level.saturating_sub(15),
                    level.saturating_sub(5),
                    level,
                ],
            });
        }

        // Wait between shooting stars.
        self.spawn_timer -= delta;

        if self.spawn_timer <= 0.0 {
            self.spawn_meteor();
        }

        // Update and draw active meteors.
        for meteor in &mut self.meteors {
            meteor.x += meteor.vx * delta;
            meteor.y += meteor.vy * delta;
            meteor.life -= delta;

            Self::draw_meteor(
                &mut frame,
                width,
                height,
                meteor,
            );
        }

        self.meteors.retain(|meteor| {
            meteor.life > 0.0
                && meteor.x < width as f32 + 40.0
                && meteor.y < height as f32 + 40.0
        });

        // Update spawn flashes.
        for flash in &mut self.flashes {
            flash.life -= delta;
        
            let progress = 1.0 - flash.life / flash.max_life;
            let fade = (flash.life / flash.max_life).clamp(0.0, 1.0);
        
            self.glows.push(Glow {
                x: flash.x,
                y: flash.y,
                radius: 1.5 + progress * 4.0,
                color: [125, 170, 255],
                intensity: fade * (1.0 - progress * 0.25),
            });
        }

        self.flashes.retain(|flash| flash.life > 0.0);

        
        // Glow around active meteor heads and their trails.
        for meteor in &self.meteors {
            let fade_in = (
                (meteor.max_life - meteor.life) / 0.22
            ).clamp(0.0, 1.0);

            let fade_out = (meteor.life / 0.65).clamp(0.0, 1.0);
            let power = fade_in.min(fade_out);

            let color = if meteor.large {
                [145, 185, 255]
            } else {
                [105, 155, 255]
            };

            // Main glow around the meteor head.
            self.glows.push(Glow {
                x: meteor.x,
                y: meteor.y,
                radius: if meteor.large { 3.8 } else { 2.0 },
                color,
                intensity: power * if meteor.large { 1.0 } else { 0.65 },
            });

            // Smaller glow points along the trail.
            let magnitude = (
                meteor.vx * meteor.vx + meteor.vy * meteor.vy
            ).sqrt().max(0.001);

            let dx = meteor.vx / magnitude;
            let dy = meteor.vy / magnitude;

            for i in [5.0_f32, 11.0, 17.0] {
                if i >= meteor.length as f32 {
                    continue;
                }

                let trail_fade = 1.0 - i / meteor.length as f32;

                self.glows.push(Glow {
                    x: meteor.x - dx * i,
                    y: meteor.y - dy * i,
                    radius: if meteor.large { 1.8 } else { 1.0 },
                    color,
                    intensity: power * trail_fade * 0.35,
                });
            }
        }

        if let Some(mut event) = self.secret_event.take() {
            event.elapsed += delta;
            if event.elapsed < SECRET_DURATION {
                self.draw_secret_constellation(&mut frame, &event);
                self.secret_event = Some(event);
            }
        }

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}