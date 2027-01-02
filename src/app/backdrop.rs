//! Animated backgrounds for the two library pages. Everything is built from
//! vertex-coloured meshes, so the gradients stay smooth at any window size.

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, pos2};

fn rgba(c: [u8; 3], a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

fn hash(i: u32, salt: u32) -> f32 {
    let mut v = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 65535.0
}

/// A strip between successive vertical slices, each slice being a list of
/// (y, colour) stops.
fn strip(painter: &egui::Painter, slices: &[(f32, Vec<(f32, Color32)>)]) {
    let mut mesh = Mesh::default();
    let Some(stops) = slices.first().map(|(_, s)| s.len() as u32) else { return };
    for (x, column) in slices {
        for (y, color) in column {
            mesh.colored_vertex(pos2(*x, *y), *color);
        }
    }
    for i in 0..slices.len() as u32 - 1 {
        for j in 0..stops - 1 {
            let a = i * stops + j;
            let b = a + stops;
            mesh.add_triangle(a, b, a + 1);
            mesh.add_triangle(a + 1, b, b + 1);
        }
    }
    painter.add(mesh);
}

fn gradient(painter: &egui::Painter, rect: Rect, stops: &[(f32, [u8; 3])]) {
    let column: Vec<_> = stops
        .iter()
        .map(|(t, c)| (rect.top() + rect.height() * t, rgba(*c, 255)))
        .collect();
    strip(painter, &[(rect.left(), column.clone()), (rect.right(), column)]);
}

/// A soft band of light that bends slowly across the screen.
#[allow(clippy::too_many_arguments)]
fn ribbon(painter: &egui::Painter, rect: Rect, time: f32, y: f32, depth: f32, color: [u8; 3], alpha: u8, phase: f32) {
    let slices: Vec<_> = (0..=64)
        .map(|i| {
            let u = i as f32 / 64.0;
            let wave = (u * 5.1 + phase + time * 0.11).sin() * 0.07
                + (u * 11.3 - phase + time * 0.07).sin() * 0.025;
            let centre = rect.top() + rect.height() * (y + wave);
            let thick = rect.height() * depth * (0.7 + 0.3 * (u * 7.0 + time * 0.19 + phase).sin());
            let fade = (u * std::f32::consts::PI).sin().max(0.0).powf(0.35);
            let core = (alpha as f32 * fade) as u8;
            (
                rect.left() + rect.width() * u,
                vec![
                    (centre - thick, rgba(color, 0)),
                    (centre, rgba(color, core)),
                    (centre + thick * 0.35, rgba(color, 0)),
                ],
            )
        })
        .collect();
    strip(painter, &slices);
}

fn motes(painter: &egui::Painter, rect: Rect, time: f32, count: u32, color: [u8; 3], rise: f32) {
    for i in 0..count {
        let x = hash(i, 1);
        let y = (hash(i, 2) - time * rise * (0.4 + hash(i, 3))).rem_euclid(1.0);
        let twinkle = 0.5 + 0.5 * (time * (0.6 + hash(i, 4)) + hash(i, 5) * 6.28).sin();
        let at: Pos2 = pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height());
        let radius = 0.5 + hash(i, 6).powi(3) * 1.6;
        painter.circle_filled(at, radius, rgba(color, (30.0 + 150.0 * twinkle * hash(i, 7)) as u8));
    }
}

fn ridge(painter: &egui::Painter, rect: Rect, base: f32, height: f32, salt: u32, top: [u8; 3], bottom: [u8; 3]) {
    let slices: Vec<_> = (0..=96)
        .map(|i| {
            let u = i as f32 / 96.0;
            let s = salt as f32;
            let shape = (u * 6.3 + s).sin() * 0.5 + (u * 15.7 + s * 2.3).sin() * 0.28
                + (u * 37.0 + s * 5.1).sin() * 0.10 + (hash(i, salt) - 0.5) * 0.08;
            let y = rect.top() + rect.height() * (base - height * (0.5 + shape * 0.5));
            (
                rect.left() + rect.width() * u,
                vec![(y, rgba(top, 255)), (rect.bottom(), rgba(bottom, 255))],
            )
        })
        .collect();
    strip(painter, &slices);
}

/// Regular library: a quiet polar night.
pub fn library(painter: &egui::Painter, rect: Rect, time: f32) {
    gradient(painter, rect, &[(0.0, [4, 6, 16]), (0.55, [9, 17, 36]), (1.0, [18, 34, 52])]);
    motes(painter, rect, time, 260, [196, 220, 255], 0.0);
    ribbon(painter, rect, time, 0.30, 0.24, [40, 190, 170], 46, 0.4);
    ribbon(painter, rect, time * 1.3, 0.42, 0.20, [86, 104, 220], 44, 2.9);
    ribbon(painter, rect, time * 0.8, 0.22, 0.14, [150, 90, 200], 30, 4.6);
    ridge(painter, rect, 0.93, 0.17, 3, [20, 38, 60], [10, 18, 30]);
    ridge(painter, rect, 1.00, 0.13, 8, [9, 17, 29], [4, 8, 14]);
}

/// Deluxe page: warm dark hall, slow shafts of gold light and floating dust.
pub fn deluxe(painter: &egui::Painter, rect: Rect, time: f32) {
    gradient(painter, rect, &[(0.0, [24, 16, 10]), (0.5, [13, 9, 10]), (1.0, [6, 4, 6])]);

    let source = pos2(rect.center().x, rect.top() - rect.height() * 0.22);
    let reach = rect.height() * 1.5;
    for i in 0..11 {
        let sway = (time * 0.09 + i as f32 * 1.7).sin() * 0.035;
        let angle = (i as f32 - 5.0) * 0.17 + sway;
        let half = 0.022 + hash(i, 9) * 0.028;
        let glow = 7.0 + 6.0 * (0.5 + 0.5 * (time * 0.23 + i as f32).sin());
        let end = |a: f32| source + egui::vec2(a.sin(), a.cos()) * reach;
        let mut mesh = Mesh::default();
        mesh.colored_vertex(source, rgba([255, 196, 108], glow as u8 * 2));
        mesh.colored_vertex(end(angle - half), rgba([255, 170, 90], 0));
        mesh.colored_vertex(end(angle), rgba([255, 184, 100], (glow * 0.7) as u8));
        mesh.colored_vertex(end(angle + half), rgba([255, 170, 90], 0));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(mesh);
    }

    ribbon(painter, rect, time, 0.72, 0.16, [196, 138, 62], 30, 1.2);
    ribbon(painter, rect, time * 0.7, 0.86, 0.20, [150, 52, 58], 40, 3.8);
    motes(painter, rect, time, 150, [255, 214, 150], 0.012);
}
