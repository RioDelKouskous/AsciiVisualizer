use crate::engine::{Animation, Cell, Frame, Glow};

#[derive(Clone, Copy)]
struct Dust {
    x: f32,
    y: f32,
    phase: f32,
    speed: f32,
    drift: f32,
}

pub struct Reach {
    width: usize,
    height: usize,
    time: f32,
    dust: Vec<Dust>,
    glows: Vec<Glow>,
}

impl Reach {
    pub fn new() -> Self {
        Self {
            width: 1,
            height: 1,
            time: 0.0,
            dust: Vec::new(),
            glows: Vec::new(),
        }
    }

    fn seed_dust(&mut self) {
        self.dust.clear();
        for i in 0..28 {
            let seed = i as f32 + 11.0;
            self.dust.push(Dust {
                x: 0.12 + hash(seed * 1.37) * 0.76,
                y: 0.08 + hash(seed * 2.61) * 0.84,
                phase: hash(seed * 3.17) * std::f32::consts::TAU,
                speed: 0.12 + hash(seed * 4.91) * 0.25,
                drift: 0.35 + hash(seed * 6.23) * 0.85,
            });
        }
    }

    fn draw_scene(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        if w < 8.0 || h < 8.0 {
            return;
        }

        let cx = w * 0.5;
        let floor_y = h * 0.755;
        let bloom_y = h * 0.285;
        let sway = (self.time * 0.62).sin();
        let rose_x = cx + sway * 0.34;
        let rose_y = bloom_y + (self.time * 0.48).cos() * 0.12;

        self.draw_background(frame);
        self.draw_spotlight_beam(frame, cx, floor_y);
        self.draw_floor_spot(frame, cx, floor_y);
        self.draw_stem_and_leaves(frame, rose_x, rose_y, floor_y, sway);
        self.draw_rose(frame, rose_x, rose_y, sway);
        self.draw_dust(frame);
        self.draw_heart(frame, cx);
    }

    fn draw_background(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let cx = w * 0.5;

        // A very restrained vignette keeps the illuminated centre in focus.
        for y in 0..self.height {
            for x in 0..self.width {
                let nx = (x as f32 - cx) / (w * 0.68).max(1.0);
                let ny = (y as f32 - h * 0.48) / (h * 0.78).max(1.0);
                let edge = (nx * nx + ny * ny).sqrt().clamp(0.0, 1.0);
                if edge > 0.76 {
                    let shade = ((edge - 0.76) / 0.24).clamp(0.0, 1.0);
                    let glyph = if (x + y) % 7 == 0 { '.' } else { ' ' };
                    if glyph != ' ' {
                        put(frame, x as f32, y as f32, glyph, mix_color([30, 25, 34], [9, 10, 17], shade));
                    }
                }
            }
        }
    }

    fn draw_spotlight_beam(&self, frame: &mut Frame, cx: f32, floor_y: f32) {
        let h = self.height as f32;
        let t = self.time;
        let breathe = 0.5 + 0.5 * (t * 0.43).sin();
        let top = h * 0.015;
        let bottom = floor_y - h * 0.025;
        let beam_height = (bottom - top).max(1.0);
        let top_half = (self.width as f32 * 0.035).max(2.0);
        let bottom_half = (self.width as f32 * 0.235).max(7.0);

        // Scattered ASCII haze inside a broad, soft cone of light.
        for y in top.ceil() as usize..bottom.max(0.0).ceil() as usize {
            let fy = (y as f32 - top) / beam_height;
            let half = top_half + (bottom_half - top_half) * fy;
            for x in 0..self.width {
                let dx = (x as f32 - cx).abs();
                if dx > half {
                    continue;
                }
                let across = dx / half.max(1.0);
                let vertical = (1.0 - fy).clamp(0.0, 1.0);
                let chance = (0.10 + (1.0 - across) * 0.10 + vertical * 0.035) * (0.78 + breathe * 0.22);
                let sample = hash(x as f32 * 0.71 + y as f32 * 1.93 + 4.0);
                if sample < chance {
                    let glyph = if sample < chance * 0.22 { ':' } else { '.' };
                    let color = mix_color([46, 43, 53], [115, 110, 115], (1.0 - across) * 0.34 + breathe * 0.10);
                    put(frame, x as f32, y as f32, glyph, color);
                }
            }
        }

        // Fine, broken edges make the beam visible without drawing a hard triangle.
        for side in [-1.0_f32, 1.0_f32] {
            let p0 = (cx + side * top_half, top);
            let p1 = (cx + side * (top_half + bottom_half) * 0.34, h * 0.30);
            let p2 = (cx + side * (top_half + bottom_half) * 0.72, h * 0.58);
            let p3 = (cx + side * bottom_half, bottom);
            draw_bezier(frame, p0, p1, p2, p3, 42, '.', [65, 61, 69]);
        }
    }

    fn draw_floor_spot(&self, frame: &mut Frame, cx: f32, cy: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pulse = 0.5 + 0.5 * (self.time * 0.52).sin();
        let rx = (w * 0.205).max(8.0);
        let ry = (h * 0.060).max(1.8);

        // A shallow white ellipse reads as a pool of light on the floor plane.
        let x0 = (cx - rx - 1.0).floor() as i32;
        let x1 = (cx + rx + 1.0).ceil() as i32;
        let y0 = (cy - ry - 1.0).floor() as i32;
        let y1 = (cy + ry + 1.0).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let nx = (x as f32 - cx) / rx;
                let ny = (y as f32 - cy) / ry;
                let d = nx * nx + ny * ny;
                if d <= 1.08 {
                    let edge = d.sqrt().clamp(0.0, 1.0);
                    let grain = (x as f32 * 0.63 + y as f32 * 1.17 + self.time * 0.15).sin();
                    let (glyph, amount) = if edge > 0.91 {
                        ('-', 0.48)
                    } else if edge > 0.72 {
                        if grain > 0.15 { ('.', 0.62) } else { (':', 0.56) }
                    } else if edge > 0.42 {
                        if grain > 0.35 { ('.', 0.80) } else { (':', 0.72) }
                    } else if grain > 0.52 {
                        (' ', 0.0)
                    } else {
                        ('.', 0.90)
                    };
                    if glyph != ' ' {
                        let brightness = amount * (0.90 + pulse * 0.10);
                        put(frame, x as f32, y as f32, glyph, mix_color([106, 101, 111], [238, 235, 226], brightness));
                    }
                }
            }
        }

        // The soft shadow grounds the stem in the centre of the lit ellipse.
        for offset in -3_i32..=3_i32 {
            let spread = 1.0 - (offset as f32 / 4.0).abs();
            put(frame, cx + offset as f32, cy + 0.2, if offset.abs() < 2 { '-' } else { '.' }, mix_color([45, 37, 47], [105, 88, 91], spread * 0.45));
        }
    }

    fn draw_stem_and_leaves(&self, frame: &mut Frame, rose_x: f32, rose_y: f32, floor_y: f32, sway: f32) {
        let h = self.height as f32;
        let stem_start = (rose_x + 0.1, rose_y + h * 0.070);
        let stem_end = (self.width as f32 * 0.493 - sway * 0.18, floor_y - h * 0.035);
        let c1 = (rose_x + h * 0.055, rose_y + h * 0.19);
        let c2 = (stem_end.0 - h * 0.055, stem_end.1 - h * 0.10);

        draw_bezier(frame, stem_start, c1, c2, stem_end, 42, '/', [49, 104, 66]);
        draw_bezier(
            frame,
            (stem_start.0 + 1.0, stem_start.1),
            (c1.0 + 1.0, c1.1),
            (c2.0 + 1.0, c2.1),
            (stem_end.0 + 1.0, stem_end.1),
            38,
            '~',
            [31, 69, 49],
        );

        let leaf_a = bezier_point(stem_start, c1, c2, stem_end, 0.40);
        let leaf_b = bezier_point(stem_start, c1, c2, stem_end, 0.68);
        let stem_angle = (stem_end.1 - stem_start.1).atan2(stem_end.0 - stem_start.0);
        let leaf_wave = (self.time * 0.75).sin() * 0.035;
        draw_leaf(
            frame,
            leaf_a.0 - h * 0.075,
            leaf_a.1 - h * 0.025,
            (self.width as f32 * 0.075).max(4.0),
            (h * 0.045).max(1.8),
            stem_angle - 0.78 + leaf_wave,
            [66, 131, 76],
        );
        draw_leaf(
            frame,
            leaf_b.0 + h * 0.065,
            leaf_b.1 - h * 0.008,
            (self.width as f32 * 0.062).max(3.5),
            (h * 0.038).max(1.5),
            stem_angle + 0.82 - leaf_wave,
            [52, 112, 67],
        );

        // A small calyx connects the bloom to the stem.
        put(frame, rose_x - 2.0, rose_y + h * 0.066, '\\', [71, 133, 77]);
        put(frame, rose_x, rose_y + h * 0.078, '|', [81, 145, 83]);
        put(frame, rose_x + 2.0, rose_y + h * 0.066, '/', [71, 133, 77]);
    }

    fn draw_rose(&self, frame: &mut Frame, cx: f32, cy: f32, sway: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let scale = (w / 100.0).min(h / 40.0).clamp(0.60, 1.25);
        let rx = (w * 0.066).clamp(4.5, 7.5) * scale;
        let ry = (h * 0.102).clamp(3.1, 5.2) * scale;

        // Back petals first, then the layered central bloom.
        draw_rose_bloom(frame, cx, cy, rx, ry, sway * 0.035, self.time);

        // Fine rim highlights and folded petal edges add a little definition.
        draw_bezier(
            frame,
            (cx - rx * 0.72, cy - ry * 0.10),
            (cx - rx * 0.52, cy - ry * 0.92),
            (cx + rx * 0.44, cy - ry * 0.94),
            (cx + rx * 0.78, cy - ry * 0.08),
            20,
            '~',
            [222, 91, 108],
        );
        draw_bezier(
            frame,
            (cx - rx * 0.76, cy + ry * 0.10),
            (cx - rx * 0.46, cy + ry * 0.84),
            (cx + rx * 0.48, cy + ry * 0.82),
            (cx + rx * 0.76, cy + ry * 0.08),
            18,
            '.',
            [114, 28, 48],
        );
    }

    fn draw_dust(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for mote in &self.dust {
            let drift = self.time * mote.speed + mote.phase;
            let x = mote.x * w + (drift * 0.72).sin() * mote.drift;
            let y = mote.y * h + (drift * 0.48).cos() * 0.65;
            let twinkle = (self.time * 1.1 + mote.phase).sin();
            let (glyph, color) = if twinkle > 0.76 {
                ('*', [150, 131, 132])
            } else if twinkle < -0.5 {
                (',', [58, 49, 60])
            } else {
                ('.', [83, 75, 86])
            };
            put(frame, x, y, glyph, color);
        }
    }

    fn draw_heart(&self, frame: &mut Frame, cx: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let beat = 0.5 + 0.5 * (self.time * 2.7).sin();
        let pulse = 0.93 + beat * 0.13;
        let bob = (self.time * 1.05).sin() * 0.32;
        let heart_y = h * 0.885 + bob;

        // Use a recognisable heart contour rather than an oval-like implicit fill.
        // The wider silhouette compensates for the visual proportions of character cells.
        let rx = (w * 0.11).clamp(9.0, 13.0) * pulse;
        let ry = (h * 0.10).clamp(4.3, 5.8) * pulse;

        // Parametric heart outline, normalized to [-1, 1] on both axes.
        // Sampling the contour gives us a clean, unmistakable cleft and pointed base.
        let mut outline: Vec<(f32, f32)> = Vec::with_capacity(96);
        for i in 0..96 {
            let t = std::f32::consts::TAU * i as f32 / 96.0;
            let sin_t = t.sin();
            let x = 16.0 * sin_t * sin_t * sin_t;
            let y = 13.0 * t.cos()
                - 5.0 * (2.0 * t).cos()
                - 2.0 * (3.0 * t).cos()
                - (4.0 * t).cos();
            outline.push((x / 16.0, (y + 2.5384) / 14.4616));
        }

        let x0 = (cx - rx - 1.0).floor() as i32;
        let x1 = (cx + rx + 1.0).ceil() as i32;
        let y0 = (heart_y - ry - 1.0).floor() as i32;
        let y1 = (heart_y + ry + 1.0).ceil() as i32;

        // Fill the silhouette with shaded ASCII characters.
        for y in y0..=y1 {
            for x in x0..=x1 {
                let nx = (x as f32 - cx) / rx.max(0.1);
                let ny = (heart_y - y as f32) / ry.max(0.1);
                if !point_in_polygon(nx, ny, &outline) {
                    continue;
                }

                // Test one character-cell in each direction to find the contour.
                let edge = !point_in_polygon(nx + 1.05 / rx, ny, &outline)
                    || !point_in_polygon(nx - 1.05 / rx, ny, &outline)
                    || !point_in_polygon(nx, ny + 1.05 / ry, &outline)
                    || !point_in_polygon(nx, ny - 1.05 / ry, &outline);

                let highlight = ((ny + 0.25) * 0.42 + (0.25 - nx) * 0.16)
                    .clamp(0.0, 0.48);
                let base = mix_color([143, 17, 47], [235, 39, 78], 0.38 + highlight);

                let (glyph, color) = if edge {
                    let contour_glyph = if ny < -0.72 {
                        'V'
                    } else if nx < -0.34 {
                        '/'
                    } else if nx > 0.34 {
                        '\\'
                    } else {
                        '~'
                    };
                    (contour_glyph, [255, 126, 151])
                } else if ny > 0.72 {
                    if nx < 0.0 { ('*', [255, 151, 167]) } else { ('o', [244, 91, 119]) }
                } else if ny > 0.28 && nx.abs() < 0.13 {
                    (':', [115, 13, 39])
                } else if ny < -0.68 {
                    ('@', [235, 53, 87])
                } else if (x + y).rem_euclid(5) == 0 {
                    ('*', [255, 113, 143])
                } else if nx.abs() > 0.70 {
                    ('%', [183, 22, 57])
                } else if (x * 3 + y * 7).rem_euclid(9) == 0 {
                    ('o', [248, 72, 105])
                } else {
                    ('#', base)
                };
                put(frame, x as f32, y as f32, glyph, color);
            }
        }

        // Draw the sampled outline last so both upper lobes and the pointed tip stay crisp.
        for i in 0..outline.len() {
            let a = outline[i];
            let b = outline[(i + 1) % outline.len()];
            let from = (cx + a.0 * rx, heart_y - a.1 * ry);
            let to = (cx + b.0 * rx, heart_y - b.1 * ry);
            let dx = to.0 - from.0;
            let dy = to.1 - from.1;
            let glyph = if dy.abs() > dx.abs() * 1.8 {
                '|'
            } else if dx.abs() > dy.abs() * 2.0 {
                '-'
            } else if dx * dy >= 0.0 {
                '\\'
            } else {
                '/'
            };
            line(frame, from, to, glyph, [255, 133, 157]);
        }

        // Small glints below the pointed base make the heart feel suspended in its glow.
        let reflection_y = heart_y + ry * 1.07;
        put(frame, cx - 2.0, reflection_y, '.', [105, 34, 54]);
        put(frame, cx, reflection_y + 0.2, ':', [150, 43, 69]);
        put(frame, cx + 2.0, reflection_y, '.', [105, 34, 54]);
    }
}

impl Animation for Reach {
    fn resize(&mut self, width: usize, height: usize) {
        let width = width.max(1);
        let height = height.max(1);
        if self.width != width || self.height != height || self.dust.is_empty() {
            self.width = width;
            self.height = height;
            self.seed_dust();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        self.time += delta.clamp(0.0, 0.05);
        let w = self.width as f32;
        let h = self.height as f32;
        let beat = 0.5 + 0.5 * (self.time * 2.7).sin();
        let light_breathe = 0.5 + 0.5 * (self.time * 0.43).sin();
        let cx = w * 0.5;
        let floor_y = h * 0.755;
        let rose_y = h * 0.285;

        self.glows.clear();
        self.glows.push(Glow {
            x: cx,
            y: h * 0.36,
            radius: h * 0.42,
            color: [205, 194, 190],
            intensity: 0.085 + light_breathe * 0.035,
        });
        self.glows.push(Glow {
            x: cx,
            y: floor_y,
            radius: h * 0.25,
            color: [226, 222, 211],
            intensity: 0.20 + light_breathe * 0.065,
        });
        self.glows.push(Glow {
            x: cx,
            y: rose_y,
            radius: h * 0.19,
            color: [176, 38, 58],
            intensity: 0.15 + light_breathe * 0.045,
        });
        self.glows.push(Glow {
            x: cx,
            y: h * 0.895,
            radius: h * 0.17,
            color: [235, 39, 78],
            intensity: 0.19 + beat * 0.20,
        });

        let mut frame = vec![vec![None; self.width]; self.height];
        self.draw_scene(&mut frame);
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}


fn point_in_polygon(x: f32, y: f32, polygon: &[(f32, f32)]) -> bool {
    let mut inside = false;
    if polygon.len() < 3 {
        return false;
    }

    let mut previous = polygon.len() - 1;
    for current in 0..polygon.len() {
        let (xi, yi) = polygon[current];
        let (xj, yj) = polygon[previous];
        let crosses = (yi > y) != (yj > y)
            && x < (xj - xi) * (y - yi) / (yj - yi) + xi;
        if crosses {
            inside = !inside;
        }
        previous = current;
    }
    inside
}

fn put(frame: &mut Frame, x: f32, y: f32, character: char, color: [u8; 3]) {
    if character == ' ' || !x.is_finite() || !y.is_finite() {
        return;
    }
    let ix = x.round() as isize;
    let iy = y.round() as isize;
    if ix < 0 || iy < 0 {
        return;
    }
    if let Some(row) = frame.get_mut(iy as usize) {
        if let Some(cell) = row.get_mut(ix as usize) {
            *cell = Some(Cell { character, color });
        }
    }
}

fn hash(value: f32) -> f32 {
    let v = (value * 127.1 + 311.7).sin() * 43_758.547;
    v - v.floor()
}

fn mix_color(a: [u8; 3], b: [u8; 3], amount: f32) -> [u8; 3] {
    let t = amount.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).round() as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).round() as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).round() as u8,
    ]
}

fn line(frame: &mut Frame, from: (f32, f32), to: (f32, f32), glyph: char, color: [u8; 3]) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        put(frame, from.0 + dx * t, from.1 + dy * t, glyph, color);
    }
}

fn bezier_point(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

fn draw_bezier(
    frame: &mut Frame,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    steps: usize,
    glyph: char,
    color: [u8; 3],
) {
    let mut previous = p0;
    for i in 1..=steps.max(1) {
        let next = bezier_point(p0, p1, p2, p3, i as f32 / steps.max(1) as f32);
        let dx = next.0 - previous.0;
        let dy = next.1 - previous.1;
        let ch = if glyph == '/' || glyph == '\\' {
            if dx * dy >= 0.0 { '\\' } else { '/' }
        } else {
            glyph
        };
        line(frame, previous, next, ch, color);
        previous = next;
    }
}

fn draw_leaf(
    frame: &mut Frame,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    angle: f32,
    color: [u8; 3],
) {
    let extent = rx.max(ry) + 1.0;
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let x0 = (cx - extent).floor() as i32;
    let x1 = (cx + extent).ceil() as i32;
    let y0 = (cy - extent).floor() as i32;
    let y1 = (cy + extent).ceil() as i32;

    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let u = (dx * cos_a + dy * sin_a) / rx.max(0.1);
            let v = (-dx * sin_a + dy * cos_a) / ry.max(0.1);
            let d = u * u + v * v;
            if d <= 1.0 {
                let glyph = if v.abs() < 0.16 {
                    '-'
                } else if (u > 0.0) == (v > 0.0) {
                    '\\'
                } else {
                    '/'
                };
                let shade = (0.58 + (1.0 - d) * 0.34).clamp(0.0, 1.0);
                put(frame, x as f32, y as f32, glyph, mix_color([22, 48, 34], color, shade));
            }
        }
    }

    let start = (cx - cos_a * rx * 0.82, cy - sin_a * rx * 0.82);
    let end = (cx + cos_a * rx * 0.82, cy + sin_a * rx * 0.82);
    line(frame, start, end, '-', [91, 149, 91]);
}

fn draw_rose_bloom(frame: &mut Frame, cx: f32, cy: f32, rx: f32, ry: f32, rotation: f32, time: f32) {
    let extent = rx.max(ry) + 1.5;
    let cos_a = rotation.cos();
    let sin_a = rotation.sin();
    let x0 = (cx - extent).floor() as i32;
    let x1 = (cx + extent).ceil() as i32;
    let y0 = (cy - extent).floor() as i32;
    let y1 = (cy + extent).ceil() as i32;

    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let u = (dx * cos_a + dy * sin_a) / rx.max(0.1);
            let v = (-dx * sin_a + dy * cos_a) / ry.max(0.1);
            let radius = (u * u + v * v).sqrt();
            let angle = v.atan2(u);
            let fold = (angle * 4.2 + radius * 15.0 + time * 0.16).sin();
            let scallop = (angle * 5.0 + 0.55).sin() * 0.075;
            let edge = 0.95 + scallop;

            if radius <= edge {
                let central = (1.0 - radius).clamp(0.0, 1.0);
                let (glyph, base) = if radius < 0.16 {
                    ('@', [255, 133, 143])
                } else if radius < 0.31 {
                    if fold > 0.10 { ('*', [229, 66, 88]) } else { ('o', [180, 34, 61]) }
                } else if radius < 0.55 {
                    if fold > 0.48 { ('%', [219, 48, 74]) }
                    else if fold < -0.40 { ('O', [139, 25, 51]) }
                    else { ('*', [201, 39, 66]) }
                } else if radius < 0.78 {
                    if fold > 0.42 { ('~', [179, 36, 61]) }
                    else if angle.cos() > 0.0 { (')', [160, 30, 54]) }
                    else { ('(', [130, 24, 48]) }
                } else if fold > 0.0 {
                    ('/', [151, 28, 49])
                } else {
                    ('\\', [118, 22, 43])
                };
                let shine = central * 0.16 + fold.max(0.0) * 0.055;
                put(frame, x as f32, y as f32, glyph, mix_color(base, [255, 153, 158], shine));
            }
        }
    }

    // Individual outer curls make the bloom recognizably rose-shaped in ASCII.
    let curls = [
        (-0.64, -0.30, '\\'),
        (-0.36, -0.72, '/'),
        (0.24, -0.78, '/'),
        (0.68, -0.34, '\\'),
        (0.70, 0.34, '/'),
        (0.12, 0.76, '-'),
        (-0.58, 0.46, '\\'),
    ];
    for (ox, oy, glyph) in curls {
        let px = cx + ox * rx * cos_a - oy * ry * sin_a;
        let py = cy + ox * rx * sin_a + oy * ry * cos_a;
        put(frame, px, py, glyph, [211, 57, 78]);
    }
}
