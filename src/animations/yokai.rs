use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

const RED: [u8; 3] = [151, 43, 58];
const RED_LIGHT: [u8; 3] = [204, 76, 82];
const WOOD_DARK: [u8; 3] = [62, 54, 51];
const GOLD: [u8; 3] = [226, 164, 91];
const GOLD_DIM: [u8; 3] = [145, 105, 69];
const SPIRIT: [u8; 3] = [106, 211, 218];
const SPIRIT_DIM: [u8; 3] = [62, 132, 148];
const PINK: [u8; 3] = [209, 119, 145];
const FOG: [u8; 3] = [81, 113, 124];
const LEAF: [u8; 3] = [48, 82, 72];
const LEAF_LIGHT: [u8; 3] = [75, 111, 87];
const NIGHT: [u8; 3] = [85, 100, 133];

#[derive(Clone, Copy)]
struct Drifter {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    phase: f32,
    kind: DriftKind,
}

#[derive(Clone, Copy)]
enum DriftKind {
    Spirit,
    Petal,
    Dust,
}

pub struct Yokai {
    width: usize,
    height: usize,
    time: f32,
    rng: rand::rngs::ThreadRng,
    drifters: Vec<Drifter>,
    glows: Vec<Glow>,
    yokai_timer: f32,
    yokai_lifetime: f32,
    yokai_duration: f32,
    yokai_x: f32,
    yokai_y: f32,
}

impl Yokai {
    pub fn new() -> Self {
        let mut this = Self {
            width: 0,
            height: 0,
            time: 0.0,
            rng: rand::rng(),
            drifters: Vec::new(),
            glows: Vec::new(),
            yokai_timer: 13.0,
            yokai_lifetime: 0.0,
            yokai_duration: 0.0,
            yokai_x: 0.0,
            yokai_y: 0.0,
        };
        this.rebuild_drifters();
        this
    }

    fn rebuild_drifters(&mut self) {
        self.drifters.clear();
        if self.width == 0 || self.height == 0 {
            return;
        }

        let w = self.width as f32;
        let h = self.height as f32;

        for _ in 0..18 {
            self.drifters.push(Drifter {
                x: self.rng.random_range(0.0..w),
                y: self.rng.random_range(h * 0.25..h),
                vx: self.rng.random_range(-1.3..1.3),
                vy: self.rng.random_range(-0.45..0.35),
                phase: self.rng.random_range(0.0..6.28),
                kind: DriftKind::Spirit,
            });
        }

        for _ in 0..22 {
            self.drifters.push(Drifter {
                x: self.rng.random_range(0.0..w),
                y: self.rng.random_range(0.0..h),
                vx: self.rng.random_range(-1.5..1.5),
                vy: self.rng.random_range(1.0..3.2),
                phase: self.rng.random_range(0.0..6.28),
                kind: DriftKind::Petal,
            });
        }

        for _ in 0..25 {
            self.drifters.push(Drifter {
                x: self.rng.random_range(0.0..w),
                y: self.rng.random_range(h * 0.2..h),
                vx: self.rng.random_range(-0.35..0.35),
                vy: self.rng.random_range(-0.25..0.25),
                phase: self.rng.random_range(0.0..6.28),
                kind: DriftKind::Dust,
            });
        }
    }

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

    fn text(frame: &mut Frame, x: i32, y: i32, value: &str, color: [u8; 3]) {
        for (i, character) in value.chars().enumerate() {
            Self::put(frame, x + i as i32, y, character, color);
        }
    }

    fn hline(frame: &mut Frame, x: i32, y: i32, length: i32, character: char, color: [u8; 3]) {
        for dx in 0..length.max(0) {
            Self::put(frame, x + dx, y, character, color);
        }
    }

    fn vline(frame: &mut Frame, x: i32, y: i32, length: i32, character: char, color: [u8; 3]) {
        for dy in 0..length.max(0) {
            Self::put(frame, x, y + dy, character, color);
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
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).max(1);
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = (x0 as f32 + dx as f32 * t).round() as i32;
            let y = (y0 as f32 + dy as f32 * t).round() as i32;
            Self::put(frame, x, y, character, color);
        }
    }

    fn add_glow(&mut self, x: f32, y: f32, radius: f32, color: [u8; 3], intensity: f32) {
        self.glows.push(Glow {
            x,
            y,
            radius,
            color,
            intensity,
        });
    }

    fn draw_sky(&mut self, frame: &mut Frame) {
        let w = self.width as i32;
        let h = self.height as i32;
        if w < 8 || h < 8 {
            return;
        }

        // A quiet moon hangs above the torii.
        let moon_x = (w as f32 * 0.82) as i32;
        let moon_y = (h as f32 * 0.16) as i32;
        Self::text(frame, moon_x - 2, moon_y - 1, " .--. ", NIGHT);
        Self::text(frame, moon_x - 2, moon_y, "(    )", NIGHT);
        Self::text(frame, moon_x - 2, moon_y + 1, " '--' ", NIGHT);

        for i in 0..22 {
            let x = ((i * 37 + 13) % w.max(1)) as i32;
            let y = ((i * 19 + 3) % ((h / 3).max(1))) as i32;
            let twinkle = (self.time * (0.7 + i as f32 * 0.025) + i as f32).sin();
            let character = if twinkle > 0.62 { '+' } else { '.' };
            let color = if twinkle > 0.62 { [133, 171, 183] } else { [63, 91, 112] };
            Self::put(frame, x, y, character, color);
        }
    }

    fn draw_pine(frame: &mut Frame, x: i32, base_y: i32, height: i32, lean: i32, bright: bool) {
        let foliage = if bright { LEAF_LIGHT } else { LEAF };
        let trunk_x = x + lean;
        let top = base_y - height;
        Self::vline(frame, trunk_x, top + 2, height.max(2), '|', WOOD_DARK);

        let tiers = (height / 3).max(2);
        for tier in 0..tiers {
            let y = top + tier * 2;
            let spread = ((tier + 1) * 2).min(height / 2 + 1);
            for dx in -spread..=spread {
                if (dx.abs() + tier) % 2 == 0 {
                    let ch = if dx == 0 { '^' } else if dx < 0 { '/' } else { '\\' };
                    Self::put(frame, trunk_x + dx, y + dx.abs() / 3, ch, foliage);
                }
            }
            if tier % 2 == 0 {
                Self::hline(frame, trunk_x - spread, y + 1, spread * 2 + 1, '_', foliage);
            }
        }
    }

    fn draw_bamboo(frame: &mut Frame, x: i32, base_y: i32, height: i32, sway: f32) {
        let sway_offset = sway.round() as i32;
        for stalk in 0..3 {
            let sx = x + stalk * 3 + sway_offset * (stalk - 1);
            let top = base_y - height + stalk * 2;
            Self::vline(frame, sx, top, height - stalk * 2, '|', [56, 103, 83]);
            for y in (top + 3..base_y).step_by(4) {
                Self::hline(frame, sx - 1, y, 3, '-', [69, 118, 91]);
            }
            for branch in 0..3 {
                let by = top + 3 + branch * 4;
                if by < base_y - 1 {
                    Self::line(frame, sx, by, sx - 3, by - 2, '/', LEAF_LIGHT);
                    Self::line(frame, sx, by + 1, sx + 3, by - 2, '\\', LEAF);
                }
            }
        }
    }

    fn draw_forest(&mut self, frame: &mut Frame) {
        let w = self.width as i32;
        let h = self.height as i32;
        let base = (h as f32 * 0.91) as i32;

        // Tall, staggered silhouettes frame the gate without closing the central view.
        let tree_specs = [
            (2, 0.78, 0.58, false),
            (7, 0.86, 0.48, true),
            (w - 3, 0.78, 0.58, false),
            (w - 8, 0.86, 0.48, true),
            (w / 6, 0.82, 0.36, false),
            (w * 5 / 6, 0.82, 0.36, false),
        ];
        for (x, base_scale, height_scale, bright) in tree_specs {
            let tree_base = (h as f32 * base_scale) as i32;
            let tree_height = (h as f32 * height_scale).max(5.0) as i32;
            if x >= 0 && x < w {
                Self::draw_pine(frame, x, tree_base.min(base), tree_height, 0, bright);
            }
        }

        // Dense bamboo clusters on both sides. Their slight sway is deliberately slow.
        let bamboo_height = (h as f32 * 0.43).max(6.0) as i32;
        let sway = (self.time * 0.55).sin() * 1.25;
        for offset in [0, 5, 10] {
            Self::draw_bamboo(frame, 1 + offset, base, bamboo_height - offset / 2, sway);
            Self::draw_bamboo(frame, w - 13 - offset, base, bamboo_height - offset / 2, -sway);
        }

        // A few thinner trunks and hanging branches sit behind the arch.
        for (x, top, lean) in [
            (w / 5, h / 4, -3),
            (w * 4 / 5, h / 4, 3),
            (w / 3, h / 3, -2),
            (w * 2 / 3, h / 3, 2),
        ] {
            Self::vline(frame, x, top, (base - top).max(1), '|', [43, 69, 66]);
            Self::line(frame, x, top + 5, x + lean * 2, top + 2, '/', [49, 79, 72]);
            Self::line(frame, x, top + 9, x - lean * 2, top + 5, '\\', [49, 79, 72]);
            Self::line(frame, x + lean, top + 7, x + lean * 3, top + 5, '-', LEAF);
        }

        // Small pools of cool light among the bamboo leaves.
        for (x, y, phase) in [
            (w as f32 * 0.10, h as f32 * 0.48, 0.0),
            (w as f32 * 0.17, h as f32 * 0.63, 1.7),
            (w as f32 * 0.90, h as f32 * 0.48, 2.8),
            (w as f32 * 0.83, h as f32 * 0.63, 4.1),
        ] {
            let pulse = 0.5 + 0.5 * (self.time * 1.1 + phase).sin();
            self.add_glow(x, y, 5.0 + pulse * 2.0, [91, 190, 174], 0.10 + pulse * 0.08);
        }
    }

    fn draw_torii(
        frame: &mut Frame,
        center_x: i32,
        base_y: i32,
        width: i32,
        height: i32,
    ) {
        let half = (width / 2).max(8);
        let top = base_y - height.max(10);
        let arch_depth = (height / 6).clamp(3, 6);
        let post_offset = ((half as f32) * 0.52).round() as i32;
        let red_shadow = [75, 27, 38];
        let red_side = [112, 34, 45];
        let red_highlight = [220, 91, 91];
        let cap = [43, 35, 40];
        let gold = [226, 174, 108];

        // The kasagi's centre sits lower while both ends sweep upward.
        // Drawing each column separately makes the curved silhouette visible
        // even at NEXUS's relatively low character-cell resolution.
        for dx in (-half - 7)..=(half + 7) {
            let x = center_x + dx;
            let u = (dx as f32 / (half + 7) as f32).abs().min(1.0);
            let curve = ((1.0 - u * u) * arch_depth as f32).round() as i32;
            let y = top + curve;

            Self::put(frame, x, y, '_', cap);
            Self::put(frame, x, y + 1, '=', red_shadow);
            Self::put(frame, x, y + 2, '=', red_highlight);
            Self::put(frame, x, y + 3, '=', RED);
            Self::put(frame, x, y + 4, '-', red_side);
        }

        // Lifted, projecting tips on both ends of the upper kasagi.
        Self::line(
            frame,
            center_x - half - 9,
            top - 1,
            center_x - half + 1,
            top + arch_depth + 1,
            '\\',
            cap,
        );
        Self::line(
            frame,
            center_x + half - 1,
            top + arch_depth + 1,
            center_x + half + 9,
            top - 1,
            '/',
            cap,
        );
        Self::line(
            frame,
            center_x - half - 8,
            top + 1,
            center_x - half + 2,
            top + arch_depth + 3,
            '\\',
            red_highlight,
        );
        Self::line(
            frame,
            center_x + half - 2,
            top + arch_depth + 3,
            center_x + half + 8,
            top + 1,
            '/',
            red_highlight,
        );

        // Thick pillars sit well inside the top beam, leaving long overhangs.
        let post_top = top + arch_depth + 4;
        for side in [-1, 1] {
            let upper_x = center_x + side * post_offset;
            let lower_x = upper_x + side * 2;

            for y in post_top..=base_y {
                let t = (y - post_top) as f32 / (base_y - post_top).max(1) as f32;
                let x = (upper_x as f32 + (lower_x - upper_x) as f32 * t).round() as i32;
                for thickness in -2..=2 {
                    let color = match thickness {
                        -2 => red_side,
                        -1 => red_highlight,
                        0 | 1 => RED,
                        _ => red_shadow,
                    };
                    Self::put(frame, x + thickness, y, '|', color);
                }
            }

            // Small brackets and carved collars at the pillar joints.
            Self::line(
                frame,
                upper_x,
                post_top + 1,
                upper_x - side * 5,
                post_top + 4,
                '/',
                gold,
            );
            Self::line(
                frame,
                upper_x,
                post_top + 1,
                upper_x + side * 4,
                post_top + 4,
                '\\',
                gold,
            );
            let collar_y = top + (height as f32 * 0.72) as i32;
            let collar_x = (upper_x as f32
                + (lower_x - upper_x) as f32
                    * ((collar_y - post_top) as f32 / (base_y - post_top).max(1) as f32))
                .round() as i32;
            Self::hline(frame, collar_x - 3, collar_y, 7, '=', red_highlight);
            Self::hline(frame, collar_x - 3, collar_y + 1, 7, '-', gold);
            Self::hline(frame, lower_x - 4, base_y + 1, 9, '_', [111, 112, 108]);
        }

        // The second tier is a separate, straight crossbeam much farther
        // down the opening, matching the two-stage silhouette in the photo.
        let lower_beam_y = top + (height as f32 * 0.54) as i32;
        let lower_half = post_offset + (half as f32 * 0.15) as i32;
        Self::hline(frame, center_x - lower_half, lower_beam_y, lower_half * 2 + 1, '-', cap);
        Self::hline(
            frame,
            center_x - lower_half,
            lower_beam_y + 1,
            lower_half * 2 + 1,
            '=',
            red_highlight,
        );
        Self::hline(
            frame,
            center_x - lower_half + 1,
            lower_beam_y + 2,
            lower_half * 2 - 1,
            '=',
            RED,
        );
        Self::hline(
            frame,
            center_x - lower_half + 2,
            lower_beam_y + 3,
            lower_half * 2 - 3,
            '-',
            red_shadow,
        );
        Self::hline(frame, center_x - 3, lower_beam_y + 2, 7, '#', gold);
    }

    fn draw_path(&self, frame: &mut Frame) {
        let w = self.width as i32;
        let h = self.height as i32;
        let cx = w / 2;
        let horizon = (h as f32 * 0.65) as i32;
        let bottom = h - 1;
        let half_bottom = (w as f32 * 0.39) as i32;

        // A clear stone path, narrow beneath the arch and broad in the foreground.
        Self::line(frame, cx - 2, horizon, cx - half_bottom, bottom, '/', [124, 112, 96]);
        Self::line(frame, cx + 2, horizon, cx + half_bottom, bottom, '\\', [124, 112, 96]);
        Self::line(frame, cx - 3, horizon + 1, cx - half_bottom + 2, bottom, '.', [65, 87, 91]);
        Self::line(frame, cx + 3, horizon + 1, cx + half_bottom - 2, bottom, '.', [65, 87, 91]);

        // Perspective stepping stones and fine gravel.
        for row in 0..8 {
            let t = (row + 1) as f32 / 9.0;
            let y = horizon + ((bottom - horizon) as f32 * t) as i32;
            let half = (2.0 + half_bottom as f32 * t * 0.36) as i32;
            let stone = if row % 2 == 0 { '=' } else { '-'};
            let color = if row % 2 == 0 { [126, 117, 105] } else { [91, 99, 99] };
            Self::hline(frame, cx - half, y, half * 2 + 1, stone, color);
            if row % 2 == 0 {
                Self::put(frame, cx - half - 2, y, '.', [92, 113, 109]);
                Self::put(frame, cx + half + 2, y, '.', [92, 113, 109]);
            }
        }
    }

    fn draw_light_rays(&mut self, frame: &mut Frame) {
        let w = self.width as i32;
        let h = self.height as i32;
        let cx = w / 2;
        let source_y = (h as f32 * 0.20) as i32;
        let ray_color = [83, 128, 139];

        // Slanted shafts of moonlight filter through the canopy behind the gate.
        for (index, spread) in [-1, 1, -2, 2].into_iter().enumerate() {
            let x0 = cx + spread * 2;
            let x1 = cx + spread * (w / 3).max(5);
            let y1 = (h as f32 * (0.53 + index as f32 * 0.025)) as i32;
            Self::line(frame, x0, source_y, x1, y1, '.', ray_color);
            self.add_glow(
                (x0 + x1) as f32 * 0.5,
                (source_y + y1) as f32 * 0.5,
                7.0,
                [86, 150, 164],
                0.075,
            );
        }

        // A soft halo around the gate and a trail of reflected light on the path.
        self.add_glow(cx as f32, (h as f32 * 0.34), (w as f32 * 0.19).max(8.0), [188, 94, 83], 0.16);
        self.add_glow(cx as f32, (h as f32 * 0.67), (w as f32 * 0.12).max(6.0), [100, 177, 185], 0.14);
        for i in 0..5 {
            let t = i as f32 / 5.0;
            let y = h as f32 * (0.70 + t * 0.25);
            let radius = 2.6 + t * 3.5;
            let intensity = 0.11 + 0.04 * (self.time * 1.3 + i as f32).sin().abs();
            self.add_glow(cx as f32, y, radius, [100, 177, 185], intensity);
        }
    }

    fn draw_lantern(&mut self, frame: &mut Frame, x: i32, y: i32, phase: f32) {
        let flicker = 0.88 + 0.12 * (self.time * 5.0 + phase).sin();
        let warm = [
            (GOLD[0] as f32 * flicker) as u8,
            (GOLD[1] as f32 * flicker) as u8,
            (GOLD[2] as f32 * flicker) as u8,
        ];
        Self::text(frame, x - 2, y - 2, ".-.-.", GOLD_DIM);
        Self::text(frame, x - 2, y - 1, "|***|", warm);
        Self::text(frame, x - 2, y, "'---'", GOLD_DIM);
        Self::vline(frame, x, y + 1, 3, '|', WOOD_DARK);
        Self::hline(frame, x - 2, y + 4, 5, '_', WOOD_DARK);
        self.add_glow(x as f32, y as f32 - 1.0, 4.5, GOLD, 0.34 * flicker);
    }

    fn draw_yokai(&mut self, frame: &mut Frame) {
        if self.yokai_lifetime <= 0.0 || self.yokai_duration <= 0.0 {
            return;
        }

        // Smooth fade-in, brief presence, then smooth fade-out.
        let elapsed = self.yokai_duration - self.yokai_lifetime;
        let fade_in = (elapsed / 1.25).clamp(0.0, 1.0);
        let fade_out = (self.yokai_lifetime / 1.35).clamp(0.0, 1.0);
        let smooth = |v: f32| v * v * (3.0 - 2.0 * v);
        let visibility = smooth(fade_in.min(fade_out));
        if visibility < 0.025 {
            return;
        }

        let float_y = (self.time * 1.1).sin() * 0.65;
        let x = self.yokai_x.round() as i32;
        let y = (self.yokai_y + float_y).round() as i32;
        let mix = |dark: u8, light: u8| {
            (dark as f32 + (light as f32 - dark as f32) * visibility).round() as u8
        };
        let shade = [mix(48, 226), mix(59, 234), mix(76, 246)];
        let highlight = [mix(78, 249), mix(94, 251), mix(112, 255)];
        let eye = [mix(93, 220), mix(156, 245), mix(170, 255)];

        // As it materialises, only the brightest fragments appear first.
        if visibility < 0.22 {
            Self::put(frame, x - 3, y - 2, '.', highlight);
            Self::put(frame, x + 3, y - 2, '.', highlight);
            Self::put(frame, x, y, ':', shade);
        } else {
            Self::text(frame, x - 5, y - 4, "  /^^\\  ", shade);
            Self::text(frame, x - 5, y - 3, " /    \\ ", shade);
            Self::text(frame, x - 6, y - 2, "(  o  o  )", shade);
            Self::text(frame, x - 5, y - 1, " \\ .--. / ", shade);
            Self::text(frame, x - 4, y, " /|    |\\ ", shade);
            Self::text(frame, x - 4, y + 1, "/_|    |_\\", shade);
            Self::put(frame, x - 2, y - 2, 'o', eye);
            Self::put(frame, x + 2, y - 2, 'o', eye);
            if visibility > 0.55 {
                Self::put(frame, x - 6, y - 1, '.', highlight);
                Self::put(frame, x + 6, y - 1, '.', highlight);
                Self::put(frame, x, y + 2, ':', highlight);
            }
        }

        self.add_glow(x as f32, y as f32 - 1.0, 5.5, [194, 221, 239], 0.22 * visibility);
    }

    fn draw_fog(&self, frame: &mut Frame) {
        let w = self.width as i32;
        let h = self.height as i32;
        for (layer, base_y, amplitude, speed) in [
            (0, (h as f32 * 0.56) as i32, 2.0, 0.24),
            (1, (h as f32 * 0.71) as i32, 2.5, -0.18),
            (2, (h as f32 * 0.86) as i32, 1.5, 0.13),
        ] {
            let drift = self.time * speed + layer as f32 * 2.1;
            for x in 0..w {
                let wave = ((x as f32 * 0.19 + drift).sin() * amplitude).round() as i32;
                let y = base_y + wave;
                if (x + (self.time as i32 * (layer + 1))) % 7 == 0 {
                    Self::put(frame, x, y, '~', FOG);
                } else if (x * 3 + layer * 11) % 13 == 0 {
                    Self::put(frame, x, y + 1, '.', [61, 91, 103]);
                }
            }
        }
    }

    fn update_drifters(&mut self, delta: f32, frame: &mut Frame) {
        let w = self.width as f32;
        let h = self.height as f32;
        for index in 0..self.drifters.len() {
            let mut p = self.drifters[index];
            p.phase += delta * (0.7 + index as f32 * 0.013);
            p.x += (p.vx + p.phase.sin() * 0.35) * delta;
            p.y += p.vy * delta;

            if p.x < -2.0 { p.x = w + 1.0; }
            if p.x > w + 1.0 { p.x = -1.0; }
            if p.y < -2.0 { p.y = h + 1.0; }
            if p.y > h + 1.0 {
                p.y = -1.0;
                p.x = self.rng.random_range(0.0..w.max(1.0));
            }

            let x = p.x.round() as i32;
            let y = p.y.round() as i32;
            match p.kind {
                DriftKind::Spirit => {
                    let pulse = (p.phase * 1.7).sin();
                    let (ch, color) = if pulse > 0.72 {
                        ('+', SPIRIT)
                    } else if pulse < -0.35 {
                        ('.', SPIRIT_DIM)
                    } else {
                        ('o', [80, 174, 183])
                    };
                    Self::put(frame, x, y, ch, color);
                    if index % 4 == 0 && pulse > 0.25 {
                        self.add_glow(p.x, p.y, 3.2, SPIRIT, 0.12);
                    }
                }
                DriftKind::Petal => {
                    let ch = if p.phase.sin() > 0.0 { ',' } else { '.' };
                    Self::put(frame, x, y, ch, PINK);
                }
                DriftKind::Dust => {
                    if (p.phase * 2.0).sin() > 0.7 {
                        Self::put(frame, x, y, '.', [103, 132, 127]);
                    }
                }
            }
            self.drifters[index] = p;
        }
    }

    fn compose(&mut self) -> Frame {
        let mut frame = vec![vec![None; self.width]; self.height];
        self.glows.clear();

        if self.width < 12 || self.height < 10 {
            return frame;
        }

        let w = self.width as i32;
        let h = self.height as i32;
        let cx = w / 2;

        self.draw_sky(&mut frame);
        self.draw_forest(&mut frame);
        self.draw_path(&mut frame);
        self.draw_light_rays(&mut frame);
        self.draw_fog(&mut frame);

        // One large, detailed torii gate is the sole architectural focal point.
        let gate_base = (h as f32 * 0.72) as i32;
        let gate_width = (w as f32 * 0.82).max(16.0) as i32;
        let gate_height = (h as f32 * 0.48).max(8.0) as i32;
        Self::draw_torii(&mut frame, cx, gate_base, gate_width, gate_height);

        // Two low lanterns mark the entrance without becoming another focal structure.
        let lantern_y = (h as f32 * 0.75) as i32;
        self.draw_lantern(&mut frame, (w as f32 * 0.16) as i32, lantern_y, 0.7);
        self.draw_lantern(&mut frame, (w as f32 * 0.84) as i32, lantern_y, 2.9);

        // Occasional pale apparition between the trees, never in the middle of the path.
        self.draw_yokai(&mut frame);

        frame
    }
}

impl Animation for Yokai {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.rebuild_drifters();
        self.yokai_lifetime = 0.0;
        self.yokai_duration = 0.0;
        self.yokai_timer = 10.0;
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.05);
        self.time += dt;

        if self.yokai_lifetime > 0.0 {
            self.yokai_lifetime -= dt;
        } else {
            self.yokai_timer -= dt;
            if self.yokai_timer <= 0.0 && self.width > 24 {
                let left_side = self.rng.random_bool(0.5);
                let side_x = if left_side {
                    self.rng.random_range(0.13..0.29)
                } else {
                    self.rng.random_range(0.71..0.87)
                };
                self.yokai_x = self.width as f32 * side_x;
                self.yokai_y = self.rng.random_range(
                    self.height as f32 * 0.43..self.height as f32 * 0.60,
                );
                self.yokai_duration = self.rng.random_range(5.0..6.2);
                self.yokai_lifetime = self.yokai_duration;
                self.yokai_timer = self.rng.random_range(15.0..25.0);
            }
        }

        let mut frame = self.compose();
        self.update_drifters(dt, &mut frame);
        frame
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
    }
}
