use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

#[derive(Clone, Copy)]
enum FlowerKind {
    Iris,
    Camellia,
}

struct Flower {
    x: f32,
    y: f32,
    base_x: f32,
    base_y: f32,
    phase: f32,
    scale: f32,
    outward: f32,
    kind: FlowerKind,
}

struct DriftingPetal {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    phase: f32,
    spin: f32,
    pink: bool,
}

struct Mote {
    x: f32,
    y: f32,
    phase: f32,
    speed: f32,
}

pub struct Bloom {
    width: usize,
    height: usize,
    time: f32,
    flowers: Vec<Flower>,
    petals: Vec<DriftingPetal>,
    motes: Vec<Mote>,
    glows: Vec<Glow>,
}

impl Bloom {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            time: 0.0,
            flowers: Vec::new(),
            petals: Vec::new(),
            motes: Vec::new(),
            glows: Vec::new(),
        }
    }

    fn build_scene(&mut self) {
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let floor = h * 0.91;

        self.flowers.clear();

        // Iris flowers rise from a fan of sword-shaped leaves on the left.
        // Their heads stay inside the left third to preserve the central void.
        let iris_layout = [
            (0.075, 0.39, 0.025, 1.08, 0.2),
            (0.235, 0.47, 0.190, 0.91, 1.7),
            (0.115, 0.61, 0.070, 0.80, 2.8),
            (0.315, 0.32, 0.275, 0.73, 4.1),
        ];

        for (x, y, base_x, scale, phase) in iris_layout {
            self.flowers.push(Flower {
                x: x * w,
                y: y * h,
                base_x: base_x * w,
                base_y: floor,
                phase,
                scale,
                outward: -1.0,
                kind: FlowerKind::Iris,
            });
        }

        // Camellias grow as woody evergreen shrubs on the right.
        let camellia_layout = [
            (0.925, 0.39, 0.975, 1.06, 0.9),
            (0.765, 0.48, 0.810, 0.92, 2.3),
            (0.885, 0.62, 0.945, 0.80, 3.6),
            (0.690, 0.32, 0.735, 0.73, 5.0),
        ];

        for (x, y, base_x, scale, phase) in camellia_layout {
            self.flowers.push(Flower {
                x: x * w,
                y: y * h,
                base_x: base_x * w,
                base_y: floor,
                phase,
                scale,
                outward: 1.0,
                kind: FlowerKind::Camellia,
            });
        }

        let mut rng = rand::rng();
        self.petals.clear();

        // A light drift of fallen petals; most remain near their own flower bed.
        for i in 0..22 {
            let left = i % 2 == 0;
            let x = if left {
                rng.random_range(0.03..0.34) * w
            } else {
                rng.random_range(0.66..0.97) * w
            };

            self.petals.push(DriftingPetal {
                x,
                y: rng.random_range(0.18..0.82) * h,
                vx: if left {
                    rng.random_range(0.8..2.6)
                } else {
                    rng.random_range(-2.6..-0.8)
                },
                vy: rng.random_range(0.8..2.7),
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                spin: rng.random_range(0.5..1.5),
                pink: !left,
            });
        }

        self.motes.clear();
        for _ in 0..34 {
            self.motes.push(Mote {
                x: rng.random_range(0.0..w),
                y: rng.random_range(0.08..0.88) * h,
                phase: rng.random_range(0.0..std::f32::consts::TAU),
                speed: rng.random_range(0.25..0.8),
            });
        }
    }

    fn background_color(y: usize, height: usize) -> [u8; 3] {
        let t = y as f32 / height.max(1) as f32;
        let top = [6.0, 7.0, 17.0];
        let bottom = [15.0, 10.0, 25.0];
        [
            (top[0] + (bottom[0] - top[0]) * t) as u8,
            (top[1] + (bottom[1] - top[1]) * t) as u8,
            (top[2] + (bottom[2] - top[2]) * t) as u8,
        ]
    }

    fn put(frame: &mut Frame, x: f32, y: f32, character: char, color: [u8; 3]) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }

        let xi = x.round() as isize;
        let yi = y.round() as isize;

        if xi >= 0 && yi >= 0 {
            let xi = xi as usize;
            let yi = yi as usize;
            if yi < frame.len() && xi < frame[yi].len() {
                frame[yi][xi] = Some(Cell { character, color });
            }
        }
    }

    fn draw_line(
        frame: &mut Frame,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        character: char,
        color: [u8; 3],
    ) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            Self::put(
                frame,
                x0 + dx * t,
                y0 + dy * t,
                character,
                color,
            );
        }
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn draw_rotated_petal(
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        length: f32,
        breadth: f32,
        angle: f32,
        scale: f32,
        kind: FlowerKind,
        iris_fall: bool,
        pulse: f32,
    ) {
        let rx = (length * scale).max(1.0);
        let ry = (breadth * scale).max(0.8);
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let extent_x = (rx * cos_a).abs() + (ry * sin_a).abs();
        let extent_y = (rx * sin_a).abs() + (ry * cos_a).abs();
        let min_x = (cx - extent_x - 1.0).floor() as isize;
        let max_x = (cx + extent_x + 1.0).ceil() as isize;
        let min_y = (cy - extent_y - 1.0).floor() as isize;
        let max_y = (cy + extent_y + 1.0).ceil() as isize;

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let dx = px as f32 - cx;
                let dy = py as f32 - cy;
                let u = (dx * cos_a + dy * sin_a) / rx;
                let v = (-dx * sin_a + dy * cos_a) / ry;
                let r2 = u * u + v * v;
                if r2 > 1.0 {
                    continue;
                }

                let edge = r2.sqrt();
                let character;
                let color: [u8; 3];

                match kind {
                    FlowerKind::Iris => {
                        let shadow = [52, 29, 112];
                        let violet = [111, 68, 183];
                        let lavender = [184, 145, 236];
                        let pale = [218, 194, 248];
                        let light = (0.20 + (1.0 - edge) * 0.56 + pulse * 0.06)
                            .clamp(0.0, 1.0);
                        let base_color = Self::mix(shadow, lavender, light);
                        let in_highlight = (0.50 + (1.0 - edge) * 0.50).clamp(0.0, 1.0);
                        let final_color = Self::mix(
                            Self::mix(violet, pale, in_highlight * 0.42),
                            base_color,
                            0.58,
                        );

                        // The three broad falls carry radiating veins and a gold beard.
                        let along = ((u + 1.0) * 0.5).clamp(0.0, 1.0);
                        let mut vein = false;
                        if iris_fall && u > -0.88 {
                            for spoke in [-1.0_f32, -0.58, -0.25, 0.25, 0.58, 1.0] {
                                let target = spoke * along * 0.62;
                                if (v - target).abs() < 0.055 + (1.0 - along) * 0.025 {
                                    vein = true;
                                    break;
                                }
                            }
                        }

                        let beard = iris_fall
                            && u > -0.92
                            && u < -0.28
                            && v.abs() < (0.10 + (u + 1.0) * 0.13);
                        if beard {
                            character = if (px + py).rem_euclid(3) == 0 { '*' } else { ':' };
                            color = [255, 218, 137];
                        } else if vein {
                            character = if (px + py).rem_euclid(2) == 0 { ':' } else { '.' };
                            color = Self::mix([116, 79, 183], [218, 197, 250], 0.62);
                        } else if edge > 0.88 {
                            character = if v < 0.0 { '\'' } else { ',' };
                            color = Self::mix(shadow, final_color, 0.62);
                        } else if v.abs() < 0.10 {
                            character = ':';
                            color = Self::mix(final_color, pale, 0.46);
                        } else if edge > 0.68 {
                            character = '~';
                            color = final_color;
                        } else {
                            character = if (px * 3 + py).rem_euclid(7) == 0 { '*' } else { ';' };
                            color = final_color;
                        }
                    }
                    FlowerKind::Camellia => {
                        let wine = [132, 43, 82];
                        let rose = [207, 79, 128];
                        let pink = [245, 139, 177];
                        let blush = [255, 197, 213];
                        let light = (0.16 + (1.0 - edge) * 0.68 + pulse * 0.05)
                            .clamp(0.0, 1.0);
                        let mut petal_color = Self::mix(wine, pink, light);
                        let fold = (v.abs() < 0.13) || (edge > 0.82);
                        if fold {
                            petal_color = Self::mix(petal_color, blush, 0.36);
                        }

                        if edge > 0.91 {
                            character = if u < -0.25 { '\'' } else { ',' };
                            color = Self::mix(rose, wine, 0.20);
                        } else if v.abs() < 0.105 {
                            character = if u > 0.35 { '\'' } else { ':' };
                            color = Self::mix(petal_color, blush, 0.42);
                        } else if edge > 0.72 {
                            character = '~';
                            color = petal_color;
                        } else if (u * 5.0 + v * 3.0).sin() > 0.68 {
                            character = ',';
                            color = Self::mix(petal_color, blush, 0.30);
                        } else {
                            character = ';';
                            color = petal_color;
                        }
                    }
                }

                if px >= 0 && py >= 0 {
                    Self::put(frame, px as f32, py as f32, character, color);
                }
            }
        }
    }

    fn draw_iris(frame: &mut Frame, x: f32, y: f32, scale: f32, time: f32, phase: f32) {
        let pulse = (time * 0.72 + phase).sin() * 0.5 + 0.5;
        let s = scale;

        // Three upright standards form the crown of the iris.
        Self::draw_rotated_petal(
            frame, x, y - 4.0 * s, 4.8, 2.45, -std::f32::consts::FRAC_PI_2,
            s, FlowerKind::Iris, false, pulse,
        );
        Self::draw_rotated_petal(
            frame, x - 3.0 * s, y - 2.5 * s, 4.4, 2.35, -2.02,
            s, FlowerKind::Iris, false, pulse,
        );
        Self::draw_rotated_petal(
            frame, x + 3.0 * s, y - 2.5 * s, 4.4, 2.35, -1.12,
            s, FlowerKind::Iris, false, pulse,
        );

        // Three wide falls sweep out from the centre and curl downwards.
        Self::draw_rotated_petal(
            frame, x - 4.1 * s, y + 1.9 * s, 4.8, 2.65, 2.50,
            s, FlowerKind::Iris, true, pulse,
        );
        Self::draw_rotated_petal(
            frame, x + 4.1 * s, y + 1.9 * s, 4.8, 2.65, 0.64,
            s, FlowerKind::Iris, true, pulse,
        );
        Self::draw_rotated_petal(
            frame, x, y + 3.2 * s, 4.7, 2.7, std::f32::consts::FRAC_PI_2,
            s, FlowerKind::Iris, true, pulse,
        );

        // Petaloid style arms and the pale throat distinguish the centre from
        // an ordinary six-petal star.
        let throat = [207, 188, 245];
        Self::draw_line(frame, x, y - 1.7 * s, x, y + 1.8 * s, '|', throat);
        Self::draw_line(frame, x - 2.0 * s, y - 0.7 * s, x - 0.7 * s, y + 1.1 * s, '/', [179, 150, 231]);
        Self::draw_line(frame, x + 2.0 * s, y - 0.7 * s, x + 0.7 * s, y + 1.1 * s, '\\', [179, 150, 231]);
        Self::put(frame, x, y + 0.45 * s, '+', [255, 220, 147]);
    }

    fn draw_camellia(frame: &mut Frame, x: f32, y: f32, scale: f32, time: f32, phase: f32) {
        // A slightly quicker, more noticeable breathing cycle. The bloom itself
        // brightens gently in sync with the soft halo drawn around it.
        let pulse = (time * 0.88 + phase).sin() * 0.5 + 0.5;
        let s = scale;

        // Formal-double camellia: many short, rounded petals in tightly packed
        // concentric whorls. Equal radial spacing on both axes keeps the head
        // round instead of stretching it into an oval.
        for i in 0..12 {
            let angle = std::f32::consts::TAU * i as f32 / 12.0
                - std::f32::consts::FRAC_PI_2;
            let cx = x + angle.cos() * 2.35 * s;
            let cy = y + angle.sin() * 2.35 * s;
            Self::draw_rotated_petal(
                frame, cx, cy, 2.55, 2.10, angle, s,
                FlowerKind::Camellia, false, pulse,
            );
        }

        for i in 0..10 {
            let angle = std::f32::consts::TAU * i as f32 / 10.0
                - std::f32::consts::FRAC_PI_2 + 0.18;
            let cx = x + angle.cos() * 1.32 * s;
            let cy = y + angle.sin() * 1.32 * s;
            Self::draw_rotated_petal(
                frame, cx, cy, 2.05, 1.78, angle, s,
                FlowerKind::Camellia, false, pulse,
            );
        }

        for i in 0..8 {
            let angle = std::f32::consts::TAU * i as f32 / 8.0
                - std::f32::consts::FRAC_PI_2 + 0.08;
            let cx = x + angle.cos() * 0.48 * s;
            let cy = y + angle.sin() * 0.48 * s;
            Self::draw_rotated_petal(
                frame, cx, cy, 1.28, 1.12, angle, s,
                FlowerKind::Camellia, false, pulse,
            );
        }

        // A compact curled rosette gives the eye a clear centre without a stamen disk.
        Self::put(frame, x - 0.38 * s, y - 0.12 * s, '\'', [255, 224, 231]);
        Self::put(frame, x + 0.12 * s, y + 0.10 * s, '@', [255, 230, 235]);
        Self::put(frame, x + 0.48 * s, y - 0.24 * s, '.', [255, 211, 225]);
    }

    fn draw_iris_blade(
        frame: &mut Frame,
        base_x: f32,
        base_y: f32,
        direction: f32,
        length: f32,
        phase: f32,
    ) {
        let tip_x = base_x + direction * (1.8 + length * 0.20) + phase.sin() * 0.7;
        let tip_y = base_y - length;
        let dx = tip_x - base_x;
        let dy = tip_y - base_y;
        let edge_color = [35, 91, 65];
        let blade_color = [58, 132, 87];
        let light_color = [91, 159, 108];

        // A narrow tapered blade with a brighter central ridge.
        let steps = length.ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = base_x + dx * t + (phase + t * 1.4).sin() * t * 0.65;
            let y = base_y + dy * t;
            let half_width = (0.25 + (1.0 - t) * 0.75) * (1.0 - t * 0.45);
            let centre = if dx.abs() < 1.2 { '|' } else if dx < 0.0 { '/' } else { '\\' };
            Self::put(frame, x, y, centre, if t > 0.68 { light_color } else { blade_color });

            if t < 0.88 {
                let side_x = x + half_width * direction.signum();
                Self::put(frame, side_x, y + 0.15, if direction < 0.0 { '/' } else { '\\' }, edge_color);
            }
        }
    }

    fn draw_camellia_leaf(
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        length: f32,
        angle: f32,
        phase: f32,
    ) {
        let rx = length.max(2.0) * 0.5;
        let ry = (length * 0.22).max(0.85);
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let extent_x = rx * cos_a.abs() + ry * sin_a.abs();
        let extent_y = rx * sin_a.abs() + ry * cos_a.abs();

        for py in (cy - extent_y - 1.0).floor() as isize..=(cy + extent_y + 1.0).ceil() as isize {
            for px in (cx - extent_x - 1.0).floor() as isize..=(cx + extent_x + 1.0).ceil() as isize {
                let dx = px as f32 - cx;
                let dy = py as f32 - cy;
                let u = dx * cos_a + dy * sin_a;
                let v = -dx * sin_a + dy * cos_a;
                let edge = (u / rx).powi(2) + (v / ry).powi(2);
                if edge <= 1.0 && px >= 0 && py >= 0 {
                    let character = if edge > 0.78 {
                        if v < 0.0 { ',' } else { '\'' }
                    } else if v.abs() < 0.28 {
                        ':'
                    } else if (px + py).rem_euclid(4) == 0 {
                        ';'
                    } else {
                        '~'
                    };
                    let color = if edge > 0.78 {
                        [74, 119, 73]
                    } else if v.abs() < 0.28 {
                        [119, 165, 104]
                    } else {
                        [38, 91, 58]
                    };
                    Self::put(frame, px as f32, py as f32, character, color);
                }
            }
        }

        let vein_start_x = cx - cos_a * rx * 0.72;
        let vein_start_y = cy - sin_a * rx * 0.72;
        let vein_end_x = cx + cos_a * rx * 0.82;
        let vein_end_y = cy + sin_a * rx * 0.82;
        Self::draw_line(
            frame,
            vein_start_x,
            vein_start_y,
            vein_end_x,
            vein_end_y,
            if phase.sin() > 0.0 { ':' } else { '-' },
            [104, 151, 92],
        );
    }

    fn draw_plant(frame: &mut Frame, flower: &Flower, time: f32) -> (f32, f32) {
        let sway = (time * 0.48 + flower.phase).sin();
        let head_x = flower.x + sway * (0.8 + flower.scale * 0.6);
        let head_y = flower.y + (time * 0.38 + flower.phase).cos() * 0.28;
        let stem_end_y = head_y + 3.8 * flower.scale;
        let bend = sway * 1.25;

        match flower.kind {
            FlowerKind::Iris => {
                // Irises have a simple upright flowering stalk and basal fans of
                // long, flat, sword-like leaves rather than ordinary oval leaves.
                let stem_color = [55, 124, 81];
                let mut previous = (flower.base_x, flower.base_y);
                for step in 1..=24 {
                    let t = step as f32 / 24.0;
                    let x = flower.base_x
                        + (head_x - flower.base_x) * t
                        + bend * (t * std::f32::consts::PI).sin();
                    let y = flower.base_y + (stem_end_y - flower.base_y) * t;
                    let character = if (x - previous.0).abs() > 0.55 {
                        if x > previous.0 { '/' } else { '\\' }
                    } else {
                        '|'
                    };
                    Self::put(frame, x, y, character, stem_color);
                    previous = (x, y);
                }

                let blade_specs = [
                    (-1.0, 14.0),
                    (-0.62, 12.0),
                    (-0.28, 10.0),
                    (0.18, 11.5),
                    (0.58, 13.0),
                    (0.94, 15.0),
                ];
                for (i, (direction, length)) in blade_specs.iter().enumerate() {
                    Self::draw_iris_blade(
                        frame,
                        flower.base_x + *direction * 0.7,
                        flower.base_y,
                        *direction,
                        *length * flower.scale,
                        time * 0.65 + flower.phase + i as f32 * 0.7,
                    );
                }

                Self::draw_iris(frame, head_x, head_y, flower.scale, time, flower.phase);
            }
            FlowerKind::Camellia => {
                // Camellia branches are woody and branching, with thick glossy
                // evergreen leaves arranged along them.
                let branch_color = [91, 83, 54];
                let branch_highlight = [114, 105, 66];
                let mut previous = (flower.base_x, flower.base_y);
                for step in 1..=22 {
                    let t = step as f32 / 22.0;
                    let x = flower.base_x
                        + (head_x - flower.base_x) * t
                        + bend * (t * std::f32::consts::PI).sin();
                    let y = flower.base_y + (stem_end_y - flower.base_y) * t;
                    let character = if (x - previous.0).abs() > 0.5 {
                        if x > previous.0 { '/' } else { '\\' }
                    } else {
                        '|'
                    };
                    Self::put(frame, x, y, character, Self::mix(branch_color, branch_highlight, t * 0.35));
                    previous = (x, y);

                    // Short side shoots carry opposite pairs of broad leaves.
                    if [5, 9, 13, 17].contains(&step) {
                        let side = if step % 2 == 0 { 1.0 } else { -1.0 };
                        let angle: f32 = if side * flower.outward > 0.0 { -0.62 } else { -2.52 };
                        let leaf_cx = x + angle.cos() * 1.5 * flower.scale;
                        let leaf_cy = y + angle.sin() * 1.5 * flower.scale;
                        Self::draw_camellia_leaf(
                            frame,
                            leaf_cx,
                            leaf_cy,
                            5.4 * flower.scale,
                            angle,
                            time + flower.phase + step as f32,
                        );
                        // A small branch joins each leaf to the main stem.
                        Self::draw_line(frame, x, y, leaf_cx, leaf_cy, '/', [77, 111, 71]);
                    }
                }

                Self::draw_camellia(frame, head_x, head_y, flower.scale, time, flower.phase);
            }
        }

        (head_x, head_y)
    }

    fn draw_ground(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let floor = h * 0.91;
        let left_end = w * 0.37;
        let right_start = w * 0.63;

        // Broken ground contours stop well short of the middle.
        let mut x = 0.0;
        while x < left_end {
            let wave = (x * 0.11 + self.time * 0.25).sin();
            let y = floor + wave * 0.7;
            let color = [47, 43, 67];
            Self::put(frame, x, y, if (x as i32) % 4 == 0 { '_' } else { '.' }, color);
            x += 1.0;
        }

        x = right_start;
        while x < w {
            let wave = (x * 0.10 + self.time * 0.22).sin();
            let y = floor + wave * 0.7;
            let color = [58, 39, 63];
            Self::put(frame, x, y, if (x as i32) % 4 == 0 { '_' } else { '.' }, color);
            x += 1.0;
        }

        let grass_left = [0.015_f32, 0.055, 0.16, 0.27, 0.34];
        for (i, nx) in grass_left.iter().enumerate() {
            let gx = nx * w;
            let sway = (self.time * 0.7 + i as f32).sin() * 1.4;
            let color = [66, 122, 82];
            Self::draw_line(frame, gx, floor, gx - 2.0 + sway, floor - 4.0, '/', color);
            Self::draw_line(frame, gx, floor, gx + 1.0 + sway, floor - 3.0, '\\', color);
            Self::put(frame, gx + sway, floor - 5.0, '|', [78, 143, 95]);
        }

        let grass_right = [0.66_f32, 0.73, 0.84, 0.94, 0.985];
        for (i, nx) in grass_right.iter().enumerate() {
            let gx = nx * w;
            let sway = (self.time * 0.72 + i as f32 + 1.5).sin() * 1.4;
            let color = [73, 119, 83];
            Self::draw_line(frame, gx, floor, gx - 1.0 + sway, floor - 3.0, '/', color);
            Self::draw_line(frame, gx, floor, gx + 2.0 + sway, floor - 4.0, '\\', color);
            Self::put(frame, gx + sway, floor - 5.0, '|', [91, 141, 99]);
        }
    }

    fn update_particles(&mut self, delta: f32, frame: &mut Frame) {
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;

        for petal in &mut self.petals {
            petal.phase += delta * petal.spin;
            petal.y += petal.vy * delta;
            petal.x += (petal.vx + petal.phase.sin() * 1.1) * delta;

            if petal.y > h + 2.0 {
                petal.y = -2.0;
                petal.x = if petal.pink {
                    w * 0.66 + (petal.phase.sin() * w * 0.12)
                } else {
                    w * 0.34 + (petal.phase.sin() * w * 0.12)
                };
            }

            if petal.x < -2.0 {
                petal.x = w + 1.0;
            } else if petal.x > w + 2.0 {
                petal.x = -1.0;
            }

            let glyph = match (petal.phase.sin() * 2.0).round() as i32 {
                -2..=-1 => ',',
                0 => '~',
                _ => '*',
            };
            let color = if petal.pink {
                [229, 119, 165]
            } else {
                [157, 121, 228]
            };
            Self::put(frame, petal.x, petal.y, glyph, color);
        }

        for mote in &mut self.motes {
            mote.phase += delta * mote.speed;
            mote.y -= delta * (0.25 + mote.speed * 0.35);
            if mote.y < 1.0 {
                mote.y = h * 0.88;
                mote.x = (mote.x + w * 0.173).rem_euclid(w);
            }

            let brightness = mote.phase.sin() * 0.5 + 0.5;
            if brightness > 0.72 {
                Self::put(
                    frame,
                    mote.x,
                    mote.y,
                    '.',
                    [
                        (80.0 + brightness * 35.0) as u8,
                        (78.0 + brightness * 38.0) as u8,
                        (113.0 + brightness * 55.0) as u8,
                    ],
                );
            }
        }
    }
}

impl Animation for Bloom {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.build_scene();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.min(0.1);
        let width = self.width;
        let height = self.height;

        let mut frame = vec![vec![None; width]; height];
        self.glows.clear();

        if width == 0 || height == 0 {
            return frame;
        }

        // Midnight-plum background; the middle remains darker than the flower beds.
        for y in 0..height {
            let background = Self::background_color(y, height);
            for x in 0..width {
                frame[y][x] = Some(Cell {
                    character: ' ',
                    color: background,
                });
            }
        }

        let pulse = (self.time * 0.42).sin() * 0.5 + 0.5;
        self.glows.push(Glow {
            x: width as f32 * 0.14,
            y: height as f32 * 0.56,
            radius: 11.0,
            color: [118, 70, 205],
            intensity: 0.22 + pulse * 0.06,
        });
        // Broader ambient pink light over the camellia shrub. Its pulse is
        // stronger than the iris-side ambience but still leaves the centre dark.
        let camellia_ambience = (self.time * 0.88 + 0.7).sin() * 0.5 + 0.5;
        self.glows.push(Glow {
            x: width as f32 * 0.86,
            y: height as f32 * 0.56,
            radius: 13.5,
            color: [235, 91, 157],
            intensity: 0.23 + camellia_ambience * 0.13,
        });

        // Stems and foliage first, then the detailed flower heads above them.
        for flower in &self.flowers {
            let (x, y) = Self::draw_plant(&mut frame, flower, self.time);
            match flower.kind {
                FlowerKind::Iris => {
                    self.glows.push(Glow {
                        x,
                        y,
                        radius: 5.0 * flower.scale,
                        color: [143, 94, 234],
                        intensity: 0.34 * (0.88 + pulse * 0.12),
                    });
                }
                FlowerKind::Camellia => {
                    // Each camellia breathes at a slightly different phase so
                    // the whole shrub feels alive rather than flashing together.
                    let bloom_pulse =
                        (self.time * 0.88 + flower.phase).sin() * 0.5 + 0.5;
                    self.glows.push(Glow {
                        x,
                        y,
                        radius: 6.4 * flower.scale,
                        color: [255, 112, 174],
                        intensity: 0.40 + bloom_pulse * 0.25,
                    });
                }
            }
        }

        self.update_particles(delta, &mut frame);
        self.draw_ground(&mut frame);

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
