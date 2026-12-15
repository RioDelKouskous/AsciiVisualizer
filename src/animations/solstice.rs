
use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

struct Cloud {
    x: f32,
    y: f32,
    width: f32,
    phase: f32,
    speed: f32,
}

pub struct Solstice {
    width: usize,
    height: usize,
    time: f32,
    clouds: Vec<Cloud>,
    glows: Vec<Glow>,
}

impl Solstice {
    const CELL_ASPECT: f32 = 0.5;

    pub fn new(width: usize, height: usize) -> Self {
        let mut scene = Self {
            width,
            height,
            time: 0.0,
            clouds: Vec::new(),
            glows: Vec::new(),
        };

        scene.create_clouds();
        scene
    }

    fn create_clouds(&mut self) {
        let mut rng = rand::rng();

        self.clouds = (0..9)
            .map(|_| Cloud {
                x: rng.random_range(
                    -20.0..self.width.max(1) as f32 + 20.0,
                ),
                y: rng.random_range(0.10..0.39),
                width: rng.random_range(5.0..15.0),
                phase: rng.random_range(0.0..6.28),
                speed: rng.random_range(0.25..0.8),
            })
            .collect();
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);

        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    }

    fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
        let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn sky_color(t: f32) -> [u8; 3] {
        let colors = [
            [43, 35, 75],     // Deep violet
            [103, 53, 105],   // Purple
            [194, 79, 119],   // Pink
            [239, 119, 112],  // Coral
            [255, 169, 112],  // Orange
            [255, 211, 151],  // Golden horizon
        ];

        let t = t.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
        let index = (t.floor() as usize).min(colors.len() - 2);
        let local = t - index as f32;

        Self::mix(colors[index], colors[index + 1], local)
    }

    fn ocean_color(depth: f32, reflection: f32) -> [u8; 3] {
        let deep = [23, 31, 65];
        let middle = [58, 48, 91];
        let warm = [183, 83, 105];
        let gold = [255, 163, 104];

        let mut color = Self::mix(
            middle,
            deep,
            Self::smoothstep(0.0, 1.0, depth),
        );

        color = Self::mix(
            color,
            warm,
            reflection * 0.65,
        );

        Self::mix(
            color,
            gold,
            reflection * 0.48,
        )
    }

    fn put(
        frame: &mut Frame,
        x: i32,
        y: i32,
        character: char,
        color: [u8; 3],
    ) {
        if x < 0 || y < 0 {
            return;
        }

        if let Some(row) = frame.get_mut(y as usize) {
            if let Some(cell) = row.get_mut(x as usize) {
                *cell = Some(Cell { character, color });
            }
        }
    }

    fn draw_sky(frame: &mut Frame, width: usize, height: usize) {
        let horizon = height as f32 * 0.47;

        for y in 0..height {
            let t = y as f32 / horizon.max(1.0);
            let base = Self::sky_color(t);

            for x in 0..width {
                let glow = 1.0
                    - ((x as f32 / width.max(1) as f32) - 0.5).abs()
                    * 0.35;

                let color = [
                    (base[0] as f32 * glow).min(255.0) as u8,
                    (base[1] as f32 * glow).min(255.0) as u8,
                    (base[2] as f32 * glow).min(255.0) as u8,
                ];

                Self::put(
                    frame,
                    x as i32,
                    y as i32,
                    if y % 3 == 0 { '.' } else { ' ' },
                    color,
                );
            }
        }
    }

    fn draw_sun(
        frame: &mut Frame,
        width: usize,
        height: usize,
        time: f32,
    ) {
        let cx = width as f32 * 0.5;
        let horizon = height as f32 * 0.47;
        let cy = horizon - height as f32 * 0.018;

        let radius = (height as f32 * 0.115).max(3.0);

        for y in 0..height {
            for x in 0..width {
                let dx = (x as f32 - cx) * Self::CELL_ASPECT;
                let dy = y as f32 - cy;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance > radius {
                    continue;
                }

                let edge = distance / radius;

                let color = Self::mix(
                    [255, 246, 204],
                    [255, 112, 82],
                    Self::smoothstep(0.05, 1.0, edge),
                );

                let shimmer =
                    (time * 0.45 + edge * 5.0).sin() * 0.025 + 0.975;

                let color = [
                    (color[0] as f32 * shimmer).min(255.0) as u8,
                    (color[1] as f32 * shimmer).min(255.0) as u8,
                    (color[2] as f32 * shimmer).min(255.0) as u8,
                ];

                Self::put(
                    frame,
                    x as i32,
                    y as i32,
                    if edge > 0.88 { ':' } else if edge > 0.65 { '*' } else { '@' },
                    color,
                );
            }
        }
    }

    fn draw_clouds(
        &mut self,
        frame: &mut Frame,
        width: usize,
        height: usize,
        delta: f32,
    ) {
        for cloud in &mut self.clouds {
            cloud.x += cloud.speed * delta;
            cloud.phase += delta * 0.7;

            if cloud.x > width as f32 + cloud.width {
                cloud.x = -cloud.width;
            }

            let center_y = cloud.y * height as f32;
            let pulse = cloud.phase.sin() * 0.5 + 0.5;

            let color = Self::mix(
                [137, 66, 111],
                [255, 157, 145],
                pulse * 0.45 + 0.25,
            );

            let start = (cloud.x - cloud.width).floor() as i32;
            let end = (cloud.x + cloud.width).ceil() as i32;

            for x in start..end {
                let dx = (x as f32 - cloud.x) / cloud.width;
                let shape = (1.0 - dx * dx).max(0.0);

                if shape <= 0.0 {
                    continue;
                }

                let cloud_height = 1.2 + shape * 1.8;

                for oy in -2..=2 {
                    let y = center_y + oy as f32;

                    let vertical = 1.0
                        - (oy as f32).abs() / cloud_height;

                    if vertical <= 0.0 {
                        continue;
                    }

                    let strength = shape * vertical;

                    if strength > 0.15 {
                        let cloud_color = Self::mix(
                            [91, 54, 100],
                            color,
                            strength,
                        );

                        Self::put(
                            frame,
                            x,
                            y.round() as i32,
                            if strength > 0.7 { '=' } else { '~' },
                            cloud_color,
                        );
                    }
                }
            }
        }
    }

    fn draw_ocean(
        frame: &mut Frame,
        width: usize,
        height: usize,
        time: f32,
    ) {
        let horizon = height as f32 * 0.47;
        let beach_top = height as f32 * 0.88;
        let cx = width as f32 * 0.5;

        for y in horizon.ceil() as usize..height {
            let depth =
                (y as f32 - horizon) / (beach_top - horizon).max(1.0);

            for x in 0..width {
                let nx = x as f32 / width.max(1) as f32;

                let wave_a =
                    (nx * 24.0 + time * 0.8 + depth * 15.0).sin();

                let wave_b =
                    (nx * 41.0 - time * 0.55 + depth * 24.0).sin();

                let wave_c =
                    (nx * 11.0 + time * 0.3 - depth * 8.0).cos();

                let waves =
                    wave_a * 0.48 + wave_b * 0.30 + wave_c * 0.22;

                let reflection_width =
                    0.035 + depth * 0.24;

                let distance =
                    ((x as f32 - cx) / width.max(1) as f32).abs();

                let reflection = (
                    1.0 - distance / reflection_width
                ).clamp(0.0, 1.0);

                let shimmer =
                    (time * 2.0 + y as f32 * 0.65 + waves * 3.0).sin();

                let reflection =
                    (reflection * (0.65 + shimmer * 0.22))
                    .clamp(0.0, 1.0);

                let color = Self::ocean_color(depth, reflection);

                let character = if reflection > 0.70 && shimmer > 0.1 {
                    '*'
                } else if waves > 0.58 {
                    '~'
                } else if waves < -0.65 {
                    '.'
                } else {
                    ' '
                };

                Self::put(
                    frame,
                    x as i32,
                    y as i32,
                    character,
                    color,
                );
            }
        }

        // Small horizontal glints across the water.
        for i in 0..22 {
            let y = horizon as usize
                + ((i as f32 / 22.0) * (beach_top - horizon)) as usize;

            let phase = time * 1.1 + i as f32 * 1.73;
            let center = cx + phase.sin() * (i as f32 * 1.2 + 2.0);
            let length = (3.0 + (phase.cos() * 0.5 + 0.5) * 9.0) as i32;

            for offset in -length..=length {
                let brightness =
                    1.0 - (offset as f32 / length.max(1) as f32).abs();

                if brightness <= 0.0 {
                    continue;
                }

                Self::put(
                    frame,
                    center as i32 + offset,
                    y as i32,
                    if brightness > 0.7 { '=' } else { '-' },
                    Self::mix(
                        [123, 77, 111],
                        [255, 205, 157],
                        brightness * 0.8,
                    ),
                );
            }
        }
    }

    fn draw_beach(
        frame: &mut Frame,
        width: usize,
        height: usize,
        time: f32,
    ) {
        let beach_top = height as f32 * 0.88;

        for x in 0..width {
            let nx = x as f32 / width.max(1) as f32;

            let shoreline = beach_top
                + (nx * 12.0 + time * 0.7).sin() * 1.5
                + (nx * 23.0 - time * 0.4).cos() * 0.8;

            for y in shoreline.ceil() as usize..height {
                let depth = (y as f32 - shoreline)
                    / (height as f32 - shoreline).max(1.0);

                let color = Self::mix(
                    [117, 65, 75],
                    [49, 37, 59],
                    depth,
                );

                Self::put(
                    frame,
                    x as i32,
                    y as i32,
                    if depth < 0.08 {
                        '.'
                    } else if depth < 0.25 {
                        ':'
                    } else {
                        ' '
                    },
                    color,
                );
            }

            // Animated pink-white foam at the water's edge.
            let foam = (nx * 18.0 + time * 1.1).sin() * 0.5 + 0.5;

            if foam > 0.72 {
                Self::put(
                    frame,
                    x as i32,
                    shoreline.round() as i32,
                    '~',
                    [255, 190, 186],
                );
            }
        }

        // Wet sand reflecting the last light.
        let wet_start = (beach_top as usize).min(height);

        for y in wet_start..(height as f32 * 0.94) as usize {
            if y >= height {
                break;
            }

            for x in 0..width {
                let distance =
                    ((x as f32 / width.max(1) as f32) - 0.5).abs();

                let reflection =
                    (1.0 - distance * 3.0).clamp(0.0, 1.0);

                let shimmer =
                    (time * 1.5 + x as f32 * 0.18 + y as f32 * 0.4)
                    .sin();

                if shimmer > 0.65 && reflection > 0.2 {
                    Self::put(
                        frame,
                        x as i32,
                        y as i32,
                        '.',
                        [226, 131, 117],
                    );
                }
            }
        }
    }

    fn create_glows(
        glows: &mut Vec<Glow>,
        width: usize,
        height: usize,
    ) {
        let cx = width as f32 * 0.5;
        let horizon = height as f32 * 0.47;
        let sun_y = horizon - height as f32 * 0.018;
        let sun_radius = (height as f32 * 0.115).max(3.0);

        // Warm atmospheric halo around the sun.
        for i in 0..16 {
            let angle =
                i as f32 / 16.0 * std::f32::consts::TAU;

            let x = cx + angle.cos() * sun_radius * 0.75
                / Self::CELL_ASPECT;

            let y = sun_y + angle.sin() * sun_radius * 0.75;

            glows.push(Glow {
                x,
                y,
                radius: 5.0,
                color: [255, 115, 110],
                intensity: 0.42,
            });
        }

        glows.push(Glow {
            x: cx,
            y: sun_y,
            radius: 11.0,
            color: [255, 139, 103],
            intensity: 0.48,
        });

        // Golden light scattered across the water.
        for i in 0..10 {
            let depth = i as f32 / 10.0;

            glows.push(Glow {
                x: cx + (i as f32 * 0.7 - 3.0),
                y: horizon + depth * height as f32 * 0.34,
                radius: 2.8 + depth * 1.5,
                color: [255, 154, 104],
                intensity: 0.25 + (1.0 - depth) * 0.12,
            });
        }
    }
}

impl Animation for Solstice {
    fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.create_clouds();
        }
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta;

        let width = self.width;
        let height = self.height;

        let mut frame = vec![vec![None; width]; height];

        if width == 0 || height == 0 {
            return frame;
        }

        self.glows.clear();

        // 1. Gradient sky.
        Self::draw_sky(&mut frame, width, height);

        // 2. Sun, partially meeting the horizon.
        Self::draw_sun(
            &mut frame,
            width,
            height,
            self.time,
        );

        // 3. Slowly drifting sunset clouds.
        self.draw_clouds(
            &mut frame,
            width,
            height,
            delta,
        );

        // 4. Ocean and shimmering reflection.
        Self::draw_ocean(
            &mut frame,
            width,
            height,
            self.time,
        );

        // 5. Foreground beach and animated shoreline.
        Self::draw_beach(
            &mut frame,
            width,
            height,
            self.time,
        );

        // 6. Atmospheric and water glow.
        Self::create_glows(
            &mut self.glows,
            width,
            height,
        );

        frame
    }
}
