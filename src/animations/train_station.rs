use rand::Rng;

use crate::engine::{Animation, Cell, Frame, Glow, Interaction};

const WHITE: [u8; 3] = [246, 246, 247];

pub struct TrainStation {
    width: usize,
    height: usize,
    time: f32,
    rng: rand::rngs::ThreadRng,
    glows: Vec<Glow>,

    // Three independent platform clocks: local PC time, a generated time,
    // and the fixed midnight display reserved for a future secret.
    live_clock_minutes: u16,
    live_clock_refresh: f32,
    random_clock_minutes: u16,

    // Platform 3 occasionally drops its digits for a brief, irregular blink.
    midnight_blink_timer: f32,
    midnight_blink_visible: bool,

    // The midnight display can trigger the one-time interruption sequence.
    midnight_glitch_enabled: bool,
    midnight_sequence_started: bool,
    midnight_sequence_requested: bool,

    // Each platform announcement has its own starting point, cadence, and scroll speed.
    // This prevents the three LED strips from moving in lockstep.
    announcement_elapsed: [f32; 3],
    announcement_rate: [f32; 3],
    announcement_scroll_speed: [f32; 3],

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
        let settings = crate::settings::load();

        // Stagger the first arrivals so the station has time to breathe.
        let next_far_train_in = rng.random_range(5.5..9.0);
        let next_near_train_in = rng.random_range(10.0..16.0);
        let live_clock_minutes = local_clock_minutes();
        let random_clock_minutes = rng.random_range(0_u16..1440_u16);
        let midnight_blink_timer = rng.random_range(5.5_f32..11.5);

        // Start each board at a different point in its announcement cycle.
        let announcement_elapsed = [
            rng.random_range(0.0_f32..16.0),
            rng.random_range(0.0_f32..16.0),
            rng.random_range(0.0_f32..16.0),
        ];
        // Slightly different playback rates make the boards drift naturally over time.
        let announcement_rate = [
            rng.random_range(0.88_f32..1.08),
            rng.random_range(0.91_f32..1.13),
            rng.random_range(0.85_f32..1.10),
        ];
        let announcement_scroll_speed = [
            rng.random_range(4.0_f32..5.1),
            rng.random_range(4.5_f32..5.8),
            rng.random_range(3.8_f32..5.4),
        ];

        Self {
            width: 120,
            height: 48,
            time: 0.0,
            rng,
            glows: Vec::new(),

            live_clock_minutes,
            live_clock_refresh: 0.0,
            random_clock_minutes,
            midnight_blink_timer,
            midnight_blink_visible: true,
            midnight_glitch_enabled: !settings.archive_interruption_record_unlocked
                || settings.train_station_midnight_glitch_enabled,
            midnight_sequence_started: false,
            midnight_sequence_requested: false,
            announcement_elapsed,
            announcement_rate,
            announcement_scroll_speed,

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
        c.fill_black();

        // The station is intentionally sparse: a thin roof lip, open pillars,
        // three clocks, the platform, and the two active rail lines.
        self.draw_roof_edge(&mut c);
        self.draw_track_bed(&mut c);
        self.draw_platform(&mut c, self.time);
        self.draw_pillars(&mut c);
        self.draw_clocks(&mut c);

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

    fn draw_roof_edge(&self, c: &mut Canvas) {
        // Only a narrow slice of the station canopy remains in frame.
        c.polygon_n(
            &[(0.0, 0.018), (1.0, 0.018), (1.0, 0.082), (0.0, 0.104)],
            '▓',
            [48, 53, 61],
        );
        c.line_n(0.0, 0.080, 1.0, 0.058, '=', [115, 124, 137]);
        c.line_n(0.0, 0.104, 1.0, 0.082, '_', [22, 26, 32]);

        // A few restrained roof ribs hint at the larger structure beyond frame.
        for x in [0.08_f32, 0.29, 0.50, 0.71, 0.92] {
            c.line_n(x, 0.025, x + 0.016, 0.080, '/', [83, 91, 103]);
        }
        c.line_n(0.0, 0.112, 1.0, 0.090, '-', [69, 77, 89]);
    }

    fn draw_pillars(&self, c: &mut Canvas) {
        // Exposed structural columns sit in the gaps between the three displays.
        // The empty spans remain completely black, keeping the station readable.
        for (index, x) in [0.015_f32, 0.335, 0.665, 0.985].iter().enumerate() {
            let width = if index == 0 || index == 3 { 0.026 } else { 0.020 };
            let left = *x - width * 0.5;
            let shade = if index == 0 || index == 3 { 59 } else { 48 };

            c.rect_n(left, 0.105, width, 0.535, '▓', [shade, shade + 5, shade + 13]);
            c.line_n(left + width * 0.70, 0.112, left + width * 0.70, 0.632, '|', [119, 127, 139]);
            c.line_n(left - 0.010, 0.116, left + width + 0.012, 0.116, '_', [143, 151, 163]);

            // Simple base plates ground the pillars into the platform.
            c.rect_n(left - 0.012, 0.625, width + 0.024, 0.025, '▒', [40, 45, 54]);
            c.line_n(left - 0.014, 0.625, left + width + 0.014, 0.625, '-', [108, 116, 128]);
        }

        // A slim beam behind the displays connects the open framework.
        c.line_n(0.015, 0.145, 0.985, 0.145, '-', [66, 74, 86]);
        c.line_n(0.015, 0.151, 0.985, 0.151, '_', [30, 35, 43]);
    }

    fn draw_clocks(&self, c: &mut Canvas) {
        let local = format_clock(self.live_clock_minutes);
        let random = format_clock(self.random_clock_minutes);
        let midnight = if self.midnight_blink_visible { "00:00" } else { "      " };

        // The times are deliberately disguised as ordinary platform displays.
        // Platform 1 is the live PC clock, Platform 2 is randomized per visit,
        // and Platform 3 remains fixed at midnight for the later secret.
        let clocks = [
            (0.035_f32, "PLATFORM 1", local.as_str(), [255, 207, 135], 0_usize),
            (0.370_f32, "PLATFORM 2", random.as_str(), [255, 207, 135], 1_usize),
            (0.705_f32, "PLATFORM 3", midnight, [255, 218, 158], 2_usize),
        ];

        const ANNOUNCEMENTS: [&[&str]; 3] = [
            &[
                "THE NEXT SERVICE IS DELAYED. PLEASE WAIT PATIENTLY.",
                "PLEASE STAND BEHIND THE YELLOW LINE WHILE WAITING.",
                "THE 18:42 SERVICE TO PARIS NORD IS APPROACHING.",
                "PLEASE LET PASSENGERS EXIT BEFORE YOU BOARD.",
                "KEEP YOUR BELONGINGS WITH YOU AT ALL TIMES.",
                "USE THE FOOTBRIDGE TO CROSS THE TRACKS. THANK YOU.",
            ],
            &[
                "FOR LILLE, PLEASE BOARD THE TRAIN AT PLATFORM 9.",
                "THE 08:15 SERVICE TO AMIENS IS NOW BOARDING.",
                "THIS TRAIN WILL CALL AT ALL STATIONS.",
                "PLEASE STAND CLEAR OF THE CLOSING DOORS.",
                "CONNECTIONS TO THE AIRPORT DEPART FROM PLATFORM 4.",
                "THE NEXT SERVICE WILL ARRIVE SHORTLY.",
            ],
            &[
                "PLEASE MIND THE GAP BETWEEN THE TRAIN AND PLATFORM.",
                "DO NOT LEAVE BAGS OR PERSONAL ITEMS UNATTENDED.",
                "ENGINEERING WORKS MAY AFFECT LATE-NIGHT SERVICES.",
                "CHECK THE DISPLAY FOR UPDATED DEPARTURE TIMES.",
                "THANK YOU FOR TRAVELLING WITH US TODAY.",
                "THE 23:56 SERVICE IS RUNNING ON TIME.",
            ],
        ];

        for (x, label, value, accent, platform_index) in clocks {
            let panel_w = 0.260_f32;
            let center = x + panel_w * 0.5;

            // Short hanging brackets keep the displays visibly attached to the roof frame.
            c.line_n(center, 0.145, center, 0.177, '|', [102, 111, 124]);
            c.put_n(center, 0.174, '+', [142, 151, 164]);

            // Larger departures-style housing, with no background wall behind it.
            c.rect_n(x, 0.178, panel_w, 0.158, '▓', [53, 60, 71]);
            c.rect_n(x + 0.006, 0.184, panel_w - 0.012, 0.146, '░', [8, 11, 16]);
            c.line_n(x + 0.010, 0.185, x + panel_w - 0.010, 0.185, '-', [104, 114, 128]);

            // Platform identification and clock are aligned like a real station board.
            c.text_center_n(center, 0.194, label, [198, 207, 220]);
            c.text_center_n(center, 0.226, value, accent);

            // Recessed announcement strip with a moving, looping passenger message.
            c.line_n(x + 0.012, 0.270, x + panel_w - 0.012, 0.270, '-', [48, 57, 69]);
            c.put_n(x + 0.014, 0.296, '›', [168, 180, 194]);
            let messages = ANNOUNCEMENTS[platform_index];
            let board_time = self.announcement_elapsed[platform_index];
            let message_index = ((board_time / 16.0).floor() as usize) % messages.len();
            let message = messages[message_index];
            let message_phase = board_time % 16.0;
            c.scrolling_text_n(
                x + 0.034,
                0.296,
                panel_w - 0.072,
                message,
                [207, 216, 228],
                message_phase,
                self.announcement_scroll_speed[platform_index],
            );
            c.put_n(x + panel_w - 0.018, 0.296, '•', [255, 207, 135]);
        }
    }

    fn draw_platform(&self, c: &mut Canvas, t: f32) {
        // Clean platform slab, with just enough geometry to ground the pillars.
        c.polygon_n(
            &[(0.0, 0.600), (1.0, 0.625), (1.0, 0.755), (0.0, 0.730)],
            '▒',
            [69, 74, 84],
        );
        c.line_n(0.0, 0.603, 1.0, 0.628, '-', [157, 165, 177]);
        c.line_n(0.0, 0.632, 1.0, 0.657, '_', [32, 37, 46]);

        // Tactile safety strip at the platform edge.
        c.line_n(0.0, 0.690, 1.0, 0.715, '=', [174, 178, 185]);
        for i in 0..34 {
            let x = i as f32 / 34.0;
            let y = 0.695 + x * 0.025;
            c.put_n(x, y, '·', [104, 112, 124]);
        }

        // Tile joints and a small moving reflection; no benches, posters, or wall clutter.
        for i in 0..15 {
            let x = i as f32 / 15.0;
            c.line_n(x, 0.729 + x * 0.020, x - 0.018, 0.785 + x * 0.018, '/', [72, 80, 92]);
        }
        let reflection = (t * 0.42).sin() * 0.5 + 0.5;
        c.line_n(0.08 + reflection * 0.55, 0.751, 0.20 + reflection * 0.55, 0.754, '-', [116, 135, 153]);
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

        // Each platform display gets its own warm LED bloom. A second,
        // softer glow sits over the scrolling announcement strip so the
        // entire housing reads as an illuminated screen rather than a lamp.
        for (x, color) in [
            (0.165_f32, [255, 195, 122]),
            (0.500_f32, [255, 195, 122]),
            (0.835_f32, [255, 207, 139]),
        ] {
            self.glows.push(Glow {
                x: self.width as f32 * x,
                y: self.height as f32 * 0.226,
                radius: self.width.min(self.height) as f32 * 0.105,
                color,
                intensity: 0.34,
            });
            self.glows.push(Glow {
                x: self.width as f32 * x,
                y: self.height as f32 * 0.296,
                radius: self.width.min(self.height) as f32 * 0.070,
                color,
                intensity: 0.19,
            });
        }

        // Passing headlights briefly illuminate only the immediate rail area.
        if let Some(x) = self.far_train_x {
            self.glows.push(Glow {
                x: self.width as f32 * (x + self.far_train_length * 0.5).clamp(0.0, 1.0),
                y: self.height as f32 * 0.77,
                radius: self.width.min(self.height) as f32 * 0.19,
                color: [210, 222, 236],
                intensity: 0.075,
            });
        }
        if let Some(right_x) = self.near_train_right_x {
            self.glows.push(Glow {
                x: self.width as f32 * (right_x - self.near_train_length * 0.5).clamp(0.0, 1.0),
                y: self.height as f32 * 0.90,
                radius: self.width.min(self.height) as f32 * 0.20,
                color: [210, 222, 236],
                intensity: 0.085,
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
    fn handle_interaction(&mut self, input: Interaction) {
        if !self.midnight_glitch_enabled
            || self.midnight_sequence_started
            || !input.primary_pressed
        {
            return;
        }

        let Some([cursor_x, cursor_y]) = input.cursor else {
            return;
        };
        if self.width < 2 || self.height < 2 {
            return;
        }

        // The text row for Platform 3's 00:00 is centered at normalized
        // (0.835, 0.226). Keep the hitbox tight around the digits.
        let normalized_x = cursor_x / (self.width - 1) as f32;
        let normalized_y = cursor_y / (self.height - 1) as f32;
        let over_midnight_digits = (normalized_x - 0.835).abs() <= 0.035
            && (normalized_y - 0.226).abs() <= 0.018;

        if over_midnight_digits {
            self.midnight_sequence_started = true;
            self.midnight_sequence_requested = true;
        }
    }

    fn take_midnight_sequence_request(&mut self) -> bool {
        std::mem::take(&mut self.midnight_sequence_requested)
    }

    fn resize(&mut self, width: usize, height: usize) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn update(&mut self, delta: f32) -> Frame {
        let dt = delta.clamp(0.0, 0.1);
        self.time += dt;

        // Each platform's ticker advances independently, with a small persistent
        // speed variation so announcements never stay synchronized.
        for index in 0..3 {
            self.announcement_elapsed[index] += dt * self.announcement_rate[index];
            // Keep the counters bounded without changing their visible phase.
            if self.announcement_elapsed[index] > 16_000.0 {
                self.announcement_elapsed[index] %= 16.0 * 6.0;
            }
        }

        self.live_clock_refresh -= dt;
        if self.live_clock_refresh <= 0.0 {
            self.live_clock_minutes = local_clock_minutes();
            self.live_clock_refresh = 1.0;
        }

        // Platform 3 remains at midnight, but the digits occasionally blink
        // out for a fraction of a second. Long, randomized gaps keep it subtle.
        self.midnight_blink_timer -= dt;
        if self.midnight_blink_timer <= 0.0 {
            if self.midnight_blink_visible {
                self.midnight_blink_visible = false;
                self.midnight_blink_timer = self.rng.random_range(0.10_f32..0.22);
            } else {
                self.midnight_blink_visible = true;
                self.midnight_blink_timer = self.rng.random_range(6.5_f32..13.5);
            }
        }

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

    fn fill_black(&mut self) {
        for row in &mut self.frame {
            for cell in row {
                *cell = Some(Cell { character: '█', color: [0, 0, 0] });
            }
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

    fn text_center_n(&mut self, center_x: f32, y: f32, text: &str, color: [u8; 3]) {
        let start = self.nx(center_x) - (text.chars().count() as i32 / 2);
        let py = self.ny(y);
        for (i, ch) in text.chars().enumerate() {
            self.put(start + i as i32, py, ch, color);
        }
    }

    /// Draws a looping leftward departure-board ticker, clipped to its own lane.
    /// Characters advance at a steady cadence to mimic a real LED information strip.
    fn scrolling_text_n(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        text: &str,
        color: [u8; 3],
        elapsed: f32,
        chars_per_second: f32,
    ) {
        let start_x = self.nx(x);
        let end_x = self.nx(x + width);
        let visible = (end_x - start_x + 1).max(0) as usize;
        if visible == 0 {
            return;
        }

        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            return;
        }

        // A short blank gap separates the end of one announcement from its repeat.
        let gap = 9_usize;
        let cycle = chars.len() + gap;
        let offset = ((elapsed.max(0.0) * chars_per_second).floor() as usize) % cycle;
        let py = self.ny(y);

        for column in 0..visible {
            let index = (offset + column) % cycle;
            let ch = if index < chars.len() { chars[index] } else { ' ' };
            self.put(start_x + column as i32, py, ch, color);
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


fn format_clock(minutes: u16) -> String {
    let minutes = minutes % 1440;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct WinSystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(system_time: *mut WinSystemTime);
}

#[cfg(windows)]
fn local_clock_minutes() -> u16 {
    let mut time = WinSystemTime::default();
    // GetLocalTime fills the Win32 SYSTEMTIME structure in the PC's local timezone.
    unsafe { GetLocalTime(&mut time); }
    time.hour.saturating_mul(60).saturating_add(time.minute).min(1439)
}

#[cfg(not(windows))]
fn local_clock_minutes() -> u16 {
    let output = std::process::Command::new("date")
        .arg("+%H:%M")
        .output();
    let Ok(output) = output else { return 0; };
    let Ok(text) = String::from_utf8(output.stdout) else { return 0; };
    let Some((hour, minute)) = text.trim().split_once(':') else { return 0; };
    let (Ok(hour), Ok(minute)) = (hour.parse::<u16>(), minute.parse::<u16>()) else {
        return 0;
    };
    hour.min(23) * 60 + minute.min(59)
}
