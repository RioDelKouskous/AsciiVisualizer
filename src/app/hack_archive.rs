use eframe::egui;

const BG: egui::Color32 = egui::Color32::from_rgb(4, 6, 11);
const PANEL: egui::Color32 = egui::Color32::from_rgba_unmultiplied_const(9, 13, 21, 76);
const PANEL_HI: egui::Color32 = egui::Color32::from_rgba_unmultiplied_const(17, 18, 29, 94);
const PANEL_DEEP: egui::Color32 = egui::Color32::from_rgba_unmultiplied_const(6, 8, 15, 82);
const RED: egui::Color32 = egui::Color32::from_rgb(245, 55, 69);
const RED_BRIGHT: egui::Color32 = egui::Color32::from_rgb(255, 91, 91);
const RED_DIM: egui::Color32 = egui::Color32::from_rgb(116, 37, 50);
const TEXT: egui::Color32 = egui::Color32::from_rgb(222, 229, 237);
const MUTED: egui::Color32 = egui::Color32::from_rgb(111, 126, 145);
const FAINT: egui::Color32 = egui::Color32::from_rgb(58, 70, 87);
const GREEN: egui::Color32 = egui::Color32::from_rgb(105, 178, 139);

#[derive(Clone, Copy)]
struct ArchiveFile {
    code: &'static str,
    title: &'static str,
    category: &'static str,
    classification: &'static str,
    size: &'static str,
    checksum: &'static str,
    bars: [f32; 5],
}

const FILES: [ArchiveFile; 6] = [
    ArchiveFile {
        code: "NODE_0001.BIN",
        title: "ORIGIN TRACE",
        category: "CORE RECORD",
        classification: "CLASSIFIED",
        size: "04.8 KB",
        checksum: "7F-A2-??-91",
        bars: [0.91, 0.63, 0.82, 0.46, 0.74],
    },
    ArchiveFile {
        code: "MEM_0017.DAT",
        title: "MEMORY FRAGMENT",
        category: "DATA FRAGMENT",
        classification: "REDACTED",
        size: "12.2 KB",
        checksum: "C0-??-18-3B",
        bars: [0.72, 0.94, 0.51, 0.78, 0.58],
    },
    ArchiveFile {
        code: "ENTITY_04.LOG",
        title: "ENTITY INDEX",
        category: "ENTITY RECORD",
        classification: "RESTRICTED",
        size: "08.1 KB",
        checksum: "04-EE-??-02",
        bars: [0.88, 0.48, 0.71, 0.59, 0.84],
    },
    ArchiveFile {
        code: "INCIDENT_???.RPT",
        title: "INCIDENT REPORT",
        category: "EVENT LOG",
        classification: "SEALED",
        size: "??.? KB",
        checksum: "UNAVAILABLE",
        bars: [0.58, 0.86, 0.63, 0.91, 0.43],
    },
    ArchiveFile {
        code: "NULL_PROTO.SYS",
        title: "NULL PROTOCOL",
        category: "SYSTEM FILE",
        classification: "REDACTED",
        size: "16.0 KB",
        checksum: "00-00-??-00",
        bars: [0.79, 0.55, 0.96, 0.47, 0.69],
    },
    ArchiveFile {
        code: "SIGNAL_0000.BIN",
        title: "UNKNOWN SIGNAL",
        category: "UNRESOLVED",
        classification: "UNRESOLVED",
        size: "??.? KB",
        checksum: "NO SIGNATURE",
        bars: [0.64, 0.83, 0.46, 0.73, 0.52],
    },
];

fn stroke(color: egui::Color32, width: f32) -> egui::Stroke {
    egui::Stroke::new(width, color)
}

fn draw_lock(painter: &egui::Painter, center: egui::Pos2, scale: f32, color: egui::Color32) {
    let shackle_center = center + egui::vec2(0.0, -scale * 0.12);
    painter.circle_stroke(shackle_center, scale * 0.29, stroke(color, 1.35));
    let body = egui::Rect::from_center_size(
        center + egui::vec2(0.0, scale * 0.18),
        egui::vec2(scale * 0.72, scale * 0.56),
    );
    painter.rect_filled(body, scale * 0.08, egui::Color32::from_rgba_unmultiplied(28, 14, 23, 205));
    painter.rect_stroke(body, scale * 0.08, stroke(color, 1.2), egui::StrokeKind::Inside);
    painter.circle_filled(center + egui::vec2(0.0, scale * 0.12), scale * 0.055, color);
    painter.line_segment(
        [center + egui::vec2(0.0, scale * 0.16), center + egui::vec2(0.0, scale * 0.29)],
        stroke(color, 1.1),
    );
}

fn draw_corner_marks(painter: &egui::Painter, rect: egui::Rect, color: egui::Color32, length: f32) {
    let l = length;
    let points = [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.left_bottom(), 1.0, -1.0),
        (rect.right_bottom(), -1.0, -1.0),
    ];
    for (point, sx, sy) in points {
        painter.line_segment(
            [point, point + egui::vec2(l * sx, 0.0)],
            stroke(color, 1.1),
        );
        painter.line_segment(
            [point, point + egui::vec2(0.0, l * sy)],
            stroke(color, 1.1),
        );
    }
}

fn draw_redaction(painter: &egui::Painter, rect: egui::Rect, bars: &[f32], alpha: u8) {
    let base = egui::Color32::from_rgba_unmultiplied(155, 40, 56, alpha);
    let edge = egui::Color32::from_rgba_unmultiplied(218, 55, 67, alpha.saturating_sub(22));
    let gap = 5.0;
    let bar_h = ((rect.height() - gap * (bars.len().saturating_sub(1)) as f32)
        / bars.len().max(1) as f32)
        .max(2.0);
    for (index, ratio) in bars.iter().enumerate() {
        let y = rect.top() + index as f32 * (bar_h + gap);
        let width = (rect.width() * ratio.clamp(0.12, 1.0)).max(4.0);
        let bar = egui::Rect::from_min_size(egui::pos2(rect.left(), y), egui::vec2(width, bar_h));
        painter.rect_filled(bar, 1.0, base);
        painter.line_segment(
            [bar.left_bottom(), bar.right_bottom()],
            stroke(edge, 0.55),
        );
    }
}

#[derive(Clone, Copy)]
struct MatrixColumn {
    x: f32,
    speed: f32,
    phase: f32,
    length: usize,
    spacing: f32,
    seed: u32,
}

// A small deterministic hash gives every stream its own stable random-looking
// properties without storing mutable RNG state in the egui paint function.
fn matrix_hash(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^ (value >> 16)
}

fn matrix_random(seed: u32) -> f32 {
    matrix_hash(seed) as f32 / u32::MAX as f32
}

fn matrix_columns(screen_width: f32, screen_height: f32) -> Vec<MatrixColumn> {
    let mut columns = Vec::new();
    let mut index = 0_u32;
    let mut x = matrix_random(0xA341_316C) * 18.0 - 4.0;

    while x < screen_width + 20.0 {
        let seed = matrix_hash(index.wrapping_mul(0x9E37_79B9) ^ 0xC801_3EA4);
        let phase = matrix_random(seed ^ 0xAD90_777D) * (screen_height + 320.0);
        let speed = 25.0 + matrix_random(seed ^ 0x7E95_761E) * 63.0;
        let length = 6 + (matrix_random(seed ^ 0x4CF5_AD43) * 11.0) as usize;
        let spacing = 11.0 + matrix_random(seed ^ 0xB529_7A4D) * 7.5;

        columns.push(MatrixColumn {
            x,
            speed,
            phase,
            length,
            spacing,
            seed,
        });

        // Uneven gaps prevent the rain from forming a rigid vertical grid.
        let gap = 19.0 + matrix_random(seed ^ 0x68E3_1DA4) * 23.0;
        x += gap;
        index = index.wrapping_add(1);
    }

    columns
}

// Shared glyph generator for the crisp rain and the blurred glass backdrop.
// Independent phases, speeds, spacing, lengths and refresh rates remove the
// synchronized diagonal/wave effect from the previous implementation.
fn for_each_matrix_glyph(
    screen_width: f32,
    screen_height: f32,
    time: f32,
    mut draw: impl FnMut(f32, f32, bool, u8),
) {
    for column in matrix_columns(screen_width, screen_height) {
        let stream_height = screen_height + 300.0;
        let head = (time * column.speed + column.phase).rem_euclid(stream_height) - 145.0;
        let refresh_rate = 0.55 + matrix_random(column.seed ^ 0x1B56_C4E9) * 2.1;
        let refresh_phase = matrix_random(column.seed ^ 0x5D58_8B65) * 13.0;
        let glyph_tick = (time * refresh_rate + refresh_phase) as u32;

        for row in 0..column.length {
            let row_seed = column.seed ^ (row as u32).wrapping_mul(0x85EB_CA6B);
            let dropout = matrix_random(row_seed ^ 0x27D4_EB2F);
            if row > 1 && dropout < 0.13 {
                continue;
            }

            let jitter = (matrix_random(row_seed ^ 0x1656_67B1) - 0.5) * 4.8;
            let y = head - row as f32 * column.spacing + jitter;
            if y < -18.0 || y > screen_height + 18.0 {
                continue;
            }

            // Characters flicker independently rather than changing in one
            // synchronized frame-wide rhythm.
            let bit_seed = matrix_hash(
                row_seed
                    ^ glyph_tick.wrapping_mul(0x27D4_EB2D)
                    ^ (glyph_tick.rotate_left((row % 31) as u32)),
            );
            let is_one = bit_seed & 1 != 0;
            let trail = 1.0 - row as f32 / column.length.max(1) as f32;
            let alpha = if row == 0 {
                (62.0 + matrix_random(row_seed ^ glyph_tick) * 42.0) as u8
            } else {
                (7.0 + trail * (17.0 + matrix_random(row_seed ^ 0xD3A2_646C) * 23.0)) as u8
            };

            draw(column.x, y, is_one, alpha);
        }
    }
}

fn draw_red_matrix_rain(painter: &egui::Painter, screen: egui::Rect, time: f32) {
    for_each_matrix_glyph(screen.width(), screen.height(), time, |x, y, is_one, alpha| {
        let color = if alpha > 55 {
            egui::Color32::from_rgba_unmultiplied(255, 72, 83, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(190, 30, 48, alpha)
        };
        painter.text(
            egui::pos2(screen.left() + x, screen.top() + y),
            egui::Align2::CENTER_CENTER,
            if is_one { "1" } else { "0" },
            egui::FontId::monospace(12.0),
            color,
        );
    });

    // Low-opacity red haze gives the falling glyphs a soft, distant glow.
    let haze = egui::Color32::from_rgba_unmultiplied(120, 8, 22, 13);
    painter.rect_filled(screen, 0.0, haze);
}

#[derive(Clone)]
struct BlurCache {
    texture: egui::TextureHandle,
    size: (usize, usize),
    updated_at: f32,
}

fn blend_pixel(pixels: &mut [egui::Color32], width: usize, height: usize, x: i32, y: i32,
               rgb: [u8; 3], alpha: u8) {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 { return; }
    let index = y as usize * width + x as usize;
    let old = pixels[index];
    let a = alpha as f32 / 255.0;
    pixels[index] = egui::Color32::from_rgb(
        (old.r() as f32 * (1.0-a) + rgb[0] as f32 * a) as u8,
        (old.g() as f32 * (1.0-a) + rgb[1] as f32 * a) as u8,
        (old.b() as f32 * (1.0-a) + rgb[2] as f32 * a) as u8,
    );
}

fn draw_blur_glyph(pixels: &mut [egui::Color32], width: usize, height: usize,
                   x: i32, y: i32, one: bool, alpha: u8) {
    const ZERO: [[u8; 3]; 5] = [
        [1,1,1], [1,0,1], [1,0,1], [1,0,1], [1,1,1],
    ];
    const ONE: [[u8; 3]; 5] = [
        [0,1,0], [1,1,0], [0,1,0], [0,1,0], [1,1,1],
    ];
    let glyph = if one { &ONE } else { &ZERO };
    for (row, bits) in glyph.iter().enumerate() {
        for (col, bit) in bits.iter().enumerate() {
            if *bit != 0 {
                blend_pixel(pixels, width, height, x + col as i32, y + row as i32,
                    [255, 42, 59], alpha);
            }
        }
    }
}

fn blur_color_image(source: &[egui::Color32], width: usize, height: usize) -> Vec<egui::Color32> {
    // Small separable Gaussian kernel. The source is intentionally downsampled,
    // so this produces a soft 10-15 px backdrop blur at normal UI scale.
    const K: [f32; 5] = [0.06136, 0.24477, 0.38774, 0.24477, 0.06136];
    let mut horizontal = vec![egui::Color32::BLACK; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut r=0.0; let mut g=0.0; let mut b=0.0;
            for (ki, weight) in K.iter().enumerate() {
                let sx = (x as isize + ki as isize - 2).clamp(0, width as isize - 1) as usize;
                let c = source[y*width+sx];
                r += c.r() as f32 * weight; g += c.g() as f32 * weight; b += c.b() as f32 * weight;
            }
            horizontal[y*width+x] = egui::Color32::from_rgb(r as u8, g as u8, b as u8);
        }
    }
    let mut output = vec![egui::Color32::BLACK; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut r=0.0; let mut g=0.0; let mut b=0.0;
            for (ki, weight) in K.iter().enumerate() {
                let sy = (y as isize + ki as isize - 2).clamp(0, height as isize - 1) as usize;
                let c = horizontal[sy*width+x];
                r += c.r() as f32 * weight; g += c.g() as f32 * weight; b += c.b() as f32 * weight;
            }
            output[y*width+x] = egui::Color32::from_rgb(r as u8, g as u8, b as u8);
        }
    }
    output
}

fn blurred_binary_texture(ctx: &egui::Context, screen: egui::Rect, time: f32) -> egui::TextureHandle {
    // Keep the backdrop texture cheaper than the crisp foreground layer, but
    // refresh it on every UI frame. The old 120 ms cache interval made the
    // rain visible through the glass jump at roughly 8 FPS while the uncovered
    // rain continued at the full repaint rate.
    let width = ((screen.width() / 5.0).round() as usize).clamp(160, 480);
    let height = ((screen.height() / 5.0).round() as usize).clamp(96, 320);
    let id = egui::Id::new("nexus_archive_blurred_binary_backdrop");
    let existing = ctx.data(|data| data.get_temp::<BlurCache>(id));
    let refresh = existing
        .as_ref()
        .map(|cache| cache.size != (width, height) || time > cache.updated_at)
        .unwrap_or(true);

    if !refresh {
        return existing.expect("cache exists when refresh is false").texture;
    }

    let mut pixels = vec![egui::Color32::from_rgb(4, 6, 11); width * height];
    for_each_matrix_glyph(screen.width(), screen.height(), time, |x_screen, y_screen, is_one, alpha| {
        let x = (x_screen / screen.width().max(1.0) * width as f32).round() as i32;
        let y = (y_screen / screen.height().max(1.0) * height as f32).round() as i32;
        // The blurred texture carries a little more light than the crisp layer,
        // so the red streams remain visible through the translucent panels.
        let blur_alpha = if alpha > 55 {
            alpha.saturating_add(38)
        } else {
            alpha.saturating_add(16)
        };
        draw_blur_glyph(&mut pixels, width, height, x, y, is_one, blur_alpha);
    });
    let blurred = blur_color_image(&pixels, width, height);
    let image = egui::ColorImage::new([width, height], blurred);
    let texture = if let Some(mut cache) = existing {
        cache.texture.set(image, egui::TextureOptions::LINEAR);
        cache.size = (width, height);
        cache.updated_at = time;
        let texture = cache.texture.clone();
        ctx.data_mut(|data| data.insert_temp(id, cache));
        texture
    } else {
        let texture = ctx.load_texture("nexus_archive_glass_blur", image, egui::TextureOptions::LINEAR);
        ctx.data_mut(|data| data.insert_temp(id, BlurCache { texture: texture.clone(), size: (width,height), updated_at: time }));
        texture
    };
    texture
}

fn draw_glass_panel(painter: &egui::Painter, rect: egui::Rect, screen: egui::Rect,
                    texture: &egui::TextureHandle, radius: f32, tint: egui::Color32,
                    border: egui::Color32) {
    let uv = egui::Rect::from_min_max(
        egui::pos2(((rect.left()-screen.left())/screen.width().max(1.0)).clamp(0.0,1.0),
                   ((rect.top()-screen.top())/screen.height().max(1.0)).clamp(0.0,1.0)),
        egui::pos2(((rect.right()-screen.left())/screen.width().max(1.0)).clamp(0.0,1.0),
                   ((rect.bottom()-screen.top())/screen.height().max(1.0)).clamp(0.0,1.0)),
    );
    painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
    painter.rect_filled(rect, radius, tint);
    painter.line_segment(
        [rect.left_top()+egui::vec2(12.0,1.0), rect.right_top()+egui::vec2(-12.0,1.0)],
        stroke(egui::Color32::from_rgba_unmultiplied(255, 218, 223, 25), 0.65),
    );
    painter.rect_stroke(rect, radius, stroke(border, 0.85), egui::StrokeKind::Inside);
}

pub fn show(ui: &mut egui::Ui) -> bool {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|input| input.time) as f32;
    let screen = ui.max_rect();
    let painter = ui.painter().clone();
    let blur_texture = blurred_binary_texture(&ctx, screen, time);
    let mut back_requested = false;

    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(&painter, screen, time);

    // Subtle engineering grid with a low-contrast moving scan line.
    let grid = egui::Color32::from_rgba_unmultiplied(74, 91, 112, 17);
    let mut gx = screen.left() + 8.0;
    while gx < screen.right() {
        painter.line_segment(
            [egui::pos2(gx, screen.top()), egui::pos2(gx, screen.bottom())],
            stroke(grid, 0.55),
        );
        gx += 38.0;
    }
    let mut gy = screen.top() + 8.0;
    while gy < screen.bottom() {
        painter.line_segment(
            [egui::pos2(screen.left(), gy), egui::pos2(screen.right(), gy)],
            stroke(grid, 0.55),
        );
        gy += 38.0;
    }
    let sweep_x = screen.left() + (time * 26.0).rem_euclid(screen.width().max(1.0));
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(sweep_x - 26.0, screen.top()),
            egui::pos2(sweep_x + 26.0, screen.bottom()),
        ),
        0.0,
        egui::Color32::from_rgba_unmultiplied(235, 38, 58, 5),
    );

    let frame_rect = screen.shrink(14.0);
    painter.rect_stroke(
        frame_rect,
        7.0,
        stroke(egui::Color32::from_rgb(42, 51, 65), 1.0),
        egui::StrokeKind::Inside,
    );
    draw_corner_marks(&painter, frame_rect.shrink(1.0), egui::Color32::from_rgb(151, 48, 62), 18.0);

    // Header / system identity.
    let header = egui::Rect::from_min_max(
        egui::pos2(screen.left() + 26.0, screen.top() + 22.0),
        egui::pos2(screen.right() - 26.0, screen.top() + 116.0),
    );
    draw_glass_panel(&painter, header, screen, &blur_texture, 6.0,
        egui::Color32::from_rgba_unmultiplied(7, 10, 17, 72), FAINT);
    painter.rect_filled(
        egui::Rect::from_min_size(header.left_top(), egui::vec2(3.0, header.height())),
        0.0,
        RED,
    );

    painter.text(
        header.left_top() + egui::vec2(24.0, 25.0),
        egui::Align2::LEFT_CENTER,
        "N E X U S   /   INTERNAL NETWORK",
        egui::FontId::monospace(10.8),
        MUTED,
    );
    painter.text(
        header.left_top() + egui::vec2(24.0, 57.0),
        egui::Align2::LEFT_CENTER,
        "RESTRICTED ARCHIVE",
        egui::FontId::proportional(26.4),
        TEXT,
    );
    painter.text(
        header.left_bottom() + egui::vec2(24.0, -12.0),
        egui::Align2::LEFT_CENTER,
        "RECOVERED DATASETS  /  LOCAL SESSION",
        egui::FontId::monospace(9.0),
        RED_DIM,
    );

    let status_rect = egui::Rect::from_min_size(
        egui::pos2(header.right() - 270.0, header.top() + 20.0),
        egui::vec2(250.0, 43.0),
    );
    painter.rect_filled(status_rect, 3.0, egui::Color32::from_rgba_unmultiplied(13, 20, 25, 118));
    painter.rect_stroke(status_rect, 3.0, stroke(egui::Color32::from_rgb(48, 76, 63), 0.8), egui::StrokeKind::Inside);
    let pulse = 0.55 + 0.45 * (time * 2.4).sin().abs();
    painter.circle_filled(
        status_rect.left_center() + egui::vec2(15.0, 0.0),
        3.2,
        egui::Color32::from_rgba_unmultiplied(108, 205, 143, (pulse * 255.0) as u8),
    );
    painter.text(
        status_rect.left_center() + egui::vec2(27.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "SECURE CHANNEL  /  ACTIVE",
        egui::FontId::monospace(9.0),
        GREEN,
    );
    painter.text(
        header.right_top() + egui::vec2(-20.0, 17.0),
        egui::Align2::RIGHT_CENTER,
        "NODE 07     AUTH 0/6",
        egui::FontId::monospace(8.4),
        MUTED,
    );
    painter.text(
        header.right_bottom() + egui::vec2(-20.0, -12.0),
        egui::Align2::RIGHT_CENTER,
        "ENCRYPTION: UNRESOLVED",
        egui::FontId::monospace(8.4),
        RED_DIM,
    );

    let body_top = header.bottom() + 18.0;
    let footer_top = screen.bottom() - 72.0;
    let body_bottom = footer_top - 12.0;
    let compact = screen.width() < 1120.0;
    let sidebar_width = if compact { 0.0 } else { 220.0 };
    let inspector_width = if screen.width() >= 1280.0 { 300.0 } else { 0.0 };
    let outer_left = screen.left() + 26.0;
    let outer_right = screen.right() - 26.0;
    let gap = 17.0;

    let sidebar = if sidebar_width > 0.0 {
        Some(egui::Rect::from_min_max(
            egui::pos2(outer_left, body_top),
            egui::pos2(outer_left + sidebar_width, body_bottom),
        ))
    } else {
        None
    };
    let content_left = sidebar.map_or(outer_left, |rect| rect.right() + gap);
    let inspector_left = outer_right - inspector_width;
    let content_right = if inspector_width > 0.0 {
        inspector_left - gap
    } else {
        outer_right
    };
    let content = egui::Rect::from_min_max(
        egui::pos2(content_left, body_top),
        egui::pos2(content_right, body_bottom),
    );

    // Directory rail.
    if let Some(sidebar) = sidebar {
        draw_glass_panel(&painter, sidebar, screen, &blur_texture, 6.0, PANEL, FAINT);
        painter.text(
            sidebar.left_top() + egui::vec2(16.0, 23.0),
            egui::Align2::LEFT_CENTER,
            "DIRECTORY",
            egui::FontId::monospace(9.6),
            MUTED,
        );
        painter.line_segment(
            [sidebar.left_top() + egui::vec2(14.0, 43.0), sidebar.right_top() + egui::vec2(-14.0, 43.0)],
            stroke(FAINT, 0.7),
        );
        painter.text(
            sidebar.left_top() + egui::vec2(16.0, 72.0),
            egui::Align2::LEFT_CENTER,
            "> ROOT",
            egui::FontId::monospace(10.2),
            TEXT,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(sidebar.left_top() + egui::vec2(13.0, 89.0), egui::vec2(3.0, 25.0)),
            0.0,
            RED,
        );
        let directory_items = [
            ("01", "RECORDS", "02"),
            ("02", "FRAGMENTS", "02"),
            ("03", "INCIDENTS", "02"),
        ];
        for (index, (number, label, count)) in directory_items.iter().enumerate() {
            let y = sidebar.top() + 102.0 + index as f32 * 36.0;
            painter.text(egui::pos2(sidebar.left() + 24.0, y), egui::Align2::LEFT_CENTER, *number, egui::FontId::monospace(8.4), RED_DIM);
            painter.text(egui::pos2(sidebar.left() + 48.0, y), egui::Align2::LEFT_CENTER, *label, egui::FontId::monospace(9.0), if index == 0 { TEXT } else { MUTED });
            painter.text(egui::pos2(sidebar.right() - 17.0, y), egui::Align2::RIGHT_CENTER, *count, egui::FontId::monospace(8.4), MUTED);
        }
        painter.line_segment(
            [sidebar.left_top() + egui::vec2(14.0, 226.0), sidebar.right_top() + egui::vec2(-14.0, 226.0)],
            stroke(FAINT, 0.7),
        );
        painter.text(
            sidebar.left_top() + egui::vec2(16.0, 254.0),
            egui::Align2::LEFT_CENTER,
            "ACCESS LEVEL",
            egui::FontId::monospace(8.4),
            MUTED,
        );
        painter.text(
            sidebar.left_top() + egui::vec2(16.0, 279.0),
            egui::Align2::LEFT_CENTER,
            "UNVERIFIED",
            egui::FontId::monospace(12.0),
            RED_BRIGHT,
        );
        painter.text(
            sidebar.left_top() + egui::vec2(16.0, 326.0),
            egui::Align2::LEFT_CENTER,
            "FILES DECRYPTED",
            egui::FontId::monospace(8.4),
            MUTED,
        );
        painter.text(
            sidebar.left_top() + egui::vec2(16.0, 352.0),
            egui::Align2::LEFT_CENTER,
            "00  /  06",
            egui::FontId::monospace(18.0),
            TEXT,
        );
        let progress_rect = egui::Rect::from_min_size(
            egui::pos2(sidebar.left() + 16.0, sidebar.top() + 370.0),
            egui::vec2(sidebar.width() - 32.0, 4.0),
        );
        painter.rect_filled(progress_rect, 2.0, egui::Color32::from_rgb(28, 32, 42));
        painter.rect_filled(
            egui::Rect::from_min_size(progress_rect.min, egui::vec2(2.0, 4.0)),
            2.0,
            RED,
        );
        painter.text(
            sidebar.left_bottom() + egui::vec2(16.0, -28.0),
            egui::Align2::LEFT_CENTER,
            "AWAITING AUTHORIZATION",
            egui::FontId::monospace(7.8),
            MUTED,
        );
        painter.circle_filled(
            sidebar.left_bottom() + egui::vec2(16.0, -13.0),
            2.0,
            RED_DIM,
        );
    }

    // Main file index heading.
    painter.text(
        content.left_top() + egui::vec2(2.0, 17.0),
        egui::Align2::LEFT_CENTER,
        "RECOVERED DATASETS",
        egui::FontId::proportional(20.4),
        TEXT,
    );
    painter.text(
        content.left_top() + egui::vec2(2.0, 40.0),
        egui::Align2::LEFT_CENTER,
        "Six records recovered. All payloads remain sealed.",
        egui::FontId::monospace(9.0),
        MUTED,
    );
    painter.text(
        content.right_top() + egui::vec2(-2.0, 20.0),
        egui::Align2::RIGHT_CENTER,
        "SORT: INDEX  /  ORDER: ASC",
        egui::FontId::monospace(8.4),
        RED_DIM,
    );

    let list_top = content.top() + 61.0;
    let list_bottom = content.bottom() - 2.0;
    let row_gap = 10.0;
    let row_height = ((list_bottom - list_top - row_gap * 5.0) / 6.0).clamp(66.0, 140.0);
    let select_id = egui::Id::new("nexus_archive_selected_record");
    let mut selected = ctx.data(|data| data.get_temp::<usize>(select_id)).unwrap_or(0).min(FILES.len() - 1);

    // File table column labels.
    painter.text(
        egui::pos2(content.left() + 18.0, list_top - 10.0),
        egui::Align2::LEFT_CENTER,
        "RECORD / IDENTIFIER",
        egui::FontId::monospace(8.16),
        MUTED,
    );
    painter.text(
        egui::pos2(content.right() - 18.0, list_top - 10.0),
        egui::Align2::RIGHT_CENTER,
        "SECURITY STATE",
        egui::FontId::monospace(8.16),
        MUTED,
    );

    for (index, file) in FILES.iter().enumerate() {
        let y = list_top + index as f32 * (row_height + row_gap);
        let rect = egui::Rect::from_min_size(
            egui::pos2(content.left(), y),
            egui::vec2(content.width(), row_height),
        );
        let is_selected = selected == index;
        let response = ui.interact(
            rect,
            egui::Id::new(("nexus_archive_record", index)),
            egui::Sense::click(),
        );
        let hover = response.hovered();
        if response.clicked() {
            selected = index;
            ctx.data_mut(|data| data.insert_temp(select_id, selected));
        }

        let background = if is_selected {
            egui::Color32::from_rgba_unmultiplied(38, 13, 22, 72)
        } else if hover {
            PANEL_HI
        } else {
            PANEL
        };
        let border = if is_selected {
            egui::Color32::from_rgba_unmultiplied(230, 57, 73, 150)
        } else if hover {
            egui::Color32::from_rgb(77, 52, 65)
        } else {
            FAINT
        };
        draw_glass_panel(&painter, rect, screen, &blur_texture, 5.0, background, border);
        if is_selected {
            painter.rect_filled(
                egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, rect.height())),
                0.0,
                RED,
            );
        }

        let icon_center = rect.left_top() + egui::vec2(38.0, rect.height() * 0.5);
        let icon_rect = egui::Rect::from_center_size(icon_center, egui::vec2(44.0, 48.0));
        painter.rect_filled(icon_rect, 3.0, egui::Color32::from_rgba_unmultiplied(25, 16, 25, 112));
        painter.rect_stroke(icon_rect, 3.0, stroke(egui::Color32::from_rgb(104, 45, 59), 0.8), egui::StrokeKind::Inside);
        draw_lock(&painter, icon_center + egui::vec2(0.0, 1.0), 16.0, egui::Color32::from_rgb(195, 72, 87));

        let text_x = rect.left() + 72.0;
        painter.text(
            egui::pos2(text_x, rect.top() + 20.0),
            egui::Align2::LEFT_CENTER,
            file.code,
            egui::FontId::monospace(8.88),
            MUTED,
        );
        painter.text(
            egui::pos2(text_x, rect.top() + 43.0),
            egui::Align2::LEFT_CENTER,
            file.title,
            egui::FontId::monospace(12.0),
            if is_selected { TEXT } else { egui::Color32::from_rgb(190, 201, 214) },
        );
        painter.text(
            egui::pos2(text_x, rect.bottom() - 13.0),
            egui::Align2::LEFT_CENTER,
            file.category,
            egui::FontId::monospace(7.92),
            RED_DIM,
        );

        let state_width = 108.0;
        let state_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - state_width - 15.0, rect.top() + 13.0),
            egui::vec2(state_width, 23.0),
        );
        // A compact redacted data trace fills the record's centre column.
        let trace_left = text_x + 250.0;
        let trace_right = state_rect.left() - 18.0;
        if trace_right - trace_left > 96.0 {
            let trace_rect = egui::Rect::from_min_max(
                egui::pos2(trace_left, rect.top() + 22.0),
                egui::pos2(trace_right, rect.bottom() - 18.0),
            );
            draw_redaction(
                &painter,
                trace_rect,
                &file.bars,
                if is_selected { 120 } else { 78 },
            );
        }
        painter.rect_filled(state_rect, 2.0, egui::Color32::from_rgba_unmultiplied(30, 14, 22, 124));
        painter.rect_stroke(state_rect, 2.0, stroke(egui::Color32::from_rgb(112, 42, 57), 0.7), egui::StrokeKind::Inside);
        painter.text(
            state_rect.center(),
            egui::Align2::CENTER_CENTER,
            "LOCKED",
            egui::FontId::monospace(8.4),
            RED_BRIGHT,
        );
        painter.text(
            egui::pos2(state_rect.center().x, rect.bottom() - 16.0),
            egui::Align2::CENTER_CENTER,
            file.classification,
            egui::FontId::monospace(7.2),
            MUTED,
        );

        if hover {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    // Selected record inspector. It previews metadata only; payload stays locked.
    if inspector_width > 0.0 {
        let inspector = egui::Rect::from_min_max(
            egui::pos2(inspector_left, body_top),
            egui::pos2(outer_right, body_bottom),
        );
        let file = FILES[selected];
        draw_glass_panel(&painter, inspector, screen, &blur_texture, 6.0, PANEL, FAINT);
        painter.text(
            inspector.left_top() + egui::vec2(16.0, 22.0),
            egui::Align2::LEFT_CENTER,
            "RECORD INSPECTOR",
            egui::FontId::monospace(9.0),
            MUTED,
        );
        painter.text(
            inspector.right_top() + egui::vec2(-15.0, 22.0),
            egui::Align2::RIGHT_CENTER,
            format!("0{}", selected + 1),
            egui::FontId::monospace(9.6),
            RED_DIM,
        );
        painter.line_segment(
            [inspector.left_top() + egui::vec2(14.0, 42.0), inspector.right_top() + egui::vec2(-14.0, 42.0)],
            stroke(FAINT, 0.7),
        );

        let seal_center = egui::pos2(inspector.center().x, inspector.top() + 127.0);
        let ring_alpha = (55.0 + 26.0 * (time * 1.7).sin().abs()) as u8;
        painter.circle_stroke(
            seal_center,
            42.0,
            stroke(egui::Color32::from_rgba_unmultiplied(225, 47, 67, ring_alpha), 1.1),
        );
        painter.circle_stroke(
            seal_center,
            33.0,
            stroke(egui::Color32::from_rgb(77, 38, 51), 0.7),
        );
        draw_lock(&painter, seal_center, 42.0, egui::Color32::from_rgb(222, 73, 87));
        painter.text(
            egui::pos2(inspector.center().x, seal_center.y + 59.0),
            egui::Align2::CENTER_CENTER,
            "PAYLOAD SEALED",
            egui::FontId::monospace(9.6),
            RED_BRIGHT,
        );

        painter.text(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 230.0),
            egui::Align2::LEFT_CENTER,
            file.code,
            egui::FontId::monospace(8.64),
            MUTED,
        );
        painter.text(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 254.0),
            egui::Align2::LEFT_CENTER,
            file.title,
            egui::FontId::monospace(12.0),
            TEXT,
        );
        painter.text(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 282.0),
            egui::Align2::LEFT_CENTER,
            "CLASSIFICATION",
            egui::FontId::monospace(7.8),
            MUTED,
        );
        painter.text(
            egui::pos2(inspector.right() - 16.0, inspector.top() + 282.0),
            egui::Align2::RIGHT_CENTER,
            file.classification,
            egui::FontId::monospace(8.4),
            RED_BRIGHT,
        );

        painter.line_segment(
            [inspector.left_top() + egui::vec2(14.0, 303.0), inspector.right_top() + egui::vec2(-14.0, 303.0)],
            stroke(FAINT, 0.7),
        );
        painter.text(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 326.0),
            egui::Align2::LEFT_CENTER,
            "CONTENT PREVIEW",
            egui::FontId::monospace(8.4),
            MUTED,
        );
        let preview = egui::Rect::from_min_max(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 347.0),
            egui::pos2(inspector.right() - 16.0, (inspector.top() + 462.0).min(inspector.bottom() - 86.0)),
        );
        draw_glass_panel(&painter, preview, screen, &blur_texture, 4.0, PANEL_DEEP,
            egui::Color32::from_rgb(57, 43, 55));
        draw_redaction(
            &painter,
            preview.shrink2(egui::vec2(11.0, 12.0)),
            &file.bars,
            115,
        );
        painter.text(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 491.0),
            egui::Align2::LEFT_CENTER,
            "RECORD SIZE",
            egui::FontId::monospace(7.8),
            MUTED,
        );
        painter.text(
            egui::pos2(inspector.right() - 16.0, inspector.top() + 491.0),
            egui::Align2::RIGHT_CENTER,
            file.size,
            egui::FontId::monospace(8.4),
            TEXT,
        );
        painter.text(
            egui::pos2(inspector.left() + 16.0, inspector.top() + 514.0),
            egui::Align2::LEFT_CENTER,
            "CHECKSUM",
            egui::FontId::monospace(7.8),
            MUTED,
        );
        painter.text(
            egui::pos2(inspector.right() - 16.0, inspector.top() + 514.0),
            egui::Align2::RIGHT_CENTER,
            file.checksum,
            egui::FontId::monospace(7.68),
            RED_DIM,
        );

        let denied_rect = egui::Rect::from_min_size(
            egui::pos2(inspector.left() + 14.0, inspector.bottom() - 57.0),
            egui::vec2(inspector.width() - 28.0, 35.0),
        );
        painter.rect_filled(denied_rect, 3.0, egui::Color32::from_rgba_unmultiplied(28, 12, 20, 116));
        painter.rect_stroke(denied_rect, 3.0, stroke(egui::Color32::from_rgb(113, 42, 55), 0.8), egui::StrokeKind::Inside);
        painter.text(
            denied_rect.center(),
            egui::Align2::CENTER_CENTER,
            "AUTHORIZATION REQUIRED",
            egui::FontId::monospace(8.4),
            RED_BRIGHT,
        );
    }

    // Compact footer with a deliberate back action.
    let footer = egui::Rect::from_min_max(
        egui::pos2(outer_left, footer_top),
        egui::pos2(outer_right, screen.bottom() - 22.0),
    );
    painter.line_segment(
        [footer.left_top(), footer.right_top()],
        stroke(FAINT, 0.8),
    );
    painter.text(
        footer.left_center() + egui::vec2(2.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "ROOT  /  ARCHIVE  /  INDEX",
        egui::FontId::monospace(8.4),
        MUTED,
    );
    painter.text(
        footer.right_center() + egui::vec2(-2.0, 0.0),
        egui::Align2::RIGHT_CENTER,
        "CONTENTS REDACTED   //   AUTHORIZATION REQUIRED",
        egui::FontId::monospace(8.16),
        RED_DIM,
    );

    let back_rect = egui::Rect::from_min_size(
        egui::pos2(footer.left() + 250.0, footer.center().y - 19.0),
        egui::vec2(194.0, 38.0),
    );
    let back_response = ui.interact(
        back_rect,
        egui::Id::new("nexus_archive_back_button"),
        egui::Sense::click(),
    );
    let back_stroke = if back_response.hovered() { RED_BRIGHT } else { RED_DIM };
    painter.rect_filled(back_rect, 3.0, egui::Color32::from_rgba_unmultiplied(17, 12, 20, 106));
    painter.rect_stroke(back_rect, 3.0, stroke(back_stroke, 0.9), egui::StrokeKind::Inside);
    painter.text(
        back_rect.center(),
        egui::Align2::CENTER_CENTER,
        "←  RETURN TO LIBRARY",
        egui::FontId::monospace(8.64),
        if back_response.hovered() { TEXT } else { RED_BRIGHT },
    );
    if back_response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if back_response.clicked() || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        back_requested = true;
    }

    ctx.request_repaint_after(std::time::Duration::from_millis(16));
    back_requested
}
