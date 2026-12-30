//! CARMINE EYE — dense, real-time procedural ASCII eye.
//!
//! The spherical eye projection, aspect-aware grid mapping and parts of the
//! procedural iris/skin shading are adapted from excepterr/asciieye (MIT).
//! This NEXUS implementation is integrated with the native Animation renderer
//! and has its own carmine palette, eyelid treatment and mouse interactions.
//! See licenses/ASCIIEYE-MIT.txt for the original MIT notice.

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};

#[cfg(not(target_os = "android"))]
#[path = "carmine_eye_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::CarmineEyeGpu;

const TEXTURE_SIZE: usize = 256;
const EYE_APERTURE: f32 = 1.46;
const SPHERE_RADIUS: f32 = 1.68;
const ASCII_RAMP: &[char] = &[
    ' ', '.', ',', ':', ';', '!', '|', '/', '\\', '~', '-', '=', '+', '*',
    'x', 'o', 'X', '%', '#', '@',
];

#[inline]
fn smoothstep(edge_a: f32, edge_b: f32, value: f32) -> f32 {
    let span = edge_b - edge_a;
    if span.abs() < 0.00001 {
        return if value >= edge_b { 1.0 } else { 0.0 };
    }
    let t = ((value - edge_a) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn hash_noise(x: f32, y: f32, seed: f32) -> f32 {
    let n = (x * 2.3 + y * 3.1 + seed).sin() * 0.45
        + (x * 5.7 - y * 4.9 + seed * 1.6).cos() * 0.30
        + (x * 13.1 + y * 11.7 - seed * 2.1).sin() * 0.15
        + (x * 27.3 - y * 23.9 + seed * 0.7).cos() * 0.10;
    0.5 + 0.5 * n
}

#[inline]
fn cell_noise(x: usize, y: usize) -> f32 {
    let mut value = (x as u32).wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263));
    value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
    value ^= value >> 16;
    value as f32 / u32::MAX as f32
}

#[inline]
fn mix_color(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

struct IrisTexture {
    size: usize,
    rgb: Vec<[f32; 3]>,
}

impl IrisTexture {
    fn procedural(size: usize) -> Self {
        let mut rgb = vec![[0.0; 3]; size * size];
        let inv = (size - 1).max(1) as f32;

        for y in 0..size {
            let v = y as f32 / inv;
            for x in 0..size {
                let u = x as f32 / inv;
                let du = u - 0.5;
                let dv = v - 0.5;
                let radius = (du * du + dv * dv).sqrt();
                let angle = dv.atan2(du);

                let n1 = hash_noise(u * 6.5, v * 6.5, 1.3);
                let n2 = hash_noise(u * 14.0, v * 14.0, 3.7);
                let n3 = hash_noise(u * 29.0, v * 29.0, 7.1);
                let fbm = 0.52 * n1 + 0.32 * n2 + 0.16 * n3;
                let rays = 0.48 * (angle * 8.0 + n1 * 1.4).sin().abs().powi(3)
                    + 0.36 * (angle * 15.0 - radius * 18.0).cos().abs().powi(4)
                    + 0.28 * (angle * 27.0 + (radius * 22.0).sin() * 1.8)
                        .sin()
                        .abs()
                        .powi(2);
                let iris_value = (0.28 + 0.52 * fbm + 0.42 * rays
                    - 0.38 * (-((radius - 0.17).powi(2)) / 0.008).exp())
                    .clamp(0.0, 1.0);
                let iris = [
                    (0.42 + 0.58 * iris_value).clamp(0.0, 1.0),
                    ((iris_value - 0.24) * 1.05).clamp(0.0, 1.0),
                    ((iris_value - 0.22) * 1.08).clamp(0.0, 1.0),
                ];

                let cheek = (-(((u - 0.26).powi(2)) / 0.08
                    + ((v - 0.78).powi(2)) / 0.06))
                    .exp()
                    * 0.42;
                let brow = (-(((u - 0.72).powi(2)) / 0.10
                    + ((v - 0.22).powi(2)) / 0.05))
                    .exp()
                    * 0.24;
                let skin_value = (fbm * 0.88 + cheek + brow - 0.16).clamp(0.0, 1.0);
                let skin = [
                    (skin_value * 1.12).clamp(0.0, 1.0),
                    ((skin_value - 0.28) * 1.25).clamp(0.0, 1.0),
                    ((skin_value - 0.26) * 1.25).clamp(0.0, 1.0),
                ];
                let iris_mask = smoothstep(0.38, 0.30, radius);
                rgb[y * size + x] = [
                    iris[0] * iris_mask + skin[0] * (1.0 - iris_mask),
                    iris[1] * iris_mask + skin[1] * (1.0 - iris_mask),
                    iris[2] * iris_mask + skin[2] * (1.0 - iris_mask),
                ];
            }
        }

        Self { size, rgb }
    }

    #[inline]
    fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        let max = (self.size - 1) as i32;
        let x = ((u * max as f32) as i32).clamp(0, max) as usize;
        let y = ((v * max as f32) as i32).clamp(0, max) as usize;
        self.rgb[y * self.size + x]
    }
}

pub struct CarmineEye {
    width: usize,
    height: usize,
    cell_aspect: f32,
    time: f32,
    gaze: [f32; 2],
    gaze_target: [f32; 2],
    gaze_velocity: [f32; 2],
    primary_down: bool,
    secondary_down: bool,
    rush: f32,
    rush_flash: f32,
    slit: f32,
    dilation: f32,
    lid_open: f32,
    texture: IrisTexture,
    glows: Vec<Glow>,
    // Geometry and gaze-independent noise are cached across frames. The cache
    // is rebuilt only when the viewport or character-cell aspect changes.
    geometry_cache: Vec<EyeCellGeometry>,
    geometry_cache_key: Option<(usize, usize, u32, u32)>,
    #[cfg(not(target_os = "android"))]
    gpu: Option<CarmineEyeGpu>,
}

#[derive(Clone, Copy)]
struct EyeCellGeometry {
    ax: f32,
    ay: f32,
    tx: f32,
    ty: f32,
    abs_x: f32,
    aperture_arch: f32,
    outer_arch: f32,
    organic_edge: f32,
    screen_radius: f32,
    screen_angle: f32,
    noise: f32,
    nx: f32,
    ny: f32,
    nz: f32,
    skin_noise: [f32; 3],
    fine_fibres: f32,
    capillaries: f32,
    speed_glyph: char,
}

#[derive(Clone, Copy)]
struct EyeFrameParams {
    cy: f32,
    sy: f32,
    cp: f32,
    sp: f32,
    rush_strength: f32,
    pupil_radius: f32,
}

impl CarmineEye {
    pub fn new() -> Self {
        Self {
            width: 120,
            height: 48,
            cell_aspect: 0.56,
            time: 0.0,
            gaze: [0.0, 0.0],
            gaze_target: [0.0, 0.0],
            gaze_velocity: [0.0, 0.0],
            primary_down: false,
            secondary_down: false,
            rush: 0.0,
            rush_flash: 0.0,
            slit: 0.0,
            dilation: 0.0,
            lid_open: 0.76,
            texture: IrisTexture::procedural(TEXTURE_SIZE),
            glows: Vec::with_capacity(4),
            geometry_cache: Vec::new(),
            geometry_cache_key: None,
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
    }

    fn rebuild_geometry_cache(&mut self, aspect: f32, eye_scale: f32) {
        let key = (
            self.width,
            self.height,
            aspect.to_bits(),
            eye_scale.to_bits(),
        );
        if self.geometry_cache_key == Some(key) {
            return;
        }

        let width = self.width as f32;
        let height = self.height as f32;
        let mut cache = Vec::with_capacity(self.width.saturating_mul(self.height));

        for y in 0..self.height {
            let gy = 1.0 - 2.0 * (y as f32 + 0.5) / height;
            let ay = gy / eye_scale;

            for x in 0..self.width {
                let gx = 2.0 * (x as f32 + 0.5) / width - 1.0;
                let ax = gx * aspect / eye_scale;

                // These coordinates never change until the viewport or cell
                // aspect changes, so calculate their geometry once, not every
                // simulation frame.
                let tx = ax * 0.97 + ay * 0.20;
                let ty = -ax * 0.20 + ay * 0.97;
                let abs_x = tx.abs();
                let aperture_q = (1.0 - (tx / EYE_APERTURE).powi(2)).clamp(0.0, 1.0);
                let aperture_arch = aperture_q.sqrt() * aperture_q.sqrt().sqrt();

                let outer_q = (1.0 - (tx / 1.72).powi(2)).clamp(0.0, 1.0);
                let outer_arch = outer_q.sqrt() * outer_q.sqrt().sqrt();
                let organic_edge = 0.026
                    * ((tx * 31.0 + (ty * 9.0).sin() * 2.0).sin()
                        + (tx * 67.0 - ty * 23.0).cos() * 0.42);

                let radius_sq = ax * ax + ay * ay;
                let nz = (SPHERE_RADIUS * SPHERE_RADIUS - radius_sq)
                    .max(0.0)
                    .sqrt()
                    / SPHERE_RADIUS;
                let nx = ax / SPHERE_RADIUS;
                let ny = ay / SPHERE_RADIUS;

                let screen_x = (x as f32 + 0.5) / width * 2.0 - 1.0;
                let screen_y = (y as f32 + 0.5) / height * 2.0 - 1.0;
                let screen_radius = (screen_x * screen_x + screen_y * screen_y).sqrt();
                let screen_angle = screen_y.atan2(screen_x);
                let speed_glyph = if screen_angle.cos().abs() > screen_angle.sin().abs() * 1.9 {
                    '-'
                } else if screen_angle.sin().abs() > screen_angle.cos().abs() * 1.9 {
                    '|'
                } else if screen_angle.sin() * screen_angle.cos() >= 0.0 {
                    '\\'
                } else {
                    '/'
                };

                cache.push(EyeCellGeometry {
                    ax,
                    ay,
                    tx,
                    ty,
                    abs_x,
                    aperture_arch,
                    outer_arch,
                    organic_edge,
                    screen_radius,
                    screen_angle,
                    noise: cell_noise(x, y),
                    nx,
                    ny,
                    nz,
                    skin_noise: [
                        hash_noise(tx * 7.5, ty * 13.0, 1.7),
                        hash_noise(tx * 19.0, ty * 27.0, 4.1),
                        hash_noise(tx * 41.0, ty * 53.0, 8.2),
                    ],
                    fine_fibres: (tx * 82.0 + (ty * 21.0).sin() * 3.0).sin().abs().powf(13.0),
                    capillaries: (tx * 47.0 - (ty * 17.0).cos() * 2.0).sin().abs().powf(18.0),
                    speed_glyph,
                });
            }
        }

        self.geometry_cache = cache;
        self.geometry_cache_key = Some(key);
    }

    fn shade_cell(
        &self,
        geometry: &EyeCellGeometry,
        y: usize,
        params: EyeFrameParams,
    ) -> Option<Cell> {
        let ax = geometry.ax;
        let ay = geometry.ay;
        let tx = geometry.tx;
        let ty = geometry.ty;
        let abs_x = geometry.abs_x;
        let aperture_arch = geometry.aperture_arch;
        let lid_shift = self.gaze[1] * 0.32;
        let upper_lid = -self.lid_open * 0.92 * aperture_arch + lid_shift * 0.62;
        let lower_lid = self.lid_open * 0.80 * aperture_arch + lid_shift * 0.34;
        let inside_eye = ty > upper_lid && ty < lower_lid && abs_x < EYE_APERTURE;

        let noise = geometry.noise;
        let rush_strength = params.rush_strength;
        let mut speed_line = 0.0_f32;
        let mut color: [f32; 3];

        if inside_eye {
            // Rotate the front hemisphere of the eyeball instead of translating
            // a flat iris. The pupil therefore follows the gaze with perspective.
            let nz = geometry.nz;
            let nx = geometry.nx;
            let ny = geometry.ny;

            let cy = params.cy;
            let sy = params.sy;
            let cp = params.cp;
            let sp = params.sp;
            let x1 = nx * cy + nz * sy;
            let z1 = -nx * sy + nz * cy;
            let y2 = ny * cp - z1 * sp;
            let z2 = ny * sp + z1 * cp;

            let projection = 0.54 / (z2 + 0.50).max(0.35);
            let u = 0.50 + x1 * projection;
            let v = 0.50 + y2 * projection;
            let du = u - 0.50;
            let dv = v - 0.50;
            let radius = (du * du + dv * dv).sqrt();
            let angle = dv.atan2(du);

            let iris_outer = 0.18;
            let pupil_radius = params.pupil_radius;
            let round_pupil =
                1.0 - smoothstep(pupil_radius - 0.012, pupil_radius + 0.012, radius);
            let slit_distance =
                ((du / 0.043).powi(2) + (dv / 0.235).powi(2)).sqrt();
            let slit_pupil = 1.0 - smoothstep(0.82, 1.04, slit_distance);
            let pupil = (round_pupil * (1.0 - self.slit) + slit_pupil * self.slit)
                .clamp(0.0, 1.0);

            let tex_radius = if radius < iris_outer {
                let warp = smoothstep(iris_outer, 0.06, radius);
                radius * (1.0 + warp * ((1.0 / (1.0 + self.dilation * 0.78)) - 1.0) * 0.52)
            } else {
                radius
            };
            let tex = self.texture.sample(
                0.50 + angle.cos() * tex_radius,
                0.50 + angle.sin() * tex_radius,
            );
            let tex_luma = 0.30 * tex[0] + 0.59 * tex[1] + 0.11 * tex[2];

            let in_pupil = pupil > 0.50;
            let in_sclera = radius >= iris_outer;

            let veins = (angle * 14.0 + (radius * 22.0).sin() * 2.2)
                .sin()
                .abs()
                .powi(9)
                * smoothstep(iris_outer, iris_outer + 0.20, radius);
            let speckle = hash_noise(u * 22.0, v * 22.0, 3.1);
            let scratch = (v * 95.0 + (u * 12.0).cos()).sin().abs() > 0.96
                && speckle > 0.62;
            let surface_shade =
                (0.97 - (radius - iris_outer) * 1.15 - 0.18 * (1.0 - nz))
                    .clamp(0.22, 1.0);

            let mut eye_color = if in_sclera {
                let vein_strength = (veins * 0.92).clamp(0.0, 1.0);
                let mottling = (0.62 * speckle + 0.38 * tex_luma).clamp(0.0, 1.0);
                let sclera_light = (0.86 + mottling * 0.14) * surface_shade;
                let base = [
                    sclera_light * 0.98,
                    sclera_light * (0.20 + mottling * 0.13),
                    sclera_light * (0.075 + mottling * 0.07),
                ];
                let vein_color = [0.24, 0.008, 0.025];
                let mut sclera = mix_color(base, vein_color, vein_strength * 0.76);

                // Warm, almost ivory reflections on the exposed white of the eye.
                // The broad off-axis sheen is a major part of the reference look.
                let left_sheen = (-(((du + 0.235).powi(2)) / 0.008
                    + (dv * dv) / 0.030))
                    .exp();
                let upper_sheen = (-(((du + 0.055).powi(2)) / 0.010
                    + ((dv - 0.235).powi(2)) / 0.006))
                    .exp();
                sclera = mix_color(
                    sclera,
                    [1.0, 0.56, 0.27],
                    (left_sheen * 0.74 + upper_sheen * 0.35).clamp(0.0, 0.88),
                );
                // Keep organic surface variation, but avoid the near-black
                // flecks that read as pinholes in the exposed sclera.
                if speckle > 0.87 || scratch {
                    sclera = mix_color(sclera, [0.36, 0.035, 0.048], 0.10);
                }
                sclera
            } else if in_pupil {
                [0.006, 0.001, 0.004]
            } else {
                let rotated_angle = angle + 0.08;
                let radial = radius;
                let fibre_noise = hash_noise(u * 9.0, v * 9.0, 5.3);
                let rays = (rotated_angle * 61.0
                    + (rotated_angle * 7.0).sin() * 2.1
                    + radial * 19.0)
                    .sin()
                    .abs()
                    .powf(10.0);
                let hairline = (rotated_angle * 113.0
                    + radial * 58.0
                    + (rotated_angle * 13.0).sin())
                    .sin()
                    .abs()
                    .powf(18.0);
                let fine_threads = (rotated_angle * 87.0
                    + radial * 33.0
                    + (rotated_angle * 11.0).sin() * 1.7)
                    .sin()
                    .abs()
                    .powf(16.0);
                let branching_fibres = (rotated_angle * 43.0
                    + radial * 77.0
                    + (rotated_angle * 9.0).sin() * 0.9)
                    .sin()
                    .abs()
                    .powf(9.0);
                let rings = (radial * 102.0
                    + (rotated_angle * 8.0).sin() * 2.0
                    + self.time * 0.08)
                    .sin()
                    .abs()
                    .powf(5.0);
                let radial_fibres =
                    0.32 + 0.68 * (rotated_angle * 29.0 + radial * 17.0).sin().abs();
                let inner_heat = 1.0 - smoothstep(0.055, 0.31, radius);
                let iris_edge = smoothstep(iris_outer, iris_outer - 0.035, radius);
                let texture_value = (0.12
                    + rays * 0.54
                    + hairline * 0.25
                    + fine_threads * 0.30
                    + branching_fibres * 0.16
                    + rings * 0.13)
                    * radial_fibres
                    * (0.68 + fibre_noise * 0.48);
                let iris_value =
                    (texture_value + inner_heat * 0.18).clamp(0.0, 1.0) * iris_edge;
                let iris_red =
                    (0.22 + iris_value * 0.76 + inner_heat * 0.08).clamp(0.0, 1.0);
                let iris_green =
                    (0.006 + iris_value * 0.16 + rings * 0.025).clamp(0.0, 0.22);
                let iris_blue = (0.010 + iris_value * 0.075).clamp(0.0, 0.10);
                let limbal = smoothstep(iris_outer - 0.045, iris_outer, radius);
                let amber_band = smoothstep(0.180, 0.145, radius)
                    * (1.0 - smoothstep(0.110, 0.077, radius));
                let collarette_ring =
                    (-((radial - 0.108).powi(2)) / 0.000050).exp();
                let outer_glint_ring =
                    (-((radial - 0.169).powi(2)) / 0.000018).exp();
                let crypt_band =
                    (-((radial - 0.137).powi(2)) / 0.00030).exp()
                    * (rotated_angle * 17.0
                        + (rotated_angle * 5.0).sin() * 0.8)
                        .sin()
                        .abs()
                        .powf(18.0);
                let warm_iris = mix_color(
                    [iris_red, iris_green, iris_blue],
                    [1.0, 0.30, 0.025],
                    amber_band * 0.82,
                );
                let collarette = mix_color(
                    warm_iris,
                    [1.0, 0.24, 0.035],
                    (collarette_ring * 0.30).clamp(0.0, 0.34),
                );
                let ring_lit = mix_color(
                    collarette,
                    [1.0, 0.43, 0.12],
                    (outer_glint_ring * 0.34).clamp(0.0, 0.38),
                );
                let crypts = mix_color(
                    ring_lit,
                    [0.065, 0.001, 0.006],
                    (crypt_band * 0.55).clamp(0.0, 0.58),
                );
                mix_color(
                    crypts,
                    [0.105, 0.002, 0.009],
                    limbal * 0.88,
                )
            };

            // Wet corneal highlights. They move with the eyeball, not the socket.
            let h1 = ((ax + 0.18 - self.gaze[0] * 0.45).powi(2)
                + (ay + 0.16 - self.gaze[1] * 0.45).powi(2))
                / 0.0055;
            let h2 = ((ax - 0.24 - self.gaze[0] * 0.35).powi(2)
                + (ay - 0.12 - self.gaze[1] * 0.35).powi(2))
                / 0.0025;
            let glint = ((-h1).exp() + 0.85 * (-h2).exp()).clamp(0.0, 1.0);
            eye_color = mix_color(eye_color, [1.0, 0.77, 0.49], glint * 0.94);

            // The upper lid casts a deep shadow over the sclera and iris.
            let lid_shadow = smoothstep(0.0, 0.14, ty - upper_lid)
                * smoothstep(0.0, 0.06, lower_lid - ty);
            eye_color[0] *= 0.40 + 0.60 * lid_shadow;
            eye_color[1] *= 0.24 + 0.76 * lid_shadow;
            eye_color[2] *= 0.24 + 0.76 * lid_shadow;

            let upper_rim = (ty - upper_lid).abs();
            let lower_rim = (ty - lower_lid).abs();
            if upper_rim < 0.027 {
                eye_color = mix_color(eye_color, [0.035, 0.001, 0.006], 0.94);
            } else if lower_rim < 0.020 {
                eye_color = mix_color(eye_color, [0.23, 0.008, 0.018], 0.72);
            }
            color = eye_color;
        } else {
            // Eyebrow and lower lid tissue extend beyond the opening. This is
            // deliberately a broad organic socket, not a clean almond outline.
            let outer_arch = geometry.outer_arch;
            let organic_edge = geometry.organic_edge;
            let socket_top = -0.10 - 0.97 * outer_arch + organic_edge;
            let socket_bottom = 0.055 + 0.82 * outer_arch + organic_edge * 0.7;
            let inside_socket =
                abs_x < 1.75 && ty > socket_top && ty < socket_bottom;

            if !inside_socket {
                // Manga-style pressure streaks converge on the eye and race
                // out toward the edges. They use a brighter pink-red than the
                // eye itself so the effect reads as motion, not extra tissue.
                let screen_radius = geometry.screen_radius;
                let angle = geometry.screen_angle;
                let angular_wave = (angle * 29.0
                    + (screen_radius * 8.0 - self.time * 14.0).sin() * 0.46
                    + (angle * 7.0 + self.time * 2.8).sin() * 0.12)
                    .sin()
                    .abs();
                let ray_core = 1.0 - smoothstep(0.018, 0.092, angular_wave);
                let radial_fade = smoothstep(0.22, 0.48, screen_radius)
                    * (1.0 - smoothstep(0.98, 1.32, screen_radius));
                let broken_streak = 0.48
                    + 0.52 * ((screen_radius * 17.0 - self.time * 17.0 + angle * 3.0)
                        .sin()
                        * 0.5
                        + 0.5);
                speed_line = (ray_core * radial_fade * broken_streak * rush_strength)
                    .clamp(0.0, 1.0);

                if speed_line > 0.075 {
                    let line_light = smoothstep(0.075, 0.80, speed_line);
                    color = mix_color(
                        [0.045, 0.001, 0.008],
                        [1.0, 0.035, 0.13],
                        line_light,
                    );
                    if noise > 0.82 && speed_line > 0.35 {
                        color = mix_color(color, [1.0, 0.48, 0.58], (noise - 0.82) * 0.72);
                    }
                } else if abs_x < 1.9 && ty.abs() < 1.25 && noise > 0.996 {
                    color = [0.38, 0.009, 0.016];
                } else {
                    return None;
                }
            } else {
                let cloud = (0.48 * geometry.skin_noise[0]
                    + 0.34 * geometry.skin_noise[1]
                    + 0.18 * geometry.skin_noise[2])
                    .clamp(0.0, 1.0);

                let brow_ridge = (-((ty - (upper_lid - 0.20)).powi(2)) / 0.055).exp()
                    * smoothstep(1.65, 0.42, abs_x);
                let lower_ridge = (-((ty - (lower_lid + 0.17)).powi(2)) / 0.070).exp()
                    * smoothstep(1.65, 0.50, abs_x);
                let left_hotspot = (-(((tx + 0.78).powi(2)) / 0.15
                    + ((ty + 0.07).powi(2)) / 0.11))
                    .exp();
                let right_hotspot = (-(((tx - 0.94).powi(2)) / 0.09
                    + ((ty - 0.08).powi(2)) / 0.13))
                    .exp();
                let fold = (-((ty - (upper_lid - 0.075)).powi(2)) / 0.0035).exp()
                    * smoothstep(1.58, 0.40, abs_x);
                let lower_fold = (-((ty - (lower_lid + 0.052)).powi(2)) / 0.0048).exp()
                    * smoothstep(1.58, 0.45, abs_x);

                let fine_fibres = geometry.fine_fibres;
                let capillaries = geometry.capillaries;
                let tissue_light = (0.19
                    + cloud * 0.46
                    + brow_ridge * 0.20
                    + lower_ridge * 0.12
                    + left_hotspot * 0.43
                    + right_hotspot * 0.19
                    + fine_fibres * 0.12)
                    .clamp(0.0, 1.0);

                let dark_base = [0.17, 0.003, 0.012];
                let warm_base = [
                    0.36 + tissue_light * 0.64,
                    0.004 + tissue_light * 0.17,
                    0.008 + tissue_light * 0.075,
                ];
                color = mix_color(dark_base, warm_base, 0.24 + cloud * 0.76);
                color = mix_color(
                    color,
                    [1.0, 0.34, 0.10],
                    (left_hotspot * 0.72).clamp(0.0, 0.82),
                );
                color = mix_color(
                    color,
                    [0.23, 0.003, 0.012],
                    (fold * 0.76).clamp(0.0, 0.82),
                );
                color = mix_color(
                    color,
                    [0.11, 0.001, 0.008],
                    (lower_fold * 0.52).clamp(0.0, 0.66),
                );
                color = mix_color(
                    color,
                    [0.10, 0.001, 0.008],
                    (capillaries * 0.48).clamp(0.0, 0.70),
                );

                let edge_distance = (ty - socket_top).min(socket_bottom - ty);
                let edge_fade = smoothstep(0.0, 0.13, edge_distance);
                color[0] *= 0.30 + 0.70 * edge_fade;
                color[1] *= 0.24 + 0.76 * edge_fade;
                color[2] *= 0.24 + 0.76 * edge_fade;

                // Upper lash roots and irregular lashes break the silhouette.
                let lash_wave = (tx * 91.0 + (tx * 18.0).sin() * 2.2)
                    .sin()
                    .abs();
                let lash_zone = ty < upper_lid - 0.015
                    && ty > upper_lid - 0.16
                    && abs_x < 1.43;
                if lash_zone && lash_wave > 0.70 && noise > 0.30 {
                    color = mix_color(color, [0.055, 0.001, 0.006], 0.92);
                }
            }
        }

        // Two fine creases give the lid edges depth without replacing the tissue.
        if !inside_eye && abs_x < 1.60 {
            let upper_crease = (ty - upper_lid + 0.115).abs();
            let lower_crease = (ty - lower_lid - 0.085).abs();
            if upper_crease < 0.018 {
                color = mix_color(color, [0.10, 0.001, 0.006], 0.65);
            } else if lower_crease < 0.016 {
                color = mix_color(color, [0.45, 0.012, 0.018], 0.45);
            }
        }

        // A faint horizontal phosphor pattern gives the ASCII a little of the
        // original monitor texture without overwhelming the generated detail.
        let scanline = if y % 2 == 0 { 0.96 } else { 1.0 };
        let grain = 0.96 + noise * 0.08;
        // A gentle gamma lift brings the crimson tissue and iris forward while
        // preserving the black void and the sharp dark anatomy.
        let color = [
            (color[0].powf(0.84) * scanline * grain).clamp(0.0, 1.0),
            (color[1].powf(0.92) * scanline * grain).clamp(0.0, 1.0),
            (color[2].powf(0.92) * scanline * grain).clamp(0.0, 1.0),
        ];

        let red_weighted_luma =
            (0.70 * color[0] + 0.22 * color[1] + 0.08 * color[2]).clamp(0.0, 1.0);
        if red_weighted_luma < 0.040 {
            return None;
        }

        let scaled = (red_weighted_luma * (ASCII_RAMP.len() - 1) as f32)
            .round()
            .clamp(0.0, (ASCII_RAMP.len() - 1) as f32) as usize;
        let glyph = if speed_line > 0.34 {
            geometry.speed_glyph
        } else {
            ASCII_RAMP[scaled]
        };
        if glyph == ' ' {
            return None;
        }

        Some(Cell {
            character: glyph,
            color: [
                (color[0] * 255.0).round() as u8,
                (color[1] * 255.0).round() as u8,
                (color[2] * 255.0).round() as u8,
            ],
        })
    }

    fn update_glows(&mut self, aspect: f32, eye_scale: f32) {
        self.glows.clear();
        let width = self.width as f32;
        let height = self.height as f32;

        let yaw = self.gaze[0];
        let pitch = self.gaze[1];
        let forward_z = pitch.cos() * yaw.cos();
        let iris_offset_x = -yaw.sin() * 0.54 / (forward_z + 0.50).max(0.35);
        let iris_offset_y = pitch.sin() * 0.54 / (forward_z + 0.50).max(0.35);

        let iris_x = (0.5 + iris_offset_x * eye_scale / aspect.max(0.1) * 0.5) * width;
        let iris_y = (0.5 - iris_offset_y * eye_scale * 0.5) * height;

        self.glows.push(Glow {
            x: width * 0.50,
            y: height * 0.50,
            radius: height * 0.24,
            color: [128, 3, 12],
            intensity: 0.085,
        });
        // A short, brighter bloom behind the eye flashes on click. The
        // surrounding speed lines remain sharp because the bloom is drawn
        // underneath the character frame by the renderer.
        let pressure_flash = (self.rush_flash * 1.0 + self.rush * 0.32).clamp(0.0, 1.0);
        if pressure_flash > 0.002 {
            self.glows.push(Glow {
                x: width * 0.50,
                y: height * 0.50,
                radius: height * 0.48,
                color: [255, 0, 28],
                intensity: pressure_flash * 0.58,
            });
        }
        self.glows.push(Glow {
            x: iris_x,
            y: iris_y,
            radius: height * 0.080,
            color: [255, 13, 8],
            intensity: 0.40,
        });
        self.glows.push(Glow {
            x: iris_x - height * 0.035,
            y: iris_y - height * 0.052,
            radius: height * 0.032,
            color: [255, 104, 49],
            intensity: 0.22,
        });
    }

    fn advance_state(&mut self, delta: f32) -> (f32, f32, EyeFrameParams) {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;

        let pressure_held = self.primary_down || self.secondary_down;
        let pressure_target = if pressure_held { 1.0 } else { 0.0 };
        let pressure_rate = if pressure_held { 10.0 } else { 3.8 };
        let pressure_blend = 1.0 - (-dt * pressure_rate).exp();
        self.rush += (pressure_target - self.rush) * pressure_blend;
        self.rush_flash = (self.rush_flash - dt * 4.2).max(0.0);

        // Spring-damped gaze with tiny independent saccades.
        let saccade_x = 0.014 * (self.time * 7.3).sin()
            + 0.008 * (self.time * 17.1).cos();
        let saccade_y = 0.010 * (self.time * 6.1).cos()
            + 0.006 * (self.time * 14.9).sin();
        let target_x = (self.gaze_target[0] + saccade_x).clamp(-0.62, 0.62);
        let target_y = (self.gaze_target[1] + saccade_y).clamp(-0.46, 0.46);

        self.gaze_velocity[0] +=
            ((target_x - self.gaze[0]) * 78.0 - self.gaze_velocity[0] * 14.5) * dt;
        self.gaze_velocity[1] +=
            ((target_y - self.gaze[1]) * 78.0 - self.gaze_velocity[1] * 14.5) * dt;
        self.gaze[0] += self.gaze_velocity[0] * dt;
        self.gaze[1] += self.gaze_velocity[1] * dt;

        let slit_target = if self.primary_down { 1.0 } else { 0.0 };
        let dilation_target = if self.secondary_down { 1.0 } else { 0.0 };
        let pupil_blend = 1.0 - (-dt * 11.0).exp();
        self.slit += (slit_target - self.slit) * pupil_blend;
        self.dilation += (dilation_target - self.dilation) * pupil_blend;

        // An occasional full blink, with a fast close and softer reopen.
        let blink_phase = (self.time / 6.7).fract();
        let blink = smoothstep(0.925, 0.944, blink_phase)
            * (1.0 - smoothstep(0.953, 0.974, blink_phase));
        self.lid_open = 0.76 * (1.0 - blink);

        // Character cells are not square: convert the grid into physical space.
        let aspect = (self.width as f32 * self.cell_aspect / self.height.max(1) as f32)
            .clamp(0.35, 3.0);
        let eye_scale = (1.08_f32).max(1.48 / aspect).clamp(1.0, 3.0);

        self.rebuild_geometry_cache(aspect, eye_scale);

        // These trigonometric values are shared by every cell in this frame.
        // Computing them once avoids repeating four sin/cos pairs per pixel.
        let frame_params = EyeFrameParams {
            cy: (-self.gaze[0]).cos(),
            sy: (-self.gaze[0]).sin(),
            cp: self.gaze[1].cos(),
            sp: self.gaze[1].sin(),
            rush_strength: self.rush.max(self.rush_flash),
            pupil_radius: 0.074 * (1.0 + self.dilation * 0.92),
        };

        (aspect, eye_scale, frame_params)
    }
}

impl Animation for CarmineEye {
    fn discard_catch_up_updates(&self) -> bool {
        true
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.geometry_cache.clear();
        self.geometry_cache_key = None;
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.cell_aspect = aspect.clamp(0.25, 1.5);
    }

    fn update(&mut self, delta: f32) -> Frame {
        let mut frame = Vec::new();
        self.update_into(delta, &mut frame);
        frame
    }

    fn update_into(&mut self, delta: f32, frame: &mut Frame) {
        let (aspect, eye_scale, frame_params) = self.advance_state(delta);

        // Retain the frame and row allocations across updates. Dense eye frames
        // overwrite every cell, so no old pixels need to be preserved.
        frame.resize_with(self.height, || Vec::with_capacity(self.width));
        for row in frame.iter_mut() {
            row.resize(self.width, None);
            row.fill(None);
        }

        let workers = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(1)
            .min(8)
            .min(self.height.max(1));

        if workers <= 1 || self.width * self.height < 4096 {
            for (y, row) in frame.iter_mut().enumerate() {
                let row_start = y * self.width;
                for (x, cell) in row.iter_mut().enumerate() {
                    *cell = self.shade_cell(
                        &self.geometry_cache[row_start + x],
                        y,
                        frame_params,
                    );
                }
            }
        } else {
            // The high-density image is CPU-rendered; split scanlines across
            // available cores. Static geometry is shared read-only by workers.
            let rows_per_worker = self.height.div_ceil(workers);
            let this: &CarmineEye = self;
            std::thread::scope(|scope| {
                for (chunk_index, rows) in frame.chunks_mut(rows_per_worker).enumerate() {
                    let start_y = chunk_index * rows_per_worker;
                    scope.spawn(move || {
                        for (local_y, row) in rows.iter_mut().enumerate() {
                            let y = start_y + local_y;
                            let row_start = y * this.width;
                            for (x, cell) in row.iter_mut().enumerate() {
                                *cell = this.shade_cell(
                                    &this.geometry_cache[row_start + x],
                                    y,
                                    frame_params,
                                );
                            }
                        }
                    });
                }
            });
        }

        self.update_glows(aspect, eye_scale);
    }

    #[cfg(not(target_os = "android"))]
    fn update_with_gpu(
        &mut self,
        delta: f32,
        frame: &mut Frame,
        render_state: &eframe::egui_wgpu::RenderState,
    ) -> bool {
        let _ = render_state;

        // The direct GPU path intentionally does not populate CPU-side cells.
        // Keep a correctly sized empty frame so Player does not mistake that
        // for a resize and rebuild the static eye geometry on every repaint.
        let frame_size_changed = frame.len() != self.height
            || frame.first().map_or(0, |row| row.len()) != self.width;
        let gpu_is_new = self.gpu.is_none();
        if frame_size_changed || gpu_is_new {
            frame.resize_with(self.height, Vec::new);
            for row in frame.iter_mut() {
                row.resize_with(self.width, || None);
                row.fill(None);
            }
        }

        let (aspect, eye_scale, params) = self.advance_state(delta);

        if gpu_is_new {
            self.gpu = Some(CarmineEyeGpu::new(&self.texture));
        }
        let geometry_key = self.geometry_cache_key.expect("geometry cache was rebuilt");
        let gpu = self.gpu.as_mut().expect("Carmine Eye GPU was just initialized");
        gpu.update_scene(geometry_key, &self.geometry_cache);
        gpu.update_frame(
            self.width,
            self.height,
            self.time,
            self.gaze,
            self.slit,
            self.dilation,
            self.lid_open,
            aspect,
            eye_scale,
            params,
        );

        self.update_glows(aspect, eye_scale);
        true
    }

    #[cfg(not(target_os = "android"))]
    fn paint_with_gpu(
        &self,
        ui: &mut eframe::egui::Ui,
        render_state: &eframe::egui_wgpu::RenderState,
        cell_width_points: f32,
        cell_height_points: f32,
        color_scale: f32,
    ) -> bool {
        self.gpu.as_ref().is_some_and(|gpu| {
            gpu.paint(
                ui,
                render_state.target_format,
                cell_width_points,
                cell_height_points,
                color_scale,
            )
        })
    }

    fn handle_interaction(&mut self, input: Interaction) {
        if let Some(cursor) = input.cursor {
            let mx = (cursor[0] / self.width.max(1) as f32) * 2.0 - 1.0;
            let my = (cursor[1] / self.height.max(1) as f32) * 2.0 - 1.0;
            self.gaze_target = [
                (mx * 0.56).clamp(-0.62, 0.62),
                (-my * 0.44).clamp(-0.46, 0.46),
            ];
        }
        let newly_pressed = (input.primary_down && !self.primary_down)
            || (input.secondary_down && !self.secondary_down);
        if newly_pressed {
            self.rush_flash = 1.0;
        }
        self.primary_down = input.primary_down;
        self.secondary_down = input.secondary_down;
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
