use eframe::egui;
use rand::Rng;

const BG: egui::Color32 = egui::Color32::from_rgb(5, 8, 15);
const PANEL: egui::Color32 = egui::Color32::from_rgb(9, 15, 25);
const TEXT: egui::Color32 = egui::Color32::from_rgb(229, 239, 247);
const MUTED: egui::Color32 = egui::Color32::from_rgb(112, 132, 151);
const VIOLET: egui::Color32 = egui::Color32::from_rgb(183, 142, 255);

#[derive(Clone, Copy)]
struct Aura {
    name: &'static str,
    rarity: &'static str,
    chance: &'static str,
    color: [u8; 3],
    subtitle: &'static str,
    weight: u32,
}

const AURAS: [Aura; 6] = [
    Aura {
        name: "STATIC",
        rarity: "COMMON",
        chance: "1 IN 2",
        color: [151, 174, 193],
        subtitle: "A quiet shimmer in the signal noise.",
        weight: 500_000,
    },
    Aura {
        name: "EMBER",
        rarity: "UNCOMMON",
        chance: "1 IN 4",
        color: [244, 139, 76],
        subtitle: "A warm spark that refuses to fade.",
        weight: 250_000,
    },
    Aura {
        name: "TIDAL",
        rarity: "RARE",
        chance: "1 IN 7",
        color: [78, 198, 211],
        subtitle: "A slow current suspended in the air.",
        weight: 150_000,
    },
    Aura {
        name: "RIFT",
        rarity: "EPIC",
        chance: "1 IN 14",
        color: [169, 112, 255],
        subtitle: "A fracture in the space around you.",
        weight: 70_000,
    },
    Aura {
        name: "SOLAR CROWN",
        rarity: "LEGENDARY",
        chance: "1 IN 40",
        color: [255, 202, 105],
        subtitle: "A miniature sunrise with a will of its own.",
        weight: 25_000,
    },
    Aura {
        name: "NULL//STAR",
        rarity: "MYTHIC",
        chance: "1 IN 200",
        color: [247, 113, 192],
        subtitle: "A signal from somewhere outside the index.",
        weight: 5_000,
    },
];

#[derive(Default)]
pub struct RngPage {
    latest: Option<usize>,
    pending: Option<usize>,
    roll_started_at: Option<f64>,
    rolls: u64,
}

fn pick_aura() -> usize {
    let value = rand::rng().random_range(0_u32..1_000_000_u32);
    let mut cumulative = 0_u32;
    for (index, aura) in AURAS.iter().enumerate() {
        cumulative += aura.weight;
        if value < cumulative {
            return index;
        }
    }
    AURAS.len() - 1
}

fn rarity_color(aura: Aura) -> egui::Color32 {
    egui::Color32::from_rgb(aura.color[0], aura.color[1], aura.color[2])
}

fn paint_aura(painter: &egui::Painter, center: egui::Pos2, radius: f32, aura: Aura, time: f32, rolling: bool) {
    let color = rarity_color(aura);
    let pulse = 0.5 + 0.5 * (time * if rolling { 8.0 } else { 1.8 }).sin();
    let halo = radius * (1.25 + pulse * 0.18);

    painter.circle_filled(
        center,
        halo,
        egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2],
            if rolling { 19 } else { 29 },
        ),
    );
    painter.circle_stroke(
        center,
        radius * 1.48,
        egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], 95,
        )),
    );
    painter.circle_stroke(
        center,
        radius * 1.23,
        egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], 150,
        )),
    );

    for index in 0..12 {
        let angle = index as f32 * std::f32::consts::TAU / 12.0
            + time * if rolling { 1.3 } else { 0.12 };
        let inner = radius * 1.34;
        let outer = radius * if index % 3 == 0 { 1.66 } else { 1.53 };
        let start = center + egui::vec2(angle.cos() * inner, angle.sin() * inner);
        let end = center + egui::vec2(angle.cos() * outer, angle.sin() * outer);
        painter.line_segment(
            [start, end],
            egui::Stroke::new(
                if index % 3 == 0 { 1.7 } else { 0.9 },
                egui::Color32::from_rgba_unmultiplied(
                    aura.color[0], aura.color[1], aura.color[2],
                    if index % 3 == 0 { 205 } else { 115 },
                ),
            ),
        );
    }

    painter.circle_filled(
        center,
        radius,
        egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], 37,
        ),
    );
    painter.circle_stroke(
        center,
        radius * 0.72,
        egui::Stroke::new(1.2, color),
    );
    painter.circle_filled(
        center,
        radius * 0.43,
        egui::Color32::from_rgba_unmultiplied(
            aura.color[0], aura.color[1], aura.color[2], (105.0 + pulse * 80.0) as u8,
        ),
    );
    painter.circle_filled(center, radius * 0.19, egui::Color32::WHITE);

    // Small orbiting points make each aura read as an energy signature.
    for index in 0..4 {
        let angle = time * (if index % 2 == 0 { 0.7 } else { -0.5 })
            + index as f32 * std::f32::consts::FRAC_PI_2;
        let orbit = radius * 1.10;
        let point = center + egui::vec2(angle.cos() * orbit, angle.sin() * orbit);
        painter.circle_filled(
            point,
            if index % 2 == 0 { 3.0 } else { 2.0 },
            color,
        );
    }
}

pub fn show(ui: &mut egui::Ui, state: &mut RngPage) -> bool {
    let screen = ui.max_rect();
    let painter = ui.painter_at(screen);
    let time = ui.ctx().input(|input| input.time) as f32;

    painter.rect_filled(screen, 0.0, BG);
    // Faint technical grid; it keeps the page grounded in the NEXUS visual language.
    let grid = egui::Color32::from_rgba_unmultiplied(73, 100, 130, 17);
    let spacing = 54.0;
    let offset = (time * 3.0).rem_euclid(spacing);
    let mut x = screen.left() - spacing + offset;
    while x < screen.right() {
        painter.line_segment(
            [egui::pos2(x, screen.top()), egui::pos2(x, screen.bottom())],
            egui::Stroke::new(0.6, grid),
        );
        x += spacing;
    }
    let mut y = screen.top() - spacing + offset;
    while y < screen.bottom() {
        painter.line_segment(
            [egui::pos2(screen.left(), y), egui::pos2(screen.right(), y)],
            egui::Stroke::new(0.6, grid),
        );
        y += spacing;
    }

    let back_rect = egui::Rect::from_min_size(
        screen.left_top() + egui::vec2(24.0, 22.0),
        egui::vec2(112.0, 34.0),
    );
    let back_response = ui.interact(
        back_rect,
        egui::Id::new("nexus_rng_back"),
        egui::Sense::click(),
    );
    let back_color = if back_response.hovered() {
        egui::Color32::from_rgb(190, 215, 232)
    } else {
        MUTED
    };
    painter.rect_filled(
        back_rect,
        6.0,
        egui::Color32::from_rgba_unmultiplied(23, 34, 48, if back_response.hovered() { 230 } else { 165 }),
    );
    painter.rect_stroke(
        back_rect,
        6.0,
        egui::Stroke::new(0.8, egui::Color32::from_rgba_unmultiplied(112, 151, 179, 125)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        back_rect.center(),
        egui::Align2::CENTER_CENTER,
        "←  LIBRARY",
        egui::FontId::monospace(9.0),
        back_color,
    );
    if back_response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let panel_width = screen.width().min(940.0).max(300.0);
    let panel_height = screen.height().sub(68.0).max(390.0).min(690.0);
    let panel = egui::Rect::from_center_size(
        egui::pos2(screen.center().x, screen.center().y + 8.0),
        egui::vec2(panel_width, panel_height),
    );
    painter.rect_filled(panel, 15.0, PANEL);
    painter.rect_stroke(
        panel,
        15.0,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(37, 57, 78)),
        egui::StrokeKind::Inside,
    );

    // Corner brackets and header strip.
    let bracket = 18.0;
    let bracket_color = egui::Color32::from_rgb(111, 154, 187);
    for (a, b) in [
        (panel.left_top() + egui::vec2(12.0, 0.0), panel.left_top() + egui::vec2(12.0 + bracket, 0.0)),
        (panel.left_top() + egui::vec2(0.0, 12.0), panel.left_top() + egui::vec2(0.0, 12.0 + bracket)),
        (panel.right_top() + egui::vec2(-12.0, 0.0), panel.right_top() + egui::vec2(-12.0 - bracket, 0.0)),
        (panel.right_bottom() + egui::vec2(-12.0, 0.0), panel.right_bottom() + egui::vec2(-12.0 - bracket, 0.0)),
    ] {
        painter.line_segment([a, b], egui::Stroke::new(1.2, bracket_color));
    }

    let scale = (panel.height() / 690.0).clamp(0.62, 1.0);
    let center_x = panel.center().x;
    painter.text(
        egui::pos2(center_x, panel.top() + 38.0 * scale),
        egui::Align2::CENTER_CENTER,
        "N E X U S   /   A U R A   S Y N T H E S I S",
        egui::FontId::monospace(10.0 * scale),
        egui::Color32::from_rgb(111, 147, 174),
    );
    painter.text(
        egui::pos2(center_x, panel.top() + 66.0 * scale),
        egui::Align2::CENTER_CENTER,
        "RNG CHAMBER",
        egui::FontId::proportional(27.0 * scale),
        TEXT,
    );
    painter.line_segment(
        [
            egui::pos2(panel.left() + 38.0, panel.top() + 91.0 * scale),
            egui::pos2(panel.right() - 38.0, panel.top() + 91.0 * scale),
        ],
        egui::Stroke::new(0.8, egui::Color32::from_rgb(36, 57, 78)),
    );

    let mut rolling_elapsed = None;
    if let Some(started_at) = state.roll_started_at {
        let elapsed = (ui.ctx().input(|input| input.time) - started_at).max(0.0);
        if elapsed >= 1.75 {
            state.latest = state.pending.take();
            state.roll_started_at = None;
        } else {
            rolling_elapsed = Some(elapsed as f32);
        }
    }
    let rolling = rolling_elapsed.is_some();

    let preview_index = if rolling {
        ((time * 16.0).floor() as usize) % AURAS.len()
    } else {
        state.latest.unwrap_or(0)
    };
    let aura = AURAS[preview_index];
    let orb_center = egui::pos2(center_x, panel.top() + 222.0 * scale);
    let orb_radius = 59.0 * scale;
    paint_aura(&painter, orb_center, orb_radius, aura, time, rolling);

    let title = if rolling {
        "SEARCHING THE FIELD..."
    } else if let Some(index) = state.latest {
        AURAS[index].name
    } else {
        "NO AURA DETECTED"
    };
    let title_color = if rolling { rarity_color(aura) } else if state.latest.is_some() {
        rarity_color(aura)
    } else {
        MUTED
    };
    painter.text(
        egui::pos2(center_x, panel.top() + 318.0 * scale),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(23.0 * scale),
        title_color,
    );

    let detail = if rolling {
        "Decoding an unknown signature"
    } else if let Some(index) = state.latest {
        AURAS[index].subtitle
    } else {
        "Press ROLL to discover your first aura"
    };
    painter.text(
        egui::pos2(center_x, panel.top() + 347.0 * scale),
        egui::Align2::CENTER_CENTER,
        detail,
        egui::FontId::proportional(11.0 * scale),
        MUTED,
    );

    if let Some(index) = state.latest.filter(|_| !rolling) {
        let result = AURAS[index];
        let badge_rect = egui::Rect::from_center_size(
            egui::pos2(center_x, panel.top() + 378.0 * scale),
            egui::vec2(156.0 * scale, 23.0 * scale),
        );
        painter.rect_filled(
            badge_rect,
            11.0,
            egui::Color32::from_rgba_unmultiplied(
                result.color[0], result.color[1], result.color[2], 28,
            ),
        );
        painter.rect_stroke(
            badge_rect,
            11.0,
            egui::Stroke::new(0.8, egui::Color32::from_rgba_unmultiplied(
                result.color[0], result.color[1], result.color[2], 115,
            )),
            egui::StrokeKind::Inside,
        );
        painter.text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("{}  ·  {}", result.rarity, result.chance),
            egui::FontId::monospace(8.0 * scale),
            rarity_color(result),
        );
    }

    let roll_rect = egui::Rect::from_center_size(
        egui::pos2(center_x, panel.top() + 438.0 * scale),
        egui::vec2(252.0 * scale, 52.0 * scale),
    );
    let roll_response = ui.interact(
        roll_rect,
        egui::Id::new("nexus_rng_roll"),
        if rolling { egui::Sense::hover() } else { egui::Sense::click() },
    );
    let roll_fill = if rolling {
        egui::Color32::from_rgb(46, 39, 67)
    } else if roll_response.hovered() {
        egui::Color32::from_rgb(91, 62, 141)
    } else {
        egui::Color32::from_rgb(64, 45, 99)
    };
    painter.rect_filled(roll_rect, 9.0, roll_fill);
    painter.rect_stroke(
        roll_rect,
        9.0,
        egui::Stroke::new(
            if roll_response.hovered() { 1.5 } else { 1.0 },
            egui::Color32::from_rgb(177, 139, 247),
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        roll_rect.center(),
        egui::Align2::CENTER_CENTER,
        if rolling { "ROLLING..." } else { "✦   ROLL AURA   ✦" },
        egui::FontId::monospace(12.0 * scale),
        egui::Color32::from_rgb(238, 225, 255),
    );
    if roll_response.hovered() && !rolling {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if roll_response.clicked() && !rolling {
        state.pending = Some(pick_aura());
        state.roll_started_at = Some(ui.ctx().input(|input| input.time));
        state.rolls = state.rolls.saturating_add(1);
    }

    painter.text(
        egui::pos2(center_x, panel.top() + 477.0 * scale),
        egui::Align2::CENTER_CENTER,
        format!("TOTAL ROLLS  /  {:04}", state.rolls),
        egui::FontId::monospace(8.0 * scale),
        MUTED,
    );

    painter.line_segment(
        [
            egui::pos2(panel.left() + 38.0, panel.top() + 505.0 * scale),
            egui::pos2(panel.right() - 38.0, panel.top() + 505.0 * scale),
        ],
        egui::Stroke::new(0.8, egui::Color32::from_rgb(36, 57, 78)),
    );
    painter.text(
        egui::pos2(center_x, panel.top() + 526.0 * scale),
        egui::Align2::CENTER_CENTER,
        "AURA FREQUENCIES",
        egui::FontId::monospace(8.0 * scale),
        egui::Color32::from_rgb(117, 142, 165),
    );

    let odds_width = (panel.width() - 64.0 * scale) / AURAS.len() as f32;
    let odds_y = panel.top() + 565.0 * scale;
    for (index, aura) in AURAS.iter().enumerate() {
        let x = panel.left() + 32.0 * scale + odds_width * (index as f32 + 0.5);
        let color = rarity_color(*aura);
        painter.circle_filled(
            egui::pos2(x, odds_y - 9.0 * scale),
            3.2 * scale,
            color,
        );
        painter.text(
            egui::pos2(x, odds_y + 5.0 * scale),
            egui::Align2::CENTER_CENTER,
            aura.rarity,
            egui::FontId::monospace(7.0 * scale),
            color,
        );
        painter.text(
            egui::pos2(x, odds_y + 20.0 * scale),
            egui::Align2::CENTER_CENTER,
            aura.chance,
            egui::FontId::monospace(7.0 * scale),
            MUTED,
        );
    }

    if rolling {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    }
    back_response.clicked()
}
