use crate::engine::{Animation, Cell, Frame};

// Slow, seamless liquid-marble motion: two offset folds twist through each
// other, with dark pigment seams and restrained satin highlights.
const LOOP_SECONDS: f32 = 18.0;
const SINE_LUT_SIZE: usize = 1024;
const SINE_LUT_CYCLES: usize = 13;
const SINE_LUT_OFFSET: f32 = 32.0;
const SINE_LUT_SCALE: f32 = SINE_LUT_SIZE as f32 / std::f32::consts::TAU;

// Brighter casino-inspired pigments: rich blue and crimson, with luminous folds.
const BLUE_SHADOW: [u8; 3] = [7, 24, 58];
const BLUE_BODY: [u8; 3] = [18, 73, 142];
const BLUE_RIM: [u8; 3] = [55, 143, 214];
const RED_SHADOW: [u8; 3] = [55, 10, 26];
const RED_BODY: [u8; 3] = [158, 28, 55];
const RED_RIM: [u8; 3] = [224, 72, 91];
const INK: [u8; 3] = [4, 7, 20];
const PEARL: [u8; 3] = [210, 127, 157];

const GLYPHS: [char; 10] = ['.', ':', ';', '-', '~', '=', '+', '*', '#', '@'];

#[derive(Clone, Copy, Default)]
struct FlowCoord {
    // Spatial phases for three overlapping vortex fields.
    a: f32,
    b: f32,
    c: f32,
    // Slow, fixed domain distortion makes the folds less mathematically regular.
    distortion: f32,
    vignette: f32,
}

pub struct Balatro {
    width: usize,
    height: usize,
    time: f32,
    coordinates: Vec<FlowCoord>,
    sine_lut: Vec<f32>,
}

impl Balatro {
    pub fn new() -> Self {
        let mut animation = Self {
            width: 120,
            height: 48,
            time: 0.0,
            coordinates: Vec::new(),
            sine_lut: Self::build_sine_lut(),
        };
        animation.rebuild_coordinates();
        animation
    }

    fn build_sine_lut() -> Vec<f32> {
        (0..=SINE_LUT_SIZE * SINE_LUT_CYCLES)
            .map(|index| {
                let angle = std::f32::consts::TAU * index as f32 / SINE_LUT_SIZE as f32;
                angle.sin()
            })
            .collect()
    }

    fn rebuild_coordinates(&mut self) {
        let width = self.width.max(1);
        let height = self.height.max(1);
        let aspect = width as f32 / height as f32;
        // Character cells are taller than they are wide in the NEXUS renderer.
        let x_scale = (aspect * 0.56).clamp(0.65, 2.2);
        let mut coordinates = Vec::with_capacity(width.saturating_mul(height));

        for y in 0..height {
            let v = ((y as f32 + 0.5) / height as f32 - 0.5) * 2.0 * 1.05;

            for x in 0..width {
                let u = ((x as f32 + 0.5) / width as f32 - 0.5) * 2.0 * x_scale;

                // Offset vortex centres create broad, interlocking swirls.
                let (r1, a1) = polar(u, v, -0.58, 0.08);
                let (r2, a2) = polar(u, v, 0.58, -0.12);
                let (r3, a3) = polar(u, v, -0.05, 0.60);

                // Integer angular harmonics keep the atan2 seam continuous.
                let a = 2.0 * a1 + r1 * 4.2;
                let b = 2.0 * a2 - r2 * 3.8;
                let c = 3.0 * a3 + r3 * 3.1;

                // This gentle static warp breaks up repeated, evenly spaced bands.
                let distortion = (u * 2.1 + v * 1.6).sin() * 0.34
                    + (u * 1.4 - v * 2.0).cos() * 0.28;

                // A broad, soft vignette keeps the middle vivid while gently
                // shading the outer sides and corners. It is precomputed on resize.
                let vignette_radius = ((u / (x_scale * 0.72)).powi(2)
                    + (v / 0.82).powi(2))
                    .sqrt();
                let vignette = 0.78
                    + 0.22 * (1.0 - smoothstep(0.64, 1.42, vignette_radius));

                coordinates.push(FlowCoord {
                    a,
                    b,
                    c,
                    distortion,
                    vignette,
                });
            }
        }

        self.coordinates = coordinates;
    }

    #[inline]
    fn sin_lut(&self, angle: f32) -> f32 {
        // All animation angles remain within this extended range, so lookup
        // needs no per-cell modulo or trigonometric operation.
        let max_position = (self.sine_lut.len() - 2) as f32;
        let position = ((angle + SINE_LUT_OFFSET) * SINE_LUT_SCALE)
            .clamp(0.0, max_position);
        let index = position as usize;
        let fraction = position - index as f32;
        lerp(self.sine_lut[index], self.sine_lut[index + 1], fraction)
    }

    fn render(&self) -> Frame {
        let width = self.width.max(1);
        let height = self.height.max(1);
        let mut frame = vec![vec![None; width]; height];
        let phase = std::f32::consts::TAU * (self.time / LOOP_SECONDS);

        for y in 0..height {
            let row = &mut frame[y];
            let row_start = y * width;

            for x in 0..width {
                let coord = self.coordinates[row_start + x];

                // Three slow waves form a broad domain warp; two warped fields
                // then make the red and blue paint fold around one another.
                let s1 = self.sin_lut(coord.a + phase + coord.distortion);
                let s2 = self.sin_lut(coord.b - phase * 2.0 + coord.distortion * 0.75);
                let s3 = self.sin_lut(coord.c + phase * 3.0 - coord.distortion * 0.5);
                let warp = s1 * 0.46 + s2 * 0.35 + s3 * 0.19;

                let flow_a = self.sin_lut(
                    coord.a + phase + warp * 1.35 + coord.distortion * 0.55,
                );
                let flow_b = self.sin_lut(
                    coord.b - phase + warp * 0.90 - coord.distortion * 0.35,
                );
                let field = flow_a * 0.56 + flow_b * 0.44;
                let red_mix = smoothstep(-0.22, 0.22, field);

                // Deep navy and muted crimson stay dominant; lighter tones only
                // appear on the moving folds instead of washing out the canvas.
                let blue = mix_color(
                    BLUE_SHADOW,
                    BLUE_BODY,
                    0.76 + 0.18 * (0.5 + 0.5 * s1),
                );
                let red = mix_color(
                    RED_SHADOW,
                    RED_BODY,
                    0.76 + 0.18 * (0.5 + 0.5 * s2),
                );
                let mut color = mix_color(blue, red, red_mix);

                // Thin dark channels separate the flowing pigments.
                let groove = (1.0 - smoothstep(0.0, 0.085, field.abs())) * 0.64;
                color = mix_color(color, INK, groove);

                // Soft, narrow satin edges follow both sides of the dark channel.
                let red_lip = 1.0 - smoothstep(0.0, 0.06, (field - 0.25).abs());
                let blue_lip = 1.0 - smoothstep(0.0, 0.065, (field + 0.24).abs());
                let sheen = (red_lip * 0.22 + blue_lip * 0.16).min(0.28);
                let rim = mix_color(BLUE_RIM, RED_RIM, red_mix);
                color = mix_color(color, rim, sheen);

                // Very subtle plum reflection; no extra glow layer or particles.
                let pearl = (sheen * 0.48).min(0.10);
                color = mix_color(color, PEARL, pearl);
                color = scale_color(color, coord.vignette);

                let luminance = (color[0] as f32 * 0.30
                    + color[1] as f32 * 0.48
                    + color[2] as f32 * 0.22)
                    / 255.0;
                let detail = (0.5 + 0.5 * s3) * 0.075;
                let density = (luminance * 1.72 + sheen * 0.55 + detail).clamp(0.0, 1.0);
                let glyph_index = ((density * (GLYPHS.len() - 1) as f32).round() as usize)
                    .min(GLYPHS.len() - 1);

                row[x] = Some(Cell {
                    character: GLYPHS[glyph_index],
                    color,
                });
            }
        }

        frame
    }
}

impl Default for Balatro {
    fn default() -> Self {
        Self::new()
    }
}

impl Animation for Balatro {
    fn resize(&mut self, width: usize, height: usize) {
        let width = width.max(1);
        let height = height.max(1);
        if self.width != width || self.height != height || self.coordinates.is_empty() {
            self.width = width;
            self.height = height;
            self.rebuild_coordinates();
        }
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = if delta.is_finite() {
            delta.clamp(0.0, 0.05)
        } else {
            0.0
        };
        self.time = (self.time + dt).rem_euclid(LOOP_SECONDS);
        self.render()
    }
}

#[inline]
fn polar(x: f32, y: f32, center_x: f32, center_y: f32) -> (f32, f32) {
    let dx = x - center_x;
    let dy = y - center_y;
    (dx.hypot(dy), dy.atan2(dx))
}

#[inline]
fn lerp(a: f32, b: f32, amount: f32) -> f32 {
    a + (b - a) * amount
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn mix_color(a: [u8; 3], b: [u8; 3], amount: f32) -> [u8; 3] {
    let t = amount.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

#[inline]
fn scale_color(color: [u8; 3], amount: f32) -> [u8; 3] {
    let scale = amount.clamp(0.0, 1.0);
    [
        (color[0] as f32 * scale) as u8,
        (color[1] as f32 * scale) as u8,
        (color[2] as f32 * scale) as u8,
    ]
}
