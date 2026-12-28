use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

const SKY: [u8; 3] = [176, 218, 241];
const SKY_LIGHT: [u8; 3] = [221, 239, 248];
const SUN: [u8; 3] = [255, 224, 145];
const SUN_CORE: [u8; 3] = [255, 247, 211];
const CLOUD: [u8; 3] = [249, 252, 253];
const CLOUD_SHADE: [u8; 3] = [218, 235, 244];
const WOOD: [u8; 3] = [156, 105, 61];
const WOOD_LIGHT: [u8; 3] = [220, 168, 105];
const METAL: [u8; 3] = [105, 132, 145];

#[derive(Clone, Copy)]
struct Cloud {
    x: f32,
    y: f32,
    speed: f32,
    scale: f32,
}

#[derive(Clone, Copy)]
struct Bird {
    x: f32,
    y: f32,
    speed: f32,
    phase: f32,
}

#[derive(Clone, Copy)]
struct Building {
    x: f32,
    y: f32,
    w: f32,
    d: f32,
    h: f32,
    roof: [u8; 3],
    left: [u8; 3],
    right: [u8; 3],
    edge: [u8; 3],
    glass: [u8; 3],
    style: u8,
    ladder: bool,
}

pub struct Rooftops {
    width: usize,
    height: usize,
    time: f32,
    clouds: Vec<Cloud>,
    birds: Vec<Bird>,
    glows: Vec<Glow>,
    moyai_mode: bool,
}

impl Rooftops {
    pub fn new() -> Self {
        let mut rng = rand::rng();

        // Roll exactly once per launch: 1 in 20 Rooftops launches becomes Moyai.
        let moyai_mode = rng.random_range(0..5) == 0;

        let clouds = (0..8)
            .map(|i| Cloud {
                x: i as f32 * 0.17 - 0.10,
                y: rng.random_range(0.48..0.79),
                speed: rng.random_range(0.004..0.012),
                scale: rng.random_range(0.75..1.35),
            })
            .collect();

        let birds = (0..5)
            .map(|i| Bird {
                x: i as f32 * 0.21 - 0.06,
                y: rng.random_range(0.18..0.42),
                speed: rng.random_range(0.018..0.038),
                phase: rng.random_range(0.0..6.28),
            })
            .collect();

        Self {
            width: 120,
            height: 48,
            time: 0.0,
            clouds,
            birds,
            glows: Vec::new(),
            moyai_mode,
        }
    }

    fn render(&mut self) -> Frame {
        // The rare variant is a complete alternate scene, not an overlay on
        // top of the normal rooftop arena.
        if self.moyai_mode {
            return self.render_moyai();
        }

        let mut c = Canvas::new(self.width, self.height);
        let t = self.time;

        self.draw_sky(&mut c, t);
        self.draw_cloud_void(&mut c, t);

        // Five distinct rooftops form one compact arena. The central tower is
        // deliberately much taller and carries the only giant antenna.
        self.draw_building(
            &mut c,
            Building {
                x: 0.085, y: 0.465, w: 0.235, d: 0.115, h: 0.405,
                roof: [119, 145, 153], left: [69, 92, 108], right: [91, 116, 130],
                edge: [181, 202, 207], glass: [126, 190, 215], style: 0, ladder: true,
            },
            t,
        );
        self.draw_building(
            &mut c,
            Building {
                x: 0.680, y: 0.455, w: 0.235, d: 0.115, h: 0.415,
                roof: [151, 151, 140], left: [91, 100, 103], right: [119, 126, 122],
                edge: [198, 202, 188], glass: [135, 192, 216], style: 1, ladder: true,
            },
            t,
        );
        self.draw_building(
            &mut c,
            Building {
                x: 0.395, y: 0.285, w: 0.210, d: 0.125, h: 0.625,
                roof: [128, 151, 159], left: [58, 79, 98], right: [79, 103, 119],
                edge: [193, 214, 218], glass: [143, 207, 230], style: 2, ladder: true,
            },
            t,
        );

        // Foreground rooftops overlap the lower parts of the rear buildings,
        // making the arena read as several separate heights and platforms.
        self.draw_building(
            &mut c,
            Building {
                x: 0.245, y: 0.655, w: 0.225, d: 0.120, h: 0.335,
                roof: [139, 128, 119], left: [89, 76, 73], right: [116, 98, 91],
                edge: [207, 183, 162], glass: [129, 188, 213], style: 3, ladder: false,
            },
            t,
        );
        self.draw_building(
            &mut c,
            Building {
                x: 0.565, y: 0.645, w: 0.235, d: 0.120, h: 0.345,
                roof: [123, 145, 146], left: [70, 91, 99], right: [94, 116, 120],
                edge: [189, 211, 205], glass: [139, 204, 222], style: 4, ladder: true,
            },
            t,
        );

        // Three narrow, slightly uneven boards are the only links between roofs.
        self.draw_bridge(&mut c, 0.305, 0.525, 0.402, 0.365, 0.014, t);
        self.draw_bridge(&mut c, 0.598, 0.365, 0.695, 0.515, 0.014, t + 1.2);
        self.draw_bridge(&mut c, 0.465, 0.720, 0.575, 0.710, 0.015, t + 2.1);

        self.draw_antenna(&mut c, t);
        self.draw_rooftop_props(&mut c, t);
        self.draw_arena_details(&mut c, t);
        self.draw_birds(&mut c, t);

        self.glows.clear();
        let short_side = self.width.min(self.height) as f32;
        self.glows.push(Glow {
            x: self.width as f32 * 0.84,
            y: self.height as f32 * 0.16,
            radius: short_side * 0.37,
            color: SUN,
            intensity: 0.48,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.49,
            y: self.height as f32 * 0.46,
            radius: short_side * 0.34,
            color: [205, 235, 249],
            intensity: 0.17,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.52,
            y: self.height as f32 * 0.82,
            radius: short_side * 0.31,
            color: CLOUD,
            intensity: 0.13,
        });

        c.frame
    }

    fn render_moyai(&mut self) -> Frame {
        let mut c = Canvas::new(self.width, self.height);
        let t = self.time;

        // Same bright high-altitude atmosphere as Rooftops, but the arena is
        // replaced by one absurdly monumental stone head above the clouds.
        self.draw_sky(&mut c, t * 0.55);
        self.draw_cloud_void(&mut c, t * 0.75);

        // A small floating rooftop plinth anchors the statue without rebuilding
        // the five-building arena in the rare scene.
        c.polygon_n(
            &[(0.265, 0.805), (0.500, 0.735), (0.735, 0.805), (0.500, 0.885)],
            '▓',
            [99, 112, 116],
        );
        c.polygon_n(
            &[(0.265, 0.805), (0.500, 0.885), (0.500, 0.955), (0.265, 0.875)],
            '▒',
            [65, 78, 84],
        );
        c.polygon_n(
            &[(0.500, 0.885), (0.735, 0.805), (0.735, 0.875), (0.500, 0.955)],
            '▒',
            [79, 91, 94],
        );
        c.line_n(0.265, 0.805, 0.500, 0.885, '_', [188, 199, 193]);
        c.line_n(0.500, 0.885, 0.735, 0.805, '_', [171, 183, 179]);

        self.draw_moyai_bust(&mut c);
        self.draw_birds(&mut c, t * 0.8);

        // Warm sunlight catches the stone; a cool cloud bounce separates it
        // from the pale sky so the silhouette remains readable.
        self.glows.clear();
        let short_side = self.width.min(self.height) as f32;
        self.glows.push(Glow {
            x: self.width as f32 * 0.50,
            y: self.height as f32 * 0.43,
            radius: short_side * 0.46,
            color: [238, 213, 164],
            intensity: 0.17,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.50,
            y: self.height as f32 * 0.76,
            radius: short_side * 0.31,
            color: [221, 238, 244],
            intensity: 0.16,
        });

        c.frame
    }

    fn draw_moyai_bust(&self, c: &mut Canvas) {
        // Shoulders and the cut-stone base: slightly uneven, like the reference
        // bust, rather than a perfectly smooth cartoon statue.
        c.polygon_n(
            &[
                (0.425, 0.675), (0.575, 0.675), (0.625, 0.748),
                (0.613, 0.808), (0.570, 0.835), (0.430, 0.835),
                (0.387, 0.808), (0.375, 0.748),
            ],
            '▓',
            [119, 116, 102],
        );
        c.polygon_n(
            &[
                (0.390, 0.742), (0.455, 0.770), (0.470, 0.833),
                (0.405, 0.822), (0.379, 0.794),
            ],
            '▒',
            [91, 91, 84],
        );
        c.polygon_n(
            &[
                (0.535, 0.754), (0.612, 0.724), (0.630, 0.774),
                (0.600, 0.817), (0.540, 0.835),
            ],
            '░',
            [154, 148, 129],
        );

        // Main head silhouette: broad rounded crown, tall temples, long jaw.
        // Its outline deliberately follows the squat, solemn Moai proportions.
        let head = [
            (0.410, 0.195), (0.426, 0.151), (0.458, 0.123),
            (0.500, 0.112), (0.545, 0.122), (0.579, 0.151),
            (0.598, 0.194), (0.608, 0.255), (0.610, 0.341),
            (0.603, 0.441), (0.594, 0.535), (0.578, 0.624),
            (0.557, 0.692), (0.536, 0.730), (0.465, 0.730),
            (0.442, 0.704), (0.423, 0.655), (0.407, 0.574),
            (0.396, 0.477), (0.392, 0.367), (0.395, 0.270),
        ];
        c.polygon_n(&head, '▓', [137, 132, 116]);

        // Broad shaded planes make the face feel carved from one block of stone.
        c.polygon_n(
            &[
                (0.410, 0.204), (0.455, 0.143), (0.490, 0.129),
                (0.488, 0.704), (0.458, 0.719), (0.426, 0.662),
                (0.405, 0.535), (0.398, 0.365),
            ],
            '▒',
            [111, 109, 99],
        );
        c.polygon_n(
            &[
                (0.510, 0.132), (0.552, 0.137), (0.583, 0.183),
                (0.600, 0.275), (0.598, 0.446), (0.582, 0.599),
                (0.558, 0.690), (0.535, 0.719), (0.514, 0.694),
            ],
            '░',
            [165, 157, 136],
        );
        c.polygon_n(
            &[
                (0.439, 0.177), (0.475, 0.143), (0.522, 0.139),
                (0.565, 0.164), (0.548, 0.193), (0.480, 0.202),
            ],
            '·',
            [190, 181, 157],
        );

        // Mineral speckling and tiny erosion marks. The distribution stays
        // inside the head silhouette so it reads as rough stone, not static.
        for i in 0..92 {
            let seed = i as f32 + 3.0;
            let x = 0.402 + moyai_hash(seed * 1.71) * 0.196;
            let y = 0.166 + moyai_hash(seed * 2.43 + 8.0) * 0.548;
            let vertical = ((y - 0.425) / 0.325).clamp(-1.0, 1.0);
            let half_width = 0.105 + 0.045 * (1.0 - vertical * vertical).sqrt();
            if (x - 0.5).abs() < half_width {
                let ch = match i % 5 {
                    0 => '.',
                    1 => '·',
                    2 => '`',
                    3 => ',',
                    _ => '˙',
                };
                let color = match i % 4 {
                    0 => [91, 88, 79],
                    1 => [188, 178, 154],
                    2 => [157, 149, 130],
                    _ => [116, 111, 98],
                };
                c.put_n(x, y, ch, color);
            }
        }


        // Forehead and temple facets, with a few chipped edges.
        c.line_n(0.414, 0.248, 0.425, 0.560, '|', [145, 138, 119]);
        c.line_n(0.585, 0.250, 0.575, 0.560, '|', [186, 176, 151]);
        c.line_n(0.425, 0.292, 0.455, 0.270, '/', [159, 151, 131]);
        c.line_n(0.566, 0.285, 0.584, 0.314, '\\', [184, 174, 148]);
        c.put_n(0.416, 0.332, '`', [91, 88, 79]);
        c.put_n(0.590, 0.353, '.', [207, 194, 165]);

        // Heavy, inward-sloping stone brow and narrow carved eyes.
        c.line_n(0.405, 0.382, 0.485, 0.365, '\\', [76, 73, 67]);
        c.line_n(0.405, 0.393, 0.482, 0.382, '_', [88, 83, 75]);
        c.line_n(0.518, 0.371, 0.592, 0.389, '/', [83, 78, 70]);
        c.line_n(0.523, 0.385, 0.586, 0.397, '_', [95, 88, 77]);
        c.line_n(0.414, 0.410, 0.475, 0.413, '─', [57, 55, 51]);
        c.line_n(0.526, 0.413, 0.579, 0.421, '─', [61, 58, 52]);
        c.put_n(0.454, 0.407, '.', [41, 40, 37]);
        c.put_n(0.554, 0.416, '.', [43, 41, 38]);

        // Long, blocky nose: dark left plane, bright projecting ridge, broad tip.
        c.polygon_n(
            &[
                (0.486, 0.385), (0.513, 0.383), (0.523, 0.475),
                (0.542, 0.592), (0.565, 0.626), (0.548, 0.649),
                (0.493, 0.645), (0.476, 0.624), (0.493, 0.581),
                (0.490, 0.477),
            ],
            '▒',
            [111, 105, 92],
        );
        c.polygon_n(
            &[
                (0.510, 0.391), (0.521, 0.449), (0.533, 0.585),
                (0.557, 0.621), (0.540, 0.632), (0.520, 0.615),
                (0.514, 0.499),
            ],
            '░',
            [190, 178, 153],
        );
        c.line_n(0.493, 0.424, 0.503, 0.575, '|', [84, 81, 72]);
        c.put_n(0.490, 0.635, '.', [65, 61, 55]);
        c.put_n(0.554, 0.637, '.', [72, 67, 59]);

        // Cheek hollows and the unmistakably straight, deadpan mouth.
        c.line_n(0.407, 0.492, 0.439, 0.520, '\\', [99, 95, 83]);
        c.line_n(0.566, 0.519, 0.593, 0.493, '/', [188, 177, 151]);
        c.line_n(0.458, 0.675, 0.553, 0.679, '─', [67, 63, 56]);
        c.line_n(0.466, 0.689, 0.547, 0.692, '─', [188, 177, 153]);
        c.line_n(0.477, 0.706, 0.535, 0.706, '_', [111, 104, 91]);
        c.put_n(0.452, 0.680, '.', [76, 71, 63]);
        c.put_n(0.559, 0.682, '.', [82, 77, 68]);
        c.line_n(0.467, 0.735, 0.542, 0.735, '_', [109, 104, 92]);

        // A tiny plaque is the final silly detail; the expression stays serious.
        c.text_n(0.468, 0.855, "MOYAI", [229, 222, 197]);
    }

    fn draw_sky(&self, c: &mut Canvas, t: f32) {
        // Sparse sky grain gives the empty space a soft blue atmosphere.
        for y in 0..self.height {
            for x in (0..self.width).step_by(3) {
                if (x + y * 2) % 5 == 0 {
                    let fade = (y as f32 / self.height.max(1) as f32).clamp(0.0, 1.0);
                    let color = mix_color(SKY_LIGHT, SKY, fade * 0.55);
                    c.put(x as i32, y as i32, '·', color);
                }
            }
        }

        let sun_x = 0.865;
        let sun_y = 0.155;
        c.text_n(sun_x - 0.012, sun_y - 0.012, "☀", SUN_CORE);
        c.line_n(sun_x, sun_y - 0.060, sun_x, sun_y - 0.086, '|', SUN_CORE);
        c.line_n(sun_x - 0.055, sun_y, sun_x - 0.081, sun_y, '-', SUN);
        c.line_n(sun_x + 0.055, sun_y, sun_x + 0.081, sun_y, '-', SUN);
        c.line_n(sun_x - 0.040, sun_y - 0.042, sun_x - 0.060, sun_y - 0.062, '/', SUN);
        c.line_n(sun_x + 0.040, sun_y - 0.042, sun_x + 0.060, sun_y - 0.062, '\\', SUN);

        // A faint high-altitude haze band, kept behind the antenna silhouette.
        for i in 0..5 {
            let x = (i as f32 * 0.23 + t * 0.004) % 1.2 - 0.1;
            c.text_n(x, 0.405 + (i as f32 * 0.7).sin() * 0.012, "~ ~ ~", [210, 232, 243]);
        }
    }

    fn draw_cloud_void(&self, c: &mut Canvas, t: f32) {
        // The buildings sit above a bright sea of clouds rather than a street-level city.
        for cloud in &self.clouds {
            let x = (cloud.x + t * cloud.speed) % 1.28 - 0.14;
            let y = cloud.y + (t * 0.18 + cloud.x * 8.0).sin() * 0.008;
            let s = cloud.scale;
            c.text_n(x, y, "   .---.   ", CLOUD_SHADE);
            c.text_n(x + 0.010 * s, y + 0.021 * s, " .(______). ", CLOUD);
            c.text_n(x + 0.020 * s, y + 0.043 * s, "(__________)", [239, 248, 251]);
        }

        // Broad rolling cloud banks fill the bottom and soften the building bases.
        for band in 0..4 {
            let y = 0.73 + band as f32 * 0.068;
            let drift = (t * (0.006 + band as f32 * 0.001) + band as f32 * 0.7).sin() * 0.018;
            let mut x = -0.08 + drift;
            while x < 1.08 {
                let shade = if band % 2 == 0 { CLOUD } else { [235, 246, 250] };
                c.text_n(x, y, " .----.  .---. ", shade);
                c.text_n(x + 0.014, y + 0.022, "(______) (_____)", CLOUD_SHADE);
                x += 0.19;
            }
        }

        // Tiny gaps of blue haze between the cloud layers.
        for i in 0..28 {
            let x = ((i as f32 * 0.137) + t * 0.003) % 1.0;
            let y = 0.55 + ((i as f32 * 1.73).sin() * 0.5 + 0.5) * 0.31;
            if i % 3 == 0 {
                c.put_n(x, y, '.', [255, 255, 255]);
            }
        }
    }

    fn draw_building(&self, c: &mut Canvas, b: Building, t: f32) {
        let left = (b.x, b.y + b.d * 0.5);
        let top = (b.x + b.w * 0.5, b.y);
        let right = (b.x + b.w, b.y + b.d * 0.5);
        let front = (b.x + b.w * 0.5, b.y + b.d);
        let left_bottom = (left.0, left.1 + b.h);
        let front_bottom = (front.0, front.1 + b.h);
        let right_bottom = (right.0, right.1 + b.h);

        // Two visible concrete faces create the angled, floating-building look.
        c.polygon_n(
            &[left, front, front_bottom, left_bottom],
            '▓',
            b.left,
        );
        c.polygon_n(
            &[front, right, right_bottom, front_bottom],
            '▒',
            b.right,
        );

        // Vertical seams and floor bands add scale without making the walls busy.
        c.line_n(left.0, left.1, left_bottom.0, left_bottom.1, '|', b.edge);
        c.line_n(front.0, front.1, front_bottom.0, front_bottom.1, '|', b.edge);
        c.line_n(right.0, right.1, right_bottom.0, right_bottom.1, '|', b.edge);
        for floor in 1..4 {
            let fy = b.y + b.d * 0.90 + b.h * floor as f32 * 0.23;
            c.line_n(b.x + b.w * 0.08, fy, b.x + b.w * 0.47, fy + b.d * 0.07, '|', [112, 132, 139]);
            c.line_n(b.x + b.w * 0.54, fy + b.d * 0.07, b.x + b.w * 0.94, fy, '|', [132, 145, 143]);
        }

        self.draw_windows(c, b);

        // Flat rooftop slab: no pitched residential roofs, just concrete platforms.
        c.polygon_n(&[left, top, right, front], '░', b.roof);
        c.line_n(left.0, left.1, top.0, top.1, '/', b.edge);
        c.line_n(top.0, top.1, right.0, right.1, '\\', b.edge);
        c.line_n(right.0, right.1, front.0, front.1, '\\', b.edge);
        c.line_n(front.0, front.1, left.0, left.1, '/', b.edge);

        // Low parapet sections, with openings where the bridges meet the roofs.
        c.line_n(left.0 + 0.012, left.1 - 0.006, top.0 - 0.018, top.1 - 0.006, '_', [209, 220, 216]);
        c.line_n(top.0 + 0.018, top.1 - 0.006, right.0 - 0.012, right.1 - 0.006, '_', [209, 220, 216]);

        self.draw_roof_equipment(c, b, t);
        if b.ladder {
            self.draw_ladder(c, b);
        }
    }

    fn draw_windows(&self, c: &mut Canvas, b: Building) {
        for row in 0..3 {
            let y_offset = b.h * (0.20 + row as f32 * 0.235);

            // Windows on the left-facing wall.
            for col in 0..2 {
                let x = b.x + b.w * (0.12 + col as f32 * 0.20);
                let u = ((x + b.w * 0.045) - b.x) / (b.w * 0.5);
                let roof_y = b.y + b.d * (0.5 + 0.5 * u.min(1.0));
                let y = roof_y + y_offset;
                c.rect_n(x, y, b.w * 0.085, b.h * 0.085, '░', b.glass);
                c.line_n(x, y, x + b.w * 0.085, y, '|', [186, 218, 225]);
            }

            // Matching windows on the right-facing wall.
            for col in 0..2 {
                let x = b.x + b.w * (0.60 + col as f32 * 0.18);
                let u = ((x + b.w * 0.04) - (b.x + b.w * 0.5)) / (b.w * 0.5);
                let roof_y = b.y + b.d * (1.0 - 0.5 * u.clamp(0.0, 1.0));
                let y = roof_y + y_offset;
                c.rect_n(x, y, b.w * 0.085, b.h * 0.085, '░', b.glass);
                c.line_n(x, y, x + b.w * 0.085, y, '|', [190, 219, 225]);
            }
        }
    }

    fn draw_roof_equipment(&self, c: &mut Canvas, b: Building, t: f32) {
        let x = b.x + b.w * 0.28;
        let y = b.y + b.d * 0.35;
        let unit_w = b.w * 0.19;
        let unit_h = b.d * 0.22;

        // HVAC housing with a dark vent grille.
        c.rect_n(x, y, unit_w, unit_h, '▒', [78, 99, 108]);
        c.line_n(x, y, x + unit_w, y, '-', [210, 221, 215]);
        c.line_n(x + unit_w * 0.25, y + unit_h * 0.35, x + unit_w * 0.25, y + unit_h * 0.86, '|', [172, 192, 190]);
        c.line_n(x + unit_w * 0.52, y + unit_h * 0.35, x + unit_w * 0.52, y + unit_h * 0.86, '|', [172, 192, 190]);
        c.line_n(x + unit_w * 0.78, y + unit_h * 0.35, x + unit_w * 0.78, y + unit_h * 0.86, '|', [172, 192, 190]);

        // A small utility hatch or service box gives each roof a different silhouette.
        let hx = b.x + b.w * 0.65;
        let hy = b.y + b.d * 0.43;
        c.rect_n(hx, hy, b.w * 0.105, b.d * 0.17, '▓', [85, 104, 111]);
        c.line_n(hx, hy, hx + b.w * 0.105, hy, '-', [214, 220, 206]);

        if b.style == 1 {
            // A small rooftop water tank on the right-hand block.
            c.text_n(b.x + b.w * 0.30, b.y + b.d * 0.06, " ___ ", [89, 111, 121]);
            c.text_n(b.x + b.w * 0.30, b.y + b.d * 0.18, "|___|", [111, 135, 143]);
            c.line_n(b.x + b.w * 0.33, b.y + b.d * 0.30, b.x + b.w * 0.33, b.y + b.d * 0.48, '|', [82, 105, 116]);
        }

        if b.style == 3 || b.style == 4 {
            // Small rooftop skylight with a moving sun glint.
            let pulse = (t * 1.3 + b.style as f32).sin() * 0.5 + 0.5;
            let shine = if pulse > 0.55 { [255, 227, 164] } else { [148, 193, 208] };
            c.rect_n(b.x + b.w * 0.56, b.y + b.d * 0.20, b.w * 0.12, b.d * 0.13, '░', shine);
        }
    }

    fn draw_ladder(&self, c: &mut Canvas, b: Building) {
        // Ladder runs up the right-facing wall and finishes just over the roof lip.
        let u = 0.72;
        let center_x = b.x + b.w * (0.5 + 0.5 * u);
        let roof_y = b.y + b.d * (1.0 - 0.5 * u);
        let y0 = roof_y - 0.018;
        let y1 = (roof_y + b.h * 0.72).min(0.965);
        let rail_gap = 0.010;

        c.line_n(center_x - rail_gap, y0, center_x - rail_gap, y1, '|', [205, 207, 190]);
        c.line_n(center_x + rail_gap, y0, center_x + rail_gap, y1, '|', [205, 207, 190]);
        for rung in 0..9 {
            let y = y0 + (y1 - y0) * rung as f32 / 8.0;
            c.line_n(center_x - rail_gap, y, center_x + rail_gap, y, '-', [222, 216, 190]);
        }
        c.line_n(center_x - rail_gap * 1.4, y0, center_x + rail_gap * 1.4, y0, '-', [235, 229, 198]);
    }

    fn draw_bridge(&self, c: &mut Canvas, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, t: f32) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let length = (dx * dx + dy * dy).sqrt().max(0.0001);
        let px = -dy / length * thickness;
        let py = dx / length * thickness;

        let corners = [
            (x1 + px, y1 + py),
            (x2 + px, y2 + py),
            (x2 - px, y2 - py),
            (x1 - px, y1 - py),
        ];
        c.polygon_n(&corners, '▓', WOOD);
        c.line_n(x1 + px, y1 + py, x2 + px, y2 + py, '-', WOOD_LIGHT);
        c.line_n(x1 - px, y1 - py, x2 - px, y2 - py, '_', [105, 72, 49]);

        // Board divisions, nails, and a tiny shifting sun reflection.
        for i in 1..6 {
            let u = i as f32 / 6.0;
            let x = x1 + dx * u;
            let y = y1 + dy * u;
            c.line_n(x + px * 0.72, y + py * 0.72, x - px * 0.72, y - py * 0.72, '|', [121, 82, 53]);
        }
        c.put_n(x1 + dx * 0.14, y1 + dy * 0.14, 'o', [237, 194, 132]);
        c.put_n(x2 - dx * 0.14, y2 - dy * 0.14, 'o', [237, 194, 132]);
        let shine = (t * 1.7).sin() * 0.5 + 0.5;
        if shine > 0.4 {
            c.put_n(x1 + dx * (0.35 + shine * 0.25), y1 + dy * (0.35 + shine * 0.25), '.', [255, 235, 185]);
        }
    }

    fn draw_antenna(&self, c: &mut Canvas, t: f32) {
        let cx = 0.5;
        let base_y = 0.294;
        let tip_y = 0.018;

        // Broad lattice mast, much taller than any neighboring roof.
        c.line_n(cx - 0.035, base_y, cx - 0.006, tip_y + 0.015, '|', [79, 103, 119]);
        c.line_n(cx + 0.035, base_y, cx + 0.006, tip_y + 0.015, '|', [88, 112, 128]);
        c.line_n(cx, base_y, cx, tip_y, '|', [222, 231, 221]);

        for i in 0..7 {
            let u = i as f32 / 7.0;
            let y = base_y - (base_y - tip_y) * u;
            let half = 0.035 * (1.0 - u) + 0.004;
            c.line_n(cx - half, y, cx + half, y, '-', [130, 157, 167]);
            if i < 6 {
                let next_u = (i + 1) as f32 / 7.0;
                let next_y = base_y - (base_y - tip_y) * next_u;
                let next_half = 0.035 * (1.0 - next_u) + 0.004;
                c.line_n(cx - half, y, cx + next_half, next_y, '/', [110, 142, 155]);
                c.line_n(cx + half, y, cx - next_half, next_y, '\\', [110, 142, 155]);
            }
        }

        // Cross arms, signal dishes, and the red aviation beacon.
        c.line_n(cx - 0.065, 0.095, cx + 0.065, 0.095, '-', METAL);
        c.line_n(cx - 0.047, 0.155, cx + 0.047, 0.155, '-', METAL);
        c.line_n(cx - 0.055, 0.215, cx + 0.055, 0.215, '-', METAL);
        c.line_n(cx - 0.072, 0.095, cx - 0.083, 0.112, '/', [147, 174, 178]);
        c.line_n(cx + 0.072, 0.095, cx + 0.083, 0.112, '\\', [147, 174, 178]);
        c.text_n(cx - 0.105, 0.165, "<o", [128, 164, 180]);
        c.text_n(cx + 0.070, 0.165, "o>", [128, 164, 180]);
        let beacon = (t * 2.1).sin() > 0.15;
        c.put_n(cx, tip_y, if beacon { '*' } else { '+' }, if beacon { [255, 94, 91] } else { [255, 192, 145] });

        // Guy wires anchor the mast to the rooftop equipment deck.
        c.line_n(cx - 0.010, 0.285, 0.455, 0.340, '/', [143, 165, 170]);
        c.line_n(cx + 0.010, 0.285, 0.545, 0.340, '\\', [143, 165, 170]);
        c.rect_n(0.474, 0.292, 0.052, 0.027, '▒', [79, 103, 115]);
    }

    fn draw_rooftop_props(&self, c: &mut Canvas, t: f32) {
        // Tiny access doors, vents, and warning lights make the roofs feel functional.
        c.text_n(0.428, 0.343, "[H]", [224, 224, 204]);
        c.text_n(0.735, 0.510, "VENT", [184, 197, 190]);
        c.text_n(0.292, 0.700, "AC", [213, 213, 193]);

        let blink = (t * 2.8).sin() > 0.35;
        c.put_n(0.285, 0.485, if blink { '*' } else { '.' }, [255, 188, 116]);
        c.put_n(0.716, 0.477, if blink { '*' } else { '.' }, [255, 188, 116]);

        // A small safety rail on one rooftop; most edges remain open like an arena.
        c.line_n(0.600, 0.681, 0.650, 0.657, '-', [177, 194, 192]);
        c.line_n(0.615, 0.675, 0.615, 0.705, '|', [177, 194, 192]);
        c.line_n(0.637, 0.664, 0.637, 0.694, '|', [177, 194, 192]);
    }

    fn draw_arena_details(&self, c: &mut Canvas, t: f32) {
        // Small, bright arena props: playful pickup-like accents, not a
        // realistic-city makeover. The existing parkour roofs stay untouched.
        c.rect_n(0.286, 0.705, 0.052, 0.026, '▒', [54, 118, 171]);
        c.line_n(0.286, 0.705, 0.338, 0.705, '-', [154, 218, 244]);
        c.text_n(0.293, 0.696, "HOP", [225, 240, 249]);

        c.rect_n(0.692, 0.674, 0.045, 0.031, '▓', [174, 76, 69]);
        c.line_n(0.692, 0.674, 0.737, 0.674, '-', [255, 157, 117]);
        c.line_n(0.714, 0.674, 0.714, 0.705, '|', [235, 119, 94]);

        let pulse = (t * 2.7).sin() * 0.5 + 0.5;
        let glyph = if pulse > 0.72 { '*' } else if pulse > 0.35 { '◆' } else { '◇' };
        let color = if pulse > 0.72 { [255, 242, 170] } else { [255, 190, 94] };
        c.put_n(0.435, 0.352 + (t * 2.0).sin() * 0.004, glyph, color);
        c.put_n(0.765, 0.682, if pulse > 0.5 { '!' } else { ':' }, [255, 205, 111]);

        for stripe in 0..5 {
            let x = 0.612 + stripe as f32 * 0.010;
            c.line_n(x, 0.712, x + 0.006, 0.704, '/', [227, 181, 91]);
        }
        c.text_n(0.615, 0.690, "ROOF", [224, 231, 220]);
    }

    fn draw_birds(&self, c: &mut Canvas, t: f32) {
        for bird in &self.birds {
            let x = (bird.x + t * bird.speed) % 1.10 - 0.05;
            let flap = (t * 4.2 + bird.phase).sin();
            let y = bird.y + flap.abs() * 0.006;
            if flap > 0.0 {
                c.text_n(x, y, "\\v/", [66, 111, 140]);
            } else {
                c.text_n(x, y, "-v-", [66, 111, 140]);
            }
        }
    }
}

impl Default for Rooftops {
    fn default() -> Self {
        Self::new()
    }
}

impl Animation for Rooftops {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.max(0.0);
        self.render()
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }

    fn music_path_override(&self) -> Option<&'static str> {
        if self.moyai_mode {
            Some("assets/music/rooftops/moyai.ogg")
        } else {
            None
        }
    }
}

struct Canvas {
    width: usize,
    height: usize,
    frame: Frame,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        Self {
            width,
            height,
            frame: vec![vec![None; width]; height],
        }
    }

    fn nx(&self, x: f32) -> i32 {
        (x.clamp(0.0, 1.0) * self.width.saturating_sub(1) as f32).round() as i32
    }

    fn ny(&self, y: f32) -> i32 {
        (y.clamp(0.0, 1.0) * self.height.saturating_sub(1) as f32).round() as i32
    }

    fn put(&mut self, x: i32, y: i32, ch: char, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        self.frame[y as usize][x as usize] = Some(Cell { character: ch, color });
    }

    fn put_n(&mut self, x: f32, y: f32, ch: char, color: [u8; 3]) {
        let px = self.nx(x);
        let py = self.ny(y);
        self.put(px, py, ch, color);
    }

    fn text_n(&mut self, x: f32, y: f32, text: &str, color: [u8; 3]) {
        let start_x = self.nx(x);
        let py = self.ny(y);
        for (i, ch) in text.chars().enumerate() {
            self.put(start_x + i as i32, py, ch, color);
        }
    }

    fn line_n(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, ch: char, color: [u8; 3]) {
        self.line(self.nx(x0), self.ny(y0), self.nx(x1), self.ny(y1), ch, color);
    }

    fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, ch: char, color: [u8; 3]) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.put(x0, y0, ch, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn rect_n(&mut self, x: f32, y: f32, w: f32, h: f32, ch: char, color: [u8; 3]) {
        let x0 = self.nx(x).min(self.nx(x + w));
        let x1 = self.nx(x).max(self.nx(x + w));
        let y0 = self.ny(y).min(self.ny(y + h));
        let y1 = self.ny(y).max(self.ny(y + h));
        for py in y0..=y1 {
            for px in x0..=x1 {
                self.put(px, py, ch, color);
            }
        }
    }

    fn polygon_n(&mut self, points: &[(f32, f32)], ch: char, color: [u8; 3]) {
        if points.len() < 3 {
            return;
        }
        let px_points: Vec<(i32, i32)> = points
            .iter()
            .map(|(x, y)| (self.nx(*x), self.ny(*y)))
            .collect();
        let min_x = px_points.iter().map(|p| p.0).min().unwrap_or(0).max(0);
        let max_x = px_points
            .iter()
            .map(|p| p.0)
            .max()
            .unwrap_or(0)
            .min(self.width as i32 - 1);
        let min_y = px_points.iter().map(|p| p.1).min().unwrap_or(0).max(0);
        let max_y = px_points
            .iter()
            .map(|p| p.1)
            .max()
            .unwrap_or(0)
            .min(self.height as i32 - 1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if point_in_polygon(x as f32 + 0.5, y as f32 + 0.5, &px_points) {
                    self.put(x, y, ch, color);
                }
            }
        }
    }
}

fn point_in_polygon(x: f32, y: f32, points: &[(i32, i32)]) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;

    for i in 0..points.len() {
        let (xi, yi) = (points[i].0 as f32, points[i].1 as f32);
        let (xj, yj) = (points[j].0 as f32, points[j].1 as f32);
        let crosses = (yi > y) != (yj > y);
        if crosses {
            let denominator = (yj - yi).abs().max(0.0001) * (if yj >= yi { 1.0 } else { -1.0 });
            let x_intersection = xi + (y - yi) * (xj - xi) / denominator;
            if x < x_intersection {
                inside = !inside;
            }
        }
        j = i;
    }

    inside
}

fn moyai_hash(value: f32) -> f32 {
    let v = (value * 127.1 + 311.7).sin() * 43_758.547;
    v - v.floor()
}

fn mix_color(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}
