use crate::engine::{Animation, Cell, Frame, Interaction};

#[cfg(not(target_os = "android"))]
#[path = "deluxe_gpu.rs"]
mod gpu;
#[cfg(not(target_os = "android"))]
use self::gpu::DeluxeGpu;

const LEVEL_ZERO_MAP: [u32; 24] = [
    16_777_215, 8_388_609, 8_388_609, 8_388_609,
    8_388_609, 8_388_609, 9_961_921, 8_782_273,
    8_782_273, 8_445_953, 8_445_953, 8_446_193,
    8_446_193, 8_391_921, 8_391_921, 8_617_985,
    8_618_041, 8_618_041, 8_392_193, 8_392_193,
    8_392_289, 8_388_609, 8_388_609, 16_777_215,
];

const CAMERA_X: f32 = 12.5;
const CAMERA_Y: f32 = 18.5;
const LEVEL_ZERO_HORIZON: f32 = 0.475;
const LEVEL_ZERO_FOV: f32 = 0.76;
const LEVEL_ZERO_YAW: f32 = 0.0;
const ASCII_SURFACE_RAMP: [char; 20] = [
    ' ', '.', ',', ':', ';', '!', '|', '/', '\\', '~',
    '-', '=', '+', '*', 'x', 'o', 'X', '%', '#', '@',
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum LevelZeroEventPhase {
    Normal,
    BlackoutToCorruption,
    Corrupted,
    BlackoutToNormal,
}

pub struct DeluxeScene {
    width: usize,
    height: usize,
    cell_aspect: f32,
    time: f32,
    scene: u32,
    flashlight_on: bool,
    flashlight_aim: [f32; 2],
    galaxy_paused: bool,
    level_zero_event_phase: LevelZeroEventPhase,
    level_zero_event_elapsed: f32,
    galaxy_cache: Frame,
    galaxy_cache_time: f32,
    #[cfg(not(target_os = "android"))]
    gpu: Option<DeluxeGpu>,
}

impl DeluxeScene {
    /// Scene 0 is Level 0; scene 1 is the Milky Way; scene 2 is Fairy Fountain.
    pub fn new(scene: u32) -> Self {
        let scene = scene.min(2);
        Self {
            width: 80,
            height: 40,
            cell_aspect: 0.66,
            time: 0.0,
            scene,
            flashlight_on: false,
            flashlight_aim: [0.0, 0.0],
            galaxy_paused: false,
            level_zero_event_phase: LevelZeroEventPhase::Normal,
            level_zero_event_elapsed: 0.0,
            galaxy_cache: Vec::new(),
            galaxy_cache_time: 0.0,
            #[cfg(not(target_os = "android"))]
            gpu: None,
        }
    }

    fn advance(&mut self, delta: f32) {
        let delta = delta.clamp(0.0, 0.05);

        // Keep the galaxy calm: its structure drifts slowly, and the pause
        // control freezes that motion without changing the camera.
        if self.scene != 1 || !self.galaxy_paused {
            self.time += delta;
        }

        // A right-click starts a half-second blackout before the corruption
        // appears or disappears. The visual state remains until another click.
        if self.scene == 0 {
            let next_phase = match self.level_zero_event_phase {
                LevelZeroEventPhase::BlackoutToCorruption => Some(LevelZeroEventPhase::Corrupted),
                LevelZeroEventPhase::BlackoutToNormal => Some(LevelZeroEventPhase::Normal),
                _ => None,
            };
            if let Some(next_phase) = next_phase {
                self.level_zero_event_elapsed += delta;
                if self.level_zero_event_elapsed >= 0.5 {
                    self.level_zero_event_elapsed = 0.0;
                    self.level_zero_event_phase = next_phase;
                }
            } else {
                self.level_zero_event_elapsed = 0.0;
            }
        }
    }

    fn level_zero_event_mode(&self) -> f32 {
        match self.level_zero_event_phase {
            LevelZeroEventPhase::Normal => 0.0,
            LevelZeroEventPhase::BlackoutToCorruption | LevelZeroEventPhase::BlackoutToNormal => 1.0,
            LevelZeroEventPhase::Corrupted => 2.0,
        }
    }

    fn fallback_frame(&self) -> Frame {
        let mut frame = vec![vec![None; self.width.max(1)]; self.height.max(1)];
        match self.scene {
            0 => self.fallback_level_zero(&mut frame),
            1 => self.fallback_galaxy(&mut frame),
            _ => self.fallback_fairy_fountain(&mut frame),
        }
        frame
    }

    /// The galaxy turns 0.02 radians a second, so the CPU renderer only needs
    /// to shade it 20 times a second; in between, the last frame is copied.
    fn galaxy_into(&mut self, frame: &mut Frame) {
        const REFRESH_SECONDS: f32 = 0.05;
        let stale = self.galaxy_cache.len() != self.height
            || self.galaxy_cache.first().map_or(0, Vec::len) != self.width
            || self.time - self.galaxy_cache_time >= REFRESH_SECONDS;
        if stale {
            let mut cache = std::mem::take(&mut self.galaxy_cache);
            cache.resize_with(self.height, Vec::new);
            for row in &mut cache {
                row.resize(self.width, None);
            }
            self.fallback_galaxy(&mut cache);
            self.galaxy_cache = cache;
            self.galaxy_cache_time = self.time;
        }
        frame.clone_from(&self.galaxy_cache);
    }

    #[inline]
    fn hash(x: usize, y: usize) -> u32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B9)
            ^ (y as u32).wrapping_mul(0x85EB_CA6B)
            ^ 0xC2B2_AE35;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^ (h >> 15)
    }

    #[inline]
    fn smooth(a: f32, b: f32, value: f32) -> f32 {
        let t = ((value - a) / (b - a).max(0.00001)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    #[inline]
    fn value_noise(x: f32, y: f32) -> f32 {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;
        let fx = x - x.floor();
        let fy = y - y.floor();
        let sx = fx * fx * (3.0 - 2.0 * fx);
        let sy = fy * fy * (3.0 - 2.0 * fy);
        let sample = |px: i32, py: i32| {
            Self::hash(px as u32 as usize, py as u32 as usize) as f32 / u32::MAX as f32
        };
        let a = sample(ix, iy);
        let b = sample(ix + 1, iy);
        let c = sample(ix, iy + 1);
        let d = sample(ix + 1, iy + 1);
        let top = a + (b - a) * sx;
        let bottom = c + (d - c) * sx;
        top + (bottom - top) * sy
    }

    #[inline]
    fn fbm(x: f32, y: f32) -> f32 {
        let a = Self::value_noise(x, y);
        let b = Self::value_noise(x * 2.03 + 17.2, y * 2.03 - 11.8);
        let c = Self::value_noise(x * 4.07 - 8.3, y * 4.07 + 21.4);
        let d = Self::value_noise(x * 8.13 + 4.7, y * 8.13 + 3.1);
        a * 0.46 + b * 0.27 + c * 0.17 + d * 0.10
    }

    #[inline]
    fn map_wall(x: i32, y: i32) -> bool {
        if !(0..24).contains(&x) || !(0..24).contains(&y) {
            return true;
        }
        LEVEL_ZERO_MAP[y as usize] & (1_u32 << x as u32) != 0
    }

    fn trace_level_zero(ray_x: f32, ray_y: f32) -> (f32, f32, bool, i32, i32) {
        let mut map_x = CAMERA_X.floor() as i32;
        let mut map_y = CAMERA_Y.floor() as i32;
        let delta_x = 1.0 / ray_x.abs().max(0.0001);
        let delta_y = 1.0 / ray_y.abs().max(0.0001);
        let step_x = if ray_x < 0.0 { -1 } else { 1 };
        let step_y = if ray_y < 0.0 { -1 } else { 1 };
        let mut side_x = if ray_x < 0.0 {
            (CAMERA_X - map_x as f32) * delta_x
        } else {
            (map_x as f32 + 1.0 - CAMERA_X) * delta_x
        };
        let mut side_y = if ray_y < 0.0 {
            (CAMERA_Y - map_y as f32) * delta_y
        } else {
            (map_y as f32 + 1.0 - CAMERA_Y) * delta_y
        };
        let mut side = false;

        for _ in 0..48 {
            if side_x < side_y {
                side_x += delta_x;
                map_x += step_x;
                side = false;
            } else {
                side_y += delta_y;
                map_y += step_y;
                side = true;
            }
            if Self::map_wall(map_x, map_y) {
                break;
            }
        }

        let distance = if side { side_y - delta_y } else { side_x - delta_x };
        let hit_x = CAMERA_X + ray_x * distance;
        let hit_y = CAMERA_Y + ray_y * distance;
        let mut u = if side {
            hit_x.rem_euclid(1.0)
        } else {
            hit_y.rem_euclid(1.0)
        };
        if (!side && ray_x > 0.0) || (side && ray_y < 0.0) {
            u = 1.0 - u;
        }
        (distance.max(0.05), u, side, map_x, map_y)
    }

    fn fallback_level_zero(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);

        if matches!(
            self.level_zero_event_phase,
            LevelZeroEventPhase::BlackoutToCorruption | LevelZeroEventPhase::BlackoutToNormal
        ) {
            for row in frame.iter_mut() {
                for cell in row {
                    *cell = Some(Cell { character: ' ', color: [0, 0, 0] });
                }
            }
            return;
        }

        let screen_aspect = (width as f32 * self.cell_aspect) / height.max(1) as f32;
        for y in 0..height {
            let v = (y as f32 + 0.5) / height.max(1) as f32;
            let screen_y = (v - LEVEL_ZERO_HORIZON) * 2.0;

            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let ray_angle = screen_x * LEVEL_ZERO_FOV + LEVEL_ZERO_YAW;
                let ray_x = ray_angle.sin();
                let ray_y = -ray_angle.cos();
                let (distance, wall_u, side, map_x, map_y) =
                    Self::trace_level_zero(ray_x, ray_y);
                let perpendicular = (distance * ray_angle.cos()).max(0.05);
                let wall_half = 0.94 / perpendicular;
                let wall_top = -wall_half;
                let wall_bottom = wall_half;
                let mut color: [f32; 3];
                let mut character;

                if screen_y >= wall_top && screen_y <= wall_bottom {
                    let wall_v = ((screen_y - wall_top) / (wall_bottom - wall_top).max(0.0001))
                        .clamp(0.0, 1.0);
                    // Continuous warm damask wallpaper; no empty cells or scattered speckles.
                    let wallpaper_u = wall_u * 3.6;
                    let wallpaper_v = wall_v * 4.2;
                    let cell_u = wallpaper_u.rem_euclid(1.0) - 0.5;
                    let cell_v = wallpaper_v.rem_euclid(1.0) - 0.5;
                    let motif_radius = (cell_u * 0.92 * cell_u * 0.92 + cell_v * cell_v).sqrt();
                    let motif_angle = cell_v.atan2(cell_u);
                    let petal_radius = 0.225 + 0.045 * (motif_angle * 4.0).cos();
                    let rosette = 1.0 - Self::smooth(0.012, 0.052, (motif_radius - petal_radius).abs());
                    let rosette_center = 1.0 - Self::smooth(0.050, 0.095, motif_radius);
                    let diamond = 1.0 - Self::smooth(
                        0.018,
                        0.060,
                        (cell_u.abs() + cell_v.abs() - 0.405).abs(),
                    );
                    let curling_vine = 1.0 - Self::smooth(
                        0.012,
                        0.040,
                        (cell_u - 0.105 * ((cell_v + 0.5) * std::f32::consts::TAU).sin()).abs(),
                    );
                    let side_leaf = 1.0 - Self::smooth(
                        0.06,
                        0.22,
                        (
                            (((cell_u.abs() - 0.29) / 0.105).powi(2)
                                + (cell_v / 0.25).powi(2))
                                .sqrt()
                                - 0.82
                        )
                            .abs(),
                    );
                    let ornament = rosette.max(rosette_center)
                        .max(diamond * 0.72)
                        .max(curling_vine * 0.72)
                        .max(side_leaf * 0.62)
                        .clamp(0.0, 1.0);
                    let paper_variation = Self::fbm(
                        wall_u * 2.3 + map_x as f32 * 0.17,
                        wall_v * 2.0 + map_y as f32 * 0.13,
                    );
                    let base = [0.92_f32, 0.82, 0.59];
                    let ink = [0.66_f32, 0.46, 0.22];
                    color = [
                        base[0] + (ink[0] - base[0]) * ornament * 0.68
                            + (paper_variation - 0.5) * 0.018,
                        base[1] + (ink[1] - base[1]) * ornament * 0.68
                            + (paper_variation - 0.5) * 0.014,
                        base[2] + (ink[2] - base[2]) * ornament * 0.68
                            + (paper_variation - 0.5) * 0.009,
                    ];
                    let wall_glyph = (3.0 + ornament * 10.0).round().clamp(3.0, 13.0) as usize;
                    character = ASCII_SURFACE_RAMP[wall_glyph];

                    if wall_v > 0.925 {
                        color = [0.70, 0.55, 0.31];
                        character = '-';
                    } else if wall_v < 0.055 {
                        color = [0.76, 0.64, 0.39];
                        character = '-';
                    }
                    if side {
                        color[0] *= 0.92;
                        color[1] *= 0.92;
                        color[2] *= 0.88;
                    }

                    let outlet_slot = (wall_u * 3.0).fract();
                    let outlet = map_x.wrapping_mul(13).wrapping_add(map_y * 7).rem_euclid(5) == 0
                        && (outlet_slot - 0.5).abs() < 0.055
                        && (wall_v - 0.80).abs() < 0.045;
                    if outlet {
                        color = [0.97, 0.88, 0.66];
                        character = '+';
                    }

                    let fog = Self::smooth(11.0, 23.0, perpendicular) * 0.24;
                    color[0] = color[0] * (1.0 - fog) + 0.78 * fog;
                    color[1] = color[1] * (1.0 - fog) + 0.70 * fog;
                    color[2] = color[2] * (1.0 - fog) + 0.52 * fog;
                    if self.level_zero_event_phase == LevelZeroEventPhase::Corrupted {
                        // The stain pattern is sampled in the wall's material coordinates.
                        // It therefore stays attached to the wallpaper instead of the display.
                        let wall_axis = if side { map_x as f32 } else { map_y as f32 };
                        let wall_u = (wall_axis + wall_u) * 3.6;
                        let wall_v = wall_v * 4.2;
                        let broad = Self::fbm(
                            wall_u * 1.1 + wall_v * 0.2,
                            wall_v * 2.3 + 3.7,
                        );
                        let fine = Self::fbm(
                            wall_u * 3.1 - 9.2,
                            wall_v * 5.7 + 12.4,
                        );
                        let pooled = Self::smooth(0.52, 0.68, broad + (fine - 0.5) * 0.25);
                        let tendril_wave = (wall_u * 8.5
                            + (wall_v * 6.0 + broad * 4.0).sin() * 2.1)
                            .sin()
                            .abs();
                        let tendrils = (1.0 - Self::smooth(0.04, 0.18, tendril_wave))
                            * Self::smooth(0.42, 0.62, broad);
                        let stain_hash = Self::hash(
                            (wall_u * 1.7).floor().max(0.0) as usize,
                            (wall_v * 2.5).floor().max(0.0) as usize,
                        );
                        let small_blotch =
                            if stain_hash % 23 == 0 && broad > 0.42 { 0.14 } else { 0.0 };
                        let corruption =
                            (pooled * 1.20 + tendrils * 0.72 + small_blotch).clamp(0.0, 0.98);
                        let edge = Self::smooth(0.22, 0.38, corruption)
                            * (1.0 - Self::smooth(0.62, 0.78, corruption));
                        let ink = [0.002_f32, 0.003, 0.004];
                        for channel in 0..3 {
                            color[channel] =
                                color[channel] * (1.0 - corruption * 0.99) + ink[channel] * corruption;
                        }
                        if corruption > 0.72 {
                            character = '@';
                        } else if corruption > 0.48 {
                            character = '#';
                        } else if edge > 0.16 {
                            character = '%';
                        }
                    }
                } else {
                    let plane_distance = (0.94 / screen_y.abs().max(0.015)).min(28.0);
                    let world_x = CAMERA_X + ray_x * plane_distance;
                    let world_y = CAMERA_Y + ray_y * plane_distance;
                    let tile_x = (world_x / 2.4).rem_euclid(1.0);
                    let tile_y = (world_y / 1.8).rem_euclid(1.0);

                    if screen_y > 0.0 {
                        // Carpet uses broad, quiet variation rather than pixel noise.
                        let broad = Self::fbm(world_x * 0.62, world_y * 0.62);
                        let weave = 0.5
                            + 0.5 * (world_x * 2.4 + (world_y * 1.25).sin() * 0.55).sin();
                        let variation = (broad - 0.5) * 0.028 + (weave - 0.5) * 0.022;
                        let stain = (broad - 0.70).max(0.0).powi(2) * 0.035;
                        color = [
                            0.62 + variation - stain,
                            0.46 + variation * 0.78 - stain * 0.76,
                            0.28 + variation * 0.48 - stain * 0.48,
                        ];
                        let carpet_glyph = (8.0 + weave * 3.0).round().clamp(8.0, 11.0) as usize;
                        character = ASCII_SURFACE_RAMP[carpet_glyph];
                    } else {
                        let tile_id = Self::hash(
                            (world_x / 2.4).floor().abs() as usize,
                            (world_y / 1.8).floor().abs() as usize,
                        );
                        let fixture_x = (tile_x - 0.5).abs();
                        let fixture_y = (tile_y - 0.5).abs();
                        let has_fixture = tile_id % 6 < 4;
                        let fixture = if has_fixture {
                            (1.0 - Self::smooth(0.15, 0.23, fixture_x))
                                * (1.0 - Self::smooth(0.25, 0.34, fixture_y))
                        } else {
                            0.0
                        };
                        // Every ceiling fixture retains its independent hard-cut flicker cycle.
                        let frequency_roll = (tile_id & 1023) as f32 / 1023.0;
                        let phase_roll = ((tile_id >> 10) & 65535) as f32 / 65535.0;
                        let flicker_frequency = 0.20 + frequency_roll * 0.55;
                        let flicker_position = self.time * flicker_frequency + phase_roll;
                        let flicker_cycle = flicker_position.floor().max(0.0) as usize;
                        let flicker_phase = flicker_position.fract();
                        let pulse_seed = Self::hash(tile_id as usize, flicker_cycle);
                        let pulse_roll = (pulse_seed & 65535) as f32 / 65535.0;
                        let blink_seconds = 0.055
                            + ((pulse_seed >> 16) & 255) as f32 / 255.0 * 0.075;
                        let hard_off = pulse_roll > 0.64
                            && flicker_phase < blink_seconds * flicker_frequency;
                        let flicker = if hard_off { 0.0 } else { 1.0 };

                        let panel_tone = 0.5 + 0.5 * (world_x * 0.65 + world_y * 0.35).sin();
                        let seam = tile_x.min(1.0 - tile_x).min(tile_y.min(1.0 - tile_y));
                        let seam = 1.0 - Self::smooth(0.012, 0.052, seam);
                        color = [
                            0.82 + (panel_tone - 0.5) * 0.018 - seam * 0.12,
                            0.78 + (panel_tone - 0.5) * 0.015 - seam * 0.11,
                            0.68 + (panel_tone - 0.5) * 0.012 - seam * 0.085,
                        ];
                        character = ASCII_SURFACE_RAMP[if seam > 0.78 {
                            12
                        } else if seam > 0.42 {
                            11
                        } else {
                            10
                        }];
                        if fixture > 0.1 {
                            if flicker > 0.5 {
                                color[0] = color[0] + (1.0 - color[0]) * fixture * 0.98;
                                color[1] = color[1] + (0.94 - color[1]) * fixture * 0.98;
                                color[2] = color[2] + (0.78 - color[2]) * fixture * 0.98;
                                character = if fixture > 0.68 { '*' } else { '+' };
                            } else {
                                character = ' ';
                            }
                        }
                    }

                    let fog = Self::smooth(10.0, 26.0, plane_distance) * 0.34;
                    color[0] = color[0] * (1.0 - fog * 0.28) + 0.69 * fog * 0.28;
                    color[1] = color[1] * (1.0 - fog * 0.28) + 0.64 * fog * 0.28;
                    color[2] = color[2] * (1.0 - fog * 0.28) + 0.53 * fog * 0.28;
                }

                // The torch is a proper screen-space aim ray. It only exists
                // while the mouse button is held; moving the mouse re-aims it.
                if self.flashlight_on {
                    // Match physical screen units on both axes so the light pool
                    // remains circular at any window aspect ratio.
                    let dx = (screen_x - self.flashlight_aim[0]) * screen_aspect.clamp(0.35, 3.0);
                    let dy = screen_y - self.flashlight_aim[1];
                    let radius = (dx * dx + dy * dy).sqrt();
                    let soft_pool = 1.0 - Self::smooth(0.14, 0.46, radius);
                    let bright_core = 1.0 - Self::smooth(0.015, 0.22, radius);
                    let beam = (soft_pool * 0.34 + bright_core * 0.72).clamp(0.0, 1.0);
                    color[0] = (color[0] + beam * 0.72).min(1.0);
                    color[1] = (color[1] + beam * 0.59).min(1.0);
                    color[2] = (color[2] + beam * 0.38).min(1.0);
                    if beam > 0.62 {
                        character = if beam > 0.88 { '@' } else { '+' };
                    }
                }

                let base_vignette =
                    (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.075).clamp(0.72, 1.0);
                let corruption_vignette =
                    if self.level_zero_event_phase == LevelZeroEventPhase::Corrupted {
                        let radius = ((screen_x * screen_aspect).powi(2) + screen_y.powi(2)).sqrt();
                        1.0 - Self::smooth(0.42, 1.58, radius) * 0.48
                    } else {
                        1.0
                    };
                let vignette = base_vignette * corruption_vignette;
                frame[y][x] = Some(Cell {
                    character,
                    color: [
                        (color[0] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[1] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[2] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                    ],
                });
            }
        }
    }


    fn fallback_fairy_fountain(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let aspect = (width as f32 * self.cell_aspect) / height.max(1) as f32;

        for y in 0..height {
            let v = (y as f32 + 0.5) / height.max(1) as f32;
            let screen_y = (v - 0.5) * 2.0;
            for x in 0..width {
                let u = (x as f32 + 0.5) / width.max(1) as f32;
                let screen_x = (u - 0.5) * 2.0;
                let physical_x = screen_x * aspect;
                let mut color = [0.20_f32, 0.49, 0.77];
                let mut glyph = 0_usize;

                // Clear blue sky, a handful of soft clouds and a warm sun.
                if v < 0.55 {
                    let sky_t = Self::smooth(0.0, 0.58, v);
                    color = [
                        0.18 + (0.58 - 0.18) * sky_t,
                        0.45 + (0.79 - 0.45) * sky_t,
                        0.76 + (0.91 - 0.76) * sky_t,
                    ];
                    let cloud_noise = Self::fbm(
                        u * 5.4 + self.time * 0.055
                            + (v * 15.0 + self.time * 0.22).sin() * 0.015,
                        v * 9.0 + 3.7,
                    );
                    let cloud_shape = Self::smooth(0.60, 0.79, cloud_noise)
                        * (1.0 - Self::smooth(0.22, 0.53, v))
                        * 0.72;
                    for channel in 0..3 {
                        color[channel] += ([0.96, 0.98, 1.0][channel] - color[channel])
                            * cloud_shape;
                    }
                    let sun_dist = ((u - 0.235) * aspect).hypot(v - 0.155);
                    let sun_halo = (-sun_dist * 6.0).exp() * 0.16;
                    for channel in 0..3 {
                        color[channel] += [0.28, 0.22, 0.10][channel] * sun_halo;
                    }
                    if sun_dist < 0.053 {
                        let edge = Self::smooth(0.039, 0.053, sun_dist);
                        color = [
                            1.0,
                            0.86 + edge * 0.11,
                            0.53 + edge * 0.26,
                        ];
                        glyph = if sun_dist < 0.025 { 19 } else { 18 };
                    } else if cloud_shape > 0.52 && cloud_noise > 0.75 {
                        glyph = if cloud_noise > 0.82 { 18 } else { 3 };
                    }
                }

                // Layered Hyrule-like mountain silhouettes and a distant green ridge.
                let peak_left = 0.075 * (-(u - 0.17).powi(2) / 0.012).exp();
                let peak_center = 0.125 * (-(u - 0.445).powi(2) / 0.010).exp();
                let peak_right = 0.085 * (-(u - 0.82).powi(2) / 0.016).exp();
                let ridge = 0.475 - peak_left.max(peak_center).max(peak_right)
                    + (u * 30.0).sin() * 0.007;
                if v >= ridge && v < 0.565 {
                    let depth = ((v - ridge) / (0.565 - ridge).max(0.001)).clamp(0.0, 1.0);
                    let rock_noise = Self::fbm(u * 18.0, v * 25.0);
                    color = [
                        0.33 + depth * 0.08 + (rock_noise - 0.5) * 0.07,
                        0.49 + depth * 0.02 + (rock_noise - 0.5) * 0.06,
                        0.62 + depth * 0.01 + (rock_noise - 0.5) * 0.05,
                    ];
                    if v < ridge + 0.012 && rock_noise > 0.47 {
                        color = [0.76, 0.84, 0.86];
                        glyph = if rock_noise > 0.67 { 12 } else { 10 };
                    } else {
                        glyph = if rock_noise > 0.73 { 3 } else { 0 };
                    }
                }

                // Open meadow with soft rolling hills and a sunlit foreground.
                if v >= 0.535 {
                    let ground_noise = Self::fbm(u * 10.0, v * 15.0 + self.time * 0.012);
                    let distance = ((v - 0.535) / 0.465).clamp(0.0, 1.0);
                    let meadow_breeze = (self.time * 1.15 + u * 13.0 + v * 3.8).sin();
                    let grass_light = (ground_noise - 0.5) * 0.13 + meadow_breeze * 0.012;
                    color = [
                        0.24 + distance * 0.09 + grass_light,
                        0.48 + distance * 0.14 + grass_light,
                        0.25 + distance * 0.04 + grass_light * 0.52,
                    ];
                    let hill_line = 0.545
                        + (u * 9.0).sin() * 0.012
                        + (u * 19.0 + 1.0).cos() * 0.005;
                    if v < hill_line + 0.045 {
                        color[0] += 0.025;
                        color[1] += 0.055;
                        color[2] += 0.020;
                    }
                    let ground_hash = Self::hash(x * 13 + 19, y * 17 + 41);
                    // Repeated blades break up the meadow into visible grass instead of
                    // leaving the whole field as a flat colour wash.
                    if v > 0.59 && ground_hash % 3 == 0 {
                        let blade = ground_hash % 4;
                        color = match blade {
                            0 => [0.37, 0.70, 0.31],
                            1 => [0.43, 0.73, 0.34],
                            2 => [0.29, 0.61, 0.27],
                            _ => [0.48, 0.75, 0.36],
                        };
                        let blade_wind = (self.time * 1.35 + u * 13.0 + v * 4.5).sin();
                        color[1] = (color[1] + blade_wind * 0.025).clamp(0.0, 1.0);
                        glyph = match blade {
                            0 => if blade_wind > 0.18 { 7 } else if blade_wind < -0.18 { 8 } else { 6 },
                            1 => if blade_wind > 0.0 { 7 } else { 6 },
                            2 => if blade_wind < 0.0 { 8 } else { 6 },
                            _ => if blade_wind > 0.55 { 7 } else if blade_wind < -0.55 { 8 } else { 5 },
                        };
                    }
                }

                // A winding pale-stone path leads toward the fountain.
                if v > 0.685 {
                    let depth = ((v - 0.685) / 0.315).clamp(0.0, 1.0);
                    let path_center = 0.525
                        + (depth * 4.0 + 0.55).sin() * 0.035
                        - depth * 0.022;
                    let path_half = 0.018 + depth * 0.145;
                    if (u - path_center).abs() < path_half {
                        let tile = Self::hash((u * 60.0) as usize, (depth * 22.0) as usize);
                        let seam = (u * 42.0 + depth * 18.0).fract();
                        color = if seam < 0.035 || tile % 11 == 0 {
                            [0.39, 0.40, 0.34]
                        } else {
                            [0.67, 0.62, 0.48]
                        };
                        glyph = if seam < 0.035 || tile % 4 == 0 { 10 } else { 2 };
                    }
                }

                // Broad circular stone dais beneath the flower and pool.
                let fountain_x = (u - 0.525) * aspect;
                let fountain_y = v - 0.59;
                let dais = ((fountain_x / 0.225).powi(2)
                    + ((fountain_y - 0.082) / 0.062).powi(2)).sqrt();
                if dais < 1.0 {
                    let ring = (dais - 0.83).abs();
                    color = if ring < 0.045 {
                        [0.72, 0.65, 0.48]
                    } else {
                        [0.48, 0.46, 0.36]
                    };
                    let stone_hash = Self::hash(x / 4 + 31, y / 3 + 17);
                    glyph = if ring < 0.045 { 10 } else if stone_hash % 4 == 0 { 2 } else { 10 };
                }

                // Ornate golden rear arch, its paired columns and round medallions.
                let arch_r = ((fountain_x / 0.118).powi(2)
                    + ((fountain_y + 0.018) / 0.155).powi(2)).sqrt();
                if fountain_y < 0.018 && (arch_r - 1.0).abs() < 0.052 {
                    color = [0.86, 0.62, 0.24];
                    glyph = if arch_r > 0.98 { 12 } else { 10 };
                }
                if fountain_y > -0.015 && fountain_y < 0.085
                    && (fountain_x.abs() - 0.112).abs() < 0.010
                {
                    color = [0.82, 0.59, 0.25];
                    glyph = if (y + x) % 4 == 0 { 12 } else { 6 };
                }
                for side in [-1.0_f32, 1.0] {
                    let medallion = ((fountain_x - side * 0.092) / 0.027).powi(2)
                        + ((fountain_y + 0.061) / 0.027).powi(2);
                    if (medallion - 1.0).abs() < 0.16 {
                        color = [0.92, 0.72, 0.36];
                        glyph = 15;
                    } else if medallion < 0.42 {
                        color = [0.62, 0.43, 0.22];
                        glyph = 12;
                    }
                }

                // Oversized pink flower petals surrounding the sacred basin.
                let petals = [
                    (0.0_f32, -0.075_f32, 0.060_f32, 0.108_f32),
                    (-0.083, -0.043, 0.080, 0.080),
                    (0.083, -0.043, 0.080, 0.080),
                    (-0.151, 0.012, 0.074, 0.068),
                    (0.151, 0.012, 0.074, 0.068),
                ];
                let petal_wind_x = fountain_x - (self.time * 0.82 + fountain_y * 7.0).sin() * 0.004;
                let mut petal_distance = 99.0_f32;
                for (px, py, rx, ry) in petals {
                    let distance = (((petal_wind_x - px) / rx).powi(2)
                        + ((fountain_y - py) / ry).powi(2)).sqrt();
                    petal_distance = petal_distance.min(distance);
                }
                if petal_distance < 1.0 {
                    let petal_noise = Self::fbm(petal_wind_x * 22.0, fountain_y * 28.0);
                    let edge = Self::smooth(0.72, 1.0, petal_distance);
                    let highlight = (petal_noise * 0.55 + (1.0 - edge) * 0.24).clamp(0.0, 1.0);
                    color = [
                        0.52 + highlight * 0.37,
                        0.18 + highlight * 0.40,
                        0.34 + highlight * 0.42,
                    ];
                    glyph = if petal_distance > 0.88 { 18 } else if petal_noise > 0.57 { 17 } else { 14 };
                }

                // A luminous turquoise pool with concentric ripples.
                let pool_d = ((fountain_x / 0.118).powi(2)
                    + ((fountain_y - 0.082) / 0.032).powi(2)).sqrt();
                if pool_d < 1.0 {
                    let ripple = (fountain_x * 45.0 + fountain_y * 31.0 - self.time * 0.55).sin();
                    if pool_d > 0.86 {
                        color = [0.78, 0.70, 0.50];
                        glyph = 10;
                    } else {
                        color = [
                            0.08 + (ripple * 0.5 + 0.5) * 0.08,
                            0.44 + (ripple * 0.5 + 0.5) * 0.26,
                            0.55 + (ripple * 0.5 + 0.5) * 0.22,
                        ];
                        glyph = if ripple > 0.0 { 11 } else { 9 };
                    }
                }

                // Tiny pastel mushrooms, wildflowers and two warm lanterns.
                for side in [-1.0_f32, 1.0] {
                    let mushroom_x = 0.525 + side * 0.155 / aspect;
                    let mushroom_y = 0.665;
                    let stem = ((u - mushroom_x) * aspect).abs() < 0.004
                        && v > mushroom_y - 0.018 && v < mushroom_y + 0.006;
                    let cap = (((u - mushroom_x) * aspect) / 0.018).powi(2)
                        + ((v - (mushroom_y - 0.020)) / 0.010).powi(2);
                    if stem {
                        color = [0.82, 0.79, 0.64];
                        glyph = 6;
                    } else if cap < 1.0 {
                        color = if side < 0.0 { [0.93, 0.64, 0.70] } else { [0.83, 0.80, 0.67] };
                        glyph = if cap < 0.4 { 15 } else { 12 };
                    }
                    let torch_x = 0.525 + side * 0.215 / aspect;
                    if (u - torch_x).abs() * aspect < 0.007 && v > 0.55 && v < 0.64 {
                        color = [0.57, 0.44, 0.25];
                        glyph = 6;
                    }
                    let torch_light = ((u - torch_x) * aspect).hypot(v - 0.555);
                    if torch_light < 0.014 {
                        color = [1.0, 0.83, 0.42];
                        glyph = 13;
                    }
                }

                // Fairies and motes drift slowly around the fountain.
                for fairy in 0..6 {
                    let angle = self.time * 0.22 + fairy as f32 * std::f32::consts::TAU / 6.0;
                    let fx = 0.525 + angle.cos() * 0.115 / aspect;
                    let fy = 0.535 + angle.sin() * 0.075;
                    let d = ((u - fx) * aspect).hypot(v - fy);
                    let glow = (-d * 125.0).exp();
                    if glow > 0.08 {
                        color[0] = (color[0] + glow * 0.58).min(1.0);
                        color[1] = (color[1] + glow * 0.49).min(1.0);
                        color[2] = (color[2] + glow * 0.28).min(1.0);
                        glyph = if d < 0.006 { 13 } else if d < 0.012 { 12 } else { 1 };
                    }
                }

                // Fine meadow flowers and shimmering particles, kept sparse.
                let flower_wind = (self.time * 0.92 + u * 11.0 + v * 3.0).sin();
                let flower_u = (u - self.time * 0.003 - flower_wind * 0.0015).rem_euclid(1.0);
                let field_hash = Self::hash(
                    (flower_u * width as f32) as usize * 19 + 7,
                    y * 11 + 53,
                );
                if v > 0.60 && glyph == 0 && field_hash % 83 == 0 {
                    let flower = field_hash % 5;
                    color = match flower {
                        0 => [0.98, 0.88, 0.66],
                        1 => [0.88, 0.68, 0.82],
                        2 => [0.70, 0.82, 0.91],
                        3 => [0.96, 0.93, 0.82],
                        _ => [0.89, 0.72, 0.53],
                    };
                    glyph = if field_hash % 2 == 0 { 13 } else { 12 };
                }

                // A restrained golden Triforce-like three-triangle emblem in the sky corner.
                let emblem_center = [aspect * 0.80, -0.79];
                let size = 0.043_f32;
                let p = [physical_x, screen_y];
                let top_a = [emblem_center[0], emblem_center[1] - size];
                let top_b = [emblem_center[0] - size, emblem_center[1] + size];
                let top_c = [emblem_center[0] + size, emblem_center[1] + size];
                let left_a = top_b;
                let left_b = [emblem_center[0] - size * 2.0, emblem_center[1] + size * 3.0];
                let left_c = [emblem_center[0], emblem_center[1] + size * 3.0];
                let right_a = top_c;
                let right_b = [emblem_center[0], emblem_center[1] + size * 3.0];
                let right_c = [emblem_center[0] + size * 2.0, emblem_center[1] + size * 3.0];
                let triangles = [
                    (top_a, top_b, top_c),
                    (left_a, left_b, left_c),
                    (right_a, right_b, right_c),
                ];
                let mut emblem_inside = false;
                let mut emblem_edge = 1.0_f32;
                for (a, b, c) in triangles {
                    let cross = |p1: [f32; 2], p2: [f32; 2], p3: [f32; 2]| {
                        (p2[0] - p1[0]) * (p3[1] - p1[1])
                            - (p2[1] - p1[1]) * (p3[0] - p1[0])
                    };
                    let d1 = cross(a, b, p);
                    let d2 = cross(b, c, p);
                    let d3 = cross(c, a, p);
                    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                    emblem_inside |= !(has_neg && has_pos);
                    let segment_distance = |start: [f32; 2], end: [f32; 2]| {
                        let dx = end[0] - start[0];
                        let dy = end[1] - start[1];
                        let length_sq = dx * dx + dy * dy;
                        let t = (((p[0] - start[0]) * dx + (p[1] - start[1]) * dy)
                            / length_sq.max(0.00001)).clamp(0.0, 1.0);
                        let qx = start[0] + dx * t;
                        let qy = start[1] + dy * t;
                        (p[0] - qx).hypot(p[1] - qy)
                    };
                    emblem_edge = emblem_edge
                        .min(segment_distance(a, b))
                        .min(segment_distance(b, c))
                        .min(segment_distance(c, a));
                }
                let sigil_pulse = (self.time * 0.58 - 1.05).sin().max(0.0).powi(10);
                let sigil_halo = (-emblem_edge * 42.0).exp() * sigil_pulse;
                if emblem_inside {
                    color = [
                        0.90 + sigil_pulse * 0.10,
                        0.68 + sigil_pulse * 0.21,
                        0.30 + sigil_pulse * 0.25,
                    ];
                    glyph = if emblem_edge < 0.008 { 19 } else { 18 };
                } else if emblem_edge < 0.0045 {
                    color = [0.97, 0.79, 0.43];
                    glyph = 12;
                } else if sigil_halo > 0.025 {
                    color[0] = (color[0] + 0.24 * sigil_halo).min(1.0);
                    color[1] = (color[1] + 0.15 * sigil_halo).min(1.0);
                    color[2] = (color[2] + 0.045 * sigil_halo).min(1.0);
                    glyph = if sigil_halo > 0.22 { 13 } else if sigil_halo > 0.08 { 3 } else { 1 };
                }

                // Keep the landscape visibly ASCII: sky stipple, rock marks, grass blades,
                // and small stone/water characters replace the old full-screen '#' fill.
                if glyph == 0 {
                    let texture_hash = Self::hash(x * 31 + 17, y * 23 + 29);
                    let roll = texture_hash % 100;
                    if pool_d < 1.0 {
                        glyph = if texture_hash & 1 == 0 { 9 } else { 11 };
                    } else if v < ridge && v < 0.55 {
                        glyph = if roll < 72 {
                            match texture_hash % 3 {
                                0 => 1,
                                1 => 2,
                                _ => 3,
                            }
                        } else {
                            1
                        };
                    } else if v < 0.565 {
                        glyph = if roll < 76 {
                            if texture_hash & 1 == 0 { 3 } else { 7 }
                        } else {
                            3
                        };
                    } else if v < 0.685 {
                        glyph = if roll < 82 {
                            match texture_hash % 4 {
                                0 => 6,
                                1 => 7,
                                2 => 8,
                                _ => 5,
                            }
                        } else {
                            1
                        };
                    } else {
                        glyph = if roll < 62 {
                            if texture_hash & 1 == 0 { 2 } else { 10 }
                        } else {
                            2
                        };
                    }
                }

                let vignette = (1.0
                    - (screen_x * screen_x + screen_y * screen_y) * 0.025)
                    .clamp(0.88, 1.0);
                frame[y][x] = Some(Cell {
                    character: ASCII_SURFACE_RAMP[glyph.min(19)],
                    color: [
                        (color[0] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[1] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[2] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                    ],
                });
            }
        }
    }

    fn fallback_galaxy(&self, frame: &mut Frame) {
        let height = frame.len();
        let width = frame.first().map_or(0, Vec::len);
        let aspect = (width as f32 * self.cell_aspect) / height.max(1) as f32;
        let rotation = self.time * 0.020;
        let (sn, cs) = rotation.sin_cos();

        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
        let rows_per_thread = height.div_ceil(threads).max(1);
        let shade_row = |y: usize, row: &mut Vec<Option<Cell>>| {
            let screen_y = ((y as f32 + 0.5) / height.max(1) as f32 - 0.5) * 2.0;
            for x in 0..width {
                let screen_x = ((x as f32 + 0.5) / width.max(1) as f32 - 0.5) * 2.0;
                let plane_x = screen_x * aspect / 1.58;
                let plane_y = screen_y / 1.08;
                let rx = plane_x * cs - plane_y * sn;
                let ry = plane_x * sn + plane_y * cs;
                let core_radius = (rx * rx + ry * ry).sqrt();
                let bar_x = rx * 0.94 + ry * 0.34;
                let bar_y = -rx * 0.34 + ry * 0.94;
                let bar = (-(bar_y / 0.040).powi(2)).exp()
                    * (-(bar_x.abs() / 0.24).powi(4)).exp()
                    * Self::smooth(0.02, 0.10, core_radius);
                let bulge = (-(core_radius / 0.19).powi(2)).exp();
                let nucleus = (-core_radius * 25.0).exp();
                let halo = (-core_radius * 1.42).exp()
                    * (1.0 - Self::smooth(0.96, 1.40, core_radius));

                let mut volume_light = [0.0_f32; 3];
                let mut transmittance = 1.0_f32;
                let mut total_dust = 0.0_f32;

                // CPU fallback uses six depth slices; the desktop GPU shader
                // uses eight. Both use the same noise-shaped volume and dust.
                for slice in 0..6 {
                    let depth = (slice as f32 + 0.5) / 6.0 * 1.32 - 0.66;
                    let px = rx + depth * 0.045;
                    let py = ry * 0.94 - depth * 0.075;
                    let radius = (px * px + py * py).sqrt();
                    let safe_radius = radius.max(0.016);
                    let angle = py.atan2(px);
                    let spiral_phase = 4.0 * angle - (safe_radius / 0.18).ln() * 13.2;
                    let wrapped_phase = spiral_phase.sin().atan2(spiral_phase.cos());
                    let arm_distance = wrapped_phase.abs() * radius * 0.25;
                    let arm_width = 0.022 + radius * 0.030;
                    let arm_core = (-(arm_distance / (arm_width * 0.68)).powi(2)).exp();
                    let arm_cloud = (-(arm_distance / (arm_width * 4.2)).powi(2)).exp();
                    let disk_edge = 1.0 - Self::smooth(1.02, 1.36, radius);
                    let disk_density = (-radius * 1.08).exp() * disk_edge;
                    let vertical_density = (-(depth / 0.52).powi(2)).exp();

                    let broad_noise = Self::value_noise(
                        px * 6.8 + 4.2,
                        py * 6.8 - 1.8,
                    );
                    let fine_noise = Self::value_noise(
                        px * 18.5 - 7.3,
                        py * 18.5 + 9.1,
                    );
                    let cloud_noise = broad_noise * 0.56 + fine_noise * 0.44;
                    let broad_cloud = Self::smooth(0.34, 0.77, cloud_noise);
                    let fine_wisps = (fine_noise - 0.58).max(0.0).powf(1.7);
                    let inter_arm_gas = Self::smooth(0.53, 0.86, broad_noise) * 0.20;
                    let irregularity = 0.88 + broad_noise * 0.20 + fine_noise * 0.10;

                    let dust_phase = spiral_phase + 0.34 + (broad_noise - 0.5) * 0.20;
                    let dust_wrapped = dust_phase.sin().atan2(dust_phase.cos());
                    let dust_distance = dust_wrapped.abs() * radius * 0.25;
                    let dust_lane = (-(dust_distance / (arm_width * 0.40)).powi(2)).exp()
                        * disk_density
                        * Self::smooth(0.11, 0.27, radius)
                        * (0.55 + fine_noise * 0.55);
                    let dust_pockets = Self::smooth(0.66, 0.91, fine_noise)
                        * arm_cloud * disk_density * 0.18;
                    let dust = (dust_lane * 0.62 + dust_pockets) * vertical_density;
                    total_dust += dust / 6.0;

                    let density_shape = (
                        arm_cloud * (0.88 + broad_cloud * 0.20)
                        + arm_core * (0.38 + fine_wisps * 0.24)
                        + broad_cloud * inter_arm_gas * 0.62
                        + fine_wisps * arm_cloud * 0.22
                    ) * disk_density * vertical_density * irregularity;
                    let opacity = 1.0 - (-density_shape * 0.31).exp();

                    // Blender's arms read as cold, granular starlight with a
                    // warmer inner disk, rather than saturated purple nebulae.
                    let cloud_mix = (broad_cloud * 0.68 + fine_wisps * 0.46).clamp(0.0, 1.0);
                    let outer_blue = [0.16, 0.25, 0.43];
                    let pale_starlight = [0.72, 0.78, 0.88];
                    let warm_inner = (1.0 - Self::smooth(0.10, 0.72, radius))
                        * broad_cloud * arm_cloud;
                    let hot_region = (fine_noise - 0.72).max(0.0).powf(2.1)
                        * arm_core * disk_density * vertical_density;
                    for channel in 0..3 {
                        let cloud = outer_blue[channel]
                            + (pale_starlight[channel] - outer_blue[channel]) * cloud_mix;
                        let warm = [0.96, 0.68, 0.39][channel];
                        let cloud = cloud + (warm - cloud) * warm_inner * 0.62;
                        let emission = cloud * (0.66 + broad_cloud * 0.56)
                            + [1.0, 0.66, 0.38][channel] * hot_region * 1.8;
                        volume_light[channel] += emission * opacity * transmittance * 2.45;
                    }
                    transmittance *= (-(density_shape * 0.105 + dust * 0.82)).exp();
                }

                let mut color = [
                    0.0008 + halo * 0.022 + volume_light[0] + bar * 0.34
                        + bulge * 0.78 + nucleus * 1.58,
                    0.0012 + halo * 0.038 + volume_light[1] + bar * 0.21
                        + bulge * 0.66 + nucleus * 1.38,
                    0.0040 + halo * 0.075 + volume_light[2] + bar * 0.13
                        + bulge * 0.52 + nucleus * 1.08,
                ];
                let dust_attenuation = 1.0 - (total_dust * 0.52).clamp(0.0, 0.55);
                for component in &mut color {
                    *component *= dust_attenuation;
                }

                let hash = Self::hash(x * 13 + 19, y * 17 + 41);
                let star_roll = (hash & 65_535) as f32 / 65_535.0;
                let star_phase = ((hash >> 9) & 1023) as f32 / 1023.0;
                let star_density = 0.0025
                    + bulge * 0.020
                    + halo * 0.0015
                    + (volume_light[0] + volume_light[1] + volume_light[2]).clamp(0.0, 2.0) * 0.0022;
                let mut character = ' ';
                if star_roll < star_density {
                    let twinkle = 0.94
                        + 0.06 * (self.time * (0.7 + star_phase * 1.7) + star_phase * 23.0).sin();
                    let temperature = ((hash >> 21) & 255) as f32 / 255.0;
                    let star_brightness = (0.34 + star_phase * 0.66) * twinkle;
                    color[0] += (0.68 + temperature * 0.32) * star_brightness * 0.92;
                    color[1] += (0.79 + (1.0 - temperature) * 0.05) * star_brightness * 0.92;
                    color[2] += (1.0 - temperature * 0.32) * star_brightness * 0.92;
                    character = if star_brightness > 0.94 {
                        '*'
                    } else if star_brightness > 0.72 {
                        '+'
                    } else {
                        '.'
                    };
                }

                for component in &mut color {
                    let lifted = component.max(0.0).powf(0.82);
                    *component = lifted / (1.0 + lifted * 0.28);
                }
                let brightness = color[0].max(color[1]).max(color[2]);
                if character == ' ' {
                    character = if brightness > 0.91 {
                        '@'
                    } else if brightness > 0.72 {
                        '#'
                    } else if brightness > 0.52 {
                        '*'
                    } else if brightness > 0.34 {
                        '+'
                    } else if brightness > 0.18 {
                        ':'
                    } else if volume_light[0] + volume_light[1] + volume_light[2] > 0.08 {
                        '.'
                    } else {
                        ' '
                    };
                }

                let vignette = (1.0 - (screen_x * screen_x + screen_y * screen_y) * 0.035)
                    .clamp(0.88, 1.0);
                row[x] = Some(Cell {
                    character,
                    color: [
                        (color[0] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[1] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                        (color[2] * vignette * 255.0).clamp(0.0, 255.0) as u8,
                    ],
                });
            }
        };

        std::thread::scope(|scope| {
            for (band, rows) in frame.chunks_mut(rows_per_thread).enumerate() {
                let shade_row = &shade_row;
                scope.spawn(move || {
                    for (offset, row) in rows.iter_mut().enumerate() {
                        shade_row(band * rows_per_thread + offset, row);
                    }
                });
            }
        });
    }

}

impl Animation for DeluxeScene {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn set_cell_aspect(&mut self, aspect: f32) {
        self.cell_aspect = aspect.clamp(0.25, 2.5);
    }

    fn cell_size_scale(&self) -> f32 {
        // A finer showcase grid for the fountain, with a modest density bump for Level 0.
        match self.scene {
            0 => 0.86,
            2 => 0.52,
            _ => 1.0,
        }
    }

    fn discard_catch_up_updates(&self) -> bool {
        true
    }

    fn update(&mut self, delta: f32) -> Frame {
        let mut frame = Vec::new();
        self.update_into(delta, &mut frame);
        frame
    }

    fn update_into(&mut self, delta: f32, frame: &mut Frame) {
        self.advance(delta);
        if self.scene == 1 {
            self.galaxy_into(frame);
        } else {
            *frame = self.fallback_frame();
        }
    }

    #[cfg(not(target_os = "android"))]
    fn update_with_gpu(
        &mut self,
        delta: f32,
        frame: &mut Frame,
        _render_state: &eframe::egui_wgpu::RenderState,
    ) -> bool {
        let gpu_is_new = self.gpu.is_none();
        if frame.len() != self.height || gpu_is_new {
            frame.resize_with(self.height, Vec::new);
        }
        for row in frame.iter_mut() {
            row.resize_with(self.width, || None);
            row.fill(None);
        }

        self.advance(delta);
        if gpu_is_new {
            self.gpu = Some(DeluxeGpu::new());
        }
        let level_zero_event_mode = self.level_zero_event_mode();
        self.gpu
            .as_mut()
            .expect("Deluxe GPU renderer was initialized")
            .update_frame(
                self.width,
                self.height,
                self.time,
                self.scene,
                level_zero_event_mode,
                self.flashlight_aim,
                self.flashlight_on,
                self.flashlight_on,
                self.flashlight_on,
                [0.0, 0.0],
                0.0,
                0.0,
                0.0,
            );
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
        if self.scene == 0 {
            // Left click remains the hold-to-use flashlight.
            self.flashlight_on = input.primary_down && input.cursor.is_some();
            if let Some(cursor) = input.cursor.filter(|_| self.flashlight_on) {
                let nx = (cursor[0] + 0.5) / self.width.max(1) as f32;
                let ny = (cursor[1] + 0.5) / self.height.max(1) as f32;
                self.flashlight_aim = [
                    (nx - 0.5) * 2.0,
                    (ny - LEVEL_ZERO_HORIZON) * 2.0,
                ];
            }

            // Right click toggles between normal and corrupted Backrooms.
            // Ignore extra clicks during the half-second transition.
            if input.secondary_pressed && input.cursor.is_some() {
                let next_phase = match self.level_zero_event_phase {
                    LevelZeroEventPhase::Normal => Some(LevelZeroEventPhase::BlackoutToCorruption),
                    LevelZeroEventPhase::Corrupted => Some(LevelZeroEventPhase::BlackoutToNormal),
                    _ => None,
                };
                if let Some(next_phase) = next_phase {
                    self.level_zero_event_phase = next_phase;
                    self.level_zero_event_elapsed = 0.0;
                }
            }
        } else if self.scene == 1 && input.primary_pressed {
            // The galaxy has exactly one interaction: pause or resume its slow
            // in-plane rotation. No pointer steering or secondary effects.
            self.galaxy_paused = !self.galaxy_paused;
        }
    }
}
