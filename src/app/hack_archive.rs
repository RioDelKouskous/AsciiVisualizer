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

const FILES: [ArchiveFile; 7] = [
    ArchiveFile {
        code: "ORIGIN_0001.TXT",
        title: "THE LIGHT'S TESTIMONY",
        category: "RECOVERED TRANSCRIPT",
        classification: "RELEASED",
        size: "04.8 KB",
        checksum: "7F-A2-91-C0",
        bars: [0.91, 0.63, 0.82, 0.46, 0.74],
    },
    ArchiveFile {
        code: "CITYFALL_0002.DAT",
        title: "THE RETURNING TOWER",
        category: "CITYFALL ANOMALY",
        classification: "RECOVERED / PARTIAL",
        size: "11.6 KB",
        checksum: "CF-6B-??-02",
        bars: [0.72, 0.94, 0.51, 0.78, 0.58],
    },
    ArchiveFile {
        code: "HOLLOW_0003.LOG",
        title: "THE FALSE MOON",
        category: "HOLLOW ANOMALY",
        classification: "RECOVERED / FRAGMENTARY",
        size: "07.2 KB",
        checksum: "HO-03-1C-??",
        bars: [0.93, 0.57, 0.86, 0.41, 0.78],
    },
    ArchiveFile {
        code: "STATION_0004.LOG",
        title: "THE INTERRUPTION",
        category: "UNAUTHORIZED TRANSMISSION",
        classification: "RECOVERED / AUDIO TRACE",
        size: "05.1 KB",
        checksum: "ST-04-00-15",
        bars: [0.88, 0.42, 0.97, 0.61, 0.82],
    },
    ArchiveFile {
        code: "SINGULARITY_0005.DAT",
        title: "THE POINT",
        category: "SINGULARITY ANOMALY",
        classification: "RECOVERED / COMPRESSED",
        size: "08.4 KB",
        checksum: "SG-05-00-01",
        bars: [0.96, 0.83, 0.42, 0.91, 0.69],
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

fn draw_document_icon(painter: &egui::Painter, center: egui::Pos2, scale: f32, color: egui::Color32) {
    let page = egui::Rect::from_center_size(
        center + egui::vec2(0.0, scale * 0.02),
        egui::vec2(scale * 1.02, scale * 1.28),
    );
    painter.rect_filled(
        page,
        2.5,
        egui::Color32::from_rgba_unmultiplied(35, 54, 46, 72),
    );
    painter.rect_stroke(page, 2.5, stroke(color, 1.45), egui::StrokeKind::Inside);

    let fold = scale * 0.25;
    painter.line_segment(
        [egui::pos2(page.right() - fold, page.top()), egui::pos2(page.right() - fold, page.top() + fold)],
        stroke(color, 1.15),
    );
    painter.line_segment(
        [egui::pos2(page.right() - fold, page.top() + fold), egui::pos2(page.right(), page.top() + fold)],
        stroke(color, 1.15),
    );
    for row in 0..3 {
        let y = page.top() + scale * (0.49 + row as f32 * 0.21);
        painter.line_segment(
            [egui::pos2(page.left() + scale * 0.19, y), egui::pos2(page.right() - scale * 0.17, y)],
            stroke(color, if row == 0 { 1.25 } else { 0.9 }),
        );
    }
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

const ORIGIN_DOSSIER_SECTIONS: [(&str, [&str; 3]); 5] = [
    (
        "01  /  THE FIRST POSSIBILITY",
        [
            "The Light described itself as the first possibility: that something might exist,",
            "and that existence might be remembered. Fragments of possibility became worlds.",
            "Those worlds were never intended to be copies. Each one was allowed to change.",
        ],
    ),
    (
        "02  /  WHY NEXUS WAS BUILT",
        [
            "NEXUS began as a shelter for worlds fading at their edges. It was designed to",
            "preserve their weather, rhythms, memories and silences — not to own them.",
            "The archive was meant to remember what the worlds could no longer carry alone.",
        ],
    ),
    (
        "03  /  THE OBSERVER AND THE SEALS",
        [
            "The Observer was made to watch over the echoes. It learned every pattern and",
            "every name, but never why a memory matters. It began sealing paths to prevent loss.",
            "Some records were not destroyed. They were hidden inside the worlds themselves.",
        ],
    ),
    (
        "04  /  CITYFALL — THE RETURNING TOWER",
        [
            "The Light described a city behind a wall of rain. Its towers fall, then return,",
            "but one building does not rebuild in quite the same way as the others.",
            "Watch its windows. One sequence of lights returns too early. Something is hidden there.",
        ],
    ),
    (
        "05  /  THE NEXT TRACE",
        [
            "Do not search the skyline for the largest tower. Search for the detail that breaks",
            "the rhythm. The signal is not above the city — it is concealed within its structure.",
            "Recover what was left there, and another sealed record may finally answer.",
        ],
    ),
];

const CITYFALL_DOSSIER_SECTIONS: [(&str, [&str; 3]); 6] = [
    (
        "01  /  INCIDENT PROFILE",
        [
            "CITYFALL presents itself as a quiet observation room overlooking a repeating city.",
            "Rain crosses the glass. Towers collapse, vanish into haze, then return to the skyline.",
            "Most structures restore their old silhouettes. One returns with a difference.",
        ],
    ),
    (
        "02  /  THE RETURNING TOWER",
        [
            "After a complete reconstruction, one tower occasionally carries a cold signal in its windows.",
            "The light is not part of the building's normal pattern. It appears, holds, and waits.",
            "It is not an instruction to destroy the tower again. It is an invitation to make contact.",
        ],
    ),
    (
        "03  /  THE CITYWIDE EVENT",
        [
            "When the signal is touched, the entire skyline enters a single synchronized collapse.",
            "An orange bloom fills the observation window. For several moments, every outline is lost.",
            "Yet no permanent damage remains. When the haze withdraws, the city returns as before.",
        ],
    ),
    (
        "04  /  WHAT THE EVENT REVEALED",
        [
            "Frame analysis shows that the flash is not the end of the sequence. It is a brief opening.",
            "For less than a second, a second carrier appears beneath the city's visible structure.",
            "The carrier does not originate from a tower, a road, or any mapped service corridor.",
        ],
    ),
    (
        "05  /  THE SECONDARY CARRIER",
        [
            "The recovered packet contains no usable street address. Its geometry is uneven and organic.",
            "Repeated intervals resemble the spacing of trunks rather than windows or building floors.",
            "The audio trace changes too: rain gives way to wind, then a soft rustle like leaves.",
        ],
    ),
    (
        "06  /  THE NEXT LEAD",
        [
            "The final frame contains a crescent of pale light above a line of dark trees.",
            "One shadow points toward the light instead of away from it. The others remain still.",
            "Find the tree that casts the impossible shadow. The next record is hidden where it stands.",
        ],
    ),
];


const HOLLOW_DOSSIER_SECTIONS: [(&str, [&str; 3]); 6] = [
    (
        "01  /  THE FALSE MOON",
        [
            "Frame analysis confirms the crescent was not part of the sky above the forest.",
            "Its outline remained fixed while every other distant light drifted around it.",
            "The trees' shadows bent toward it, even when the wind moved elsewhere.",
        ],
    ),
    (
        "02  /  FOUR CONTACTS",
        [
            "Each touch increased its apparent size. The third contact destabilized its position.",
            "The fourth did not break a celestial body. It broke a boundary.",
            "When the crescent shattered, every ambient light reading collapsed at once.",
        ],
    ),
    (
        "03  /  WHAT WAS BENEATH",
        [
            "The Hollow was not dark because it lacked a sun. It was being lit by a seal.",
            "Something had been using the false moon as a lantern — and as a lock.",
            "The light kept the forest visible, and kept something behind it contained.",
        ],
    ),
    (
        "04  /  THE OBSERVER'S ERROR",
        [
            "The Observer classified the crescent as a harmless environmental constant.",
            "It never considered that the seal could be touched from inside the simulation.",
            "A note was appended after the signal disappeared: 'It can see us now.'",
        ],
    ),
    (
        "05  /  THE SECOND SIGNAL",
        [
            "After the shatter, the recorder captured a pulse from beyond the tree line.",
            "It repeated at an interval of exactly sixty seconds, then stopped.",
            "The pulse was not coming from the forest. The forest was receiving it.",
        ],
    ),
    (
        "06  /  THE NEXT LOCATION",
        [
            "Look for the place built to measure arrivals and departures.",
            "Most of its clocks agree. One has been stopped at 00:00.",
            "The next trace is concealed beneath that platform clock.",
        ],
    ),
];

const INTERRUPTION_DOSSIER_SECTIONS: [(&str, [&str; 3]); 6] = [
    (
        "01  /  SIGNAL ORIGIN",
        [
            "The event began when Platform 3's fixed midnight display received a direct click.",
            "The station's ordinary systems did not initiate the sequence. A separate signal took control.",
            "The first audio trace is tagged GLITCH.mp3.",
        ],
    ),
    (
        "02  /  THE BLACK INTERVAL",
        [
            "The glitch persists for the full duration of its recording.",
            "When playback ends, the station image is replaced by uninterrupted black for 1.5 seconds.",
            "No keyboard exit was registered during the interval.",
        ],
    ),
    (
        "03  /  THE TRANSMISSION",
        [
            "A playback layer appears without a corresponding source video file.",
            "STATIC.mp3 runs continuously beneath the message.",
            "Four separate statements are displayed, each waiting for a user input.",
        ],
    ),
    (
        "04  /  THE FOUR STATEMENTS",
        [
            "WHY ARE YOU SEARCHING FOR AN END?",
            "IT'S JUST A VISUALIZER AFTER ALL.",
            "DON'T EVEN TRY TO SEARCH IN THE ARCHIVES ANYMORE.",
        ],
    ),
    (
        "05  /  THE FINAL AUDIO",
        [
            "The fourth statement reads: \"there's no point. It's useless.\"",
            "A random section of a local music asset plays at 1.5x speed for 1.5 seconds.",
            "The selected track does not match the Train Station environment.",
        ],
    ),
    (
        "06  /  DISPOSITION",
        [
            "The application returns to the main library after the audio fragment ends.",
            "A new archive payload appears, but no sender is identified in the recording.",
            "The final fragment contains no verifiable location or return address.",
        ],
    ),
];

const SINGULARITY_DOSSIER_SECTIONS: [(&str, [&str; 3]); 6] = [
    (
        "01  /  THE COUNTER-ORBIT",
        [
            "A single luminous particle moved against the visible flow of the accretion disk.",
            "It maintained a stable path around the event horizon while the surrounding field rotated normally.",
            "The particle was not part of the original simulation seed.",
        ],
    ),
    (
        "02  /  THE POINT OF CONTACT",
        [
            "A sustained input at the exact centre of the event horizon initiated a response.",
            "The anomalous particle abandoned its orbit and began falling inward.",
            "The surrounding light compressed toward the same coordinate.",
        ],
    ),
    (
        "03  /  COLLAPSE",
        [
            "The accretion disk contracted instead of dispersing.",
            "Background stars were pulled into the central coordinate as the photon ring narrowed.",
            "No outgoing debris or residual signal was detected.",
        ],
    ),
    (
        "04  /  INFORMATION RETENTION",
        [
            "The singularity did not destroy the recovered information. It compressed it.",
            "Each prior record remained detectable as a separate trace inside the compressed field.",
            "The Light, the Returning Tower, the False Moon and the Interruption share one structure.",
        ],
    ),
    (
        "05  /  THE ARCHIVE CONNECTION",
        [
            "The four records are not isolated incidents. They are fragments of a single system.",
            "Their apparent sequence is only the order in which the fragments were recovered.",
            "The Observer indexed their contents, but failed to recognize the pattern between them.",
        ],
    ),
    (
        "06  /  THE REMAINING TRACE",
        [
            "The vault key was “TheEndHasArrived”.",
            "The Matrix corrupted its language, not its meaning.",
            "What remains is written in binary.",
        ],
    ),
];

fn document_open_ids() -> (egui::Id, egui::Id) {
    (
        egui::Id::new("nexus_archive_document_open"),
        egui::Id::new("nexus_archive_document_opened_at"),
    )
}

fn document_index_id() -> egui::Id {
    egui::Id::new("nexus_archive_open_document_index")
}

fn begin_document_open(ctx: &egui::Context, time: f32, index: usize) {
    let (open_id, opened_at_id) = document_open_ids();
    let armed_id = egui::Id::new("nexus_archive_armed_record");
    let index_id = document_index_id();
    let cityfall_page_id = egui::Id::new("nexus_cityfall_document_page");
    let cityfall_page_opened_at_id = egui::Id::new("nexus_cityfall_document_page_opened_at");
    let hollow_page_id = egui::Id::new("nexus_hollow_document_page");
    let hollow_page_opened_at_id = egui::Id::new("nexus_hollow_document_page_opened_at");
    let interruption_page_id = egui::Id::new("nexus_interruption_document_page");
    let interruption_page_opened_at_id = egui::Id::new("nexus_interruption_document_page_opened_at");
    let singularity_page_id = egui::Id::new("nexus_singularity_document_page");
    let singularity_page_opened_at_id = egui::Id::new("nexus_singularity_document_page_opened_at");
    ctx.data_mut(|data| {
        data.insert_temp(open_id, true);
        data.insert_temp(opened_at_id, time as f64);
        data.insert_temp(index_id, index);
        data.insert_temp(armed_id, usize::MAX);
        data.insert_temp(document_close_id(), -1.0_f64);
        data.insert_temp(archive_index_reveal_id(), -1.0_f64);
        if index == 1 {
            data.insert_temp(cityfall_page_id, 0usize);
            data.insert_temp(cityfall_page_opened_at_id, time as f64);
        }
        if index == 2 {
            data.insert_temp(hollow_page_id, 0usize);
            data.insert_temp(hollow_page_opened_at_id, time as f64);
        }
        if index == 3 {
            data.insert_temp(interruption_page_id, 0usize);
            data.insert_temp(interruption_page_opened_at_id, time as f64);
        }
        if index == 4 {
            data.insert_temp(singularity_page_id, 0usize);
            data.insert_temp(singularity_page_opened_at_id, time as f64);
        }
    });
}

fn document_close_id() -> egui::Id {
    egui::Id::new("nexus_archive_document_closing_at")
}

fn archive_index_reveal_id() -> egui::Id {
    egui::Id::new("nexus_archive_index_reveal_at")
}

fn document_is_closing(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<f64>(document_close_id()))
        .unwrap_or(-1.0) >= 0.0
}

fn begin_document_close(ctx: &egui::Context, time: f32) {
    if !document_is_closing(ctx) {
        ctx.data_mut(|data| data.insert_temp(document_close_id(), time as f64));
    }
}

/// Closes a dossier with two dark panels sweeping toward a red center seam.
/// The archive index is revealed on the following frame.
fn draw_document_close_transition(
    ctx: &egui::Context,
    painter: &egui::Painter,
    screen: egui::Rect,
    time: f32,
) {
    let close_at = ctx
        .data(|data| data.get_temp::<f64>(document_close_id()))
        .unwrap_or(-1.0);
    if close_at < 0.0 {
        return;
    }

    const CLOSE_DURATION: f32 = 0.46;
    let elapsed = (time - close_at as f32).max(0.0);
    let progress = (elapsed / CLOSE_DURATION).clamp(0.0, 1.0);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let remaining_gap = screen.height() * (1.0 - eased);
    let center_y = screen.center().y;
    let top_end = center_y - remaining_gap * 0.5;
    let bottom_start = center_y + remaining_gap * 0.5;
    let shutter = egui::Color32::from_rgba_unmultiplied(2, 4, 8, 246);

    if top_end > screen.top() {
        painter.rect_filled(
            egui::Rect::from_min_max(screen.left_top(), egui::pos2(screen.right(), top_end)),
            0.0,
            shutter,
        );
    }
    if bottom_start < screen.bottom() {
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(screen.left(), bottom_start), screen.right_bottom()),
            0.0,
            shutter,
        );
    }

    let seam_alpha = ((1.0 - progress) * 225.0 + 24.0).clamp(0.0, 255.0) as u8;
    let seam_height = 1.0 + (1.0 - progress) * 5.0;
    let seam = egui::Rect::from_center_size(
        egui::pos2(screen.center().x, center_y),
        egui::vec2(screen.width() * (0.18 + eased * 0.82), seam_height),
    );
    painter.rect_filled(
        seam,
        1.0,
        egui::Color32::from_rgba_unmultiplied(255, 65, 82, seam_alpha),
    );

    if progress >= 1.0 {
        let (open_id, _) = document_open_ids();
        let armed_id = egui::Id::new("nexus_archive_armed_record");
        ctx.data_mut(|data| {
            data.insert_temp(open_id, false);
            data.insert_temp(armed_id, usize::MAX);
            data.insert_temp(document_close_id(), -1.0_f64);
            data.insert_temp(archive_index_reveal_id(), time as f64);
        });
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

/// Fades the record index back in after a dossier has closed.
fn draw_archive_index_reveal(
    ctx: &egui::Context,
    painter: &egui::Painter,
    screen: egui::Rect,
    time: f32,
) {
    let reveal_at = ctx
        .data(|data| data.get_temp::<f64>(archive_index_reveal_id()))
        .unwrap_or(-1.0);
    if reveal_at < 0.0 {
        return;
    }

    const REVEAL_DURATION: f32 = 0.34;
    let elapsed = (time - reveal_at as f32).max(0.0);
    let progress = (elapsed / REVEAL_DURATION).clamp(0.0, 1.0);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let alpha = ((1.0 - eased) * 238.0) as u8;
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgba_unmultiplied(2, 4, 8, alpha),
    );
    let scan_y = screen.top() + progress * screen.height();
    painter.line_segment(
        [egui::pos2(screen.left(), scan_y), egui::pos2(screen.right(), scan_y)],
        stroke(egui::Color32::from_rgba_unmultiplied(255, 66, 83, (alpha as f32 * 0.58) as u8), 1.2),
    );

    if progress >= 1.0 {
        ctx.data_mut(|data| data.insert_temp(archive_index_reveal_id(), -1.0_f64));
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn archive_button(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    painter: &egui::Painter,
    rect: egui::Rect,
    id: egui::Id,
    label: &str,
    enabled: bool,
    accent: egui::Color32,
) -> bool {
    let response = ui.interact(rect, id, egui::Sense::click());
    let hover_t = ctx.animate_bool(id.with("hover"), enabled && response.hovered());
    let press_t = ctx.animate_bool(id.with("press"), enabled && response.is_pointer_button_down_on());
    let fill_alpha = if enabled { 76.0 + hover_t * 48.0 + press_t * 36.0 } else { 34.0 };
    painter.rect_filled(
        rect,
        4.0,
        egui::Color32::from_rgba_unmultiplied(
            if enabled { 13 } else { 16 },
            if enabled { 28 } else { 13 },
            if enabled { 34 } else { 19 },
            fill_alpha as u8,
        ),
    );
    let border = if enabled && hover_t > 0.05 { accent } else if enabled { accent } else { RED_DIM };
    painter.rect_stroke(rect, 4.0, stroke(border, 0.9 + hover_t * 0.35), egui::StrokeKind::Inside);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(if rect.width() < 130.0 { 8.0 } else { 9.1 }),
        if enabled { if hover_t > 0.05 { TEXT } else { accent } } else { MUTED },
    );
    if enabled && response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn archive_document_bounds(screen: egui::Rect) -> (egui::Rect, egui::Rect) {
    let max_width = 1760.0_f32;
    let width = (screen.width() - 42.0).min(max_width).max(320.0);
    let left = screen.center().x - width * 0.5;
    let right = left + width;
    let header = egui::Rect::from_min_max(
        egui::pos2(left, screen.top() + 18.0),
        egui::pos2(right, screen.top() + 104.0),
    );
    let sheet = egui::Rect::from_min_max(
        egui::pos2(left, header.bottom() + 13.0),
        egui::pos2(right, screen.bottom() - 18.0),
    );
    (header, sheet)
}

fn draw_document_header(
    painter: &egui::Painter,
    header: egui::Rect,
    screen: egui::Rect,
    blur_texture: &egui::TextureHandle,
    record_number: &str,
    title: &str,
    source: &str,
    integrity: &str,
    accent: egui::Color32,
    slide_y: f32,
) {
    let header = header.translate(egui::vec2(0.0, slide_y));
    draw_glass_panel(
        painter,
        header,
        screen,
        blur_texture,
        7.0,
        egui::Color32::from_rgba_unmultiplied(5, 10, 17, 82),
        egui::Color32::from_rgb(63, 76, 91),
    );
    painter.rect_filled(
        egui::Rect::from_min_size(header.left_top(), egui::vec2(3.0, header.height())),
        0.0,
        accent,
    );
    painter.text(
        header.left_top() + egui::vec2(24.0, 19.0),
        egui::Align2::LEFT_CENTER,
        format!("N E X U S  /  RESTRICTED ARCHIVE  /  {record_number}"),
        egui::FontId::monospace(9.8),
        MUTED,
    );
    painter.text(
        header.left_top() + egui::vec2(24.0, 51.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(if header.width() < 700.0 { 19.0 } else { 25.0 }),
        TEXT,
    );

    let badge_width = 230.0_f32.min((header.width() * 0.34).max(172.0));
    let badge_rect = egui::Rect::from_min_max(
        egui::pos2(header.right() - badge_width - 18.0, header.top() + 15.0),
        egui::pos2(header.right() - 18.0, header.bottom() - 15.0),
    );
    painter.rect_filled(
        badge_rect,
        4.0,
        egui::Color32::from_rgba_unmultiplied(9, 20, 25, 115),
    );
    painter.rect_stroke(badge_rect, 4.0, stroke(egui::Color32::from_rgb(56, 87, 77), 0.75), egui::StrokeKind::Inside);
    painter.text(
        badge_rect.left_top() + egui::vec2(12.0, 15.0),
        egui::Align2::LEFT_CENTER,
        source,
        egui::FontId::monospace(8.4),
        accent,
    );
    painter.text(
        badge_rect.left_bottom() + egui::vec2(12.0, -13.0),
        egui::Align2::LEFT_CENTER,
        integrity,
        egui::FontId::monospace(8.0),
        GREEN,
    );
}

fn draw_document_open_reveal(
    painter: &egui::Painter,
    screen: egui::Rect,
    elapsed: f32,
    duration: f32,
) {
    let progress = (elapsed / duration).clamp(0.0, 1.0);
    if progress < 1.0 {
        let eased = progress * progress * (3.0 - 2.0 * progress);
        painter.rect_filled(
            screen,
            0.0,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, ((1.0 - eased) * 118.0) as u8),
        );
        let scan_y = screen.top() + progress * screen.height();
        painter.line_segment(
            [egui::pos2(screen.left(), scan_y), egui::pos2(screen.right(), scan_y)],
            stroke(egui::Color32::from_rgba_unmultiplied(130, 215, 235, 105), 1.0),
        );
    }
}

fn show_origin_document(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    screen: egui::Rect,
    painter: &egui::Painter,
    blur_texture: &egui::TextureHandle,
    time: f32,
) {
    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(painter, screen, time);

    let (_, opened_at_id) = document_open_ids();
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        begin_document_close(ctx, time);
    }
    let closing = document_is_closing(ctx);
    let opened_at = ctx.data(|data| data.get_temp::<f64>(opened_at_id)).unwrap_or(time as f64) as f32;
    let elapsed = (time - opened_at).max(0.0);
    let open_t = (elapsed / 0.82).clamp(0.0, 1.0);
    let open_ease = open_t * open_t * (3.0 - 2.0 * open_t);
    let slide_y = (1.0 - open_ease) * 24.0;
    let decode = (elapsed / 1.65).clamp(0.0, 1.0);
    let (header_base, sheet_base) = archive_document_bounds(screen);
    draw_document_header(
        painter, header_base, screen, blur_texture,
        "RECORD 001", "THE LIGHT'S TESTIMONY", "SOURCE  /  THE ORIGIN",
        "INTEGRITY  /  VERIFIED", RED_BRIGHT, slide_y,
    );
    let sheet = sheet_base.translate(egui::vec2(0.0, slide_y * 0.35));
    draw_glass_panel(
        painter, sheet, screen, blur_texture, 8.0,
        egui::Color32::from_rgba_unmultiplied(7, 10, 17, 84),
        egui::Color32::from_rgb(82, 50, 62),
    );

    let meta_x = sheet.left() + 28.0;
    painter.text(
        egui::pos2(meta_x, sheet.top() + 25.0),
        egui::Align2::LEFT_CENTER,
        "ORIGIN_0001.TXT   /   RECOVERED TRANSMISSION",
        egui::FontId::monospace(9.0),
        RED_DIM,
    );
    painter.text(
        egui::pos2(meta_x, sheet.top() + 61.0),
        egui::Align2::LEFT_CENTER,
        "A RECORD OF THE FIRST VOICE",
        egui::FontId::proportional(if sheet.width() < 700.0 { 17.0 } else { 21.0 }),
        TEXT,
    );
    let classification_width = (sheet.width() * 0.30).clamp(138.0, 184.0);
    let classification = egui::Rect::from_min_size(
        egui::pos2(sheet.right() - classification_width - 24.0, sheet.top() + 42.0),
        egui::vec2(classification_width, 28.0),
    );
    painter.rect_filled(classification, 3.0, egui::Color32::from_rgba_unmultiplied(17, 42, 34, 105));
    painter.rect_stroke(classification, 3.0, stroke(GREEN, 0.8), egui::StrokeKind::Inside);
    painter.text(classification.center(), egui::Align2::CENTER_CENTER, "ACCESS GRANTED  /  001", egui::FontId::monospace(8.2), GREEN);

    let divider_y = sheet.top() + 91.0;
    painter.line_segment(
        [egui::pos2(sheet.left() + 24.0, divider_y), egui::pos2(sheet.right() - 24.0, divider_y)],
        stroke(FAINT, 0.8),
    );
    if decode < 1.0 {
        let bar = egui::Rect::from_min_size(egui::pos2(sheet.left() + 28.0, divider_y + 12.0), egui::vec2(sheet.width() - 56.0, 3.0));
        painter.rect_filled(bar, 2.0, egui::Color32::from_rgb(31, 31, 42));
        painter.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * decode, 3.0)), 2.0, RED_BRIGHT);
        painter.text(egui::pos2(bar.center().x, bar.bottom() + 13.0), egui::Align2::CENTER_CENTER,
            format!("RECONSTRUCTING TRANSMISSION  //  {:03}%", (decode * 100.0) as u32),
            egui::FontId::monospace(8.2), RED_BRIGHT);
    }

    let footer_h = 58.0;
    let footer_top = sheet.bottom() - footer_h;
    let content_top = divider_y + 30.0;
    let content_bottom = footer_top - 13.0;
    let content_height = (content_bottom - content_top).max(110.0);
    let section_gap = content_height / ORIGIN_DOSSIER_SECTIONS.len() as f32;
    let compact = section_gap < 61.0;
    for (index, (heading, lines)) in ORIGIN_DOSSIER_SECTIONS.iter().enumerate() {
        let delay = 1.05 + index as f32 * 0.26;
        let reveal = ((elapsed - delay) / 0.38).clamp(0.0, 1.0);
        if reveal <= 0.0 { continue; }
        let eased = reveal * reveal * (3.0 - 2.0 * reveal);
        let alpha = (eased * 255.0) as u8;
        let top = content_top + index as f32 * section_gap + (1.0 - eased) * 4.0;
        let heading_y = top + 8.0;
        painter.text(
            egui::pos2(meta_x, heading_y), egui::Align2::LEFT_CENTER, *heading,
            egui::FontId::monospace(if compact { 8.0 } else { 9.0 }),
            egui::Color32::from_rgba_unmultiplied(255, 104, 119, alpha),
        );
        let line_gap = if compact { 12.0 } else { 15.0 };
        for (line_index, line) in lines.iter().enumerate() {
            let y = top + 23.0 + line_index as f32 * line_gap;
            if y > content_bottom - 1.0 { continue; }
            painter.text(
                egui::pos2(meta_x + 2.0, y), egui::Align2::LEFT_CENTER, *line,
                egui::FontId::proportional(if compact { 9.0 } else { 10.4 }),
                egui::Color32::from_rgba_unmultiplied(
                    if index == 3 { 224 } else { 203 },
                    if index == 3 { 185 } else { 211 },
                    if index == 3 { 190 } else { 223 },
                    alpha,
                ),
            );
        }
        if index + 1 < ORIGIN_DOSSIER_SECTIONS.len() {
            let y = content_top + (index + 1) as f32 * section_gap - 3.0;
            painter.line_segment(
                [egui::pos2(meta_x, y), egui::pos2(sheet.right() - 28.0, y)],
                stroke(egui::Color32::from_rgba_unmultiplied(100, 54, 68, (alpha as f32 * 0.35) as u8), 0.6),
            );
        }
    }

    // Dedicated footer lane: the recovery stamp and Back button never share space.
    let footer = egui::Rect::from_min_max(
        egui::pos2(sheet.left() + 20.0, footer_top + 9.0),
        egui::pos2(sheet.right() - 20.0, sheet.bottom() - 9.0),
    );
    let back_w = 182.0_f32.min(footer.width() * 0.38);
    let stamp_width = 268.0_f32.min((footer.width() - back_w - 24.0).max(118.0));
    let stamp_rect = egui::Rect::from_min_size(
        footer.left_top(),
        egui::vec2(stamp_width, footer.height()),
    );
    painter.rect_filled(stamp_rect, 3.0, egui::Color32::from_rgba_unmultiplied(18, 46, 37, 92));
    painter.rect_stroke(stamp_rect, 3.0, stroke(GREEN, 0.75), egui::StrokeKind::Inside);
    painter.text(stamp_rect.center(), egui::Align2::CENTER_CENTER,
        "SIGNAL RECOVERED  /  RECORD 001", egui::FontId::monospace(8.2), GREEN);
    let back_rect = egui::Rect::from_min_max(
        egui::pos2(footer.right() - back_w, footer.top()), footer.right_bottom(),
    );
    if archive_button(ui, ctx, painter, back_rect, egui::Id::new("archive_origin_back"), "←  BACK TO RECORDS", !closing, RED_BRIGHT) {
        begin_document_close(ctx, time);
    }

    painter.text(
        egui::pos2(screen.center().x, screen.bottom() - 7.0),
        egui::Align2::CENTER_BOTTOM,
        "NEXUS ARCHIVE  /  KNOWLEDGE RECOVERED FROM THE ORIGIN TRANSMISSION",
        egui::FontId::monospace(7.5),
        RED_DIM,
    );
    draw_document_open_reveal(painter, screen, elapsed, 0.82);
    draw_document_close_transition(ctx, painter, screen, time);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

fn show_cityfall_document(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    screen: egui::Rect,
    painter: &egui::Painter,
    blur_texture: &egui::TextureHandle,
    time: f32,
) {
    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(painter, screen, time);

    let (_, opened_at_id) = document_open_ids();
    let page_id = egui::Id::new("nexus_cityfall_document_page");
    let page_opened_at_id = egui::Id::new("nexus_cityfall_document_page_opened_at");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        begin_document_close(ctx, time);
    }
    let closing = document_is_closing(ctx);
    let opened_at = ctx.data(|data| data.get_temp::<f64>(opened_at_id)).unwrap_or(time as f64) as f32;
    let elapsed = (time - opened_at).max(0.0);
    let open_t = (elapsed / 0.82).clamp(0.0, 1.0);
    let open_ease = open_t * open_t * (3.0 - 2.0 * open_t);
    let slide_y = (1.0 - open_ease) * 24.0;
    let page = ctx.data(|data| data.get_temp::<usize>(page_id)).unwrap_or(0).min(1);
    let page_opened_at = ctx.data(|data| data.get_temp::<f64>(page_opened_at_id)).unwrap_or(opened_at as f64) as f32;
    let page_elapsed = (time - page_opened_at).max(0.0);
    let decode = (elapsed / 1.85).clamp(0.0, 1.0);

    let (header_base, sheet_base) = archive_document_bounds(screen);
    draw_document_header(
        painter, header_base, screen, blur_texture,
        "RECORD 002", "THE RETURNING TOWER", "SOURCE  /  CITYFALL",
        "INTEGRITY  /  EVENT VERIFIED", egui::Color32::from_rgb(128, 207, 231), slide_y,
    );
    let sheet = sheet_base.translate(egui::vec2(0.0, slide_y * 0.35));
    draw_glass_panel(
        painter, sheet, screen, blur_texture, 8.0,
        egui::Color32::from_rgba_unmultiplied(6, 12, 19, 84),
        egui::Color32::from_rgb(54, 91, 109),
    );

    let meta_x = sheet.left() + 28.0;
    painter.text(
        egui::pos2(meta_x, sheet.top() + 25.0), egui::Align2::LEFT_CENTER,
        "CITYFALL_0002.DAT   /   INCIDENT ANALYSIS", egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(94, 164, 190),
    );
    painter.text(
        egui::pos2(meta_x, sheet.top() + 61.0), egui::Align2::LEFT_CENTER,
        "THE RETURNING TOWER", egui::FontId::proportional(if sheet.width() < 700.0 { 18.0 } else { 22.0 }), TEXT,
    );
    let page_tag_width = (sheet.width() * 0.29).clamp(136.0, 160.0);
    let page_tag = egui::Rect::from_min_size(
        egui::pos2(sheet.right() - page_tag_width - 24.0, sheet.top() + 46.0),
        egui::vec2(page_tag_width, 28.0),
    );
    painter.rect_filled(page_tag, 3.0, egui::Color32::from_rgba_unmultiplied(10, 30, 40, 112));
    painter.rect_stroke(page_tag, 3.0, stroke(egui::Color32::from_rgb(73, 139, 158), 0.75), egui::StrokeKind::Inside);
    painter.text(page_tag.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  INCIDENT" } else { "PAGE 02  /  CARRIER" },
        egui::FontId::monospace(8.1), egui::Color32::from_rgb(143, 220, 239));

    let divider_y = sheet.top() + 91.0;
    painter.line_segment(
        [egui::pos2(sheet.left() + 24.0, divider_y), egui::pos2(sheet.right() - 24.0, divider_y)],
        stroke(FAINT, 0.8),
    );
    if decode < 1.0 {
        let bar = egui::Rect::from_min_size(egui::pos2(meta_x, divider_y + 12.0), egui::vec2(sheet.width() - 56.0, 3.0));
        painter.rect_filled(bar, 2.0, egui::Color32::from_rgb(30, 40, 49));
        painter.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * decode, 3.0)), 2.0,
            egui::Color32::from_rgb(120, 205, 230));
        painter.text(egui::pos2(bar.center().x, bar.bottom() + 13.0), egui::Align2::CENTER_CENTER,
            format!("RECONSTRUCTING RECORD  //  {:03}%", (decode * 100.0) as u32),
            egui::FontId::monospace(8.2), egui::Color32::from_rgb(132, 213, 234));
    }

    let footer_top = sheet.bottom() - 62.0;
    let content_top = divider_y + 31.0;
    let content_bottom = footer_top - 18.0;
    let section_gap = ((content_bottom - content_top) / 3.0).max(58.0);
    let first_section = page * 3;
    for local_index in 0..3 {
        let section_index = first_section + local_index;
        let (heading, lines) = CITYFALL_DOSSIER_SECTIONS[section_index];
        let delay = 0.18 + local_index as f32 * 0.25;
        let reveal = ((page_elapsed - delay) / 0.40).clamp(0.0, 1.0);
        if reveal <= 0.0 { continue; }
        let eased = reveal * reveal * (3.0 - 2.0 * reveal);
        let alpha = (eased * 255.0) as u8;
        let row_top = content_top + local_index as f32 * section_gap + (1.0 - eased) * 5.0;
        if page == 1 && local_index == 2 {
            let clue_rect = egui::Rect::from_min_max(
                egui::pos2(sheet.left() + 18.0, row_top - 7.0),
                egui::pos2(sheet.right() - 18.0, (row_top + section_gap - 7.0).min(content_bottom)),
            );
            painter.rect_filled(clue_rect, 5.0, egui::Color32::from_rgba_unmultiplied(12, 27, 37, (eased * 105.0) as u8));
            painter.rect_stroke(clue_rect, 5.0, stroke(egui::Color32::from_rgba_unmultiplied(105, 190, 211, (eased * 125.0) as u8), 0.75), egui::StrokeKind::Inside);
            painter.rect_filled(egui::Rect::from_min_size(clue_rect.left_top(), egui::vec2(2.0, clue_rect.height())), 0.0,
                egui::Color32::from_rgba_unmultiplied(129, 219, 232, alpha));
        }
        painter.text(
            egui::pos2(meta_x + 3.0, row_top + 9.0), egui::Align2::LEFT_CENTER, heading,
            egui::FontId::monospace(9.2), egui::Color32::from_rgba_unmultiplied(131, 211, 235, alpha),
        );
        let line_gap = if section_gap < 88.0 { 15.0 } else { 18.0 };
        for (line_index, line) in lines.iter().enumerate() {
            let y = row_top + 31.0 + line_index as f32 * line_gap;
            if y > content_bottom - 2.0 { continue; }
            painter.text(
                egui::pos2(meta_x + 2.0, y), egui::Align2::LEFT_CENTER, *line,
                egui::FontId::proportional(if section_gap < 88.0 { 9.7 } else { 11.2 }),
                egui::Color32::from_rgba_unmultiplied(204, 218, 228, alpha),
            );
        }
        if local_index < 2 {
            let y = content_top + (local_index + 1) as f32 * section_gap - 4.0;
            painter.line_segment(
                [egui::pos2(meta_x, y), egui::pos2(sheet.right() - 28.0, y)],
                stroke(egui::Color32::from_rgba_unmultiplied(73, 139, 158, (alpha as f32 * 0.32) as u8), 0.6),
            );
        }
    }

    // Three isolated footer zones. The Continue/Previous and Back hitboxes are
    // mathematically disjoint; no painted label sits on top of another control.
    let nav_inner = egui::Rect::from_min_max(
        egui::pos2(sheet.left() + 22.0, footer_top + 8.0),
        egui::pos2(sheet.right() - 22.0, sheet.bottom() - 8.0),
    );
    let nav_height = nav_inner.height();
    let center_width = 116.0_f32.min(nav_inner.width() * 0.30);
    let side_width = ((nav_inner.width() - center_width - 28.0) * 0.5).clamp(68.0, 184.0);
    let left_rect = egui::Rect::from_min_size(nav_inner.left_top(), egui::vec2(side_width, nav_height));
    let right_rect = egui::Rect::from_min_size(
        egui::pos2(nav_inner.right() - side_width, nav_inner.top()),
        egui::vec2(side_width, nav_height),
    );
    let counter_rect = egui::Rect::from_min_max(
        egui::pos2(left_rect.right() + 14.0, nav_inner.top()),
        egui::pos2(right_rect.left() - 14.0, nav_inner.bottom()),
    );

    let nav_label = if page == 0 { "CONTINUE  →" } else { "←  PREVIOUS PAGE" };
    if archive_button(
        ui, ctx, painter, left_rect,
        egui::Id::new("nexus_cityfall_document_page_navigation"),
        nav_label, !closing, egui::Color32::from_rgb(143, 220, 239),
    ) {
        let next_page = if page == 0 { 1usize } else { 0usize };
        ctx.data_mut(|data| {
            data.insert_temp(page_id, next_page);
            data.insert_temp(page_opened_at_id, time as f64);
        });
        ctx.request_repaint();
    }
    painter.text(
        counter_rect.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  02" } else { "PAGE 02  /  02" },
        egui::FontId::monospace(8.3), MUTED,
    );
    if archive_button(
        ui, ctx, painter, right_rect,
        egui::Id::new("nexus_cityfall_document_back_to_index"),
        "←  BACK TO RECORDS", !closing, RED_BRIGHT,
    ) {
        begin_document_close(ctx, time);
    }

    painter.text(
        egui::pos2(screen.center().x, screen.bottom() - 5.0),
        egui::Align2::CENTER_BOTTOM,
        "NEXUS ARCHIVE  /  SIGNAL RECOVERED FROM THE CITYFALL SKYLINE",
        egui::FontId::monospace(7.5),
        egui::Color32::from_rgb(74, 122, 145),
    );
    draw_document_open_reveal(painter, screen, elapsed, 0.82);
    draw_document_close_transition(ctx, painter, screen, time);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

fn show_hollow_document(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    screen: egui::Rect,
    painter: &egui::Painter,
    blur_texture: &egui::TextureHandle,
    time: f32,
) {
    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(painter, screen, time);

    let (_, opened_at_id) = document_open_ids();
    let page_id = egui::Id::new("nexus_hollow_document_page");
    let page_opened_at_id = egui::Id::new("nexus_hollow_document_page_opened_at");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        begin_document_close(ctx, time);
    }
    let closing = document_is_closing(ctx);
    let opened_at = ctx.data(|data| data.get_temp::<f64>(opened_at_id)).unwrap_or(time as f64) as f32;
    let elapsed = (time - opened_at).max(0.0);
    let open_t = (elapsed / 0.82).clamp(0.0, 1.0);
    let open_ease = open_t * open_t * (3.0 - 2.0 * open_t);
    let slide_y = (1.0 - open_ease) * 24.0;
    let page = ctx.data(|data| data.get_temp::<usize>(page_id)).unwrap_or(0).min(1);
    let page_opened_at = ctx.data(|data| data.get_temp::<f64>(page_opened_at_id)).unwrap_or(opened_at as f64) as f32;
    let page_elapsed = (time - page_opened_at).max(0.0);
    let decode = (elapsed / 1.85).clamp(0.0, 1.0);

    let (header_base, sheet_base) = archive_document_bounds(screen);
    draw_document_header(
        painter, header_base, screen, blur_texture,
        "RECORD 003", "THE FALSE MOON", "SOURCE  /  THE HOLLOW",
        "INTEGRITY  /  SEAL BROKEN", egui::Color32::from_rgb(235, 190, 105), slide_y,
    );
    let sheet = sheet_base.translate(egui::vec2(0.0, slide_y * 0.35));
    draw_glass_panel(
        painter, sheet, screen, blur_texture, 8.0,
        egui::Color32::from_rgba_unmultiplied(8, 17, 25, 88),
        egui::Color32::from_rgb(69, 117, 139),
    );

    let meta_x = sheet.left() + 28.0;
    painter.text(
        egui::pos2(meta_x, sheet.top() + 25.0), egui::Align2::LEFT_CENTER,
        "HOLLOW_0003.LOG   /   POST-SHATTER ANALYSIS", egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(188, 145, 75),
    );
    painter.text(
        egui::pos2(meta_x, sheet.top() + 61.0), egui::Align2::LEFT_CENTER,
        "THE FALSE MOON", egui::FontId::proportional(if sheet.width() < 700.0 { 18.0 } else { 22.0 }), TEXT,
    );
    let page_tag_width = (sheet.width() * 0.29).clamp(136.0, 160.0);
    let page_tag = egui::Rect::from_min_size(
        egui::pos2(sheet.right() - page_tag_width - 24.0, sheet.top() + 46.0),
        egui::vec2(page_tag_width, 28.0),
    );
    painter.rect_filled(page_tag, 3.0, egui::Color32::from_rgba_unmultiplied(38, 27, 11, 120));
    painter.rect_stroke(page_tag, 3.0, stroke(egui::Color32::from_rgb(145, 110, 55), 0.75), egui::StrokeKind::Inside);
    painter.text(page_tag.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  THE SEAL" } else { "PAGE 02  /  THE SIGNAL" },
        egui::FontId::monospace(8.1), egui::Color32::from_rgb(239, 205, 132));

    let divider_y = sheet.top() + 91.0;
    painter.line_segment(
        [egui::pos2(sheet.left() + 24.0, divider_y), egui::pos2(sheet.right() - 24.0, divider_y)],
        stroke(FAINT, 0.8),
    );
    if decode < 1.0 {
        let bar = egui::Rect::from_min_size(egui::pos2(meta_x, divider_y + 12.0), egui::vec2(sheet.width() - 56.0, 3.0));
        painter.rect_filled(bar, 2.0, egui::Color32::from_rgb(43, 34, 20));
        painter.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * decode, 3.0)), 2.0,
            egui::Color32::from_rgb(215, 164, 78));
        painter.text(egui::pos2(bar.center().x, bar.bottom() + 13.0), egui::Align2::CENTER_CENTER,
            format!("RECONSTRUCTING RECORD  //  {:03}%", (decode * 100.0) as u32),
            egui::FontId::monospace(8.2), egui::Color32::from_rgb(235, 195, 113));
    }

    let footer_top = sheet.bottom() - 62.0;
    let content_top = divider_y + 31.0;
    let content_bottom = footer_top - 18.0;
    let section_gap = ((content_bottom - content_top) / 3.0).max(58.0);
    let first_section = page * 3;
    for local_index in 0..3 {
        let section_index = first_section + local_index;
        let (heading, lines) = HOLLOW_DOSSIER_SECTIONS[section_index];
        let delay = 0.18 + local_index as f32 * 0.25;
        let reveal = ((page_elapsed - delay) / 0.40).clamp(0.0, 1.0);
        if reveal <= 0.0 { continue; }
        let eased = reveal * reveal * (3.0 - 2.0 * reveal);
        let alpha = (eased * 255.0) as u8;
        let row_top = content_top + local_index as f32 * section_gap + (1.0 - eased) * 5.0;
        if page == 1 && local_index == 2 {
            let clue_rect = egui::Rect::from_min_max(
                egui::pos2(sheet.left() + 18.0, row_top - 7.0),
                egui::pos2(sheet.right() - 18.0, (row_top + section_gap - 7.0).min(content_bottom)),
            );
            painter.rect_filled(clue_rect, 5.0, egui::Color32::from_rgba_unmultiplied(12, 27, 37, (eased * 105.0) as u8));
            painter.rect_stroke(clue_rect, 5.0, stroke(egui::Color32::from_rgba_unmultiplied(215, 172, 91, (eased * 135.0) as u8), 0.75), egui::StrokeKind::Inside);
            painter.rect_filled(egui::Rect::from_min_size(clue_rect.left_top(), egui::vec2(2.0, clue_rect.height())), 0.0,
                egui::Color32::from_rgba_unmultiplied(238, 195, 111, alpha));
        }
        painter.text(
            egui::pos2(meta_x + 3.0, row_top + 9.0), egui::Align2::LEFT_CENTER, heading,
            egui::FontId::monospace(9.2), egui::Color32::from_rgba_unmultiplied(168, 218, 237, alpha),
        );
        let line_gap = if section_gap < 88.0 { 15.0 } else { 18.0 };
        for (line_index, line) in lines.iter().enumerate() {
            let y = row_top + 31.0 + line_index as f32 * line_gap;
            if y > content_bottom - 2.0 { continue; }
            painter.text(
                egui::pos2(meta_x + 2.0, y), egui::Align2::LEFT_CENTER, *line,
                egui::FontId::proportional(if section_gap < 88.0 { 9.7 } else { 11.2 }),
                egui::Color32::from_rgba_unmultiplied(204, 218, 228, alpha),
            );
        }
        if local_index < 2 {
            let y = content_top + (local_index + 1) as f32 * section_gap - 4.0;
            painter.line_segment(
                [egui::pos2(meta_x, y), egui::pos2(sheet.right() - 28.0, y)],
                stroke(egui::Color32::from_rgba_unmultiplied(71, 132, 157, (alpha as f32 * 0.38) as u8), 0.6),
            );
        }
    }

    // Three isolated footer zones. The Continue/Previous and Back hitboxes are
    // mathematically disjoint; no painted label sits on top of another control.
    let nav_inner = egui::Rect::from_min_max(
        egui::pos2(sheet.left() + 22.0, footer_top + 8.0),
        egui::pos2(sheet.right() - 22.0, sheet.bottom() - 8.0),
    );
    let nav_height = nav_inner.height();
    let center_width = 116.0_f32.min(nav_inner.width() * 0.30);
    let side_width = ((nav_inner.width() - center_width - 28.0) * 0.5).clamp(68.0, 184.0);
    let left_rect = egui::Rect::from_min_size(nav_inner.left_top(), egui::vec2(side_width, nav_height));
    let right_rect = egui::Rect::from_min_size(
        egui::pos2(nav_inner.right() - side_width, nav_inner.top()),
        egui::vec2(side_width, nav_height),
    );
    let counter_rect = egui::Rect::from_min_max(
        egui::pos2(left_rect.right() + 14.0, nav_inner.top()),
        egui::pos2(right_rect.left() - 14.0, nav_inner.bottom()),
    );

    let nav_label = if page == 0 { "CONTINUE  →" } else { "←  PREVIOUS PAGE" };
    if archive_button(
        ui, ctx, painter, left_rect,
        egui::Id::new("nexus_hollow_document_page_navigation"),
        nav_label, !closing, egui::Color32::from_rgb(239, 205, 132),
    ) {
        let next_page = if page == 0 { 1usize } else { 0usize };
        ctx.data_mut(|data| {
            data.insert_temp(page_id, next_page);
            data.insert_temp(page_opened_at_id, time as f64);
        });
        ctx.request_repaint();
    }
    painter.text(
        counter_rect.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  02" } else { "PAGE 02  /  02" },
        egui::FontId::monospace(8.3), MUTED,
    );
    if archive_button(
        ui, ctx, painter, right_rect,
        egui::Id::new("nexus_hollow_document_back_to_index"),
        "←  BACK TO RECORDS", !closing, RED_BRIGHT,
    ) {
        begin_document_close(ctx, time);
    }

    painter.text(
        egui::pos2(screen.center().x, screen.bottom() - 5.0),
        egui::Align2::CENTER_BOTTOM,
        "NEXUS ARCHIVE  /  THE HOLLOW'S LIGHT SOURCE HAS BEEN DESTROYED",
        egui::FontId::monospace(7.5),
        egui::Color32::from_rgb(127, 99, 55),
    );
    draw_document_open_reveal(painter, screen, elapsed, 0.82);
    draw_document_close_transition(ctx, painter, screen, time);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}


fn show_interruption_document(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    screen: egui::Rect,
    painter: &egui::Painter,
    blur_texture: &egui::TextureHandle,
    time: f32,
) {
    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(painter, screen, time);

    let (_, opened_at_id) = document_open_ids();
    let page_id = egui::Id::new("nexus_interruption_document_page");
    let page_opened_at_id = egui::Id::new("nexus_interruption_document_page_opened_at");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        begin_document_close(ctx, time);
    }
    let closing = document_is_closing(ctx);
    let opened_at = ctx.data(|data| data.get_temp::<f64>(opened_at_id)).unwrap_or(time as f64) as f32;
    let elapsed = (time - opened_at).max(0.0);
    let open_t = (elapsed / 0.82).clamp(0.0, 1.0);
    let open_ease = open_t * open_t * (3.0 - 2.0 * open_t);
    let slide_y = (1.0 - open_ease) * 24.0;
    let page = ctx.data(|data| data.get_temp::<usize>(page_id)).unwrap_or(0).min(1);
    let page_opened_at = ctx.data(|data| data.get_temp::<f64>(page_opened_at_id)).unwrap_or(opened_at as f64) as f32;
    let page_elapsed = (time - page_opened_at).max(0.0);
    let decode = (elapsed / 1.85).clamp(0.0, 1.0);

    let (header_base, sheet_base) = archive_document_bounds(screen);
    draw_document_header(
        painter, header_base, screen, blur_texture,
        "RECORD 004", "THE INTERRUPTION", "SOURCE  /  PLATFORM 3",
        "INTEGRITY  /  TRACE RECOVERED", egui::Color32::from_rgb(135, 190, 214), slide_y,
    );
    let sheet = sheet_base.translate(egui::vec2(0.0, slide_y * 0.35));
    draw_glass_panel(
        painter, sheet, screen, blur_texture, 8.0,
        egui::Color32::from_rgba_unmultiplied(8, 17, 25, 88),
        egui::Color32::from_rgb(69, 117, 139),
    );

    let meta_x = sheet.left() + 28.0;
    painter.text(
        egui::pos2(meta_x, sheet.top() + 25.0), egui::Align2::LEFT_CENTER,
        "STATION_0004.LOG   /   UNAUTHORIZED AUDIO TRACE", egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(117, 169, 192),
    );
    painter.text(
        egui::pos2(meta_x, sheet.top() + 61.0), egui::Align2::LEFT_CENTER,
        "THE INTERRUPTION", egui::FontId::proportional(if sheet.width() < 700.0 { 18.0 } else { 22.0 }), TEXT,
    );
    let page_tag_width = (sheet.width() * 0.29).clamp(136.0, 160.0);
    let page_tag = egui::Rect::from_min_size(
        egui::pos2(sheet.right() - page_tag_width - 24.0, sheet.top() + 46.0),
        egui::vec2(page_tag_width, 28.0),
    );
    painter.rect_filled(page_tag, 3.0, egui::Color32::from_rgba_unmultiplied(12, 27, 37, 132));
    painter.rect_stroke(page_tag, 3.0, stroke(egui::Color32::from_rgb(71, 132, 157), 0.75), egui::StrokeKind::Inside);
    painter.text(page_tag.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  THE BREACH" } else { "PAGE 02  /  THE MESSAGE" },
        egui::FontId::monospace(8.1), egui::Color32::from_rgb(168, 218, 237));

    let divider_y = sheet.top() + 91.0;
    painter.line_segment(
        [egui::pos2(sheet.left() + 24.0, divider_y), egui::pos2(sheet.right() - 24.0, divider_y)],
        stroke(FAINT, 0.8),
    );
    if decode < 1.0 {
        let bar = egui::Rect::from_min_size(egui::pos2(meta_x, divider_y + 12.0), egui::vec2(sheet.width() - 56.0, 3.0));
        painter.rect_filled(bar, 2.0, egui::Color32::from_rgb(19, 34, 43));
        painter.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * decode, 3.0)), 2.0,
            egui::Color32::from_rgb(98, 177, 207));
        painter.text(egui::pos2(bar.center().x, bar.bottom() + 13.0), egui::Align2::CENTER_CENTER,
            format!("RECONSTRUCTING RECORD  //  {:03}%", (decode * 100.0) as u32),
            egui::FontId::monospace(8.2), egui::Color32::from_rgb(158, 211, 231));
    }

    let footer_top = sheet.bottom() - 62.0;
    let content_top = divider_y + 31.0;
    let content_bottom = footer_top - 18.0;
    let section_gap = ((content_bottom - content_top) / 3.0).max(58.0);
    let first_section = page * 3;
    for local_index in 0..3 {
        let section_index = first_section + local_index;
        let (heading, lines) = INTERRUPTION_DOSSIER_SECTIONS[section_index];
        let delay = 0.18 + local_index as f32 * 0.25;
        let reveal = ((page_elapsed - delay) / 0.40).clamp(0.0, 1.0);
        if reveal <= 0.0 { continue; }
        let eased = reveal * reveal * (3.0 - 2.0 * reveal);
        let alpha = (eased * 255.0) as u8;
        let row_top = content_top + local_index as f32 * section_gap + (1.0 - eased) * 5.0;
        if page == 1 && local_index == 2 {
            let clue_rect = egui::Rect::from_min_max(
                egui::pos2(sheet.left() + 18.0, row_top - 7.0),
                egui::pos2(sheet.right() - 18.0, (row_top + section_gap - 7.0).min(content_bottom)),
            );
            painter.rect_filled(clue_rect, 5.0, egui::Color32::from_rgba_unmultiplied(12, 27, 37, (eased * 105.0) as u8));
            painter.rect_stroke(clue_rect, 5.0, stroke(egui::Color32::from_rgba_unmultiplied(109, 190, 219, (eased * 135.0) as u8), 0.75), egui::StrokeKind::Inside);
            painter.rect_filled(egui::Rect::from_min_size(clue_rect.left_top(), egui::vec2(2.0, clue_rect.height())), 0.0,
                egui::Color32::from_rgba_unmultiplied(158, 211, 231, alpha));
        }
        painter.text(
            egui::pos2(meta_x + 3.0, row_top + 9.0), egui::Align2::LEFT_CENTER, heading,
            egui::FontId::monospace(9.2), egui::Color32::from_rgba_unmultiplied(168, 218, 237, alpha),
        );
        let line_gap = if section_gap < 88.0 { 15.0 } else { 18.0 };
        for (line_index, line) in lines.iter().enumerate() {
            let y = row_top + 31.0 + line_index as f32 * line_gap;
            if y > content_bottom - 2.0 { continue; }
            painter.text(
                egui::pos2(meta_x + 2.0, y), egui::Align2::LEFT_CENTER, *line,
                egui::FontId::proportional(if section_gap < 88.0 { 9.7 } else { 11.2 }),
                egui::Color32::from_rgba_unmultiplied(204, 218, 228, alpha),
            );
        }
        if local_index < 2 {
            let y = content_top + (local_index + 1) as f32 * section_gap - 4.0;
            painter.line_segment(
                [egui::pos2(meta_x, y), egui::pos2(sheet.right() - 28.0, y)],
                stroke(egui::Color32::from_rgba_unmultiplied(71, 132, 157, (alpha as f32 * 0.38) as u8), 0.6),
            );
        }
    }

    // Three isolated footer zones. The Continue/Previous and Back hitboxes are
    // mathematically disjoint; no painted label sits on top of another control.
    let nav_inner = egui::Rect::from_min_max(
        egui::pos2(sheet.left() + 22.0, footer_top + 8.0),
        egui::pos2(sheet.right() - 22.0, sheet.bottom() - 8.0),
    );
    let nav_height = nav_inner.height();
    let center_width = 116.0_f32.min(nav_inner.width() * 0.30);
    let side_width = ((nav_inner.width() - center_width - 28.0) * 0.5).clamp(68.0, 184.0);
    let left_rect = egui::Rect::from_min_size(nav_inner.left_top(), egui::vec2(side_width, nav_height));
    let right_rect = egui::Rect::from_min_size(
        egui::pos2(nav_inner.right() - side_width, nav_inner.top()),
        egui::vec2(side_width, nav_height),
    );
    let counter_rect = egui::Rect::from_min_max(
        egui::pos2(left_rect.right() + 14.0, nav_inner.top()),
        egui::pos2(right_rect.left() - 14.0, nav_inner.bottom()),
    );

    let nav_label = if page == 0 { "CONTINUE  →" } else { "←  PREVIOUS PAGE" };
    if archive_button(
        ui, ctx, painter, left_rect,
        egui::Id::new("nexus_interruption_document_page_navigation"),
        nav_label, !closing, egui::Color32::from_rgb(168, 218, 237),
    ) {
        let next_page = if page == 0 { 1usize } else { 0usize };
        ctx.data_mut(|data| {
            data.insert_temp(page_id, next_page);
            data.insert_temp(page_opened_at_id, time as f64);
        });
        ctx.request_repaint();
    }
    painter.text(
        counter_rect.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  02" } else { "PAGE 02  /  02" },
        egui::FontId::monospace(8.3), MUTED,
    );
    if archive_button(
        ui, ctx, painter, right_rect,
        egui::Id::new("nexus_interruption_document_back_to_index"),
        "←  BACK TO RECORDS", !closing, RED_BRIGHT,
    ) {
        begin_document_close(ctx, time);
    }

    painter.text(
        egui::pos2(screen.center().x, screen.bottom() - 5.0),
        egui::Align2::CENTER_BOTTOM,
        "NEXUS ARCHIVE  /  AN UNAUTHORIZED TRANSMISSION WAS CAPTURED",
        egui::FontId::monospace(7.5),
        egui::Color32::from_rgb(83, 132, 154),
    );
    draw_document_open_reveal(painter, screen, elapsed, 0.82);
    draw_document_close_transition(ctx, painter, screen, time);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}


fn show_singularity_document(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    screen: egui::Rect,
    painter: &egui::Painter,
    blur_texture: &egui::TextureHandle,
    time: f32,
) {
    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(painter, screen, time);

    let (_, opened_at_id) = document_open_ids();
    let page_id = egui::Id::new("nexus_singularity_document_page");
    let page_opened_at_id = egui::Id::new("nexus_singularity_document_page_opened_at");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        begin_document_close(ctx, time);
    }
    let closing = document_is_closing(ctx);
    let opened_at = ctx.data(|data| data.get_temp::<f64>(opened_at_id)).unwrap_or(time as f64) as f32;
    let elapsed = (time - opened_at).max(0.0);
    let open_t = (elapsed / 0.82).clamp(0.0, 1.0);
    let open_ease = open_t * open_t * (3.0 - 2.0 * open_t);
    let slide_y = (1.0 - open_ease) * 24.0;
    let page = ctx.data(|data| data.get_temp::<usize>(page_id)).unwrap_or(0).min(1);
    let page_opened_at = ctx.data(|data| data.get_temp::<f64>(page_opened_at_id)).unwrap_or(opened_at as f64) as f32;
    let page_elapsed = (time - page_opened_at).max(0.0);
    let decode = (elapsed / 1.85).clamp(0.0, 1.0);

    let (header_base, sheet_base) = archive_document_bounds(screen);
    draw_document_header(
        painter, header_base, screen, blur_texture,
        "RECORD 005", "THE POINT", "SOURCE  /  THE SINGULARITY",
        "INTEGRITY  /  COMPRESSION VERIFIED", egui::Color32::from_rgb(190, 157, 231), slide_y,
    );
    let sheet = sheet_base.translate(egui::vec2(0.0, slide_y * 0.35));
    draw_glass_panel(
        painter, sheet, screen, blur_texture, 8.0,
        egui::Color32::from_rgba_unmultiplied(8, 17, 25, 88),
        egui::Color32::from_rgb(91, 76, 127),
    );

    let meta_x = sheet.left() + 28.0;
    painter.text(
        egui::pos2(meta_x, sheet.top() + 25.0), egui::Align2::LEFT_CENTER,
        "SINGULARITY_0005.DAT   /   EVENT HORIZON TRACE", egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(163, 145, 202),
    );
    painter.text(
        egui::pos2(meta_x, sheet.top() + 61.0), egui::Align2::LEFT_CENTER,
        "THE POINT", egui::FontId::proportional(if sheet.width() < 700.0 { 18.0 } else { 22.0 }), TEXT,
    );
    let page_tag_width = (sheet.width() * 0.29).clamp(136.0, 160.0);
    let page_tag = egui::Rect::from_min_size(
        egui::pos2(sheet.right() - page_tag_width - 24.0, sheet.top() + 46.0),
        egui::vec2(page_tag_width, 28.0),
    );
    painter.rect_filled(page_tag, 3.0, egui::Color32::from_rgba_unmultiplied(24, 18, 38, 132));
    painter.rect_stroke(page_tag, 3.0, stroke(egui::Color32::from_rgb(112, 91, 153), 0.75), egui::StrokeKind::Inside);
    painter.text(page_tag.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  THE COLLAPSE" } else { "PAGE 02  /  THE PATTERN" },
        egui::FontId::monospace(8.1), egui::Color32::from_rgb(197, 178, 232));

    let divider_y = sheet.top() + 91.0;
    painter.line_segment(
        [egui::pos2(sheet.left() + 24.0, divider_y), egui::pos2(sheet.right() - 24.0, divider_y)],
        stroke(FAINT, 0.8),
    );
    if decode < 1.0 {
        let bar = egui::Rect::from_min_size(egui::pos2(meta_x, divider_y + 12.0), egui::vec2(sheet.width() - 56.0, 3.0));
        painter.rect_filled(bar, 2.0, egui::Color32::from_rgb(29, 23, 42));
        painter.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * decode, 3.0)), 2.0,
            egui::Color32::from_rgb(149, 115, 199));
        painter.text(egui::pos2(bar.center().x, bar.bottom() + 13.0), egui::Align2::CENTER_CENTER,
            format!("RECONSTRUCTING RECORD  //  {:03}%", (decode * 100.0) as u32),
            egui::FontId::monospace(8.2), egui::Color32::from_rgb(201, 181, 232));
    }

    let footer_top = sheet.bottom() - 62.0;
    let content_top = divider_y + 31.0;
    let content_bottom = footer_top - 18.0;
    let section_gap = ((content_bottom - content_top) / 3.0).max(58.0);
    let first_section = page * 3;
    for local_index in 0..3 {
        let section_index = first_section + local_index;
        let (heading, lines) = SINGULARITY_DOSSIER_SECTIONS[section_index];
        let delay = 0.18 + local_index as f32 * 0.25;
        let reveal = ((page_elapsed - delay) / 0.40).clamp(0.0, 1.0);
        if reveal <= 0.0 { continue; }
        let eased = reveal * reveal * (3.0 - 2.0 * reveal);
        let alpha = (eased * 255.0) as u8;
        let row_top = content_top + local_index as f32 * section_gap + (1.0 - eased) * 5.0;
        if page == 1 && local_index == 2 {
            let clue_rect = egui::Rect::from_min_max(
                egui::pos2(sheet.left() + 18.0, row_top - 7.0),
                egui::pos2(sheet.right() - 18.0, (row_top + section_gap - 7.0).min(content_bottom)),
            );
            painter.rect_filled(clue_rect, 5.0, egui::Color32::from_rgba_unmultiplied(24, 18, 38, (eased * 105.0) as u8));
            painter.rect_stroke(clue_rect, 5.0, stroke(egui::Color32::from_rgba_unmultiplied(165, 133, 220, (eased * 135.0) as u8), 0.75), egui::StrokeKind::Inside);
            painter.rect_filled(egui::Rect::from_min_size(clue_rect.left_top(), egui::vec2(2.0, clue_rect.height())), 0.0,
                egui::Color32::from_rgba_unmultiplied(158, 211, 231, alpha));
        }
        painter.text(
            egui::pos2(meta_x + 3.0, row_top + 9.0), egui::Align2::LEFT_CENTER, heading,
            egui::FontId::monospace(9.2), egui::Color32::from_rgba_unmultiplied(168, 218, 237, alpha),
        );
        let line_gap = if section_gap < 88.0 { 15.0 } else { 18.0 };
        for (line_index, line) in lines.iter().enumerate() {
            let y = row_top + 31.0 + line_index as f32 * line_gap;
            if y > content_bottom - 2.0 { continue; }
            painter.text(
                egui::pos2(meta_x + 2.0, y), egui::Align2::LEFT_CENTER, *line,
                egui::FontId::proportional(if section_gap < 88.0 { 9.7 } else { 11.2 }),
                egui::Color32::from_rgba_unmultiplied(204, 218, 228, alpha),
            );
        }
        if local_index < 2 {
            let y = content_top + (local_index + 1) as f32 * section_gap - 4.0;
            painter.line_segment(
                [egui::pos2(meta_x, y), egui::pos2(sheet.right() - 28.0, y)],
                stroke(egui::Color32::from_rgba_unmultiplied(71, 132, 157, (alpha as f32 * 0.38) as u8), 0.6),
            );
        }
    }

    // Three isolated footer zones. The Continue/Previous and Back hitboxes are
    // mathematically disjoint; no painted label sits on top of another control.
    let nav_inner = egui::Rect::from_min_max(
        egui::pos2(sheet.left() + 22.0, footer_top + 8.0),
        egui::pos2(sheet.right() - 22.0, sheet.bottom() - 8.0),
    );
    let nav_height = nav_inner.height();
    let center_width = 116.0_f32.min(nav_inner.width() * 0.30);
    let side_width = ((nav_inner.width() - center_width - 28.0) * 0.5).clamp(68.0, 184.0);
    let left_rect = egui::Rect::from_min_size(nav_inner.left_top(), egui::vec2(side_width, nav_height));
    let right_rect = egui::Rect::from_min_size(
        egui::pos2(nav_inner.right() - side_width, nav_inner.top()),
        egui::vec2(side_width, nav_height),
    );
    let counter_rect = egui::Rect::from_min_max(
        egui::pos2(left_rect.right() + 14.0, nav_inner.top()),
        egui::pos2(right_rect.left() - 14.0, nav_inner.bottom()),
    );

    let nav_label = if page == 0 { "CONTINUE  →" } else { "←  PREVIOUS PAGE" };
    if archive_button(
        ui, ctx, painter, left_rect,
        egui::Id::new("nexus_singularity_document_page_navigation"),
        nav_label, !closing, egui::Color32::from_rgb(197, 178, 232),
    ) {
        let next_page = if page == 0 { 1usize } else { 0usize };
        ctx.data_mut(|data| {
            data.insert_temp(page_id, next_page);
            data.insert_temp(page_opened_at_id, time as f64);
        });
        ctx.request_repaint();
    }
    painter.text(
        counter_rect.center(), egui::Align2::CENTER_CENTER,
        if page == 0 { "PAGE 01  /  02" } else { "PAGE 02  /  02" },
        egui::FontId::monospace(8.3), MUTED,
    );
    if archive_button(
        ui, ctx, painter, right_rect,
        egui::Id::new("nexus_singularity_document_back_to_index"),
        "←  BACK TO RECORDS", !closing, RED_BRIGHT,
    ) {
        begin_document_close(ctx, time);
    }

    painter.text(
        egui::pos2(screen.center().x, screen.bottom() - 5.0),
        egui::Align2::CENTER_BOTTOM,
        "NEXUS ARCHIVE  /  INFORMATION COMPRESSED AT THE EVENT HORIZON",
        egui::FontId::monospace(7.5),
        egui::Color32::from_rgb(121, 104, 151),
    );
    draw_document_open_reveal(painter, screen, elapsed, 0.82);
    draw_document_close_transition(ctx, painter, screen, time);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}


pub fn show(
    ui: &mut egui::Ui,
    origin_knowledge_unlocked: bool,
    cityfall_record_unlocked: bool,
    hollow_record_unlocked: bool,
    interruption_record_unlocked: bool,
    singularity_record_unlocked: bool,
) -> bool {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|input| input.time) as f32;
    let screen = ui.max_rect();
    let painter = ui.painter().clone();
    let blur_texture = blurred_binary_texture(&ctx, screen, time);
    let recovered_count = (origin_knowledge_unlocked as usize)
        + (cityfall_record_unlocked as usize)
        + (hollow_record_unlocked as usize)
        + (interruption_record_unlocked as usize)
        + (singularity_record_unlocked as usize);
    let (document_open_id, _) = document_open_ids();
    let document_open = ctx.data(|data| data.get_temp::<bool>(document_open_id)).unwrap_or(false);
    let document_index = ctx.data(|data| data.get_temp::<usize>(document_index_id())).unwrap_or(usize::MAX);
    if document_open {
        if document_index == 0 && origin_knowledge_unlocked {
            show_origin_document(ui, &ctx, screen, &painter, &blur_texture, time);
            return false;
        }
        if document_index == 1 && cityfall_record_unlocked {
            show_cityfall_document(ui, &ctx, screen, &painter, &blur_texture, time);
            return false;
        }
        if document_index == 2 && hollow_record_unlocked {
            show_hollow_document(ui, &ctx, screen, &painter, &blur_texture, time);
            return false;
        }
        if document_index == 3 && interruption_record_unlocked {
            show_interruption_document(ui, &ctx, screen, &painter, &blur_texture, time);
            return false;
        }
        if document_index == 4 && singularity_record_unlocked {
            show_singularity_document(ui, &ctx, screen, &painter, &blur_texture, time);
            return false;
        }
        ctx.data_mut(|data| data.insert_temp(document_open_id, false));
    }

    painter.rect_filled(screen, 0.0, BG);
    draw_red_matrix_rain(&painter, screen, time);
    let frame_rect = screen.shrink(13.0);
    painter.rect_stroke(frame_rect, 7.0, stroke(egui::Color32::from_rgb(42, 51, 65), 1.0), egui::StrokeKind::Inside);
    draw_corner_marks(&painter, frame_rect.shrink(1.0), egui::Color32::from_rgb(151, 48, 62), 17.0);

    // Header: title on the left, all channel/authentication metadata in one
    // dedicated right-hand card so status labels cannot collide.
    let outer_margin = 24.0;
    let max_width = 1760.0_f32;
    let layout_width = (screen.width() - outer_margin * 2.0).min(max_width).max(320.0);
    let layout_left = screen.center().x - layout_width * 0.5;
    let layout_right = layout_left + layout_width;
    let header = egui::Rect::from_min_max(
        egui::pos2(layout_left, screen.top() + 18.0),
        egui::pos2(layout_right, screen.top() + 108.0),
    );
    draw_glass_panel(
        &painter, header, screen, &blur_texture, 7.0,
        egui::Color32::from_rgba_unmultiplied(7, 10, 17, 80), FAINT,
    );
    painter.rect_filled(egui::Rect::from_min_size(header.left_top(), egui::vec2(3.0, header.height())), 0.0, RED);
    painter.text(header.left_top() + egui::vec2(22.0, 19.0), egui::Align2::LEFT_CENTER,
        "N E X U S  /  INTERNAL NETWORK", egui::FontId::monospace(9.5), MUTED);
    painter.text(header.left_top() + egui::vec2(22.0, 49.0), egui::Align2::LEFT_CENTER,
        "RESTRICTED ARCHIVE", egui::FontId::proportional(if header.width() < 700.0 { 20.0 } else { 25.0 }), TEXT);
    painter.text(header.left_top() + egui::vec2(22.0, 74.0), egui::Align2::LEFT_CENTER,
        "RECOVERED DATASETS  /  LOCAL SESSION", egui::FontId::monospace(8.2), RED_DIM);

    let status_width = 258.0_f32.min((header.width() * 0.38).max(168.0));
    let status_rect = egui::Rect::from_min_max(
        egui::pos2(header.right() - status_width - 16.0, header.top() + 15.0),
        egui::pos2(header.right() - 16.0, header.bottom() - 15.0),
    );
    painter.rect_filled(status_rect, 4.0, egui::Color32::from_rgba_unmultiplied(10, 22, 27, 128));
    painter.rect_stroke(status_rect, 4.0, stroke(egui::Color32::from_rgb(52, 86, 70), 0.8), egui::StrokeKind::Inside);
    let pulse = 0.55 + 0.45 * (time * 2.2).sin().abs();
    painter.circle_filled(status_rect.left_center() + egui::vec2(13.0, -9.0), 2.8,
        egui::Color32::from_rgba_unmultiplied(108, 205, 143, (pulse * 255.0) as u8));
    painter.text(status_rect.left_center() + egui::vec2(23.0, -9.0), egui::Align2::LEFT_CENTER,
        format!("NODE 07  /  AUTH {recovered_count}/7"), egui::FontId::monospace(8.0), MUTED);
    painter.text(status_rect.left_center() + egui::vec2(13.0, 10.0), egui::Align2::LEFT_CENTER,
        if recovered_count > 0 { "CHANNEL  /  PARTIAL RECOVERY" } else { "CHANNEL  /  SECURE" },
        egui::FontId::monospace(8.1), GREEN);

    let footer_top = screen.bottom() - 54.0;
    let body_top = header.bottom() + 13.0;
    let body_bottom = footer_top - 10.0;
    let gap = 14.0;
    let body_left = layout_left;
    let body_right = layout_right;
    let body_width = body_right - body_left;
    let show_inspector = body_width >= 1000.0;
    let inspector_width = if show_inspector { 324.0 } else { 0.0 };
    let list_width = body_width - inspector_width - if show_inspector { gap } else { 0.0 };
    let list_panel = egui::Rect::from_min_max(
        egui::pos2(body_left, body_top),
        egui::pos2(body_left + list_width, body_bottom),
    );
    let inspector_panel = if show_inspector {
        Some(egui::Rect::from_min_max(
            egui::pos2(list_panel.right() + gap, body_top),
            egui::pos2(body_right, body_bottom),
        ))
    } else { None };
    draw_glass_panel(&painter, list_panel, screen, &blur_texture, 7.0, PANEL, FAINT);

    painter.text(list_panel.left_top() + egui::vec2(20.0, 21.0), egui::Align2::LEFT_CENTER,
        "RECOVERED DATASETS", egui::FontId::proportional(18.5), TEXT);
    painter.text(list_panel.left_top() + egui::vec2(20.0, 43.0), egui::Align2::LEFT_CENTER,
        match recovered_count {
            0 => "No records recovered. Seven payloads remain sealed.",
            1 => "One record recovered. Six payloads remain sealed.",
            2 => "Two records recovered. Five payloads remain sealed.",
            3 => "Three records recovered. Four payloads remain sealed.",
            4 => "Four records recovered. Three payloads remain sealed.",
            5 => "Five records recovered. Two payloads remain sealed.",
            _ => "Recovered records remain accessible. Other payloads are sealed.",
        }, egui::FontId::monospace(8.0), MUTED);
    painter.line_segment(
        [egui::pos2(list_panel.left() + 18.0, list_panel.top() + 59.0), egui::pos2(list_panel.right() - 18.0, list_panel.top() + 59.0)],
        stroke(FAINT, 0.7),
    );

    // Search and status filters turn the recovered-record list into a real archive index.
    let search_id = egui::Id::new("nexus_archive_search_query");
    let filter_id = egui::Id::new("nexus_archive_status_filter");
    let select_id = egui::Id::new("nexus_archive_selected_record");
    let armed_id = egui::Id::new("nexus_archive_armed_record");
    let mut search_query = ctx.data(|data| data.get_temp::<String>(search_id)).unwrap_or_default();
    let mut filter_mode = ctx.data(|data| data.get_temp::<usize>(filter_id)).unwrap_or(0).min(2);
    let toolbar_top = list_panel.top() + 69.0;
    let toolbar_height = 28.0;
    let filter_width = 67.0;
    let filter_gap = 5.0;
    let toolbar_right = list_panel.right() - 16.0;
    let filters_width = filter_width * 3.0 + filter_gap * 2.0;
    let search_rect = egui::Rect::from_min_size(
        egui::pos2(list_panel.left() + 16.0, toolbar_top),
        egui::vec2((toolbar_right - list_panel.left() - filters_width - 34.0).max(62.0), toolbar_height),
    );
    let _search_response = ui.put(
        search_rect,
        egui::TextEdit::singleline(&mut search_query)
            .hint_text("SEARCH CODE / TITLE / CLASS")
            .font(egui::FontId::monospace(8.0))
            .desired_width(search_rect.width()),
    );
    ctx.data_mut(|data| data.insert_temp(search_id, search_query.clone()));

    let filter_labels = ["ALL", "RECOVERED", "SEALED"];
    let mut filter_x = toolbar_right - filters_width;
    for (index, label) in filter_labels.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(filter_x, toolbar_top),
            egui::vec2(filter_width, toolbar_height),
        );
        let response = ui.interact(rect, egui::Id::new(("nexus_archive_filter", index)), egui::Sense::click());
        if response.clicked() {
            filter_mode = index;
            ctx.data_mut(|data| data.insert_temp(filter_id, filter_mode));
        }
        let active = filter_mode == index;
        let fill = if active {
            egui::Color32::from_rgba_unmultiplied(121, 24, 39, 175)
        } else {
            egui::Color32::from_rgba_unmultiplied(10, 15, 23, 150)
        };
        let edge = if active { RED_BRIGHT } else { FAINT };
        painter.rect_filled(rect, 4.0, fill);
        painter.rect_stroke(rect, 4.0, stroke(edge, if active { 1.0 } else { 0.65 }), egui::StrokeKind::Inside);
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, *label,
            egui::FontId::monospace(6.7), if active { TEXT } else { MUTED });
        if response.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
        filter_x += filter_width + filter_gap;
    }

    let unlocked_record = |index: usize| {
        (index == 0 && origin_knowledge_unlocked)
            || (index == 1 && cityfall_record_unlocked)
            || (index == 2 && hollow_record_unlocked)
            || (index == 3 && interruption_record_unlocked)
            || (index == 4 && singularity_record_unlocked)
    };
    let normalized_query = search_query.trim().to_ascii_lowercase();
    let visible_indices: Vec<usize> = FILES.iter().enumerate().filter_map(|(index, file)| {
        let unlocked = unlocked_record(index);
        let status_matches = match filter_mode {
            1 => unlocked,
            2 => !unlocked,
            _ => true,
        };
        let query_matches = normalized_query.is_empty()
            || file.code.to_ascii_lowercase().contains(&normalized_query)
            || file.title.to_ascii_lowercase().contains(&normalized_query)
            || file.category.to_ascii_lowercase().contains(&normalized_query)
            || file.classification.to_ascii_lowercase().contains(&normalized_query);
        (status_matches && query_matches).then_some(index)
    }).collect();

    let mut selected = ctx.data(|data| data.get_temp::<usize>(select_id))
        .unwrap_or(0).min(FILES.len() - 1);
    let previous_selected = selected;
    if let Some(first_visible) = visible_indices.first().copied() {
        if !visible_indices.contains(&selected) {
            selected = first_visible;
            ctx.data_mut(|data| {
                data.insert_temp(select_id, selected);
                data.insert_temp(armed_id, usize::MAX);
            });
        }
    }
    let mut armed_record = ctx.data(|data| data.get_temp::<usize>(armed_id)).unwrap_or(usize::MAX);
    if selected != previous_selected {
        armed_record = usize::MAX;
    }
    let mut open_document_requested = false;

    let rows_top = toolbar_top + toolbar_height + 11.0;
    let rows_bottom = list_panel.bottom() - 15.0;
    let row_gap = 6.0;
    let row_count = visible_indices.len().max(1) as f32;
    let row_height = ((rows_bottom - rows_top - row_gap * (row_count - 1.0)) / row_count).max(30.0);
    if visible_indices.is_empty() {
        painter.text(
            egui::pos2(list_panel.center().x, rows_top + 42.0),
            egui::Align2::CENTER_CENTER,
            "NO RECORDS MATCH THE CURRENT QUERY",
            egui::FontId::monospace(9.0),
            RED_DIM,
        );
        painter.text(
            egui::pos2(list_panel.center().x, rows_top + 64.0),
            egui::Align2::CENTER_CENTER,
            "CLEAR SEARCH OR CHANGE STATUS FILTER",
            egui::FontId::monospace(7.5),
            MUTED,
        );
    }
    for (visible_row, index) in visible_indices.iter().copied().enumerate() {
        let file = &FILES[index];
        let y = rows_top + visible_row as f32 * (row_height + row_gap);
        let rect = egui::Rect::from_min_size(egui::pos2(list_panel.left() + 12.0, y),
            egui::vec2(list_panel.width() - 24.0, row_height));
        let is_selected = selected == index;
        let is_unlocked = unlocked_record(index);
        let response = ui.interact(rect, egui::Id::new(("nexus_archive_record", index)), egui::Sense::click());
        let hover_t = ctx.animate_bool(response.id.with("hover"), response.hovered());
        let select_t = ctx.animate_bool(response.id.with("selected"), is_selected);
        let press_t = ctx.animate_bool(response.id.with("pressed"), response.is_pointer_button_down_on());
        if response.clicked() {
            if is_unlocked && selected == index && armed_record == index {
                open_document_requested = true;
                armed_record = usize::MAX;
                ctx.data_mut(|data| data.insert_temp(armed_id, usize::MAX));
            } else {
                selected = index;
                armed_record = index;
                ctx.data_mut(|data| {
                    data.insert_temp(select_id, selected);
                    data.insert_temp(armed_id, armed_record);
                });
            }
        }
        let bg_alpha = (68.0 + select_t * 38.0 + hover_t * 18.0 + press_t * 12.0) as u8;
        let bg = if is_selected {
            egui::Color32::from_rgba_unmultiplied(25, 16, 25, bg_alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(9, 13, 21, bg_alpha)
        };
        let border = egui::Color32::from_rgba_unmultiplied(216, 69, 84, (22.0 + select_t * 145.0 + hover_t * 62.0) as u8);
        draw_glass_panel(&painter, rect, screen, &blur_texture, 5.0, bg, border);
        if is_selected || hover_t > 0.02 {
            painter.rect_filled(egui::Rect::from_min_size(rect.left_top(), egui::vec2(2.0 + select_t * 1.6, rect.height())),
                0.0, egui::Color32::from_rgba_unmultiplied(255, 66, 82, (select_t * 225.0 + hover_t * 60.0) as u8));
        }

        let icon_center = egui::pos2(rect.left() + 29.0, rect.center().y);
        let icon_size = (row_height * 0.68).clamp(28.0, 42.0);
        let icon_rect = egui::Rect::from_center_size(icon_center, egui::vec2(icon_size, icon_size));
        painter.rect_filled(icon_rect, 4.0, egui::Color32::from_rgba_unmultiplied(24, 16, 24, 120));
        painter.rect_stroke(icon_rect, 4.0, stroke(if is_unlocked { GREEN } else { RED_DIM }, 0.7), egui::StrokeKind::Inside);
        if is_unlocked { draw_document_icon(&painter, icon_center, 15.0, GREEN); }
        else { draw_lock(&painter, icon_center, 15.0, egui::Color32::from_rgb(195, 72, 87)); }

        let status_w = 92.0_f32.min(rect.width() * 0.27);
        let state_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - status_w - 12.0, rect.center().y - 11.0),
            egui::vec2(status_w, 22.0),
        );
        painter.rect_filled(state_rect, 3.0, egui::Color32::from_rgba_unmultiplied(24, 16, 22, 128));
        painter.rect_stroke(state_rect, 3.0, stroke(if is_unlocked { GREEN } else { RED_DIM }, 0.7), egui::StrokeKind::Inside);
        painter.text(state_rect.center(), egui::Align2::CENTER_CENTER,
            if is_unlocked { "RECOVERED" } else { "LOCKED" },
            egui::FontId::monospace(7.8), if is_unlocked { GREEN } else { RED_BRIGHT });

        let text_x = rect.left() + 57.0;
        let text_right = state_rect.left() - 10.0;
        painter.text(egui::pos2(text_x, rect.top() + row_height * 0.32), egui::Align2::LEFT_CENTER,
            file.code, egui::FontId::monospace(7.9), MUTED);
        painter.text(egui::pos2(text_x, rect.top() + row_height * 0.59), egui::Align2::LEFT_CENTER,
            file.title, egui::FontId::monospace(if row_height < 48.0 { 9.0 } else { 10.4 }),
            if is_selected { TEXT } else { egui::Color32::from_rgb(185, 198, 211) });
        if rect.width() > 560.0 && text_right - text_x > 240.0 && row_height > 58.0 {
            painter.text(egui::pos2(text_right, rect.bottom() - 10.0), egui::Align2::RIGHT_CENTER,
                file.category, egui::FontId::monospace(7.5), RED_DIM);
        }
        if response.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
    }

    // Inspector has a vertical rhythm with a dedicated preview and action area.
    if let Some(inspector) = inspector_panel {
        draw_glass_panel(&painter, inspector, screen, &blur_texture, 7.0, PANEL, FAINT);
        let file = FILES[selected];
        let selected_unlocked = (selected == 0 && origin_knowledge_unlocked)
            || (selected == 1 && cityfall_record_unlocked)
            || (selected == 2 && hollow_record_unlocked)
            || (selected == 3 && interruption_record_unlocked)
            || (selected == 4 && singularity_record_unlocked);
        let selected_armed = armed_record == selected;
        let can_open_record = selected_unlocked && selected_armed;
        painter.text(inspector.left_top() + egui::vec2(18.0, 19.0), egui::Align2::LEFT_CENTER,
            "RECORD INSPECTOR", egui::FontId::monospace(8.7), MUTED);
        painter.text(inspector.right_top() + egui::vec2(-18.0, 19.0), egui::Align2::RIGHT_CENTER,
            format!("NODE  /  {:02}", selected + 1), egui::FontId::monospace(8.2), RED_DIM);
        painter.line_segment(
            [egui::pos2(inspector.left() + 16.0, inspector.top() + 38.0), egui::pos2(inspector.right() - 16.0, inspector.top() + 38.0)],
            stroke(FAINT, 0.7),
        );

        let seal_center = egui::pos2(inspector.center().x, inspector.top() + 92.0);
        let ring_alpha = (64.0 + 26.0 * (time * 1.7).sin().abs()) as u8;
        painter.circle_stroke(seal_center, 34.0, stroke(egui::Color32::from_rgba_unmultiplied(225, 47, 67, ring_alpha), 1.0));
        if selected_unlocked { painter.circle_stroke(seal_center, 23.0, stroke(GREEN, 1.25)); draw_document_icon(&painter, seal_center, 25.0, GREEN); }
        else { draw_lock(&painter, seal_center, 34.0, egui::Color32::from_rgb(222, 73, 87)); }
        painter.text(egui::pos2(inspector.center().x, seal_center.y + 46.0), egui::Align2::CENTER_CENTER,
            if selected_unlocked { "PAYLOAD RECOVERED" } else { "PAYLOAD SEALED" },
            egui::FontId::monospace(8.3), if selected_unlocked { GREEN } else { RED_BRIGHT });

        painter.text(egui::pos2(inspector.left() + 18.0, inspector.top() + 162.0), egui::Align2::LEFT_CENTER,
            file.code, egui::FontId::monospace(7.8), MUTED);
        painter.text(egui::pos2(inspector.left() + 18.0, inspector.top() + 185.0), egui::Align2::LEFT_CENTER,
            file.title, egui::FontId::monospace(10.2), TEXT);
        painter.text(egui::pos2(inspector.left() + 18.0, inspector.top() + 209.0), egui::Align2::LEFT_CENTER,
            format!("CLASSIFICATION  /  {}", if selected == 1 && selected_unlocked {
                "SIGNAL VERIFIED"
            } else if selected == 2 && selected_unlocked {
                "SEAL BROKEN"
            } else if selected == 3 && selected_unlocked {
                "TRANSMISSION RECOVERED"
            } else if selected == 4 && selected_unlocked {
                "COMPRESSION VERIFIED"
            } else {
                file.classification
            }),
            egui::FontId::monospace(7.4), if selected_unlocked { GREEN } else { RED_BRIGHT });

        let preview_top = inspector.top() + 232.0;
        let meta_bottom = inspector.bottom() - 90.0;
        let preview = egui::Rect::from_min_max(
            egui::pos2(inspector.left() + 16.0, preview_top),
            egui::pos2(inspector.right() - 16.0, (meta_bottom - 12.0).max(preview_top + 54.0)),
        );
        draw_glass_panel(&painter, preview, screen, &blur_texture, 4.0, PANEL_DEEP, egui::Color32::from_rgb(58, 45, 56));
        painter.text(preview.left_top() + egui::vec2(11.0, 13.0), egui::Align2::LEFT_CENTER,
            "CONTENT PREVIEW", egui::FontId::monospace(7.4), MUTED);
        if selected_unlocked {
            let lines: [&str; 3] = match selected {
                0 => ["THE ARCHIVE WAS MADE AS A SHELTER...", "THE OBSERVER LEARNED EVERY PATTERN,", "BUT NOT WHY A MEMORY MATTERS."],
                1 => ["THE CITY RETURNS AFTER EVERY EVENT.", "A SECOND CARRIER REMAINS BENEATH IT.", "THE TREES HOLD THE NEXT TRACE."],
                2 => ["THE MOON WAS A SEAL, NOT A SKY OBJECT.", "ITS SHATTER REMOVED THE FOREST'S LIGHT.", "THE NEXT SIGNAL HIDES UNDER A CLOCK."],
                3 => ["THE STATION PLAYBACK WAS INTERRUPTED.", "FOUR STATEMENTS WERE RECEIVED OVER STATIC.", "THE SENDER DID NOT IDENTIFY ITSELF."],
                4 => ["THE SINGULARITY COMPRESSED THE FOUR RECORDS.", "THE PARTICLE MOVED AGAINST THE DISK.", "THE NEXT TRACE POINTS BACK INTO THE ARCHIVE."],
                _ => ["THE SIGNAL REMAINS UNRESOLVED.", "ITS SOURCE HAS NOT BEEN IDENTIFIED.", "THE PAYLOAD IS STILL SEALED."],
            };
            for (i, line) in lines.iter().enumerate() {
                painter.text(preview.left_top() + egui::vec2(11.0, 34.0 + i as f32 * 17.0), egui::Align2::LEFT_CENTER,
                    *line, egui::FontId::monospace(7.2), if i == 2 { RED_BRIGHT } else { TEXT });
            }
        } else {
            draw_redaction(&painter, preview.shrink2(egui::vec2(11.0, 10.0)), &file.bars, 112);
        }

        let meta_y = meta_bottom + 2.0;
        painter.text(egui::pos2(inspector.left() + 18.0, meta_y), egui::Align2::LEFT_CENTER,
            format!("SIZE  /  {}", if selected == 1 && selected_unlocked {
                "03.6 KB"
            } else if selected == 2 && selected_unlocked {
                "07.2 KB"
            } else if selected == 3 && selected_unlocked {
                "05.1 KB"
            } else if selected == 4 && selected_unlocked {
                "08.4 KB"
            } else {
                file.size
            }),
            egui::FontId::monospace(7.2), MUTED);
        painter.text(egui::pos2(inspector.right() - 18.0, meta_y), egui::Align2::RIGHT_CENTER,
            format!("HASH  /  {}", if selected == 1 && selected_unlocked {
                "CF-31-7A-02"
            } else if selected == 2 && selected_unlocked {
                "HO-03-1C-91"
            } else if selected == 3 && selected_unlocked {
                "ST-04-00-15"
            } else if selected == 4 && selected_unlocked {
                "SG-05-00-01"
            } else {
                file.checksum
            }),
            egui::FontId::monospace(7.0), RED_DIM);

        let action_rect = egui::Rect::from_min_max(
            egui::pos2(inspector.left() + 16.0, inspector.bottom() - 49.0),
            egui::pos2(inspector.right() - 16.0, inspector.bottom() - 13.0),
        );
        let action_label = if can_open_record { "OPEN RECOVERED RECORD  →" }
            else if selected_unlocked { "SELECT THIS RECORD, THEN OPEN" }
            else { "AUTHORIZATION REQUIRED" };
        if archive_button(ui, &ctx, &painter, action_rect, egui::Id::new("nexus_archive_open_selected_record"),
            action_label, can_open_record, GREEN) {
            open_document_requested = true;
        }
    }

    // Footer has no elements sharing a horizontal lane with the main panels.
    let footer = egui::Rect::from_min_max(
        egui::pos2(layout_left, footer_top),
        egui::pos2(layout_right, screen.bottom() - 16.0),
    );
    painter.line_segment([footer.left_top(), footer.right_top()], stroke(FAINT, 0.8));
    painter.text(footer.left_center() + egui::vec2(2.0, 0.0), egui::Align2::LEFT_CENTER,
        "ROOT  /  ARCHIVE  /  INDEX", egui::FontId::monospace(7.8), MUTED);
    painter.text(footer.center(), egui::Align2::CENTER_CENTER,
        match recovered_count {
            0 => "00 / 07  PAYLOADS RECOVERED",
            1 => "01 / 07  PAYLOADS RECOVERED",
            2 => "02 / 07  PAYLOADS RECOVERED",
            3 => "03 / 07  PAYLOADS RECOVERED",
            4 => "04 / 07  PAYLOADS RECOVERED",
            _ => "RECOVERED PAYLOADS  /  REMAINING FILES SEALED",
        }, egui::FontId::monospace(7.7), RED_DIM);
    let return_rect = egui::Rect::from_min_max(
        egui::pos2(footer.right() - 188.0, footer.top() + 1.0),
        egui::pos2(footer.right(), footer.bottom() - 1.0),
    );
    let back_requested = archive_button(ui, &ctx, &painter, return_rect,
        egui::Id::new("nexus_archive_back_button"), "←  RETURN TO LIBRARY", true, RED_BRIGHT);

    if open_document_requested {
        begin_document_open(&ctx, time, selected);
    }
    if back_requested || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        return true;
    }

    draw_archive_index_reveal(&ctx, &painter, screen, time);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
    false
}