use eframe::egui;

const BG: egui::Color32 = egui::Color32::from_rgb(5, 8, 15);
const TEXT: egui::Color32 = egui::Color32::from_rgb(231, 240, 247);
const MUTED: egui::Color32 = egui::Color32::from_rgb(132, 151, 169);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(129, 188, 236);
const AURA_COUNT: usize = 6;
const REVEAL_DURATION: f64 = 1.35;

#[derive(Clone, Copy)]
struct Aura {
    name: &'static str,
    rarity: &'static str,
    color: [u8; 3],
    subtitle: &'static str,
}

const AURAS: [Aura; AURA_COUNT] = [
    Aura {
        name: "STATIC",
        rarity: "COMMON",
        color: [151, 174, 193],
        subtitle: "A quiet shimmer in the signal noise.",
    },
    Aura {
        name: "EMBER",
        rarity: "UNCOMMON",
        color: [244, 139, 76],
        subtitle: "A warm spark that refuses to fade.",
    },
    Aura {
        name: "TIDAL",
        rarity: "RARE",
        color: [78, 198, 211],
        subtitle: "A slow current suspended in the air.",
    },
    Aura {
        name: "RIFT",
        rarity: "EPIC",
        color: [169, 112, 255],
        subtitle: "A fracture in the space around you.",
    },
    Aura {
        name: "SOLAR CROWN",
        rarity: "LEGENDARY",
        color: [255, 202, 105],
        subtitle: "A miniature sunrise with a will of its own.",
    },
    Aura {
        name: "NULL//STAR",
        rarity: "MYTHIC",
        color: [247, 113, 192],
        subtitle: "A signal from somewhere outside the index.",
    },
];

const UNKNOWN_AURA: Aura = Aura {
    name: "UNKNOWN",
    rarity: "UNRESOLVED",
    color: [138, 158, 180],
    subtitle: "An unclassified signature is forming.",
};

pub struct RngPage {
    counts: [u32; AURA_COUNT],
    discoveries: u64,
    latest: Option<usize>,
    selected: Option<usize>,
    pending: Option<usize>,
    roll_started_at: Option<f64>,
    inventory_open: bool,
}

impl Default for RngPage {
    fn default() -> Self {
        Self::new([0; AURA_COUNT], 0)
    }
}

impl RngPage {
    pub fn new(counts: [u32; AURA_COUNT], discoveries: u64) -> Self {
        let latest = counts.iter().rposition(|count| *count > 0);
        Self {
            counts,
            discoveries,
            latest,
            selected: latest,
            pending: None,
            roll_started_at: None,
            inventory_open: false,
        }
    }

    fn next_undiscovered(&self) -> Option<usize> {
        self.counts.iter().position(|count| *count == 0)
    }

    fn collection_size(&self) -> usize {
        self.counts.iter().filter(|count| **count > 0).count()
    }

    fn complete_pending(&mut self) {
        let Some(index) = self.pending.take() else {
            return;
        };
        if let Some((counts, discoveries)) = crate::settings::record_rng_aura(index) {
            self.counts = counts;
            self.discoveries = discoveries;
            self.latest = Some(index);
            self.selected = Some(index);
        }
        self.roll_started_at = None;
    }
}

fn aura_color(aura: Aura) -> egui::Color32 {
    egui::Color32::from_rgb(aura.color[0], aura.color[1], aura.color[2])
}

fn paint_aura(painter: &egui::Painter, center: egui::Pos2, radius: f32, aura: Aura, time: f32, active: bool) {
    let color = aura_color(aura);
    let pulse = 0.5 + 0.5 * (time * if active { 5.2 } else { 1.45 }).sin();
    let alpha = if active { 32 } else { 24 };

    painter.circle_filled(
        center,
        radius * (1.72 + pulse * 0.10),
        egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], alpha,
        ),
    );
    for (scale, opacity) in [(1.48, 62), (1.22, 104), (0.96, 178)] {
        painter.circle_stroke(
            center,
            radius * scale,
            egui::Stroke::new(
                if scale > 1.3 { 0.8 } else { 1.15_f32 },
                egui::Color32::from_rgba_unmultiplied(
                    aura.color[0], aura.color[1], aura.color[2], opacity,
                ),
            ),
        );
    }

    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0
            + time * if active { 0.72 } else { 0.10 };
        let inner = radius * 1.28;
        let outer = radius * if index % 2 == 0 { 1.52 } else { 1.42 };
        painter.line_segment(
            [
                center + egui::vec2(angle.cos() * inner, angle.sin() * inner),
                center + egui::vec2(angle.cos() * outer, angle.sin() * outer),
            ],
            egui::Stroke::new(
                if index % 2 == 0 { 1.4 } else { 0.8_f32 },
                egui::Color32::from_rgba_unmultiplied(
                    aura.color[0], aura.color[1], aura.color[2],
                    if index % 2 == 0 { 190 } else { 95 },
                ),
            ),
        );
    }

    painter.circle_filled(
        center,
        radius * 0.69,
        egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], 36,
        ),
    );
    painter.circle_stroke(
        center,
        radius * 0.62,
        egui::Stroke::new(1.0_f32, color),
    );
    painter.circle_filled(
        center,
        radius * (0.27 + pulse * 0.035),
        egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], 170,
        ),
    );
    painter.circle_filled(center, radius * 0.11, egui::Color32::WHITE);

    for index in 0..3 {
        let angle = time * (0.34 + index as f32 * 0.12)
            + index as f32 * std::f32::consts::TAU / 3.0;
        let orbit = radius * 1.06;
        painter.circle_filled(
            center + egui::vec2(angle.cos() * orbit, angle.sin() * orbit),
            2.2 + (index % 2) as f32,
            color,
        );
    }
}

fn glass_panel(painter: &egui::Painter, rect: egui::Rect, fill_alpha: u8) {
    painter.rect_filled(
        rect,
        9.0,
        egui::Color32::from_rgba_unmultiplied(10, 17, 28, fill_alpha),
    );
    painter.rect_stroke(
        rect,
        9.0,
        egui::Stroke::new(
            0.85_f32,
            egui::Color32::from_rgba_unmultiplied(123, 164, 198, 105),
        ),
        egui::StrokeKind::Inside,
    );
}

fn small_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: &'static str,
    label: &str,
    accent: egui::Color32,
) -> egui::Response {
    let response = ui.interact(rect, egui::Id::new(id), egui::Sense::click());
    let painter = ui.painter();
    let fill_alpha = if response.hovered() { 205 } else { 150 };
    painter.rect_filled(
        rect,
        7.0,
        egui::Color32::from_rgba_unmultiplied(17, 27, 41, fill_alpha),
    );
    painter.rect_stroke(
        rect,
        7.0,
        egui::Stroke::new(
            if response.hovered() { 1.15 } else { 0.75_f32 },
            egui::Color32::from_rgba_unmultiplied(
                accent.r(), accent.g(), accent.b(),
                if response.hovered() { 220 } else { 120 },
            ),
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(8.5),
        if response.hovered() { TEXT } else { accent },
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn show_inventory(ui: &mut egui::Ui, state: &mut RngPage, screen: egui::Rect, time: f32) {
    let width = screen.width().min(390.0).max(250.0);
    let height = (screen.height() - 112.0).max(330.0).min(540.0);
    let panel = egui::Rect::from_min_size(
        egui::pos2(screen.right() - width - 18.0, screen.top() + 76.0),
        egui::vec2(width, height),
    );
    let painter = ui.painter_at(panel);
    glass_panel(&painter, panel, 226);

    painter.text(
        panel.left_top() + egui::vec2(20.0, 25.0),
        egui::Align2::LEFT_CENTER,
        "AURA STORAGE",
        egui::FontId::monospace(12.0),
        TEXT,
    );
    painter.text(
        panel.left_top() + egui::vec2(20.0, 47.0),
        egui::Align2::LEFT_CENTER,
        format!("{}/{} DISCOVERED", state.collection_size(), AURA_COUNT),
        egui::FontId::monospace(7.5),
        MUTED,
    );

    let close_rect = egui::Rect::from_center_size(
        panel.right_top() + egui::vec2(-24.0, 25.0),
        egui::vec2(30.0, 28.0),
    );
    if small_button(ui, close_rect, "nexus_rng_inventory_close", "×", MUTED).clicked() {
        state.inventory_open = false;
        return;
    }

    let mut row_y = panel.top() + 78.0;
    let row_height = 54.0;
    let mut any = false;
    for (index, aura) in AURAS.iter().enumerate() {
        let count = state.counts[index];
        if count == 0 {
            continue;
        }
        any = true;
        let row = egui::Rect::from_min_size(
            egui::pos2(panel.left() + 12.0, row_y),
            egui::vec2(panel.width() - 24.0, row_height - 5.0),
        );
        let selected = state.selected == Some(index);
        painter.rect_filled(
            row,
            6.0,
            egui::Color32::from_rgba_unmultiplied(
                aura.color[0], aura.color[1], aura.color[2],
                if selected { 37 } else { 17 },
            ),
        );
        painter.rect_stroke(
            row,
            6.0,
            egui::Stroke::new(
                if selected { 1.0 } else { 0.6_f32 },
                egui::Color32::from_rgba_unmultiplied(
                    aura.color[0], aura.color[1], aura.color[2],
                    if selected { 150 } else { 65 },
                ),
            ),
            egui::StrokeKind::Inside,
        );
        painter.circle_filled(
            row.left_center() + egui::vec2(19.0, 0.0),
            7.0,
            egui::Color32::from_rgba_unmultiplied(
                aura.color[0], aura.color[1], aura.color[2], 205,
            ),
        );
        painter.circle_stroke(
            row.left_center() + egui::vec2(19.0, 0.0),
            10.0,
            egui::Stroke::new(0.8_f32, egui::Color32::from_rgba_unmultiplied(
                aura.color[0], aura.color[1], aura.color[2], 115,
            )),
        );
        painter.text(
            row.left_top() + egui::vec2(42.0, 14.0),
            egui::Align2::LEFT_CENTER,
            aura.name,
            egui::FontId::proportional(13.0),
            aura_color(*aura),
        );
        painter.text(
            row.left_top() + egui::vec2(42.0, 34.0),
            egui::Align2::LEFT_CENTER,
            aura.rarity,
            egui::FontId::monospace(7.0),
            MUTED,
        );
        painter.text(
            row.right_center() - egui::vec2(12.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            format!("×{count}"),
            egui::FontId::monospace(9.0),
            TEXT,
        );

        let response = ui.interact(
            row,
            egui::Id::new(("nexus_rng_inventory_item", index)),
            egui::Sense::click(),
        );
        if response.clicked() {
            state.selected = Some(index);
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        row_y += row_height;
    }

    if !any {
        painter.text(
            panel.center() + egui::vec2(0.0, -9.0),
            egui::Align2::CENTER_CENTER,
            "NO AURAS DISCOVERED",
            egui::FontId::monospace(9.0),
            MUTED,
        );
        painter.text(
            panel.center() + egui::vec2(0.0, 15.0),
            egui::Align2::CENTER_CENTER,
            "Your discoveries will appear here.",
            egui::FontId::proportional(10.0),
            MUTED,
        );
    }

    painter.text(
        egui::pos2(panel.center().x, panel.bottom() - 22.0),
        egui::Align2::CENTER_CENTER,
        format!("{} TOTAL DISCOVERIES", state.discoveries),
        egui::FontId::monospace(7.0),
        MUTED,
    );

    let _ = time;
}

pub fn show(ui: &mut egui::Ui, state: &mut RngPage) -> bool {
    let screen = ui.max_rect();
    let painter = ui.painter_at(screen);
    let time = ui.ctx().input(|input| input.time) as f32;

    painter.rect_filled(screen, 0.0, BG);

    // Low-contrast moving specks and a very soft radial atmosphere.
    let center = screen.center();
    for index in 0..72 {
        let seed = index as f32;
        let x_mix = ((seed * 71.7 + 19.0).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let y_mix = ((seed * 37.9 + 7.0).cos() * 0.5 + 0.5).clamp(0.0, 1.0);
        let twinkle = 0.45 + 0.55 * (time * 0.55 + seed).sin().abs();
        let point = egui::pos2(
            screen.left() + x_mix * screen.width(),
            screen.top() + y_mix * screen.height(),
        );
        painter.circle_filled(
            point,
            if index % 9 == 0 { 1.35 } else { 0.7 },
            egui::Color32::from_rgba_unmultiplied(140, 180, 218, (28.0 + twinkle * 36.0) as u8),
        );
    }
    painter.circle_filled(
        egui::pos2(center.x, center.y - 20.0),
        screen.height().min(screen.width()) * 0.34,
        egui::Color32::from_rgba_unmultiplied(49, 80, 129, 10),
    );

    // Floating top HUD.
    let top_bar = egui::Rect::from_min_size(
        egui::pos2(screen.left() + 18.0, screen.top() + 16.0),
        egui::vec2((screen.width() - 36.0).max(200.0), 48.0),
    );
    glass_panel(&painter, top_bar, 142);

    let back_rect = egui::Rect::from_min_size(
        top_bar.left_top() + egui::vec2(10.0, 8.0),
        egui::vec2(94.0, 32.0),
    );
    let back_response = small_button(ui, back_rect, "nexus_rng_back", "←  LIBRARY", MUTED);

    painter.text(
        egui::pos2(screen.center().x, top_bar.center().y),
        egui::Align2::CENTER_CENTER,
        "N E X U S   /   A U R A   S T O R A G E",
        egui::FontId::monospace(8.5),
        egui::Color32::from_rgb(149, 174, 198),
    );

    let inventory_rect = egui::Rect::from_min_size(
        top_bar.right_top() + egui::vec2(-140.0, 8.0),
        egui::vec2(128.0, 32.0),
    );
    let inventory_response = small_button(
        ui,
        inventory_rect,
        "nexus_rng_inventory",
        &format!("INVENTORY  {}", state.collection_size()),
        ACCENT,
    );
    if inventory_response.clicked() {
        state.inventory_open = !state.inventory_open;
    }

    // Resolve the held reveal only after the presentation has had time to play.
    let mut rolling = false;
    if let Some(started_at) = state.roll_started_at {
        let elapsed = (ui.ctx().input(|input| input.time) - started_at).max(0.0);
        if elapsed >= REVEAL_DURATION {
            state.complete_pending();
        } else {
            rolling = true;
        }
    }

    let selected_index = state.selected.or(state.latest);
    let aura = if rolling {
        UNKNOWN_AURA
    } else {
        selected_index.map(|index| AURAS[index]).unwrap_or(UNKNOWN_AURA)
    };

    let orb_center = egui::pos2(
        screen.center().x,
        screen.top() + screen.height() * 0.405,
    );
    let orb_radius = (screen.height().min(screen.width()) * 0.105).clamp(42.0, 78.0);
    paint_aura(&painter, orb_center, orb_radius, aura, time, rolling);

    let title = if rolling {
        "DECODING SIGNAL"
    } else if let Some(index) = selected_index {
        AURAS[index].name
    } else {
        "NO SIGNAL RECORDED"
    };
    let title_color = if rolling || selected_index.is_none() {
        MUTED
    } else {
        aura_color(aura)
    };
    painter.text(
        egui::pos2(screen.center().x, orb_center.y + orb_radius * 1.88),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(25.0),
        title_color,
    );

    let subtitle = if rolling {
        "A new signature is being resolved..."
    } else if let Some(index) = selected_index {
        AURAS[index].subtitle
    } else {
        "Press DISCOVER to unlock your first aura."
    };
    painter.text(
        egui::pos2(screen.center().x, orb_center.y + orb_radius * 2.25),
        egui::Align2::CENTER_CENTER,
        subtitle,
        egui::FontId::proportional(11.0),
        MUTED,
    );

    if let Some(index) = selected_index.filter(|_| !rolling) {
        let result = AURAS[index];
        painter.text(
            egui::pos2(screen.center().x, orb_center.y + orb_radius * 2.62),
            egui::Align2::CENTER_CENTER,
            result.rarity,
            egui::FontId::monospace(8.0),
            aura_color(result),
        );
    }

    // The primary action is intentionally a regular bottom-centre HUD button.
    let roll_width = 250.0_f32.min((screen.width() - 48.0).max(180.0));
    let roll_rect = egui::Rect::from_center_size(
        egui::pos2(screen.center().x, screen.bottom() - 82.0),
        egui::vec2(roll_width, 52.0),
    );
    let next = state.next_undiscovered();
    let can_roll = !rolling && next.is_some();
    let roll_response = ui.interact(
        roll_rect,
        egui::Id::new("nexus_rng_roll"),
        if can_roll { egui::Sense::click() } else { egui::Sense::hover() },
    );
    let roll_fill = if rolling {
        egui::Color32::from_rgba_unmultiplied(49, 67, 91, 196)
    } else if roll_response.hovered() && can_roll {
        egui::Color32::from_rgba_unmultiplied(61, 104, 151, 224)
    } else if can_roll {
        egui::Color32::from_rgba_unmultiplied(31, 65, 103, 194)
    } else {
        egui::Color32::from_rgba_unmultiplied(24, 37, 51, 160)
    };
    painter.rect_filled(roll_rect, 8.0, roll_fill);
    painter.rect_stroke(
        roll_rect,
        8.0,
        egui::Stroke::new(
            if roll_response.hovered() && can_roll { 1.35 } else { 0.85_f32 },
            egui::Color32::from_rgba_unmultiplied(
                139, 193, 237,
                if can_roll { 190 } else { 85 },
            ),
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        roll_rect.center(),
        egui::Align2::CENTER_CENTER,
        if rolling {
            "DISCOVERING..."
        } else if next.is_some() {
            "DISCOVER"
        } else {
            "COLLECTION COMPLETE"
        },
        egui::FontId::monospace(13.0),
        if can_roll { TEXT } else { MUTED },
    );
    if roll_response.hovered() && can_roll {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if roll_response.clicked() && can_roll {
        state.pending = next;
        state.roll_started_at = Some(ui.ctx().input(|input| input.time));
    }

    // A neutral progress status replaces odds and luck modifiers.
    let progress = state.collection_size() as f32 / AURA_COUNT as f32;
    let progress_rect = egui::Rect::from_center_size(
        egui::pos2(screen.center().x, screen.bottom() - 24.0),
        egui::vec2(210.0, 4.0),
    );
    painter.rect_filled(
        progress_rect,
        2.0,
        egui::Color32::from_rgba_unmultiplied(105, 130, 156, 48),
    );
    if progress > 0.0 {
        painter.rect_filled(
            egui::Rect::from_min_size(
                progress_rect.min,
                egui::vec2(progress_rect.width() * progress, progress_rect.height()),
            ),
            2.0,
            egui::Color32::from_rgba_unmultiplied(129, 188, 236, 205),
        );
    }
    painter.text(
        egui::pos2(screen.center().x, screen.bottom() - 38.0),
        egui::Align2::CENTER_CENTER,
        format!("COLLECTION  {} / {}", state.collection_size(), AURA_COUNT),
        egui::FontId::monospace(7.5),
        MUTED,
    );

    if state.inventory_open {
        show_inventory(ui, state, screen, time);
    }

    if rolling {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    }

    back_response.clicked()
}
