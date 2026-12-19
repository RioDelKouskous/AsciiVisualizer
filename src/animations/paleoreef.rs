//! PALEOREEF
//!
//! A frontal tyrannosaurid fossil, half-buried in a deep-water reef. Kelp and coral
//! grow over the fossil while small fish weave through the water and sometimes
//! shelter inside its empty eye socket or nasal cavity.
//!
//! The scene is entirely procedural and uses only the NEXUS Animation API.

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};
use std::f32::consts::TAU;

const DEEP: [u8; 3] = [3, 13, 24];
const BONE: [u8; 3] = [190, 190, 157];
const BONE_LIGHT: [u8; 3] = [226, 221, 185];

#[derive(Clone, Copy)]
struct Fish {
    x: f32,
    y: f32,
    start_x: f32,
    start_y: f32,
    speed: f32,
    direction: f32,
    phase: f32,
    size: f32,
    color: [u8; 3],
    mode: FishMode,
    mode_time: f32,
    next_hide: f32,
    target_x: f32,
    target_y: f32,
    exit_x: f32,
    exit_y: f32,
    hide_spot: u8,
    travel_duration: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FishMode {
    Cruising,
    Diving,
    Hidden,
    Emerging,
}

#[derive(Clone, Copy)]
struct CursorBubble {
    x: f32,
    y: f32,
    life: f32,
    max_life: f32,
    drift: f32,
    phase: f32,
    size: f32,
}

pub struct Paleoreef {
    width: usize,
    height: usize,
    time: f32,
    glows: Vec<Glow>,
    fish: Vec<Fish>,
    skull_frame: Frame,
    cursor: Option<[f32; 2]>,
    spook_center: Option<[f32; 2]>,
    spook_timer: f32,
    cursor_bubbles: Vec<CursorBubble>,
}

impl Paleoreef {
    pub fn new() -> Self {
        let mut scene = Self {
            width: 80,
            height: 40,
            time: 0.0,
            glows: Vec::with_capacity(8),
            fish: Vec::new(),
            skull_frame: Vec::new(),
            cursor: None,
            spook_center: None,
            spook_timer: 0.0,
            cursor_bubbles: Vec::with_capacity(32),
        };
        scene.create_fish();
        scene.rebuild_skull();
        scene
    }

    fn create_fish(&mut self) {
        let palette = [
            [115, 204, 207],
            [209, 184, 119],
            [155, 190, 218],
            [224, 153, 111],
            [129, 210, 183],
            [191, 186, 221],
            [220, 205, 151],
        ];

        self.fish.clear();
        for i in 0..7 {
            let phase = i as f32 * 1.71 + 0.4;
            let direction = if i % 3 == 0 { -1.0 } else { 1.0 };
            let x = self.width as f32 * (0.10 + (i % 4) as f32 * 0.22);
            let y = self.height as f32 * (0.12 + (i % 3) as f32 * 0.065);
            self.fish.push(Fish {
                x,
                y,
                start_x: x,
                start_y: y,
                speed: 1.35 + (i % 4) as f32 * 0.30,
                direction,
                phase,
                size: if i % 3 == 0 { 1.15 } else { 0.82 },
                color: palette[i],
                mode: FishMode::Cruising,
                mode_time: 0.0,
                next_hide: 10.0 + i as f32 * 3.4,
                target_x: 0.0,
                target_y: 0.0,
                exit_x: 0.0,
                exit_y: 0.0,
                hide_spot: (i % 3) as u8,
                travel_duration: 5.0,
            });
        }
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
    fn shade(color: [u8; 3], factor: f32) -> [u8; 3] {
        [
            (color[0] as f32 * factor).clamp(0.0, 255.0) as u8,
            (color[1] as f32 * factor).clamp(0.0, 255.0) as u8,
            (color[2] as f32 * factor).clamp(0.0, 255.0) as u8,
        ]
    }

    #[inline]
    fn hash(x: usize, y: usize, salt: u32) -> u32 {
        let mut n = (x as u32).wrapping_mul(374761393)
            ^ (y as u32).wrapping_mul(668265263)
            ^ salt.wrapping_mul(2246822519);
        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        n ^ (n >> 16)
    }

    fn line(
        frame: &mut Frame,
        start: (f32, f32),
        end: (f32, f32),
        character: char,
        color: [u8; 3],
    ) {
        let mut x0 = start.0.round() as i32;
        let mut y0 = start.1.round() as i32;
        let x1 = end.0.round() as i32;
        let y1 = end.1.round() as i32;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            Self::put(frame, x0, y0, character, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice = error * 2;
            if twice >= dy {
                error += dy;
                x0 += sx;
            }
            if twice <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    fn polyline(frame: &mut Frame, points: &[(f32, f32)], character: char, color: [u8; 3]) {
        for pair in points.windows(2) {
            Self::line(frame, pair[0], pair[1], character, color);
        }
    }

    fn ellipse_outline(
        frame: &mut Frame,
        center: (f32, f32),
        radius: (f32, f32),
        character: char,
        color: [u8; 3],
        phase: f32,
    ) {
        let steps = ((radius.0 + radius.1) * 5.0).clamp(48.0, 180.0) as usize;
        for i in 0..steps {
            let angle = i as f32 / steps as f32 * TAU + phase;
            let x = center.0 + angle.cos() * radius.0;
            let y = center.1 + angle.sin() * radius.1;
            Self::put(frame, x.round() as i32, y.round() as i32, character, color);
        }
    }

    // Deep orbital cavities are irregular, dark openings rather than outlined
    // cartoon eyes. The surrounding SDF supplies the bone rim and depth.
    fn draw_orbit(frame: &mut Frame, center: (f32, f32), radius: (f32, f32), phase: f32) {
        let rx = radius.0.max(1.0);
        let ry = radius.1.max(1.0);
        let height = frame.len();
        if height == 0 { return; }
        let width = frame[0].len();
        if width == 0 { return; }

        let min_y = (center.1 - ry - 1.0).floor().max(0.0) as usize;
        let max_y = (center.1 + ry + 1.0).ceil().min((height - 1) as f32) as usize;
        for y in min_y..=max_y {
            let ny = (y as f32 - center.1) / ry;
            if ny.abs() > 1.08 { continue; }
            let taper = 0.94 + 0.08 * ny;
            let half = rx * (1.0 - ny * ny).max(0.0).sqrt() * taper;
            if half < 0.45 { continue; }
            let row_center = center.0 + ny * rx * 0.045;
            let min_x = (row_center - half - 1.0).floor().max(0.0) as usize;
            let max_x = (row_center + half + 1.0).ceil().min((width - 1) as f32) as usize;
            for x in min_x..=max_x {
                let nx = (x as f32 - row_center) / half.max(0.1);
                let angle = ny.atan2(nx);
                let wobble = 1.0 + 0.055 * (angle * 3.0 + phase).sin()
                    + 0.028 * (angle * 5.0 - phase).cos();
                let d = (nx / wobble).powi(2) + (ny * 0.98).powi(2);
                if d > 1.12 { continue; }

                // The center falls almost to black; a faint cool edge gives
                // the socket depth without drawing a bright ring around it.
                let (glyph, color) = if d > 0.88 {
                    if (x * 7 + y * 11) % 3 == 0 { (':', [28, 43, 42]) }
                    else { ('#', [5, 14, 17]) }
                } else if d > 0.38 {
                    ('#', [2, 8, 11])
                } else {
                    ('@', [0, 3, 5])
                };
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }
    }

    // Fill an elliptical cavity with near-black pixels. Fish are drawn over
    // this layer afterwards, so they appear inside the opening rather than
    // floating in front of the fossil.
    fn fill_ellipse(frame: &mut Frame, center: (f32, f32), radius: (f32, f32)) {
        let rx = radius.0.abs().max(0.5);
        let ry = radius.1.abs().max(0.5);
        let height = frame.len();
        if height == 0 { return; }
        let width = frame[0].len();
        if width == 0 { return; }

        let min_x = (center.0 - rx).floor().max(0.0) as usize;
        let max_x = (center.0 + rx).ceil().min((width - 1) as f32) as usize;
        let min_y = (center.1 - ry).floor().max(0.0) as usize;
        let max_y = (center.1 + ry).ceil().min((height - 1) as f32) as usize;
        if min_x > max_x || min_y > max_y { return; }

        let inv_rx2 = 1.0 / (rx * rx);
        let inv_ry2 = 1.0 / (ry * ry);
        for y in min_y..=max_y {
            let dy = y as f32 - center.1;
            let dy2 = dy * dy * inv_ry2;
            if dy2 > 1.0 { continue; }
            for x in min_x..=max_x {
                let dx = x as f32 - center.0;
                let d = dx * dx * inv_rx2 + dy2;
                if d <= 1.0 {
                    let (glyph, color) = if d < 0.28 {
                        ('@', [1, 4, 7])
                    } else if d < 0.72 {
                        ('#', [2, 9, 13])
                    } else {
                        (':', [5, 20, 25])
                    };
                    frame[y][x] = Some(Cell { character: glyph, color });
                }
            }
        }
    }

    #[inline]
    fn sd_ellipsoid(p: [f32; 3], center: [f32; 3], radii: [f32; 3]) -> f32 {
        let q = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
        let rx = radii[0].max(0.001);
        let ry = radii[1].max(0.001);
        let rz = radii[2].max(0.001);
        let k0 = ((q[0] / rx).powi(2) + (q[1] / ry).powi(2) + (q[2] / rz).powi(2)).sqrt();
        let k1 = ((q[0] / (rx * rx)).powi(2)
            + (q[1] / (ry * ry)).powi(2)
            + (q[2] / (rz * rz)).powi(2)).sqrt();
        if k1 > 0.00001 { k0 * (k0 - 1.0) / k1 } else { -rx.min(ry).min(rz) }
    }

    #[inline]
    fn sd_capsule(p: [f32; 3], a: [f32; 3], b: [f32; 3], radius: f32) -> f32 {
        let pa = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let ba = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let baba = ba[0] * ba[0] + ba[1] * ba[1] + ba[2] * ba[2];
        let h = ((pa[0] * ba[0] + pa[1] * ba[1] + pa[2] * ba[2]) / baba.max(0.00001)).clamp(0.0, 1.0);
        let dx = pa[0] - ba[0] * h;
        let dy = pa[1] - ba[1] * h;
        let dz = pa[2] - ba[2] * h;
        (dx * dx + dy * dy + dz * dz).sqrt() - radius
    }

    #[inline]
    fn sd_tapered_capsule(p: [f32; 3], a: [f32; 3], b: [f32; 3], radius_start: f32, radius_tip: f32) -> f32 {
        let pa = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let ba = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let baba = ba[0] * ba[0] + ba[1] * ba[1] + ba[2] * ba[2];
        let t = ((pa[0] * ba[0] + pa[1] * ba[1] + pa[2] * ba[2])
            / baba.max(0.00001)).clamp(0.0, 1.0);
        let dx = pa[0] - ba[0] * t;
        let dy = pa[1] - ba[1] * t;
        let dz = pa[2] - ba[2] * t;
        let radius = radius_start + (radius_tip - radius_start) * t;
        (dx * dx + dy * dy + dz * dz).sqrt() - radius
    }

    #[inline]
    fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
        let h = (0.5 + 0.5 * (b - a) / k.max(0.001)).clamp(0.0, 1.0);
        b * (1.0 - h) + a * h - k * h * (1.0 - h)
    }

    // Frontal tyrannosaurid skull, seen almost straight-on with a slight
    // three-quarter turn. The broad cranial table narrows into a heavy snout;
    // orbital and nasal openings are true cavities, not drawn-on features.
    fn skull_distance(p: [f32; 3]) -> f32 {
        let roll = 0.028_f32;
        let cr = roll.cos();
        let sr = roll.sin();
        let xr = cr * p[0] + sr * p[1];
        let yr = -sr * p[0] + cr * p[1];

        let yaw = -0.070_f32;
        let cy = yaw.cos();
        let sy = yaw.sin();
        let q = [cy * xr - sy * p[2], yr, sy * xr + cy * p[2]];

        // The rear skull is broad and slightly flattened, with flared temporal
        // plates instead of a round human-like forehead.
        let braincase = Self::sd_ellipsoid(q, [0.0, 0.40, 0.07], [0.82, 0.57, 0.52]);
        let skull_roof = Self::sd_ellipsoid(q, [0.0, 0.67, -0.09], [0.69, 0.27, 0.41]);
        let left_temporal = Self::sd_ellipsoid(q, [-0.66, 0.17, -0.12], [0.22, 0.36, 0.33]);
        let right_temporal = Self::sd_ellipsoid(q, [0.66, 0.17, -0.12], [0.22, 0.36, 0.33]);

        // Deep maxillary plates and a long, blunt rostrum form a recognisable
        // dinosaur muzzle rather than a short human-like nose and chin.
        let maxilla = Self::sd_ellipsoid(q, [0.0, -0.08, -0.55], [0.61, 0.35, 0.48]);
        let rostrum = Self::sd_ellipsoid(q, [0.0, -0.34, -0.84], [0.43, 0.22, 0.31]);
        let muzzle_left = Self::sd_ellipsoid(q, [-0.30, -0.27, -0.74], [0.27, 0.22, 0.31]);
        let muzzle_right = Self::sd_ellipsoid(q, [0.30, -0.27, -0.74], [0.27, 0.22, 0.31]);

        // Lower mandible: two strong side rami and a shallow chin, held apart
        // from the upper jaw by a narrow, dark opening.
        let jaw_chin = Self::sd_ellipsoid(q, [0.0, -0.75, -0.55], [0.45, 0.105, 0.32]);
        let jaw_tip = Self::sd_ellipsoid(q, [0.0, -0.73, -0.78], [0.34, 0.085, 0.20]);
        let jaw_left = Self::sd_capsule(q, [-0.57, -0.39, -0.18], [-0.40, -0.75, -0.63], 0.090);
        let jaw_right = Self::sd_capsule(q, [0.57, -0.39, -0.18], [0.40, -0.75, -0.63], 0.090);

        let mut bone = Self::smooth_min(braincase, skull_roof, 0.10);
        bone = Self::smooth_min(bone, left_temporal, 0.08);
        bone = Self::smooth_min(bone, right_temporal, 0.08);
        bone = Self::smooth_min(bone, maxilla, 0.11);
        bone = Self::smooth_min(bone, rostrum, 0.075);
        bone = Self::smooth_min(bone, muzzle_left, 0.075);
        bone = Self::smooth_min(bone, muzzle_right, 0.075);

        let mut jaw = Self::smooth_min(jaw_chin, jaw_tip, 0.06);
        jaw = jaw.min(jaw_left).min(jaw_right);
        bone = bone.min(jaw);

        // Suborbital cheek bars frame the cavities from below and outside.
        // No raised arches cross the top of the eye sockets.
        bone = bone.min(Self::sd_capsule(q, [-0.74, 0.16, -0.18], [-0.63, -0.22, -0.51], 0.073));
        bone = bone.min(Self::sd_capsule(q, [0.74, 0.16, -0.18], [0.63, -0.22, -0.51], 0.073));
        bone = bone.min(Self::sd_capsule(q, [-0.63, -0.22, -0.51], [-0.43, -0.43, -0.65], 0.060));
        bone = bone.min(Self::sd_capsule(q, [0.63, -0.22, -0.51], [0.43, -0.43, -0.65], 0.060));

        // Central nasal keel and paired maxillary ridges.
        bone = bone.min(Self::sd_capsule(q, [0.0, 0.53, -0.42], [0.0, -0.34, -0.99], 0.068));
        bone = bone.min(Self::sd_capsule(q, [-0.37, -0.33, -0.67], [-0.17, -0.49, -0.91], 0.048));
        bone = bone.min(Self::sd_capsule(q, [0.37, -0.33, -0.67], [0.17, -0.49, -0.91], 0.048));

        // Paired recessed orbits and small nasal openings.
        let eye_near = Self::sd_ellipsoid(q, [-0.41, 0.34, -0.47], [0.178, 0.213, 0.43]);
        let eye_far = Self::sd_ellipsoid(q, [0.41, 0.34, -0.47], [0.168, 0.202, 0.41]);
        let naris_near = Self::sd_ellipsoid(q, [-0.125, -0.16, -0.91], [0.066, 0.054, 0.16]);
        let naris_far = Self::sd_ellipsoid(q, [0.125, -0.16, -0.91], [0.061, 0.051, 0.15]);

        // A narrow, vertically biased mouth cavity. It reads as a jaw opening,
        // not a long horizontal smile, and is one of the fish shelter locations.
        let mouth_gap = Self::sd_ellipsoid(q, [0.0, -0.585, -0.79], [0.205, 0.090, 0.29]);

        bone = bone.max(-eye_near).max(-eye_far);
        bone = bone.max(-naris_near).max(-naris_far);
        bone = bone.max(-mouth_gap);

        // Upper teeth: six individual tapered fossil teeth with varied lengths
        // and slight angles. Their tips project into the mouth cavity.
        let upper_teeth: [([f32; 3], [f32; 3], f32, f32); 6] = [
            ([-0.50, -0.43, -1.00], [-0.51, -0.58, -1.08], 0.036, 0.004),
            ([-0.34, -0.45, -1.04], [-0.32, -0.56, -1.10], 0.030, 0.004),
            ([-0.17, -0.46, -1.07], [-0.18, -0.54, -1.12], 0.024, 0.003),
            ([0.17, -0.46, -1.07], [0.16, -0.55, -1.12], 0.025, 0.003),
            ([0.34, -0.45, -1.04], [0.36, -0.57, -1.10], 0.031, 0.004),
            ([0.50, -0.43, -1.00], [0.49, -0.59, -1.08], 0.037, 0.004),
        ];
        for (a, b, root, tip) in upper_teeth {
            bone = bone.min(Self::sd_tapered_capsule(q, a, b, root, tip));
        }

        // A few shorter teeth rise from the lower jaw, offset so the two rows
        // do not form a neat, artificial fence.
        let lower_teeth: [([f32; 3], [f32; 3], f32, f32); 4] = [
            ([-0.40, -0.70, -0.98], [-0.39, -0.61, -1.04], 0.027, 0.003),
            ([-0.22, -0.70, -1.01], [-0.23, -0.63, -1.06], 0.021, 0.003),
            ([0.24, -0.70, -1.01], [0.23, -0.62, -1.06], 0.022, 0.003),
            ([0.41, -0.70, -0.98], [0.42, -0.60, -1.04], 0.027, 0.003),
        ];
        for (a, b, root, tip) in lower_teeth {
            bone = bone.min(Self::sd_tapered_capsule(q, a, b, root, tip));
        }

        bone
    }

    fn skull_normal(p: [f32; 3]) -> [f32; 3] {
        let e = 0.006;
        let dx = Self::skull_distance([p[0] + e, p[1], p[2]])
            - Self::skull_distance([p[0] - e, p[1], p[2]]);
        let dy = Self::skull_distance([p[0], p[1] + e, p[2]])
            - Self::skull_distance([p[0], p[1] - e, p[2]]);
        let dz = Self::skull_distance([p[0], p[1], p[2] + e])
            - Self::skull_distance([p[0], p[1], p[2] - e]);
        let len = (dx * dx + dy * dy + dz * dz).sqrt().max(0.0001);
        [dx / len, dy / len, dz / len]
    }

    fn smooth(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn draw_background(&self, frame: &mut Frame) {
        let w = self.width;
        let h = self.height;
        let wf = w as f32;
        let hf = h as f32;
        let tick = (self.time * 7.0) as u32;

        for y in 0..h {
            let depth = y as f32 / hf.max(1.0);
            let base = Self::mix([7, 37, 54], DEEP, (depth * 1.17).clamp(0.0, 1.0));
            let beam_center_a = wf * 0.16 + y as f32 * 0.27 + (self.time * 0.13).sin() * 2.0;
            let beam_center_b = wf * 0.72 - y as f32 * 0.20 + (self.time * 0.10 + 1.7).sin() * 2.2;

            for x in 0..w {
                let da = (x as f32 - beam_center_a).abs();
                let db = (x as f32 - beam_center_b).abs();
                let beam = (1.0 - da / (wf * 0.085).max(2.0)).max(0.0) * 0.17
                    + (1.0 - db / (wf * 0.060).max(2.0)).max(0.0) * 0.12;
                let shimmer = 0.94 + ((x * 3 + y * 5 + tick as usize) % 17) as f32 * 0.004;
                let mut color = Self::shade(base, shimmer + beam);
                let hash = Self::hash(x, y, tick / 2);
                let character = if hash % 211 == 0 {
                    Some(('.', [63, 117, 129]))
                } else if hash % 307 == 0 {
                    Some(('.', [40, 91, 107]))
                } else {
                    None
                };
                if let Some((ch, particle_color)) = character {
                    color = particle_color;
                    Self::put(frame, x as i32, y as i32, ch, color);
                } else {
                    // A very sparse water texture keeps the background alive,
                    // but most cells stay empty so the fossil reads clearly.
                    if beam > 0.12 && hash % 4 == 0 {
                        Self::put(frame, x as i32, y as i32, ':', color);
                    } else if hash % 43 == 0 {
                        Self::put(frame, x as i32, y as i32, '.', color);
                    }
                }
            }
        }

        // Long, pale shafts of surface light. Each is drawn in broken strokes
        // so the light feels scattered by water rather than like solid bars.
        for ray in 0..5 {
            let start_x = wf * (0.07 + ray as f32 * 0.205);
            let lean = if ray % 2 == 0 { 0.22 } else { -0.15 };
            let drift = (self.time * 0.22 + ray as f32 * 1.3).sin() * 1.8;
            for step in 0..(hf * 0.58) as usize {
                let y = step as f32;
                let x = start_x + y * lean + drift;
                if (step + ray * 7) % 4 != 0 {
                    let alpha = 1.0 - y / (hf * 0.7).max(1.0);
                    let color = Self::mix([13, 55, 69], [52, 103, 113], alpha * 0.38);
                    Self::put(frame, x.round() as i32, y.round() as i32, if step % 5 == 0 { ':' } else { '.' }, color);
                }
            }
        }

        // Bubble chains rise at different speeds and drift gently sideways.
        for i in 0..13 {
            let phase = i as f32 * 7.13;
            let travel = (self.time * (2.1 + (i % 4) as f32 * 0.42) + phase)
                .rem_euclid(hf + 5.0);
            let y = hf - travel;
            let base_x = (i as f32 * wf / 13.0 + phase.sin() * 2.0).rem_euclid(wf.max(1.0));
            let x = base_x + (self.time * 0.8 + phase).sin() * 1.4;
            let ch = if i % 3 == 0 { 'o' } else if i % 3 == 1 { 'o' } else { '.' };
            let color = if i % 3 == 0 { [87, 155, 169] } else { [57, 123, 143] };
            Self::put(frame, x.round() as i32, y.round() as i32, ch, color);
        }
    }

    fn draw_far_reef(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let floor = h * 0.84;
        // Low, distant reef silhouettes frame the focal point without clutter.
        for side in 0..2 {
            let base_x = if side == 0 { w * 0.04 } else { w * 0.92 };
            let dir = if side == 0 { 1.0 } else { -1.0 };
            for branch in 0..5 {
                let bx = base_x + dir * branch as f32 * (w * 0.012).max(1.0);
                let height = h * (0.10 + (branch % 3) as f32 * 0.035);
                let sway = (self.time * 0.45 + branch as f32).sin() * 1.5;
                let top_x = bx + sway + dir * (branch as f32 * 0.45);
                Self::line(frame, (bx, floor), (top_x, floor - height), '|', [24, 76, 80]);
                Self::line(frame, (top_x, floor - height * 0.55), (top_x + dir * 2.0, floor - height * 0.78), '/', [31, 94, 91]);
                Self::line(frame, (top_x, floor - height * 0.42), (top_x - dir * 2.0, floor - height * 0.66), '\\', [28, 86, 89]);
            }
        }
    }

    fn skull_layout(&self) -> ((f32, f32), (f32, f32), (f32, f32)) {
        let w = self.width as f32;
        let h = self.height as f32;
        let dome = (w * 0.50, h * 0.40);
        let near_eye = (w * 0.375, h * 0.402);
        let nose = (w * 0.483, h * 0.598);
        (dome, near_eye, nose)
    }

    fn opening_layout(&self, spot: u8) -> ((f32, f32), (f32, f32)) {
        let w = self.width as f32;
        let h = self.height as f32;
        let (_, near_eye, _) = self.skull_layout();
        let far_eye = (w * 0.642, h * 0.402);
        let mouth = (w * 0.520, h * 0.764);
        match spot % 3 {
            0 => (near_eye, ((w * 0.044).max(2.7), (h * 0.071).max(1.8))),
            1 => (far_eye, ((w * 0.042).max(2.5), (h * 0.068).max(1.8))),
            _ => (mouth, ((w * 0.068).max(3.8), (h * 0.040).max(1.6))),
        }
    }

    fn hole_for(&self, spot: u8) -> ((f32, f32), (f32, f32)) {
        self.opening_layout(spot)
    }

    fn render_skull(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let (_, near_eye, near_naris) = self.skull_layout();
        let far_eye = (w * 0.642, h * 0.402);
        let far_naris = (w * 0.566, h * 0.598);
        let mouth_center = (w * 0.520, h * 0.764);

        // Fill only the actual narrow jaw opening. The 3D-rendered bone and
        // teeth are composited on top, leaving their natural silhouettes.
        Self::fill_ellipse(frame, mouth_center, (w * 0.068, h * 0.040));

        let x_start = (w * 0.12).floor() as usize;
        let x_end = (w * 0.88).ceil() as usize;
        let y_start = (h * 0.12).floor() as usize;
        let y_end = (h * 0.89).ceil() as usize;
        let light = [-0.48_f32, 0.78_f32, -0.40_f32];
        let light_len = (light[0] * light[0] + light[1] * light[1] + light[2] * light[2]).sqrt();
        let light = [light[0] / light_len, light[1] / light_len, light[2] / light_len];

        for y in y_start..y_end.min(self.height) {
            for x in x_start..x_end.min(self.width) {
                let sx = ((x as f32 + 0.5) / w - 0.5) * 3.05;
                let sy = (0.535 - (y as f32 + 0.5) / h) * 2.55;
                let mut travel = 0.0_f32;
                let mut hit: Option<[f32; 3]> = None;

                for _ in 0..66 {
                    let z = -2.20 + travel;
                    let p = [sx + z * 0.012, sy, z];
                    let distance = Self::skull_distance(p);
                    if distance < 0.0035 {
                        hit = Some(p);
                        break;
                    }
                    travel += distance.clamp(0.008, 0.105);
                    if travel > 3.75 { break; }
                }

                if let Some(p) = hit {
                    let normal = Self::skull_normal(p);
                    let diffuse = (normal[0] * light[0] + normal[1] * light[1] + normal[2] * light[2]).max(0.0);
                    let edge_light = (1.0 - normal[2].abs()) * 0.045;
                    let grain = ((x * 17 + y * 31 + 19) % 29) as f32;
                    let pit = if (x * 13 + y * 29) % 43 == 0 { -0.07 } else { 0.0 };
                    let shade = (0.30 + diffuse * 0.73 + edge_light + (grain - 14.0) * 0.0025 + pit)
                        .clamp(0.17, 1.0);
                    let glyph = if shade < 0.27 { '@' }
                        else if shade < 0.37 { '%' }
                        else if shade < 0.49 { '#' }
                        else if shade < 0.61 { '*' }
                        else if shade < 0.72 { '+' }
                        else if shade < 0.82 { '=' }
                        else if shade < 0.91 { '-' }
                        else if shade < 0.97 { ':' }
                        else { '.' };
                    let base = if grain < 5.0 { [151, 137, 108] }
                        else if grain > 23.0 { [207, 198, 164] }
                        else { [180, 174, 145] };
                    let color = Self::shade(base, 0.58 + shade * 0.48);
                    Self::put(frame, x as i32, y as i32, glyph, color);
                }
            }
        }

        // Deep, unoutlined orbits. The bony structure itself creates the rim.
        Self::draw_orbit(frame, near_eye, (w * 0.044, h * 0.071), 0.45);
        Self::draw_orbit(frame, far_eye, (w * 0.042, h * 0.068), 1.20);

        // Paired nasal openings sit higher on the snout, away from the mouth.
        Self::fill_ellipse(frame, near_naris, (w * 0.014, h * 0.022));
        Self::fill_ellipse(frame, far_naris, (w * 0.013, h * 0.021));

        // Short mineral fissures break up the bone without forming facial lines.
        Self::polyline(frame, &[
            (w * 0.265, h * 0.335), (w * 0.281, h * 0.365),
            (w * 0.270, h * 0.392),
        ], '`', [111, 121, 102]);
        Self::polyline(frame, &[
            (w * 0.733, h * 0.318), (w * 0.716, h * 0.351),
            (w * 0.725, h * 0.382),
        ], '`', [111, 121, 102]);
        Self::polyline(frame, &[
            (w * 0.458, h * 0.535), (w * 0.469, h * 0.558),
            (w * 0.461, h * 0.578),
        ], '`', [111, 121, 102]);
        Self::polyline(frame, &[
            (w * 0.548, h * 0.522), (w * 0.535, h * 0.550),
        ], '`', [111, 121, 102]);
    }

    fn rebuild_skull(&mut self) {
        let mut frame = vec![vec![None; self.width]; self.height];
        self.render_skull(&mut frame);
        self.skull_frame = frame;
    }

    fn draw_skull(&self, frame: &mut Frame) {
        for (y, row) in self.skull_frame.iter().enumerate() {
            if let Some(target_row) = frame.get_mut(y) {
                for (x, cell) in row.iter().enumerate() {
                    if let Some(cell) = cell {
                        if let Some(target) = target_row.get_mut(x) {
                            *target = Some(*cell);
                        }
                    }
                }
            }
        }
    }

    fn draw_kelp(&self, frame: &mut Frame, base_x: f32, base_y: f32, length: f32, phase: f32, color: [u8; 3], thickness: usize) {
        for step in 0..length.max(1.0) as usize {
            let t = step as f32 / length.max(1.0);
            let sway = (self.time * 0.72 + phase + t * 2.1).sin() * (0.8 + t * 2.6);
            let curl = (self.time * 0.38 + phase * 1.7 + t * 3.2).cos() * t * 1.3;
            let x = base_x + sway + curl;
            let y = base_y - step as f32;
            let glyph = if step % 5 == 0 { 'Y' } else if sway + curl > 0.55 { '/' } else if sway + curl < -0.55 { '\\' } else { '|' };
            let c = Self::shade(color, 0.70 + (1.0 - t) * 0.38);
            Self::put(frame, x.round() as i32, y.round() as i32, glyph, c);
            if thickness > 1 && step % 4 == 0 {
                Self::put(frame, (x + 1.0).round() as i32, y as i32, if step % 8 == 0 { '~' } else { '.' }, Self::shade(c, 0.78));
            }
        }
    }

    fn draw_coral(&self, frame: &mut Frame, x: f32, y: f32, scale: f32, phase: f32, color: [u8; 3]) {
        let sway = (self.time * 0.35 + phase).sin() * 0.8;
        let top = y - 5.0 * scale;
        let mid = y - 2.5 * scale;
        let stem_x = x + sway;
        Self::line(frame, (x, y), (stem_x, top), 'Y', Self::shade(color, 0.86));
        for branch in 0..3 {
            let side = if branch % 2 == 0 { -1.0 } else { 1.0 };
            let by = y - (1.5 + branch as f32 * 1.0) * scale;
            let bx = stem_x + side * (1.4 + branch as f32 * 0.4) * scale;
            Self::line(frame, (stem_x, by), (bx, by - 1.7 * scale), '/', color);
            Self::line(frame, (bx, by - 1.7 * scale), (bx + side * 0.8, by - 2.6 * scale), '|', Self::shade(color, 1.12));
            Self::put(frame, bx.round() as i32, (by - 2.8 * scale).round() as i32, '*', Self::shade(color, 1.12));
        }
        Self::line(frame, (x, y), (x - 1.4 * scale, mid), '\\', Self::shade(color, 0.75));
    }

    fn draw_seabed(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let base_y = h * 0.845;

        for x in 0..self.width {
            let undulation = (x as f32 * 0.19 + self.time * 0.18).sin() * 0.8
                + (x as f32 * 0.07 - self.time * 0.11).cos() * 0.6;
            let y = base_y + undulation;
            let color = if x % 7 == 0 { [39, 68, 65] } else { [24, 49, 51] };
            Self::put(frame, x as i32, y.round() as i32, if x % 4 == 0 { '_' } else { '.' }, color);
            if y + 1.0 < h {
                Self::put(frame, x as i32, (y + 1.0) as i32, if x % 3 == 0 { ':' } else { '.' }, [15, 34, 39]);
            }
        }

        // Scattered stones and shell fragments.
        for i in 0..24 {
            let x = (i as f32 * w / 24.0 + (i as f32 * 1.7).sin() * 2.0).round() as i32;
            let y = (base_y + 1.0 + (i % 3) as f32).round() as i32;
            Self::put(frame, x, y, if i % 4 == 0 { 'o' } else { '.' }, [49, 70, 67]);
        }
    }

    fn emit_cursor_bubbles(&mut self, x: f32, y: f32) {
        for i in 0..13 {
            if self.cursor_bubbles.len() >= 48 {
                self.cursor_bubbles.remove(0);
            }
            let phase = i as f32 * 2.399 + self.time * 0.7;
            let spread = 0.45 + (i % 4) as f32 * 0.34;
            self.cursor_bubbles.push(CursorBubble {
                x: x + phase.cos() * spread,
                y: y + phase.sin() * spread * 0.45,
                life: 1.5 + (i % 5) as f32 * 0.16,
                max_life: 1.5 + (i % 5) as f32 * 0.16,
                drift: phase.sin() * 0.42,
                phase,
                size: if i % 4 == 0 { 1.0 } else { 0.65 },
            });
        }
    }

    fn update_cursor_bubbles(&mut self, delta: f32) {
        for bubble in &mut self.cursor_bubbles {
            bubble.life -= delta;
            bubble.y -= (0.72 + bubble.size * 0.28) * delta;
            bubble.x += (bubble.drift + (self.time * 1.7 + bubble.phase).sin() * 0.22) * delta;
        }
        self.cursor_bubbles.retain(|bubble| bubble.life > 0.0 && bubble.y > -2.0);
    }

    fn draw_cursor_bubbles(&self, frame: &mut Frame) {
        for bubble in &self.cursor_bubbles {
            let fade = (bubble.life / bubble.max_life).clamp(0.0, 1.0);
            let color = [
                (48.0 + 34.0 * fade) as u8,
                (135.0 + 88.0 * fade) as u8,
                (156.0 + 88.0 * fade) as u8,
            ];
            let x = bubble.x.round() as i32;
            let y = bubble.y.round() as i32;
            Self::put(frame, x, y, if bubble.size > 0.9 { 'o' } else { '.' }, color);
            if bubble.size > 0.9 && fade > 0.5 {
                Self::put(frame, x + 1, y - 1, '.', [104, 198, 211]);
            }
        }
    }

    fn update_fish(&mut self, delta: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let targets = [self.opening_layout(0), self.opening_layout(1), self.opening_layout(2)];
        let cursor = self.cursor;
        let spook_center = self.spook_center;
        let spook_timer = self.spook_timer;

        for fish in &mut self.fish {
            match fish.mode {
                FishMode::Cruising => {
                    fish.x += fish.speed * fish.direction * delta;
                    fish.y = fish.start_y + (self.time * 0.72 + fish.phase).sin() * 0.8;

                    // Free swimmers are curious about a nearby pointer and
                    // gently investigate it. A click makes them dart away.
                    if spook_timer > 0.0 {
                        if let Some([sx, sy]) = spook_center {
                            let dx = fish.x - sx;
                            let dy = fish.y - sy;
                            let distance = (dx * dx + dy * dy).sqrt().max(0.01);
                            if distance < 13.0 {
                                let strength = (1.0 - distance / 13.0).clamp(0.0, 1.0);
                                fish.x += dx / distance * strength * 5.2 * delta;
                                fish.y += dy / distance * strength * 2.8 * delta;
                                if dx.abs() > 0.15 { fish.direction = dx.signum(); }
                            }
                        }
                    } else if let Some([cx, cy]) = cursor {
                        let dx = cx - fish.x;
                        let dy = cy - fish.y;
                        let distance = (dx * dx + dy * dy).sqrt().max(0.01);
                        if distance < 11.0 {
                            let strength = (1.0 - distance / 11.0).clamp(0.0, 1.0);
                            fish.x += dx / distance * strength * 1.45 * delta;
                            fish.y += dy / distance * strength * 0.90 * delta;
                            if dx.abs() > 0.5 { fish.direction = dx.signum(); }
                        }
                    }
                    fish.mode_time += delta;

                    if fish.mode_time >= fish.next_hide {
                        let (target, _) = targets[(fish.hide_spot % 3) as usize];
                        fish.start_x = fish.x;
                        fish.start_y = fish.y;
                        fish.target_x = target.0;
                        fish.target_y = target.1;
                        fish.direction = if fish.target_x >= fish.x { 1.0 } else { -1.0 };
                        let dx = fish.target_x - fish.x;
                        let dy = fish.target_y - fish.y;
                        let distance = (dx * dx + dy * dy).sqrt();
                        // Travel time is based on distance. This prevents a fish
                        // from snapping across half the screen in a fixed 1.35 sec.
                        fish.travel_duration = (distance / 2.35).clamp(4.0, 15.0);
                        fish.mode = FishMode::Diving;
                        fish.mode_time = 0.0;
                    }

                    if fish.x < -5.0 { fish.x = w + 4.0; }
                    else if fish.x > w + 5.0 { fish.x = -4.0; }
                }
                FishMode::Diving => {
                    fish.mode_time += delta;
                    let t = (fish.mode_time / fish.travel_duration.max(0.1)).clamp(0.0, 1.0);
                    let ease = Self::smooth(t);
                    fish.x = fish.start_x + (fish.target_x - fish.start_x) * ease;
                    fish.y = fish.start_y + (fish.target_y - fish.start_y) * ease;
                    if t >= 1.0 {
                        fish.mode = FishMode::Hidden;
                        fish.mode_time = 0.0;
                    }
                }
                FishMode::Hidden => {
                    fish.mode_time += delta;
                    fish.x = fish.target_x;
                    fish.y = fish.target_y;
                    // Let the fish shelter for a while instead of popping straight back out.
                    if fish.mode_time >= 4.0 + fish.phase.sin().abs() * 3.0 {
                        fish.mode = FishMode::Emerging;
                        fish.mode_time = 0.0;
                        fish.start_x = fish.target_x;
                        fish.start_y = fish.target_y;
                        // Each cavity has its own outward route into open water.
                        // The fish no longer has to cross the jaw or travel through bone.
                        let (out_x, out_y) = match fish.hide_spot % 3 {
                            0 => (-w * 0.16, -h * 0.075),
                            1 => (-w * 0.15, h * 0.035),
                            _ => (w * 0.15, -h * 0.105),
                        };
                        fish.exit_x = fish.target_x + out_x;
                        fish.exit_y = fish.target_y + out_y;
                        fish.direction = if out_x >= 0.0 { 1.0 } else { -1.0 };
                        fish.travel_duration = 4.8 + (fish.phase.cos().abs() * 1.7);
                    }
                }
                FishMode::Emerging => {
                    fish.mode_time += delta;
                    let t = (fish.mode_time / fish.travel_duration.max(0.1)).clamp(0.0, 1.0);
                    let ease = Self::smooth(t);
                    fish.x = fish.start_x + (fish.exit_x - fish.start_x) * ease;
                    fish.y = fish.start_y + (fish.exit_y - fish.start_y) * ease;
                    if t >= 1.0 {
                        fish.mode = FishMode::Cruising;
                        fish.mode_time = 0.0;
                        fish.direction = if fish.exit_x >= fish.target_x { 1.0 } else { -1.0 };
                        fish.start_x = fish.x;
                        fish.start_y = fish.y;
                        fish.speed = 1.35 + (fish.phase.cos().abs() * 0.75);
                        fish.next_hide = 12.0 + (fish.phase.cos().abs() * 10.0);
                        fish.hide_spot = (fish.hide_spot + 1) % 3;
                    }
                }
            }
        }
    }

    fn draw_fish_shape(
        frame: &mut Frame,
        fish: &Fish,
        opacity: f32,
        clip: Option<((f32, f32), (f32, f32))>,
        time: f32,
    ) {
        let x = fish.x.round() as i32;
        let y = fish.y.round() as i32;
        let s = fish.size;
        let direction = fish.direction;
        let darken = (1.0 - opacity.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        let color = Self::mix(fish.color, [2, 8, 15], darken);
        let pale = Self::mix(Self::mix(fish.color, [219, 231, 205], 0.48), [2, 8, 15], darken);
        let dark = Self::mix(Self::shade(fish.color, 0.62), [1, 5, 11], darken);

        let mut cells: Vec<(i32, i32, char, [u8; 3])> = Vec::with_capacity(6);
        if direction >= 0.0 {
            cells.push((x - (2.0 * s) as i32, y, '<', dark));
            cells.push((x - (1.0 * s) as i32, y, '(', color));
            cells.push((x, y, '=', pale));
            cells.push((x + (1.0 * s) as i32, y, '>', color));
        } else {
            cells.push((x + (2.0 * s) as i32, y, '>', dark));
            cells.push((x + (1.0 * s) as i32, y, ')', color));
            cells.push((x, y, '=', pale));
            cells.push((x - (1.0 * s) as i32, y, '<', color));
        }
        cells.push((x, y - 1, '.', pale));
        if (time * 9.0 + fish.phase).sin() > 0.0 {
            cells.push((x, y + 1, '\\', dark));
        }

        for (cx, cy, ch, c) in cells {
            if let Some((center, radius)) = clip {
                let nx = (cx as f32 - center.0) / radius.0.max(0.1);
                let ny = (cy as f32 - center.1) / radius.1.max(0.1);
                if nx * nx + ny * ny > 0.90 { continue; }
            }
            Self::put(frame, cx, cy, ch, c);
        }
    }

    // Normal swimmers sit behind the fossil. The bone therefore occludes them
    // naturally; the only portion drawn over the skull is what fits inside a void.
    fn draw_fish(&self, frame: &mut Frame) {
        for fish in &self.fish {
            if fish.mode == FishMode::Hidden { continue; }
            Self::draw_fish_shape(frame, fish, 1.0, None, self.time);
        }
    }

    // A swimmer becomes visible only as it enters a black opening. Its body is
    // clipped to the cavity from the start, then gradually darkens deeper inside.
    // On the way out it fades back in while still framed by the socket.
    fn draw_fish_in_openings(&self, frame: &mut Frame) {
        for fish in &self.fish {
            let (center, radius) = self.hole_for(fish.hide_spot);
            match fish.mode {
                FishMode::Diving => {
                    let t = fish.mode_time / fish.travel_duration.max(0.1);
                    let fade = 1.0 - Self::smooth((t - 0.68) / 0.32);
                    Self::draw_fish_shape(frame, fish, fade, Some((center, radius)), self.time);
                }
                FishMode::Emerging => {
                    let t = (fish.mode_time / fish.travel_duration.max(0.1)).clamp(0.0, 1.0);
                    if t <= 0.28 {
                        // First the head/body becomes visible inside the black socket.
                        let fade = 0.88 * (1.0 - Self::smooth(t / 0.28)) + 0.12;
                        Self::draw_fish_shape(frame, fish, fade, Some((center, radius)), self.time);
                    }
                    // Then the whole swimmer fades into the foreground as it clears the rim.
                    let emerge = Self::smooth((t - 0.10) / 0.48);
                    if emerge > 0.001 {
                        Self::draw_fish_shape(frame, fish, emerge, None, self.time);
                    }
                }
                _ => {}
            }
        }
    }

    // Irregular living crust grown directly onto the fossil surface. The
    // deterministic pattern avoids per-frame RNG and reads as moss, algae,
    // mineral staining and tiny attached organisms rather than random noise.
    fn draw_biofilm(&self, frame: &mut Frame, center: (f32, f32), radius: (f32, f32), seed: u32) {
        let rx = radius.0.max(1.0);
        let ry = radius.1.max(1.0);
        let min_x = (center.0 - rx).floor().max(0.0) as usize;
        let max_x = (center.0 + rx).ceil().min((self.width.saturating_sub(1)) as f32) as usize;
        let min_y = (center.1 - ry).floor().max(0.0) as usize;
        let max_y = (center.1 + ry).ceil().min((self.height.saturating_sub(1)) as f32) as usize;
        if min_x > max_x || min_y > max_y { return; }

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let nx = (x as f32 - center.0) / rx;
                let ny = (y as f32 - center.1) / ry;
                let d = nx * nx + ny * ny;
                if d > 1.0 { continue; }
                let hash = Self::hash(x, y, seed);
                let edge = (1.0 - d).clamp(0.0, 1.0);
                let chance = 28.0 + edge * 50.0;
                if (hash % 100) as f32 > chance { continue; }

                let (glyph, color) = match hash % 7 {
                    0 => ('o', [83, 119, 82]),       // tiny sponge / barnacle
                    1 => ('~', [61, 126, 105]),      // soft algae
                    2 => ('.', [104, 139, 91]),      // moss fleck
                    3 => (':', [55, 101, 79]),       // darker biofilm
                    4 => ('`', [127, 139, 91]),      // mineral-lichen edge
                    _ => ('.', [74, 120, 87]),
                };
                Self::put(frame, x as i32, y as i32, glyph, color);
            }
        }
    }

    fn draw_sea_fan(&self, frame: &mut Frame, x: f32, y: f32, scale: f32, phase: f32, color: [u8; 3]) {
        let sway = (self.time * 0.24 + phase).sin() * 0.7;
        let width = 5.0 * scale;
        let height = 8.0 * scale;
        let top = y - height;
        Self::line(frame, (x, y), (x + sway, top), '|', Self::shade(color, 0.78));
        for branch in 0..9 {
            let t = branch as f32 / 8.0;
            let spread = (t - 0.5) * width * 2.0;
            let branch_y = y - height * (0.28 + (1.0 - (t - 0.5).abs() * 1.25) * 0.60);
            let end = (x + sway + spread, branch_y - (0.8 + (1.0 - (t - 0.5).abs() * 2.0) * 1.6) * scale);
            Self::line(frame, (x + sway * 0.45, branch_y + 1.0), end, if branch % 2 == 0 { '/' } else { '\\' }, color);
            Self::put(frame, end.0.round() as i32, end.1.round() as i32, if branch % 3 == 0 { '*' } else { '.' }, Self::shade(color, 1.15));
            if branch % 2 == 0 {
                let mid = (x + sway + spread * 0.54, branch_y - 1.0 * scale);
                Self::line(frame, mid, (mid.0 + spread.signum() * 1.2 * scale, mid.1 - 1.7 * scale), '/', Self::shade(color, 0.88));
            }
        }
    }

    fn draw_sponge_cluster(&self, frame: &mut Frame, x: f32, y: f32, scale: f32, color: [u8; 3]) {
        for tube in 0..4 {
            let dx = (tube as f32 - 1.5) * 1.65 * scale;
            let height = (2.5 + ((tube * 7) % 4) as f32) * scale;
            let base = (x + dx, y);
            let top = (x + dx + (tube as f32 * 0.31).sin() * scale, y - height);
            Self::line(frame, base, top, '|', Self::shade(color, 0.78 + tube as f32 * 0.05));
            Self::put(frame, top.0.round() as i32, top.1.round() as i32, 'o', Self::shade(color, 1.20));
        }
    }

    fn draw_foreground_vegetation(&self, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        let floor = h * 0.86;

        // Dense edge kelp forests frame the fossil and sway at different rates.
        for i in 0..12 {
            let side = if i % 2 == 0 { 0.0 } else { 1.0 };
            let column = (i / 2) as f32;
            let x = if side == 0.0 {
                w * (0.018 + column * 0.025)
            } else {
                w * (0.982 - column * 0.025)
            };
            let length = h * (0.18 + (i % 4) as f32 * 0.045);
            let palette = [[43, 130, 107], [33, 105, 101], [66, 145, 106], [48, 119, 91]];
            self.draw_kelp(frame, x, floor, length, i as f32 * 1.19, palette[i % palette.len()], 2);
        }

        // Branching coral colonies climb over the crown, temples, cheeks and jaw.
        // They are placed around (never inside) the paired black skull openings.
        self.draw_coral(frame, w * 0.245, h * 0.365, 1.38, 0.3, [190, 106, 125]);
        self.draw_coral(frame, w * 0.755, h * 0.370, 1.30, 1.7, [155, 125, 188]);
        self.draw_coral(frame, w * 0.315, h * 0.535, 1.12, 2.4, [207, 143, 106]);
        self.draw_coral(frame, w * 0.690, h * 0.545, 1.18, 0.8, [181, 112, 143]);
        self.draw_coral(frame, w * 0.405, h * 0.735, 0.92, 3.0, [188, 144, 103]);
        self.draw_coral(frame, w * 0.615, h * 0.735, 1.02, 4.1, [136, 151, 185]);
        self.draw_coral(frame, w * 0.125, h * 0.825, 1.55, 1.1, [189, 113, 120]);
        self.draw_coral(frame, w * 0.865, h * 0.825, 1.62, 2.5, [182, 128, 104]);

        // Large sea fans add broad silhouettes, contrasting with the thin kelp.
        self.draw_sea_fan(frame, w * 0.13, floor + 1.0, 1.05, 0.2, [151, 113, 169]);
        self.draw_sea_fan(frame, w * 0.28, floor + 1.0, 0.78, 1.6, [177, 103, 133]);
        self.draw_sea_fan(frame, w * 0.72, floor + 1.0, 0.92, 2.8, [126, 150, 178]);
        self.draw_sea_fan(frame, w * 0.87, floor + 1.0, 1.12, 4.0, [177, 111, 130]);

        // Kelp and ribbon algae root in cracks across the brow and cheek plates.
        self.draw_kelp(frame, w * 0.285, h * 0.345, h * 0.15, 4.4, [48, 139, 105], 1);
        self.draw_kelp(frame, w * 0.720, h * 0.355, h * 0.13, 1.8, [55, 145, 112], 1);
        self.draw_kelp(frame, w * 0.285, h * 0.610, h * 0.12, 3.0, [42, 125, 101], 1);
        self.draw_kelp(frame, w * 0.730, h * 0.625, h * 0.12, 5.0, [48, 133, 102], 1);
        self.draw_kelp(frame, w * 0.455, h * 0.765, h * 0.085, 2.2, [53, 137, 104], 1);

        // Moss, algae and mineral corrosion spread in irregular patches over
        // exposed bone. The patches avoid the eye sockets, nasal holes and teeth.
        self.draw_biofilm(frame, (w * 0.285, h * 0.285), (w * 0.070, h * 0.030), 31);
        self.draw_biofilm(frame, (w * 0.705, h * 0.290), (w * 0.066, h * 0.028), 47);
        self.draw_biofilm(frame, (w * 0.265, h * 0.485), (w * 0.050, h * 0.052), 59);
        self.draw_biofilm(frame, (w * 0.735, h * 0.485), (w * 0.052, h * 0.048), 73);
        self.draw_biofilm(frame, (w * 0.315, h * 0.665), (w * 0.060, h * 0.030), 89);
        self.draw_biofilm(frame, (w * 0.685, h * 0.670), (w * 0.062, h * 0.030), 101);
        self.draw_biofilm(frame, (w * 0.425, h * 0.755), (w * 0.050, h * 0.022), 113);
        self.draw_biofilm(frame, (w * 0.585, h * 0.755), (w * 0.050, h * 0.022), 127);

        // Tube sponges and small encrusting colonies grow where the jaw meets sand.
        self.draw_sponge_cluster(frame, w * 0.205, floor + 1.0, 1.0, [188, 158, 105]);
        self.draw_sponge_cluster(frame, w * 0.785, floor + 1.0, 1.05, [176, 130, 105]);
        self.draw_sponge_cluster(frame, w * 0.520, floor + 1.0, 0.72, [143, 166, 125]);

        // Scattered barnacle clusters sit on ledges and old fractures.
        for i in 0..26 {
            let x = w * (0.19 + ((i * 17) % 63) as f32 / 100.0);
            let y = h * (0.29 + ((i * 11) % 48) as f32 / 100.0);
            let near_eye = ((x - w * 0.375) / (w * 0.052)).powi(2)
                + ((y - h * 0.402) / (h * 0.080)).powi(2) < 1.0;
            let far_eye = ((x - w * 0.642) / (w * 0.050)).powi(2)
                + ((y - h * 0.402) / (h * 0.077)).powi(2) < 1.0;
            let near_naris = ((x - w * 0.483) / (w * 0.025)).powi(2)
                + ((y - h * 0.598) / (h * 0.035)).powi(2) < 1.0;
            let far_naris = ((x - w * 0.566) / (w * 0.024)).powi(2)
                + ((y - h * 0.598) / (h * 0.034)).powi(2) < 1.0;
            let mouth = ((x - w * 0.520) / (w * 0.075)).powi(2)
                + ((y - h * 0.764) / (h * 0.047)).powi(2) < 1.0;
            let covers_opening = near_eye || far_eye || near_naris || far_naris || mouth;
            let hash = Self::hash(i * 13 + 7, i * 5 + 3, 151);
            if !covers_opening && hash % 3 == 0 {
                Self::put(frame, x.round() as i32, y.round() as i32, 'o', [112, 126, 101]);
            } else if !covers_opening && hash % 3 == 1 {
                Self::put(frame, x.round() as i32, y.round() as i32, '.', [143, 137, 105]);
            }
        }
    }

    fn rebuild_glows(&mut self) {
        self.glows.clear();
        let h = self.height as f32;
        let w = self.width as f32;
        let pulse = 0.72 + (self.time * 0.48).sin().abs() * 0.18;
        // Keep bloom in the open water, away from the sockets: their interiors
        // must stay genuinely dark so a fish entering them remains readable.
        self.glows.push(Glow {
            x: w * 0.13,
            y: h * 0.18,
            radius: (w * 0.055).max(2.5),
            color: [52, 163, 183],
            intensity: 0.12 * pulse,
        });
        self.glows.push(Glow {
            x: self.width as f32 * 0.79,
            y: self.height as f32 * 0.82,
            radius: (self.width as f32 * 0.10).max(3.0),
            color: [171, 89, 113],
            intensity: 0.12,
        });
    }
}

impl Animation for Paleoreef {
    fn handle_interaction(&mut self, input: Interaction) {
        self.cursor = input.cursor;
        if input.primary_pressed {
            if let Some([x, y]) = input.cursor {
                self.spook_center = Some([x, y]);
                self.spook_timer = 0.95;
                self.emit_cursor_bubbles(x, y);
            }
        }
        if input.secondary_pressed {
            if let Some([x, y]) = input.cursor {
                self.emit_cursor_bubbles(x, y);
            }
        }
    }

    fn resize(&mut self, width: usize, height: usize) {
        let new_width = width.max(1);
        let new_height = height.max(1);
        if self.width == new_width && self.height == new_height {
            return;
        }
        let old_w = self.width.max(1) as f32;
        let old_h = self.height.max(1) as f32;
        self.width = new_width;
        self.height = new_height;
        self.cursor = None;

        // Scale the swimmers with the viewport instead of leaving them
        // clustered in the original 80-column layout after a resize.
        let sx = self.width as f32 / old_w;
        let sy = self.height as f32 / old_h;
        let w = self.width as f32;
        let h = self.height as f32;
        for fish in &mut self.fish {
            fish.x = (fish.x * sx).clamp(-4.0, w + 4.0);
            fish.start_x *= sx;
            fish.target_x *= sx;
            fish.exit_x *= sx;
            fish.y = (fish.y * sy).clamp(1.0, (h - 2.0).max(1.0));
            fish.start_y = fish.y;
            fish.target_y *= sy;
            fish.exit_y *= sy;
        }
        self.rebuild_skull();
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.1);
        self.time += dt;
        self.spook_timer = (self.spook_timer - dt).max(0.0);
        if self.spook_timer <= 0.0 { self.spook_center = None; }
        self.update_cursor_bubbles(dt);
        let mut frame = vec![vec![None; self.width]; self.height];

        self.draw_background(&mut frame);
        self.draw_far_reef(&mut frame);
        self.draw_seabed(&mut frame);
        self.draw_cursor_bubbles(&mut frame);
        self.draw_kelp(
            &mut frame,
            self.width as f32 * 0.12,
            self.height as f32 * 0.84,
            self.height as f32 * 0.28,
            0.7,
            [35, 116, 105],
            1,
        );
        self.draw_kelp(
            &mut frame,
            self.width as f32 * 0.90,
            self.height as f32 * 0.85,
            self.height as f32 * 0.22,
            2.6,
            [42, 127, 105],
            1,
        );

        self.update_fish(delta.clamp(0.0, 0.1));
        self.draw_fish(&mut frame);
        self.draw_skull(&mut frame);
        self.draw_fish_in_openings(&mut frame);
        self.draw_foreground_vegetation(&mut frame);
        self.rebuild_glows();

        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
