use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow};

const WHITE: [u8; 3] = [246, 246, 247];

pub struct TrainStation {
    width: usize,
    height: usize,
    time: f32,
    rng: rand::rngs::ThreadRng,
    glows: Vec<Glow>,

    // Two independent services on parallel tracks, travelling in opposite directions.
    next_far_train_in: f32,
    far_train_x: Option<f32>,
    far_train_speed: f32,
    far_train_length: f32,
    far_lag_rollbacks_left: u8,
    far_lag_distance_left: f32,
    far_lag_pause: f32,

    next_near_train_in: f32,
    near_train_right_x: Option<f32>,
    near_train_speed: f32,
    near_train_length: f32,
    near_lag_rollbacks_left: u8,
    near_lag_distance_left: f32,
    near_lag_pause: f32,
}

impl TrainStation {
    pub fn new() -> Self {
        let mut rng = rand::rng();

        // Stagger the first arrivals so the station has time to breathe.
        let next_far_train_in = rng.random_range(5.5..9.0);
        let next_near_train_in = rng.random_range(10.0..16.0);

        Self {
            width: 120,
            height: 48,
            time: 0.0,
            rng,
            glows: Vec::new(),

            next_far_train_in,
            far_train_x: None,
            far_train_speed: 3.15,
            far_train_length: 1.22,
            far_lag_rollbacks_left: 0,
            far_lag_distance_left: 0.0,
            far_lag_pause: 0.0,

            next_near_train_in,
            near_train_right_x: None,
            near_train_speed: 3.05,
            near_train_length: 1.34,
            near_lag_rollbacks_left: 0,
            near_lag_distance_left: 0.0,
            near_lag_pause: 0.0,
        }
    }

    fn render(&mut self) -> Frame {
        let mut c = Canvas::new(self.width, self.height);
        let t = self.time;

        self.draw_atmosphere(&mut c, t);
        self.draw_station_building(&mut c, t);
        self.draw_canopy(&mut c, t);
        self.draw_platform(&mut c, t);
        self.draw_track_bed(&mut c);
        self.draw_overhead_lines(&mut c, t);
        self.draw_distant_platform_details(&mut c);

        // Far railway: a longer commuter train rushes from left to right.
        if let Some(x) = self.far_train_x {
            self.draw_train(
                &mut c,
                x,
                self.far_train_length,
                1.0,
                0.674,
                0.846,
                [197, 197, 201],
                [115, 115, 121],
            );
        }

        // Near railway: a slightly larger train passes in the opposite direction.
        if let Some(right_x) = self.near_train_right_x {
            self.draw_train(
                &mut c,
                right_x - self.near_train_length,
                self.near_train_length,
                -1.0,
                0.808,
                0.984,
                [181, 181, 186],
                [91, 91, 98],
            );
        }

        self.update_glows();
        c.frame
    }

    fn draw_atmosphere(&self, c: &mut Canvas, t: f32) {
        // Soft overcast sky: a quiet, pale grayscale field with a little paper-like grain.
        // Filling it with light shade glyphs keeps the whole scene monochrome instead of
        // letting the application's dark background dominate the open sky.
        for y in 0..self.height {
            let p = y as f32 / self.height.max(1) as f32;
            let shade = (226.0 - p * 34.0 + (t * 0.12).sin() * 1.4) as u8;
            for x in 0..self.width {
                c.put(x as i32, y as i32, '░', gray(shade));
            }
        }

        // A pale distant skyline almost dissolves into the mist.
        let skyline = [
            (0.00, 0.405, 0.10), (0.09, 0.365, 0.13), (0.20, 0.392, 0.08),
            (0.31, 0.345, 0.15), (0.46, 0.388, 0.09), (0.58, 0.354, 0.13),
            (0.72, 0.390, 0.09), (0.83, 0.350, 0.15), (0.96, 0.386, 0.11),
        ];
        for (x, y, h) in skyline {
            c.rect_n(x, y, 0.075, h, '░', [204, 204, 207]);
            c.line_n(x + 0.012, y + 0.025, x + 0.062, y + 0.025, '-', [218, 218, 220]);
        }

        // Distant catenary poles and wires fade toward the vanishing point.
        for i in 0..5 {
            let x = 0.06 + i as f32 * 0.22;
            let top = 0.285 + i as f32 * 0.018;
            let bottom = 0.705 + i as f32 * 0.018;
            let shade = 126_u8.saturating_add((i * 8) as u8);
            c.line_n(x, top, x, bottom, '|', gray(shade));
            c.line_n(x - 0.025, top + 0.035, x + 0.035, top + 0.035, '-', gray(shade));
            c.line_n(x - 0.015, top + 0.035, x - 0.030, top + 0.060, '/', gray(shade));
            c.line_n(x + 0.025, top + 0.035, x + 0.040, top + 0.060, '\\', gray(shade));
        }
        c.line_n(0.00, 0.315, 1.00, 0.390, '-', [145, 145, 149]);
        c.line_n(0.00, 0.337, 1.00, 0.410, '-', [171, 171, 175]);
    }

    fn draw_station_building(&self, c: &mut Canvas, t: f32) {
        // Back wall and glass panels.
        c.polygon_n(
            &[(0.0, 0.265), (1.0, 0.315), (1.0, 0.635), (0.0, 0.610)],
            '▒',
            [125, 125, 130],
        );
        c.line_n(0.0, 0.270, 1.0, 0.320, '-', [218, 218, 221]);
        c.line_n(0.0, 0.610, 1.0, 0.635, '_', [75, 75, 80]);

        // Repeating tall windows with dark mullions.
        for i in 0..9 {
            let x = 0.025 + i as f32 * 0.108;
            let top = 0.352 + x * 0.045;
            let bottom = 0.570 + x * 0.040;
            c.polygon_n(
                &[
                    (x, top), (x + 0.082, top + 0.004),
                    (x + 0.082, bottom), (x, bottom - 0.002),
                ],
                '░',
                if i % 2 == 0 { [178, 178, 183] } else { [190, 190, 194] },
            );
            c.line_n(x, top, x, bottom, '|', [78, 78, 83]);
            c.line_n(x + 0.082, top + 0.004, x + 0.082, bottom, '|', [83, 83, 88]);
            c.line_n(x + 0.040, top + 0.002, x + 0.040, bottom, '|', [105, 105, 110]);
            c.line_n(x, top + (bottom - top) * 0.53, x + 0.082, top + (bottom - top) * 0.53, '-', [111, 111, 116]);
        }

        // A compact station-name panel anchors the facade without the stray EXIT label.
        c.rect_n(0.425, 0.366, 0.145, 0.032, '▓', [47, 47, 52]);
        c.rect_n(0.431, 0.371, 0.133, 0.021, '░', [198, 198, 202]);
        c.text_n(0.457, 0.375, "STATION", [50, 50, 55]);

        // A sheltered entrance, recessed into the wall.
        c.rect_n(0.425, 0.405, 0.145, 0.205, '▓', [49, 49, 53]);
        c.rect_n(0.438, 0.418, 0.119, 0.176, '░', [159, 159, 164]);
        c.line_n(0.497, 0.420, 0.497, 0.594, '|', [70, 70, 75]);
        c.put_n(0.545, 0.510, 'o', [235, 235, 237]);
        c.line_n(0.445, 0.580, 0.550, 0.580, '-', [208, 208, 212]);
        c.put_n(0.456, 0.435, '|', [213, 213, 216]);
        c.put_n(0.538, 0.435, '|', [213, 213, 216]);

        // A small station clock with gently moving hands.
        c.text_n(0.835, 0.330, "(     )", [57, 57, 62]);
        c.text_n(0.846, 0.337, "  .", [238, 238, 240]);
        c.line_n(0.865, 0.364, 0.865 + (t * 0.08).sin() * 0.012, 0.348, '|', WHITE);
        c.line_n(0.865, 0.364, 0.881, 0.369, '-', WHITE);
        c.put_n(0.865, 0.364, '•', WHITE);

        // Timetable board: mostly graphic marks so it reads at different resolutions.
        c.rect_n(0.645, 0.390, 0.150, 0.112, '▓', [43, 43, 47]);
        c.rect_n(0.653, 0.399, 0.134, 0.094, '░', [184, 184, 188]);
        c.text_n(0.661, 0.414, "DEPARTURES", [47, 47, 51]);
        c.line_n(0.661, 0.442, 0.776, 0.442, '-', [83, 83, 88]);
        c.text_n(0.661, 0.454, "07:42  ----", [57, 57, 62]);
        c.text_n(0.661, 0.472, "08:06  ----", [57, 57, 62]);

        // Subtle reflected light on the glass.
        let glint = (t * 0.34).sin() * 0.5 + 0.5;
        c.line_n(0.07 + glint * 0.22, 0.395, 0.11 + glint * 0.22, 0.555, '-', [222, 222, 224]);
    }

    fn draw_canopy(&self, c: &mut Canvas, t: f32) {
        // Broad station canopy overhead with a layered metal fascia.
        c.polygon_n(
            &[(0.0, 0.095), (0.88, 0.115), (1.0, 0.155), (0.12, 0.140)],
            '▓',
            [54, 54, 59],
        );
        c.polygon_n(
            &[(0.0, 0.140), (1.0, 0.195), (1.0, 0.245), (0.0, 0.190)],
            '▒',
            [88, 88, 93],
        );
        c.line_n(0.0, 0.140, 1.0, 0.195, '-', [223, 223, 226]);
        c.line_n(0.0, 0.190, 1.0, 0.245, '_', [39, 39, 43]);
        c.line_n(0.0, 0.248, 1.0, 0.292, '=', [64, 64, 69]);
        c.line_n(0.0, 0.254, 1.0, 0.298, '-', [170, 170, 174]);

        // Roof ribs and supports, narrowing slightly toward the far end.
        for i in 0..8 {
            let x = i as f32 * 0.145 - 0.035;
            let y0 = 0.145 + x.max(0.0) * 0.052;
            c.line_n(x, y0, x + 0.018, 0.285, '/', [119, 119, 124]);
            c.line_n(x + 0.018, 0.285, x + 0.095, 0.310, '-', [83, 83, 88]);
        }
        for x in [0.075, 0.365, 0.655, 0.945] {
            c.rect_n(x, 0.205, 0.014, 0.405, '▓', [63, 63, 68]);
            c.line_n(x + 0.014, 0.210, x + 0.014, 0.610, '|', [176, 176, 180]);
            c.line_n(x - 0.010, 0.610, x + 0.026, 0.610, '_', [55, 55, 60]);
            c.line_n(x - 0.010, 0.265, x + 0.024, 0.285, '/', [138, 138, 143]);
            c.rect_n(x - 0.010, 0.585, 0.036, 0.030, '▒', [78, 78, 83]);
            c.line_n(x - 0.013, 0.585, x + 0.029, 0.585, '_', [193, 193, 197]);
        }

        // Long fluorescent fixtures; their light gently breathes but never changes hue.
        for (i, x) in [0.16_f32, 0.48, 0.80].iter().enumerate() {
            let pulse = (t * 0.72 + i as f32 * 1.8).sin() * 0.5 + 0.5;
            let shade = (215.0 + pulse * 25.0) as u8;
            c.line_n(*x, 0.215, *x + 0.105, 0.221, '=', gray(shade));
            c.line_n(*x + 0.01, 0.222, *x + 0.095, 0.227, '-', [120, 120, 125]);
        }

        // Hanging destination board at the centre of the composition.
        c.rect_n(0.355, 0.270, 0.255, 0.064, '▓', [42, 42, 46]);
        c.rect_n(0.363, 0.278, 0.239, 0.048, '▒', [177, 177, 182]);
        c.text_n(0.380, 0.291, "PLATFORM  02", [39, 39, 43]);
        c.line_n(0.385, 0.327, 0.570, 0.327, '-', [94, 94, 99]);
        c.line_n(0.470, 0.334, 0.470, 0.355, '|', [70, 70, 75]);
        c.line_n(0.540, 0.334, 0.540, 0.355, '|', [70, 70, 75]);
    }

    fn draw_platform(&self, c: &mut Canvas, t: f32) {
        // Platform deck and its clean edge line.
        c.polygon_n(
            &[(0.0, 0.600), (1.0, 0.625), (1.0, 0.745), (0.0, 0.725)],
            '▒',
            [142, 142, 147],
        );
        c.line_n(0.0, 0.603, 1.0, 0.628, '-', [225, 225, 228]);
        c.line_n(0.0, 0.632, 1.0, 0.657, '_', [77, 77, 82]);

        // Tactile safety strip, bright against the dark platform edge.
        c.line_n(0.0, 0.690, 1.0, 0.715, '=', [231, 231, 233]);
        for i in 0..34 {
            let x = i as f32 / 34.0;
            let y = 0.695 + x * 0.025;
            c.line_n(x, y, x + 0.006, y + 0.004, '|', [113, 113, 118]);
        }

        // Platform tile joints and a faint wet reflection.
        for i in 0..15 {
            let x = i as f32 / 15.0;
            c.line_n(x, 0.724 + x * 0.020, x - 0.018, 0.785 + x * 0.018, '/', [110, 110, 115]);
        }
        let reflection = (t * 0.42).sin() * 0.5 + 0.5;
        c.line_n(0.08 + reflection * 0.55, 0.751, 0.20 + reflection * 0.55, 0.754, '-', [202, 202, 205]);

        // Bench on the quiet end of the platform.
        c.line_n(0.145, 0.545, 0.280, 0.548, '_', [47, 47, 51]);
        c.line_n(0.150, 0.525, 0.278, 0.528, '-', [84, 84, 89]);
        c.line_n(0.165, 0.552, 0.160, 0.605, '|', [59, 59, 64]);
        c.line_n(0.265, 0.554, 0.270, 0.608, '|', [59, 59, 64]);
        c.line_n(0.148, 0.523, 0.148, 0.544, '|', [174, 174, 178]);
        c.line_n(0.280, 0.526, 0.280, 0.548, '|', [174, 174, 178]);

        // A lone waste bin and a narrow poster frame add a lived-in station detail.
        c.rect_n(0.900, 0.535, 0.036, 0.085, '▓', [61, 61, 66]);
        c.line_n(0.900, 0.545, 0.936, 0.545, '-', [181, 181, 185]);
        c.rect_n(0.735, 0.430, 0.050, 0.155, '▒', [68, 68, 73]);
        c.rect_n(0.742, 0.438, 0.036, 0.115, '░', [201, 201, 204]);
        c.text_n(0.747, 0.460, "  --", [70, 70, 75]);
        c.text_n(0.747, 0.482, " /  ", [70, 70, 75]);
    }

    fn draw_track_bed(&self, c: &mut Canvas) {
        // Two separate recessed rail beds. The far track sits just beyond the
        // platform edge; the near track is larger and lower in perspective.
        c.polygon_n(
            &[(0.0, 0.742), (1.0, 0.765), (1.0, 0.875), (0.0, 0.850)],
            '▒',
            [73, 73, 78],
        );
        c.polygon_n(
            &[(0.0, 0.858), (1.0, 0.883), (1.0, 1.0), (0.0, 1.0)],
            '░',
            [57, 57, 62],
        );

        // Far-track sleepers and rails.
        for i in 0..30 {
            let x = i as f32 / 29.0;
            let y = 0.755 + x * 0.030;
            c.line_n(x, y, x + 0.020, y + 0.078, '|', [104, 104, 109]);
        }
        c.line_n(0.0, 0.765, 1.0, 0.795, '=', [211, 211, 215]);
        c.line_n(0.0, 0.778, 1.0, 0.808, '-', [39, 39, 44]);
        c.line_n(0.0, 0.834, 1.0, 0.864, '=', [197, 197, 202]);
        c.line_n(0.0, 0.846, 1.0, 0.876, '-', [37, 37, 42]);

        // Near-track sleepers and rails, drawn heavier to sell the foreground depth.
        for i in 0..28 {
            let x = i as f32 / 27.0;
            let y = 0.873 + x * 0.038;
            c.line_n(x, y, x + 0.025, y + 0.090, '|', [91, 91, 97]);
        }
        c.line_n(0.0, 0.890, 1.0, 0.928, '=', [220, 220, 224]);
        c.line_n(0.0, 0.903, 1.0, 0.941, '-', [35, 35, 40]);
        c.line_n(0.0, 0.958, 1.0, 0.996, '=', [204, 204, 209]);
        c.line_n(0.0, 0.970, 1.0, 1.0, '-', [32, 32, 37]);

        // Thin rail-head highlights catch the overcast light.
        for i in 0..18 {
            let x = i as f32 * 0.056;
            c.line_n(x, 0.764 + x * 0.030, x + 0.026, 0.765 + x * 0.030, '-', [240, 240, 242]);
            c.line_n(x, 0.889 + x * 0.038, x + 0.026, 0.890 + x * 0.038, '-', [232, 232, 235]);
        }

        // A narrow ballast divider makes the two tracks read as independent lines.
        c.line_n(0.0, 0.855, 1.0, 0.882, '_', [133, 133, 138]);
        c.line_n(0.0, 0.862, 1.0, 0.889, '-', [45, 45, 50]);
    }

    fn draw_overhead_lines(&self, c: &mut Canvas, _t: f32) {
        // Catenary wires and insulators over the track.
        c.line_n(0.0, 0.395, 1.0, 0.430, '-', [92, 92, 97]);
        c.line_n(0.0, 0.418, 1.0, 0.451, '-', [141, 141, 146]);
        for x in [0.12_f32, 0.46, 0.80] {
            c.line_n(x, 0.402 + x * 0.035, x, 0.485 + x * 0.035, '|', [96, 96, 101]);
            c.put_n(x, 0.485 + x * 0.035, '+', [176, 176, 180]);
        }

        // A second, lower contact wire follows the tracks into the distance.
        c.line_n(0.00, 0.515, 1.00, 0.545, '-', [112, 112, 117]);
        c.line_n(0.00, 0.526, 1.00, 0.556, '-', [151, 151, 156]);
        for x in [0.18_f32, 0.52, 0.86] {
            c.line_n(x, 0.438 + x * 0.035, x, 0.535 + x * 0.030, '|', [105, 105, 110]);
            c.line_n(x - 0.018, 0.535 + x * 0.030, x + 0.018, 0.535 + x * 0.030, '-', [172, 172, 177]);
        }
    }

    fn draw_distant_platform_details(&self, c: &mut Canvas) {
        // Small, quiet silhouettes near the far end of the platform.
        c.rect_n(0.565, 0.505, 0.048, 0.090, '▒', [72, 72, 77]);
        c.rect_n(0.572, 0.515, 0.034, 0.067, '░', [187, 187, 191]);
        c.line_n(0.580, 0.530, 0.599, 0.530, '-', [71, 71, 76]);
        c.line_n(0.580, 0.548, 0.599, 0.548, '-', [71, 71, 76]);
        c.line_n(0.580, 0.565, 0.599, 0.565, '-', [71, 71, 76]);

        // Small edge markers fade with distance.
        for i in 0..7 {
            let x = 0.34 + i as f32 * 0.085;
            let y = 0.666 + x * 0.024;
            c.put_n(x, y, '|', [179, 179, 183]);
        }
    }

    fn draw_train(
        &self,
        c: &mut Canvas,
        left_x: f32,
        length: f32,
        direction: f32,
        y_top: f32,
        y_bottom: f32,
        body_color: [u8; 3],
        window_color: [u8; 3],
    ) {
        // direction = 1: nose faces right. direction = -1: mirrored nose faces left.
        let tx = |u: f32| {
            if direction >= 0.0 { left_x + u } else { left_x + length - u }
        };
        let nose_x = tx(length);

        // Long, layered motion streaks trail behind the train without particle noise.
        for i in 0..8 {
            let offset = i as f32 * 0.014;
            let yy = y_top + 0.018 + i as f32 * 0.017;
            let (start, end) = if direction >= 0.0 {
                (left_x - 0.22 - offset, left_x - 0.045 - offset * 0.35)
            } else {
                (left_x + length + 0.045 + offset * 0.35, left_x + length + 0.22 + offset)
            };
            let shade = 145_u8.saturating_add((i * 11) as u8);
            c.line_n(start, yy, end, yy + (i as f32 - 3.5) * 0.0012, '-', gray(shade));
        }

        // Long-bodied electric commuter train, now noticeably taller and fuller.
        let body = [
            (0.0, y_top + 0.014),
            (length - 0.205, y_top),
            (length - 0.085, y_top + 0.025),
            (length, y_top + 0.078),
            (length - 0.018, y_bottom - 0.014),
            (length - 0.115, y_bottom),
            (0.0, y_bottom),
        ];
        let mapped: Vec<(f32, f32)> = body.iter().map(|(u, y)| (tx(*u), *y)).collect();
        c.polygon_n(&mapped, '▓', body_color);

        c.line_n(tx(0.0), y_top + 0.014, tx(length - 0.205), y_top, '-', WHITE);
        c.line_n(tx(length - 0.205), y_top, tx(length - 0.085), y_top + 0.025, '-', [232, 232, 235]);
        c.line_n(tx(length - 0.085), y_top + 0.025, nose_x, y_top + 0.078, '\\', [246, 246, 247]);
        c.line_n(tx(0.0), y_bottom, tx(length - 0.115), y_bottom, '_', [48, 48, 53]);
        c.line_n(tx(length - 0.115), y_bottom, tx(length - 0.018), y_bottom - 0.014, '-', [73, 73, 78]);

        // Continuous dark window band, then individual bright rectangular windows.
        c.rect_n(
            tx(length - 0.30).min(tx(0.045)),
            y_top + 0.043,
            (length - 0.345).max(0.02),
            0.060,
            '▒',
            [43, 43, 48],
        );
        for i in 0..9 {
            let wx = 0.075 + i as f32 * 0.118;
            if wx < length - 0.285 {
                let a = tx(wx);
                let b = tx(wx + 0.082);
                c.rect_n(a.min(b), y_top + 0.047, (a - b).abs(), 0.047, '░', window_color);
                c.line_n(a, y_top + 0.046, b, y_top + 0.046, '-', [239, 239, 242]);
                c.line_n(b, y_top + 0.047, b, y_top + 0.094, '|', [31, 31, 36]);
            }
        }

        // Carriage divisions and sliding doors.
        for i in 0..6 {
            let dx = 0.205 + i as f32 * 0.175;
            if dx < length - 0.23 {
                c.line_n(tx(dx), y_top + 0.030, tx(dx), y_bottom - 0.014, '|', [76, 76, 82]);
                c.line_n(tx(dx + 0.012), y_top + 0.105, tx(dx + 0.012), y_bottom - 0.025, '|', [218, 218, 222]);
            }
        }

        // Broad cab glazing and paired headlights on the leading end.
        c.line_n(tx(length - 0.095), y_top + 0.045, nose_x, y_top + 0.078, '/', [63, 63, 68]);
        c.line_n(tx(length - 0.085), y_top + 0.055, nose_x - direction * 0.018, y_top + 0.080, '-', [222, 222, 226]);
        c.put_n(nose_x - direction * 0.018, y_top + 0.112, '*', WHITE);
        c.put_n(nose_x - direction * 0.050, y_top + 0.126, '+', [222, 222, 226]);
        c.line_n(tx(length - 0.115), y_top + 0.144, tx(length - 0.025), y_top + 0.144, '-', [70, 70, 75]);

        // Visible wheelsets under the long body.
        for i in 0..6 {
            let wx = 0.12 + i as f32 * 0.195;
            if wx < length - 0.08 {
                c.put_n(tx(wx), y_bottom + 0.008, 'o', [29, 29, 34]);
                c.line_n(tx(wx - 0.035), y_bottom + 0.018, tx(wx + 0.035), y_bottom + 0.018, '=', [56, 56, 61]);
            }
        }

        // Rail reflections stretch with the passing carriage.
        let reflection_y = if y_bottom < 0.90 { 0.855 } else { 0.978 };
        c.line_n(
            left_x - if direction > 0.0 { 0.05 } else { -0.05 },
            reflection_y,
            left_x + length + if direction > 0.0 { 0.02 } else { 0.05 },
            reflection_y + 0.008,
            '=',
            [221, 221, 225],
        );

    }

    fn update_glows(&mut self) {
        self.glows.clear();
        let pulse = (self.time * 0.72).sin() * 0.5 + 0.5;
        for (i, x) in [0.21_f32, 0.53, 0.84].iter().enumerate() {
            self.glows.push(Glow {
                x: self.width as f32 * *x,
                y: self.height as f32 * 0.235,
                radius: self.width.min(self.height) as f32 * 0.115,
                color: [225, 225, 229],
                intensity: 0.075 + pulse * 0.025 + i as f32 * 0.002,
            });
        }
        self.glows.push(Glow {
            x: self.width as f32 * 0.50,
            y: self.height as f32 * 0.53,
            radius: self.width.min(self.height) as f32 * 0.30,
            color: [196, 196, 201],
            intensity: 0.055,
        });
        if let Some(x) = self.far_train_x {
            self.glows.push(Glow {
                x: self.width as f32 * (x + self.far_train_length * 0.5).clamp(0.0, 1.0),
                y: self.height as f32 * 0.77,
                radius: self.width.min(self.height) as f32 * 0.28,
                color: [242, 242, 245],
                intensity: 0.13,
            });
        }
        if let Some(right_x) = self.near_train_right_x {
            self.glows.push(Glow {
                x: self.width as f32 * (right_x - self.near_train_length * 0.5).clamp(0.0, 1.0),
                y: self.height as f32 * 0.90,
                radius: self.width.min(self.height) as f32 * 0.30,
                color: [235, 235, 240],
                intensity: 0.14,
            });
        }
    }
}

impl Default for TrainStation {
    fn default() -> Self {
        Self::new()
    }
}

impl Animation for TrainStation {
    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.1);
        self.time += dt;

        // Far track: left-to-right. Each arrival has an independent 1-in-5
        // chance of a short Lag Train-style rollback sequence.
        if let Some(mut x) = self.far_train_x {
            if self.far_lag_rollbacks_left > 0 && self.far_lag_distance_left > 0.0 {
                // Move visibly backwards for a few frames instead of merely freezing.
                let step = (self.far_train_speed * 0.78 * dt)
                    .min(self.far_lag_distance_left);
                x -= step;
                self.far_lag_distance_left -= step;

                if self.far_lag_distance_left <= 0.0001 {
                    self.far_lag_distance_left = 0.0;
                    self.far_lag_rollbacks_left -= 1;
                    self.far_lag_pause = self.rng.random_range(0.075..0.12);
                }
            } else {
                // The train keeps moving forward between rollback spikes.
                x += self.far_train_speed * dt;
                if self.far_lag_rollbacks_left > 0 {
                    self.far_lag_pause -= dt;
                    if self.far_lag_pause <= 0.0 {
                        self.far_lag_distance_left = self.rng.random_range(0.12..0.16);
                    }
                }
            }

            if x > 1.08 {
                self.far_train_x = None;
                self.far_lag_rollbacks_left = 0;
                self.far_lag_distance_left = 0.0;
                self.far_lag_pause = 0.0;
                self.next_far_train_in = self.rng.random_range(8.0..14.0);
            } else {
                self.far_train_x = Some(x);
            }
        } else {
            self.next_far_train_in -= dt;
            if self.next_far_train_in <= 0.0 {
                self.far_train_x = Some(-self.far_train_length - 0.08);
                self.far_train_speed = self.rng.random_range(2.85..3.35);

                if self.rng.random_range(0..5) == 0 {
                    self.far_lag_rollbacks_left = self.rng.random_range(3..=4);
                    // Wait until the train is clearly on-screen before glitching.
                    self.far_lag_pause = 0.38;
                } else {
                    self.far_lag_rollbacks_left = 0;
                    self.far_lag_distance_left = 0.0;
                    self.far_lag_pause = 0.0;
                }
            }
        }

        // Near track: right-to-left, with its own independent 1-in-5 roll.
        if let Some(mut right_x) = self.near_train_right_x {
            if self.near_lag_rollbacks_left > 0 && self.near_lag_distance_left > 0.0 {
                // Positive right_x moves this left-facing train backwards to the right.
                let step = (self.near_train_speed * 0.78 * dt)
                    .min(self.near_lag_distance_left);
                right_x += step;
                self.near_lag_distance_left -= step;

                if self.near_lag_distance_left <= 0.0001 {
                    self.near_lag_distance_left = 0.0;
                    self.near_lag_rollbacks_left -= 1;
                    self.near_lag_pause = self.rng.random_range(0.075..0.12);
                }
            } else {
                right_x -= self.near_train_speed * dt;
                if self.near_lag_rollbacks_left > 0 {
                    self.near_lag_pause -= dt;
                    if self.near_lag_pause <= 0.0 {
                        self.near_lag_distance_left = self.rng.random_range(0.12..0.16);
                    }
                }
            }

            if right_x < -0.08 {
                self.near_train_right_x = None;
                self.near_lag_rollbacks_left = 0;
                self.near_lag_distance_left = 0.0;
                self.near_lag_pause = 0.0;
                self.next_near_train_in = self.rng.random_range(10.0..17.0);
            } else {
                self.near_train_right_x = Some(right_x);
            }
        } else {
            self.next_near_train_in -= dt;
            if self.next_near_train_in <= 0.0 {
                self.near_train_right_x = Some(1.12 + self.near_train_length);
                self.near_train_speed = self.rng.random_range(2.80..3.30);

                if self.rng.random_range(0..5) == 0 {
                    self.near_lag_rollbacks_left = self.rng.random_range(3..=4);
                    self.near_lag_pause = 0.38;
                } else {
                    self.near_lag_rollbacks_left = 0;
                    self.near_lag_distance_left = 0.0;
                    self.near_lag_pause = 0.0;
                }
            }
        }

        self.render()
    }

    fn glows(&self) -> &[Glow] {
        &self.glows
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
        (x.clamp(-0.25, 1.25) * self.width.saturating_sub(1) as f32).round() as i32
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
        self.put(self.nx(x), self.ny(y), ch, color);
    }

    fn text_n(&mut self, x: f32, y: f32, text: &str, color: [u8; 3]) {
        let sx = self.nx(x);
        let py = self.ny(y);
        for (i, ch) in text.chars().enumerate() {
            self.put(sx + i as i32, py, ch, color);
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
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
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
        if points.len() < 3 { return; }
        let pp: Vec<(i32, i32)> = points.iter().map(|(x, y)| (self.nx(*x), self.ny(*y))).collect();
        let min_x = pp.iter().map(|p| p.0).min().unwrap_or(0).max(0);
        let max_x = pp.iter().map(|p| p.0).max().unwrap_or(0).min(self.width as i32 - 1);
        let min_y = pp.iter().map(|p| p.1).min().unwrap_or(0).max(0);
        let max_y = pp.iter().map(|p| p.1).max().unwrap_or(0).min(self.height as i32 - 1);
        if min_x > max_x || min_y > max_y { return; }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if point_in_polygon(x as f32 + 0.5, y as f32 + 0.5, &pp) {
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
        if (yi > y) != (yj > y) {
            let denominator = if (yj - yi).abs() < 0.0001 { 0.0001 } else { yj - yi };
            let cross_x = xi + (y - yi) * (xj - xi) / denominator;
            if x < cross_x { inside = !inside; }
        }
        j = i;
    }
    inside
}

fn gray(value: u8) -> [u8; 3] {
    [value, value, value]
}
