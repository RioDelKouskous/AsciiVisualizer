use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

const TAU: f32 = std::f32::consts::TAU;
// NEXUS renders each character cell wider than it is tall only by roughly
// half: one horizontal cell is about 0.52 of a vertical cell in screen space.
// This correction is essential for circular shapes drawn on the character grid.
const CELL_ASPECT: f32 = 0.52;

#[derive(Clone, Copy)]
struct Ember {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    phase: f32,
    brightness: f32,
    size: f32,
}

/// ECLIPSE — a black sun hangs over a vast, burning obsidian sea.
pub struct Eclipse {
    width: usize,
    height: usize,
    time: f32,
    embers: Vec<Ember>,
    glows: Vec<Glow>,
}

impl Eclipse {
    pub fn new() -> Self {
        let mut scene = Self {
            width: 80,
            height: 40,
            time: 0.0,
            embers: Vec::new(),
            glows: Vec::with_capacity(32),
        };
        scene.rebuild_embers();
        scene
    }

    fn rebuild_embers(&mut self) {
        let mut rng = rand::rng();
        let count = (self.width * self.height / 27).clamp(55, 180);
        self.embers = (0..count)
            .map(|_| Ember {
                x: rng.random_range(0.0..self.width.max(1) as f32),
                y: rng.random_range(self.height as f32 * 0.48..self.height.max(1) as f32),
                vx: rng.random_range(-0.55..0.55),
                vy: rng.random_range(-1.6..-0.18),
                phase: rng.random_range(0.0..TAU),
                brightness: rng.random_range(0.35..1.0),
                size: rng.random_range(0.0..1.0),
            })
            .collect();
    }

    #[inline]
    fn put(frame: &mut Frame, x: i32, y: i32, character: char, color: [u8; 3]) {
        if x < 0 || y < 0 {
            return;
        }
        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    #[inline]
    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    #[inline]
    fn hash(ix: i32, iy: i32) -> f32 {
        // Integer avalanche hash: deterministic and much cheaper than calling
        // sin() for every cloud-noise lattice sample.
        let mut n = (ix as u32).wrapping_mul(374_761_393)
            .wrapping_add((iy as u32).wrapping_mul(668_265_263));
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        n ^= n >> 16;
        n as f32 / u32::MAX as f32
    }

    #[inline]
    fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
        let t = ((value - edge0) / (edge1 - edge0).max(0.0001)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    // Smooth value-noise used to form broad, evolving cloud masses.
    fn noise2(x: f32, y: f32) -> f32 {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;
        let fx = x - ix as f32;
        let fy = y - iy as f32;
        let ux = fx * fx * (3.0 - 2.0 * fx);
        let uy = fy * fy * (3.0 - 2.0 * fy);
        let a = Self::hash(ix, iy);
        let b = Self::hash(ix + 1, iy);
        let c = Self::hash(ix, iy + 1);
        let d = Self::hash(ix + 1, iy + 1);
        let top = a + (b - a) * ux;
        let bottom = c + (d - c) * ux;
        top + (bottom - top) * uy
    }

    fn fbm(mut x: f32, mut y: f32, octaves: usize) -> f32 {
        let mut total = 0.0;
        let mut amplitude = 0.5;
        let mut normalizer = 0.0;
        for _ in 0..octaves {
            total += Self::noise2(x, y) * amplitude;
            normalizer += amplitude;
            x *= 2.03;
            y *= 2.03;
            amplitude *= 0.5;
        }
        (total / normalizer.max(0.001)).clamp(0.0, 1.0)
    }

    // A low, broad rise rather than a jagged mountain range.  The God Hand
    // stands on this small plain, with the water occupying only the foreground.
    fn far_ridge(&self, nx: f32) -> f32 {
        let h = self.height as f32;
        let centre_hill = (1.0 - ((nx - 0.50) / 0.32).powi(2)).clamp(0.0, 1.0);
        h * 0.690
            - centre_hill * h * 0.062
            + (nx * 6.2 + 0.4).sin() * h * 0.012
            + (nx * 14.0 + 1.7).sin() * h * 0.006
    }

    fn near_ridge(&self, nx: f32) -> f32 {
        let h = self.height as f32;
        self.far_ridge(nx) + h * 0.066
            + (nx * 10.0 + 1.3).sin() * h * 0.009
            + (nx * 24.0 - 0.7).sin() * h * 0.004
    }


    fn draw_sky(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let drift = self.time * 0.018;

        for y in 0..self.height {
            let ny = y as f32 / h.max(1.0);
            for x in 0..self.width {
                let nx = x as f32 / w.max(1.0);
                // Broad noise creates large storm banks; smaller octaves tear
                // their edges into wisps instead of creating parallel stripes.
                let bend = (nx * 8.0 + self.time * 0.024).sin() * 0.10
                    + (nx * 17.0 - self.time * 0.013).sin() * 0.035;
                let px = nx * 8.2;
                let py = ny * 4.0;
                let broad = Self::fbm(px + drift + bend, py + self.time * 0.006, 4);
                let detail = Self::fbm(
                    px * 2.35 - drift * 2.8 + 7.3,
                    py * 2.1 + self.time * 0.011 + 2.1,
                    3,
                );
                let fine = Self::fbm(
                    px * 5.6 + drift * 4.2 + 19.0,
                    py * 4.7 - self.time * 0.018 + 11.0,
                    2,
                );
                let field = broad * 0.58 + detail * 0.29 + fine * 0.13;

                // Two overlapping cloud decks: a high, wide storm ceiling and
                // a lower band of broken clouds rolling above the horizon.
                let high_center = 0.205 + bend * 0.30;
                let low_center = 0.475 + (nx * 7.0 - self.time * 0.012).sin() * 0.035;
                let high_band = (-((ny - high_center) / 0.205).powi(2) * 1.7).exp();
                let low_band = (-((ny - low_center) / 0.145).powi(2) * 1.8).exp();
                let high_mass = Self::smoothstep(0.365, 0.695, field) * high_band;
                let low_field = (field * 0.78 + detail * 0.22 + 0.055).clamp(0.0, 1.0);
                let low_mass = Self::smoothstep(0.39, 0.70, low_field) * low_band * 0.92;
                let cloud = high_mass.max(low_mass).clamp(0.0, 1.0);

                // Thread-like highlights trace the turbulent upper edges.
                let ridge_noise = 1.0 - (field - 0.60).abs() * 4.0;
                let streak_wave = (px * 2.9 + py * 0.48 - self.time * 0.12
                    + detail * 3.2).sin();
                let wisps = (ridge_noise.clamp(0.0, 1.0)
                    * (0.5 + 0.5 * streak_wave)
                    * (high_band.max(low_band) * 0.85))
                    .clamp(0.0, 1.0);

                let horizon_haze = Self::smoothstep(0.42, 0.78, ny)
                    * (1.0 - Self::smoothstep(0.78, 0.98, ny));
                let base = [
                    (3.0 + horizon_haze * 17.0) as u8,
                    (1.0 + horizon_haze * 2.0) as u8,
                    (5.0 + horizon_haze * 4.0) as u8,
                ];
                let cloud_light = (cloud * 0.78 + wisps * 0.24).clamp(0.0, 1.0);
                let cloud_color = [
                    (20.0 + cloud_light * 91.0 + horizon_haze * 30.0) as u8,
                    (2.0 + cloud_light * 13.0 + wisps * 7.0) as u8,
                    (7.0 + cloud_light * 9.0) as u8,
                ];
                let color = Self::mix(base, cloud_color, cloud_light.clamp(0.0, 0.94));

                let character = if cloud > 0.77 && detail > 0.46 {
                    '▓'
                } else if cloud > 0.59 {
                    if fine > 0.49 { '▒' } else { '░' }
                } else if cloud > 0.39 || wisps > 0.48 {
                    if wisps > 0.62 { '·' } else { '░' }
                } else {
                    ' '
                };
                frame[y][x] = Some(Cell { character, color });

                // A few stars show through the thinner breaks in the storm.
                let star = Self::hash(x as i32 + 91, y as i32 - 37);
                if ny < 0.53 && star > 0.9982 && cloud < 0.28 {
                    let flicker = 0.55 + 0.45 * (self.time * 1.25 + star * 13.0).sin().abs();
                    let level = (128.0 + flicker * 112.0) as u8;
                    Self::put(
                        frame,
                        x as i32,
                        y as i32,
                        if star > 0.9995 { '+' } else { '·' },
                        [level, level / 3, level / 5],
                    );
                }
            }
        }

        // Wispy, torn streamers drift at different speeds across the cloud deck.
        // Their fragments are broken up by noise so they never read as straight lines.
        for band in 0..9 {
            let phase = self.time * (0.055 + band as f32 * 0.009) + band as f32 * 1.37;
            let y_base = h * (0.105 + band as f32 * 0.060);
            for x in 0..self.width {
                let nx = x as f32 / w.max(1.0);
                let y_wave = (nx * 9.0 + phase).sin() * 1.15
                    + (nx * 21.0 - phase * 0.72).sin() * 0.42;
                let y = (y_base + y_wave).round() as i32;
                let fragment = Self::fbm(nx * 15.0 + phase * 0.65, band as f32 * 0.73, 2);
                let brightness = Self::fbm(nx * 24.0 - phase, band as f32 * 1.1 + 4.0, 2);
                if fragment > 0.52 && brightness > 0.48 {
                    let color = if band % 3 == 0 { [97, 12, 12] } else { [57, 6, 10] };
                    Self::put(frame, x as i32, y, if brightness > 0.72 { '━' } else { '─' }, color);
                }
            }
        }
    }

    fn draw_eclipse(&mut self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let cy = h * 0.285;

        // Radius is defined in vertical-cell units, then corrected horizontally
        // so the eclipse remains circular in actual screen pixels.
        let radius_y = (h * 0.178).min(w * CELL_ASPECT * 0.172).clamp(3.8, 8.4);
        let radius_x = radius_y / CELL_ASPECT;
        let pulse = 0.5 + 0.5 * (self.time * 0.44).sin();

        let bound_x = (radius_x * 1.58).ceil() as i32;
        let bound_y = (radius_y * 1.58).ceil() as i32;
        for y in (cy as i32 - bound_y).max(0)..=(cy as i32 + bound_y).min(self.height as i32 - 1) {
            for x in (cx as i32 - bound_x).max(0)..=(cx as i32 + bound_x).min(self.width as i32 - 1) {
                let dx = (x as f32 - cx) / radius_x;
                let dy = (y as f32 - cy) / radius_y;
                let distance = (dx * dx + dy * dy).sqrt();
                let angle = dy.atan2(dx);

                let irregularity = (angle * 8.0 + self.time * 0.16).sin() * 0.012
                    + (angle * 19.0 - self.time * 0.11).sin() * 0.009
                    + (angle * 37.0 + self.time * 0.07).sin() * 0.006;
                let inner_edge = 0.965 + irregularity * 0.24;
                let corona_edge = 1.145 + irregularity + pulse * 0.014;

                if distance < inner_edge {
                    // A truly lightless disk; the radius correction above makes it round.
                    Self::put(frame, x, y, ' ', [0, 0, 1]);
                } else if distance < corona_edge {
                    let band = ((distance - inner_edge) / (corona_edge - inner_edge).max(0.01)).clamp(0.0, 1.0);
                    let flame = (0.5 + 0.5 * (angle * 15.0 + self.time * 1.35).sin()).powf(1.25);
                    let flare = (0.55 + flame * 0.45) * (0.72 + pulse * 0.28);
                    let radial = 1.0 - band * 0.52;
                    let red = (142.0 + flare * 112.0) * radial;
                    let green = (11.0 + flare * 82.0) * (1.0 - band * 0.76);
                    let blue = 3.0 + flare * 15.0 * (1.0 - band);
                    let character = if band < 0.18 {
                        if flame > 0.76 { '✦' } else { '█' }
                    } else if band < 0.54 {
                        if flame > 0.71 { '▓' } else { '▒' }
                    } else if flame > 0.78 {
                        '░'
                    } else {
                        '·'
                    };
                    Self::put(frame, x, y, character, [red as u8, green as u8, blue as u8]);
                } else if distance < 1.48 {
                    let haze = ((1.48 - distance) / 0.34).clamp(0.0, 1.0);
                    let radial_flicker = 0.70 + 0.30 * (angle * 9.0 + self.time * 0.55).sin().abs();
                    let strength = haze * radial_flicker * (0.20 + pulse * 0.13);
                    Self::put(frame, x, y, '·', [(strength * 135.0) as u8, (strength * 12.0) as u8, 4]);
                }
            }
        }

        // Long, uneven prominences make the corona feel violent rather than geometric.
        for ray in 0..58 {
            let angle = ray as f32 / 58.0 * TAU + (ray as f32 * 1.91).sin() * 0.018;
            let random_shape = (ray as f32 * 7.31).sin().abs();
            let length = 0.25 + random_shape.powf(1.7) * (1.4 + pulse * 1.5);
            let start = 1.105 + (ray as f32 * 2.43).sin() * 0.025;
            let steps = (length * 2.0).ceil() as usize;
            for step in 0..steps {
                let radial = start + step as f32 * 0.31;
                let px = cx + angle.cos() * radius_x * radial;
                let py = cy + angle.sin() * radius_y * radial;
                let flicker = (self.time * 1.7 + ray as f32 * 1.33 + step as f32 * 0.7).sin();
                if flicker > -0.30 {
                    let color = if step == 0 { [255, 122, 34] } else if step == 1 { [183, 35, 12] } else { [91, 13, 9] };
                    let ch = if step == 0 && random_shape > 0.63 { '✧' } else if step == 0 { '╎' } else { '·' };
                    Self::put(frame, px.round() as i32, py.round() as i32, ch, color);
                }
            }
        }

        // A few concentrated prominences: small, extremely bright eruptions on the rim.
        for (index, angle) in [-2.32_f32, -0.92, 0.24, 1.92, 2.70].iter().enumerate() {
            let flare = 0.5 + 0.5 * (self.time * 1.8 + index as f32 * 1.7).sin();
            let radius = 1.16 + flare * 0.18;
            let x = cx + angle.cos() * radius_x * radius;
            let y = cy + angle.sin() * radius_y * radius;
            Self::put(frame, x.round() as i32, y.round() as i32, '✦', [255, 170, 72]);
            self.glows.push(Glow {
                x,
                y,
                radius: 3.0 + flare * 2.0,
                color: [255, 96, 27],
                intensity: 0.42 + flare * 0.18,
            });
        }

        // Corona haze and local hot spots.
        for index in 0..16 {
            let angle = index as f32 / 16.0 * TAU + self.time * 0.012;
            let radius = 1.18 + 0.11 * (self.time * 0.53 + index as f32 * 0.9).sin();
            self.glows.push(Glow {
                x: cx + angle.cos() * radius_x * radius,
                y: cy + angle.sin() * radius_y * radius,
                radius: 4.2 + pulse * 2.5,
                color: if index % 3 == 0 { [255, 92, 26] } else { [190, 20, 12] },
                intensity: 0.20 + pulse * 0.13,
            });
        }
        self.glows.push(Glow {
            x: cx,
            y: cy,
            radius: radius_y * 2.8,
            color: [212, 19, 10],
            intensity: 0.18 + pulse * 0.07,
        });
    }

    fn draw_horizon_and_land(&mut self, frame: &mut Frame) -> f32 {
        let w = self.width as f32;
        let h = self.height as f32;
        let water_y = (h * 0.905).clamp(0.0, (h - 1.0).max(0.0));

        // A visible, gently rising plain. The land has its own silhouette,
        // texture and colour instead of disappearing into the black sky.
        for x in 0..self.width {
            let nx = x as f32 / w.max(1.0);
            let far = self.far_ridge(nx);
            let near = self.near_ridge(nx);
            for y in 0..self.height {
                let yf = y as f32;
                if yf < far || yf >= water_y {
                    continue;
                }

                let depth = ((yf - far) / (water_y - far).max(1.0)).clamp(0.0, 1.0);
                let texture = (nx * 41.0 + yf * 1.7).sin() * 0.42
                    + (nx * 87.0 - yf * 0.9).sin() * 0.30
                    + (nx * 13.0 + yf * 0.43).sin() * 0.28;
                let upper_slope = yf < near;
                let ash = Self::hash(x as i32, y as i32);

                let (character, color) = if upper_slope {
                    let ch = if ash > 0.58 { '░' }
                        else if texture > 0.48 && ash > 0.24 { '·' }
                        else { ' ' };
                    (ch, [31, 4, 8])
                } else {
                    let ch = if ash > 0.48 || texture > -0.12 { '▒' }
                        else if ash > 0.24 { '░' }
                        else { ' ' };
                    let red = (17.0 + depth * 10.0 + texture.max(0.0) * 8.0) as u8;
                    (ch, [red, 3, 7])
                };
                Self::put(frame, x as i32, y as i32, character, color);
            }
        }

        // The crest is deliberately readable: broken red-orange grass catches
        // the eclipse light and clearly separates land from the sky.
        for x in 0..self.width {
            let nx = x as f32 / w.max(1.0);
            let ridge = self.far_ridge(nx);
            let y = ridge.round() as i32;
            let pulse = 0.48 + 0.52 * (nx * 31.0 + self.time * 0.16).sin().abs();
            let ch = if (nx * 57.0).sin() > 0.76 { '╱' }
                else if (nx * 37.0 + 0.8).sin() > 0.15 { '▔' }
                else { '·' };
            Self::put(frame, x as i32, y, ch, [
                (90.0 + pulse * 105.0) as u8,
                (4.0 + pulse * 17.0) as u8,
                5,
            ]);
            if x % 3 == 0 {
                Self::put(frame, x as i32, y + 1, '░', [34, 3, 7]);
            }
        }

        // A shallow shelf line gives the plain visible depth and separates
        // the rear rise from the lower ground in front of it.
        for x in 0..self.width {
            let nx = x as f32 / w.max(1.0);
            let shelf = self.near_ridge(nx).round() as i32;
            if x % 4 != 0 {
                Self::put(frame, x as i32, shelf, '─', [53, 5, 9]);
            }
            if x % 9 == 0 {
                Self::put(frame, x as i32, shelf + 1, '╱', [69, 6, 8]);
            }
        }

        // The God Hand floats in the open sky above the hill; worshippers stay
        // lower on the plain, separate from the five hovering silhouettes.
        self.draw_ground_scars(frame, water_y);
        self.draw_godhand(frame);
        self.draw_witnesses(frame, water_y);
        self.draw_black_sea(frame, water_y);

        self.glows.push(Glow {
            x: w * 0.5,
            y: water_y - 1.0,
            radius: 11.0,
            color: [255, 35, 9],
            intensity: 0.16,
        });

        water_y
    }


    fn draw_godhand(&mut self, frame: &mut Frame) {
        if self.width < 54 || self.height < 30 {
            return;
        }

        // The God Hand is no longer planted on the hill. Five separate,
        // floating silhouettes hang in the blood-red sky above the ridge.
        // Their compact masks are deliberately broad in screen space (ASCII
        // cells are narrow) so they read as strange beings, not five trees.
        let w = self.width as f32;
        let h = self.height as f32;
        let sy = (h / 40.0).clamp(0.62, 0.90);
        let sx = sy / CELL_ASPECT;
        let anchors = [0.155_f32, 0.3275, 0.50, 0.6725, 0.845];

        // Conrad-like: a compact, swollen cocoon with folded lower lobes.
        let conrad: &[&str] = &[
            "  ####  ",
            " ########",
            "########",
            "########",
            " ###### ",
            "  ####  ",
            " ##  ## ",
            "##    ##",
        ];
        // Slan-like: a flowing, suspended shape with trailing tendrils.
        let slan: &[&str] = &[
            "#      #",
            "##    ##",
            " ###  ##",
            "  ######",
            "   #### ",
            "  ######",
            " ## ## ##",
            "##  ##  #",
            " #  ##  #",
            "/#      #\\",
        ];
        // Void-like: tall hood, narrow neck and a wide, tapering robe.
        let void: &[&str] = &[
            "   ###   ",
            "  #####  ",
            " ########",
            "  ###### ",
            "   ####  ",
            "  ###### ",
            " ########",
            "#########",
            "#########",
            " ####### ",
            "  #####  ",
            "   ###   ",
        ];
        // Ubik-like: a small floating mass with thin, dangling appendages.
        let ubik: &[&str] = &[
            "  ####  ",
            " ###### ",
            "########",
            " ###### ",
            "  ####  ",
            " ##  ## ",
            "##    ##",
            "  #  #  ",
            "  /  \\  ",
        ];
        // Femto-like: unmistakable swept wings around a narrow central body.
        let femto: &[&str] = &[
            "#      #",
            "##    ##",
            "###  ###",
            " ###### ",
            "  ##### ",
            "   ###  ",
            "   ###  ",
            "  ## ## ",
            " ##   ##",
        ];

        let masks: [(&[&str], f32, f32, f32); 5] = [
            (conrad, 0.82, 0.82, -0.5),
            (slan, 0.92, 0.88, 0.5),
            (void, 0.96, 1.04, -0.2),
            (ubik, 0.78, 0.78, 1.0),
            (femto, 1.02, 0.88, 0.2),
        ];

        for (index, ((mask, width_scale, height_scale, _), anchor)) in
            masks.iter().zip(anchors.iter()).enumerate()
        {
            let center_x = (w * *anchor).round() as i32;
            // Vary the altitude slightly. All figures remain clearly suspended
            // several rows above the hill rather than standing on its crest.
            let float = (self.time * 0.72 + index as f32 * 1.23).sin() * 0.42;
            let vertical_offset = match index {
                0 => 0.7,
                1 => -0.9,
                2 => -1.5,
                3 => -0.2,
                _ => -1.0,
            };
            let feet = (h * 0.625 + vertical_offset + float).round() as i32;
            let pulse = 0.45 + 0.55 * (self.time * 0.42 + index as f32 * 0.91).sin().abs();
            let figure_sx = sx * *width_scale;
            let figure_sy = sy * *height_scale;

            Self::draw_figure_mask(
                frame,
                center_x,
                feet,
                mask,
                figure_sx,
                figure_sy,
                pulse,
            );

            // A soft, separate crimson aura makes each entity legible against
            // the clouds without turning the silhouettes into glowing trees.
            self.glows.push(Glow {
                x: center_x as f32,
                y: feet as f32 - mask.len() as f32 * figure_sy * 0.54,
                radius: if index == 2 { 5.2 } else { 4.0 },
                color: [185, 13, 12],
                intensity: 0.13 + pulse * 0.08,
            });
        }
    }

    fn draw_figure_mask(
        frame: &mut Frame,
        center_x: i32,
        feet_y: i32,
        mask: &[&str],
        scale_x: f32,
        scale_y: f32,
        pulse: f32,
    ) {
        let mask_width = mask.iter().map(|line| line.len()).max().unwrap_or(0);
        let rendered_width = (((mask_width.saturating_sub(1)) as f32 * scale_x).round() as i32) + 1;
        let left = center_x - rendered_width / 2;
        let top = feet_y - (((mask.len().saturating_sub(1)) as f32 * scale_y).round() as i32);

        let filled_at = |row: isize, column: isize| -> bool {
            if row < 0 || column < 0 {
                return false;
            }
            mask.get(row as usize)
                .and_then(|line| line.as_bytes().get(column as usize))
                .copied() == Some(b'#')
        };

        for (row, line) in mask.iter().enumerate() {
            for (column, byte) in line.as_bytes().iter().enumerate() {
                let x = left + (column as f32 * scale_x).round() as i32;
                let y = top + (row as f32 * scale_y).round() as i32;
                if *byte == b'/' || *byte == b'\\' {
                    Self::put(
                        frame,
                        x,
                        y,
                        if *byte == b'/' { '╱' } else { '╲' },
                        [93, 8, 13],
                    );
                    continue;
                }
                if *byte != b'#' {
                    continue;
                }

                let r = row as isize;
                let c = column as isize;
                let edge = !filled_at(r - 1, c)
                    || !filled_at(r + 1, c)
                    || !filled_at(r, c - 1)
                    || !filled_at(r, c + 1);
                let upper_edge = !filled_at(r - 1, c);
                let (glyph, color) = if edge {
                    if upper_edge {
                        ('▓', [
                            (75.0 + pulse * 35.0) as u8,
                            (4.0 + pulse * 7.0) as u8,
                            9,
                        ])
                    } else {
                        ('▓', [48, 3, 8])
                    }
                } else if (row * 3 + column) % 11 == 0 {
                    ('▒', [12, 1, 5])
                } else {
                    ('█', [2, 0, 3])
                };
                Self::put(frame, x, y, glyph, color);
            }
        }
    }

    fn draw_witnesses(&self, frame: &mut Frame, water_y: f32) {
        if self.height < 24 || self.width < 34 { return; }

        let w = self.width as f32;
        let h = self.height as f32;
        let shadow = [2, 0, 2];
        let rim = [66, 4, 8];

        // Far congregation: slightly smaller figures on both shoulders of the
        // hill, leaving a clear opening around the God Hand.
        let far_count = (self.width / 8).clamp(10, 24);
        for i in 0..far_count {
            let side = if i % 2 == 0 { 0.0 } else { 1.0 };
            let half_index = (i / 2) as f32;
            let nx = if side == 0.0 {
                0.035 + half_index * 0.032
            } else {
                0.965 - half_index * 0.032
            };
            let x = (nx * w).round() as i32;
            let feet = (h * 0.815 + (i as f32 * 1.9).sin() * 0.45).round() as i32;
            let head = feet - 3;
            Self::put(frame, x, head, '●', [5, 0, 1]);
            Self::put(frame, x, head + 1, '█', shadow);
            Self::put(frame, x - 1, head + 1, '╱', rim);
            Self::put(frame, x + 1, head + 1, '╲', shadow);
            Self::put(frame, x, feet, '╱', shadow);
        }

        // Foreground congregation: more numerous and more clearly human,
        // with varied heights and shoulders instead of tiny dots.
        let count = (self.width as f32 * 0.30).round().clamp(20.0, 50.0) as usize;
        for i in 0..count {
            let nx = (i as f32 + 0.5) / count as f32;
            let x = (nx * w).round() as i32;
            let variation = ((i * 7 % 5) as f32 - 2.0) * 0.28;
            let feet = (h * 0.884 + variation).round() as i32;
            if feet as f32 >= water_y - 1.0 { continue; }
            let tall = i % 7 == 0 || i % 11 == 0;
            let head_y = feet - if tall { 4 } else { 3 };
            let robe = if i % 4 == 0 { [4, 0, 3] } else { shadow };

            Self::put(frame, x, head_y, '●', [5, 0, 1]);
            Self::put(frame, x - 1, head_y + 1, '╱', if i % 3 == 0 { rim } else { robe });
            Self::put(frame, x, head_y + 1, '█', robe);
            Self::put(frame, x + 1, head_y + 1, '╲', robe);
            Self::put(frame, x - 1, head_y + 2, '█', robe);
            Self::put(frame, x, head_y + 2, '█', robe);
            Self::put(frame, x + 1, head_y + 2, '█', robe);
            if tall {
                Self::put(frame, x - 1, head_y + 3, '╱', robe);
                Self::put(frame, x, head_y + 3, '█', robe);
                Self::put(frame, x + 1, head_y + 3, '╲', robe);
            } else {
                Self::put(frame, x, feet, '│', robe);
            }
        }
    }


    fn draw_ground_scars(&mut self, frame: &mut Frame, water_y: f32) {
        let w = self.width.max(1);
        let h = self.height as f32;
        for crack in 0..9 {
            let x0 = ((crack * 43 + 7) % w) as i32;
            let nx = x0 as f32 / w as f32;
            let start_y = self.near_ridge(nx) + 1.0 + (crack as f32 * 3.1).sin().abs() * 3.2;
            let length = 2 + (crack % 5) as i32;
            for step in 0..length {
                let x = x0 + if crack % 2 == 0 { step } else { -step };
                let y = (start_y + step as f32 * 0.58).round() as i32;
                if y as f32 >= water_y - 1.0 || y < 0 {
                    continue;
                }
                let flicker = 0.45 + 0.55 * (self.time * 1.5 + crack as f32 * 0.9).sin().abs();
                let color = [
                    (104.0 + flicker * 130.0) as u8,
                    (8.0 + flicker * 32.0) as u8,
                    4,
                ];
                Self::put(frame, x, y, if step == 0 { '╱' } else { '·' }, color);
            }
        }

        // Ash drifts horizontally just above the ground.
        for x in 0..self.width {
            let nx = x as f32 / self.width.max(1) as f32;
            let y = (h * 0.835 + (nx * 24.0 + self.time * 0.09).sin() * 0.55).round() as i32;
            if Self::hash(x as i32, y) > 0.81 {
                Self::put(frame, x as i32, y, '.', [90, 8, 6]);
            }
        }
    }

    fn draw_black_sea(&mut self, frame: &mut Frame, water_y: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;
        let radius_y = (h * 0.178).min(w * CELL_ASPECT * 0.172).clamp(3.8, 8.4);

        // Only the bottom strip is water. Its repeated horizontal ripples and
        // dark blue-black base make it visually distinct from the dusty plain.
        for y in water_y.ceil() as usize..self.height {
            let ny = (y as f32 - water_y) / (h - water_y).max(1.0);
            for x in 0..self.width {
                let xf = x as f32;
                let a = (xf * 0.34 + y as f32 * 0.32 + self.time * 0.78).sin();
                let b = (xf * 0.13 - y as f32 * 0.52 - self.time * 0.60).sin();
                let c = (xf * 0.66 + y as f32 * 0.18 - self.time * 1.05).sin();
                let centre_wobble = a * (0.45 + ny * 1.7);
                let spread = 0.035 + ny * 0.18;
                let dist = ((xf - cx - centre_wobble) / (w * spread).max(1.0)).abs();
                let reflection = (1.0 - dist).clamp(0.0, 1.0);
                let broken = (0.5 + 0.5 * b).powf(3.5);
                let bands = (0.5 + 0.5 * c).powf(5.5);
                let strength = (reflection * (broken * 0.68 + bands * 0.32) * (0.76 - ny * 0.30)).clamp(0.0, 1.0);

                let surface_wave = (xf * 0.19 + y as f32 * 0.58 - self.time * 0.72).sin();
                let character = if strength > 0.72 { '═' }
                    else if strength > 0.40 { '─' }
                    else if strength > 0.18 && (x + y) % 3 == 0 { '╌' }
                    else if (x + y * 2) % 5 == 0 { if surface_wave > 0.0 { '≈' } else { '~' } }
                    else if a > 0.91 { '˙' }
                    else { ' ' };
                let color = [
                    (13.0 + strength * 225.0) as u8,
                    (4.0 + strength * 39.0) as u8,
                    (12.0 + strength * 31.0) as u8,
                ];
                Self::put(frame, x as i32, y as i32, character, color);
            }
        }

        // A broken, clearly horizontal shoreline separates the land from water.
        for x in 0..self.width {
            let nx = x as f32 / w.max(1.0);
            let wobble = (nx * 19.0 + self.time * 0.10).sin() * 0.22;
            let y = (water_y + wobble).round() as i32;
            let pulse = 0.5 + 0.5 * (nx * 29.0 - self.time * 0.24).sin();
            Self::put(frame, x as i32, y, if x % 5 == 0 { '━' } else { '·' },
                [ (105.0 + pulse * 125.0) as u8, (5.0 + pulse * 20.0) as u8, 6 ]);
        }

        // A narrow reflection descends from the eclipse into the water.
        self.glows.push(Glow {
            x: cx,
            y: water_y + 1.1,
            radius: radius_y * 1.35,
            color: [255, 43, 12],
            intensity: 0.17,
        });
    }


    fn update_embers(&mut self, frame: &mut Frame, delta: f32) {
        let mut rng = rand::rng();
        let height = self.height as f32;
        let width = self.width as f32;

        for (index, ember) in self.embers.iter_mut().enumerate() {
            ember.x += ember.vx * delta + (self.time * 0.55 + ember.phase).sin() * delta * 0.20;
            ember.y += ember.vy * delta;
            ember.phase += delta * (1.1 + ember.size * 1.8);

            if ember.y < height * 0.10 || ember.x < -1.0 || ember.x >= width + 1.0 {
                ember.x = rng.random_range(0.0..self.width.max(1) as f32);
                ember.y = rng.random_range(height * 0.72..height.max(1.0));
                ember.vx = rng.random_range(-0.55..0.55);
                ember.vy = rng.random_range(-1.6..-0.18);
                ember.brightness = rng.random_range(0.35..1.0);
                ember.size = rng.random_range(0.0..1.0);
            }

            let flicker = 0.56 + 0.44 * (ember.phase * 2.2).sin().abs();
            let brightness = ember.brightness * flicker;
            let color = [
                (112.0 + brightness * 143.0) as u8,
                (6.0 + brightness * 59.0) as u8,
                (2.0 + brightness * 13.0) as u8,
            ];
            let ch = if brightness > 0.84 { '✦' } else if brightness > 0.52 { '·' } else { '.' };
            Self::put(frame, ember.x.round() as i32, ember.y.round() as i32, ch, color);

            if index % 13 == 0 && brightness > 0.52 {
                self.glows.push(Glow {
                    x: ember.x,
                    y: ember.y,
                    radius: 1.3 + brightness * 1.1,
                    color: [255, 57, 14],
                    intensity: brightness * 0.22,
                });
            }
        }
    }
}

impl Animation for Eclipse {
    fn resize(&mut self, width: usize, height: usize) {
        let width = width.max(1);
        let height = height.max(1);
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.rebuild_embers();
            self.glows.clear();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;
        self.glows.clear();

        let mut frame = vec![vec![None; self.width]; self.height];
        self.draw_sky(&mut frame);
        self.draw_eclipse(&mut frame);
        self.draw_horizon_and_land(&mut frame);
        self.update_embers(&mut frame, dt);
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
