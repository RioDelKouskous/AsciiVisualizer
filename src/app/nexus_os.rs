use crate::audio::AudioEngine;
use eframe::egui;
use std::time::Duration;

const DESKTOP_BLUE: egui::Color32 = egui::Color32::from_rgb(2, 0, 48);
const WINDOW_BLACK: egui::Color32 = egui::Color32::from_rgb(0, 0, 0);
const SILVER: egui::Color32 = egui::Color32::from_rgb(192, 192, 192);
const NAVY: egui::Color32 = egui::Color32::from_rgb(0, 0, 128);
const TEXT: egui::Color32 = egui::Color32::from_rgb(220, 220, 220);
const MUTED: egui::Color32 = egui::Color32::from_rgb(150, 150, 150);
const GREEN: egui::Color32 = egui::Color32::from_rgb(77, 220, 103);
const BLUE: egui::Color32 = egui::Color32::from_rgb(70, 160, 255);

#[derive(Clone, Copy, PartialEq, Eq)]
enum BootPhase {
    Bios,
    Loading,
    Desktop,
    Closing,
    Closed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Folder,
    File,
    HiddenFolder,
}

#[derive(Clone, Copy)]
struct OsEntry {
    name: &'static str,
    kind: EntryKind,
    target: &'static str,
}

#[derive(Clone)]
enum OsWindow {
    Explorer {
        path: String,
        selected: Option<String>,
        show_hidden: bool,
    },
    Document {
        title: String,
        body: String,
    },
    Terminal,
    ExitScript,
    SystemInfo,
    RecycleBin,
    ShutdownWarning,
}

pub struct NexusOs {
    phase: BootPhase,
    elapsed: f32,
    desktop_elapsed: f32,
    startup_sound_pending: bool,
    logon_sound_pending: bool,
    menu_open: bool,
    selected_icon: Option<String>,
    window: Option<OsWindow>,
    /// Windows opened behind the active one, ordered from back to front.
    window_stack: Vec<(OsWindow, egui::Pos2)>,
    window_pos: egui::Pos2,
    terminal_path: String,
    terminal_input: String,
    terminal_lines: Vec<String>,
    lore_progress: u8,
    notification: Option<String>,
    notification_left: f32,
}

impl NexusOs {
    pub fn new(lore_progress: u8) -> Self {
        Self {
            phase: BootPhase::Desktop,
            elapsed: 0.0,
            desktop_elapsed: 0.0,
            startup_sound_pending: false,
            logon_sound_pending: false,
            menu_open: false,
            selected_icon: None,
            window: None,
            window_stack: Vec::new(),
            window_pos: egui::pos2(150.0, 110.0),
            terminal_path: "C:\\".to_owned(),
            terminal_input: String::new(),
            terminal_lines: vec![
                "Microsoft Windows [Version 6.0.6002]".to_owned(),
                "(C) NEXUS SYSTEMS. All rights reserved.".to_owned(),
                String::new(),
            ],
            lore_progress: lore_progress.min(2),
            notification: None,
            notification_left: 0.0,
        }
    }

    pub fn start_boot(&mut self) {
        self.phase = BootPhase::Bios;
        self.elapsed = 0.0;
        self.desktop_elapsed = 0.0;
        self.startup_sound_pending = true;
        self.logon_sound_pending = false;
        self.menu_open = false;
        self.selected_icon = None;
        self.window = None;
        self.window_stack.clear();
        self.terminal_path = "C:\\".to_owned();
        self.terminal_input.clear();
        self.terminal_lines = vec![
            "Microsoft Windows [Version 6.0.6002]".to_owned(),
            "(C) NEXUS SYSTEMS. All rights reserved.".to_owned(),
            String::new(),
        ];
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        delta: f32,
        audio: Option<&mut AudioEngine>,
    ) -> bool {
        let mut audio = audio;
        if self.startup_sound_pending {
            play_os_sound(&mut audio, "Windows XP Startup.wav");
            self.startup_sound_pending = false;
        }

        self.elapsed += delta.max(0.0).min(0.1);
        match self.phase {
            BootPhase::Bios => {
                self.draw_bios(ui);
                if self.elapsed >= 6.2 {
                    self.phase = BootPhase::Loading;
                    self.elapsed = 0.0;
                }
            }
            BootPhase::Loading => {
                self.draw_loading(ui);
                if self.elapsed >= 2.8 {
                    self.phase = BootPhase::Desktop;
                    self.elapsed = 0.0;
                    self.logon_sound_pending = true;
                }
            }
            BootPhase::Desktop => {
                if self.logon_sound_pending {
                    play_os_sound(&mut audio, "Windows XP Logon Sound.wav");
                    self.logon_sound_pending = false;
                }
                self.desktop_elapsed += delta.max(0.0);
                if self.notification_left > 0.0 {
                    self.notification_left = (self.notification_left - delta).max(0.0);
                    if self.notification_left == 0.0 {
                        self.notification = None;
                    }
                }
                self.draw_desktop(ui, ctx, &mut audio);
            }
            BootPhase::Closing => {
                self.draw_closing(ui);
                if self.elapsed >= 1.15 {
                    self.phase = BootPhase::Closed;
                    return true;
                }
            }
            BootPhase::Closed => return false,
        }

        ctx.request_repaint_after(Duration::from_millis(16));
        false
    }

    fn draw_bios(&self, ui: &mut egui::Ui) {
        let viewport = ui.max_rect();
        let painter = ui.painter_at(viewport);
        painter.rect_filled(viewport, 0.0, WINDOW_BLACK);

        let (scale, screen) = crt_geometry(viewport);
        draw_crt_bezel(&painter, screen, scale);
        painter.rect_filled(screen, 20.0 * scale, WINDOW_BLACK);

        let font = egui::FontId::monospace(14.0 * scale);
        let x = screen.left() + 18.0 * scale;
        let mut y = screen.top() + 18.0 * scale;
        let line_height = 22.0 * scale;
        let lines = [
            (0.05, "nexusOS Firmware Revision 1.91M"),
            (0.40, "Copyright (C) 2026 NEXUS SYSTEMS. All rights reserved."),
            (0.85, "Main Processor : NEXUS Core v4.7 @ 3.80GHz"),
            (1.45, "Memory Testing :"),
            (2.15, "IDE Channel 0 Device 0 : NEXUS Synthetic Drive 40.0GB"),
            (2.70, "IDE Channel 0 Device 1 : None"),
            (3.25, "IDE Channel 1 Device 0 : NEXUS Recovery Partition"),
            (3.85, "Verifying Disk..."),
            (4.45, "Recovered Instance : 02"),
            (4.95, "Observer Authorization : PRESENT"),
            (5.55, "Booting nexusOS..."),
        ];

        for (index, (delay, line)) in lines.iter().enumerate() {
            if self.elapsed >= *delay {
                let text = if index == 3 {
                    let memory = ((self.elapsed / 2.0).clamp(0.0, 1.0) * 65536.0) as u32;
                    format!("Memory Testing : {memory}K  OK")
                } else {
                    (*line).to_owned()
                };
                painter.text(
                    egui::pos2(x, y),
                    egui::Align2::LEFT_TOP,
                    text,
                    font.clone(),
                    egui::Color32::WHITE,
                );
            }
            y += line_height;
        }

        if self.elapsed > 5.85 {
            let cursor_alpha = if (self.elapsed * 3.0).fract() > 0.5 { 220 } else { 40 };
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(x, y + 3.0 * scale),
                    egui::vec2(8.0 * scale, 14.0 * scale),
                ),
                0.0,
                egui::Color32::from_white_alpha(cursor_alpha),
            );
        }

        draw_crt_overlay(&painter, screen, scale, self.elapsed);
    }

    fn draw_loading(&self, ui: &mut egui::Ui) {
        let viewport = ui.max_rect();
        let painter = ui.painter_at(viewport);
        painter.rect_filled(viewport, 0.0, WINDOW_BLACK);

        let (scale, screen) = crt_geometry(viewport);
        draw_crt_bezel(&painter, screen, scale);
        painter.rect_filled(screen, 20.0 * scale, WINDOW_BLACK);

        let center = screen.center() - egui::vec2(0.0, 35.0 * scale);
        let progress = (self.elapsed / 2.8).clamp(0.0, 1.0);
        let rotation = self.elapsed * 4.2;

        painter.circle_stroke(
            center,
            42.0 * scale,
            egui::Stroke::new(1.0_f32 * scale, egui::Color32::from_rgb(45, 54, 72)),
        );
        for index in 0..12 {
            let angle = rotation + index as f32 * std::f32::consts::TAU / 12.0;
            let direction = egui::vec2(angle.cos(), angle.sin());
            let start = center + direction * 24.0 * scale;
            let end = center + direction * 38.0 * scale;
            let alpha = (40.0 + 215.0 * (index as f32 / 12.0)).clamp(0.0, 255.0) as u8;
            painter.line_segment(
                [start, end],
                egui::Stroke::new(
                    4.0_f32 * scale,
                    egui::Color32::from_rgba_unmultiplied(95, 164, 255, alpha),
                ),
            );
        }

        painter.text(
            center + egui::vec2(0.0, 76.0 * scale),
            egui::Align2::CENTER_CENTER,
            "nexusOS",
            egui::FontId::proportional(27.0 * scale),
            egui::Color32::from_rgb(235, 239, 247),
        );
        painter.text(
            center + egui::vec2(0.0, 101.0 * scale),
            egui::Align2::CENTER_CENTER,
            "RECOVERING INSTANCE 02",
            egui::FontId::monospace(10.0 * scale),
            egui::Color32::from_rgb(126, 145, 171),
        );

        let bar_width = 250.0 * scale;
        let bar = egui::Rect::from_center_size(
            egui::pos2(screen.center().x, screen.bottom() - 52.0 * scale),
            egui::vec2(bar_width, 15.0 * scale),
        );
        painter.rect_filled(bar, 0.0, egui::Color32::from_rgb(18, 18, 18));
        painter.rect_stroke(
            bar,
            0.0,
            egui::Stroke::new(1.0_f32 * scale, egui::Color32::from_rgb(90, 90, 90)),
            egui::StrokeKind::Inside,
        );
        let filled = (progress * 20.0).floor() as usize;
        for index in 0..20 {
            let segment = egui::Rect::from_min_size(
                egui::pos2(bar.left() + 3.0 * scale + index as f32 * 12.0 * scale, bar.top() + 3.0 * scale),
                egui::vec2(9.0 * scale, 9.0 * scale),
            );
            painter.rect_filled(
                segment,
                0.0,
                if index < filled {
                    egui::Color32::from_rgb(65, 139, 235)
                } else {
                    egui::Color32::from_rgb(38, 38, 38)
                },
            );
        }
        painter.text(
            egui::pos2(screen.center().x, bar.bottom() + 17.0 * scale),
            egui::Align2::CENTER_CENTER,
            "PLEASE WAIT WHILE nexusOS LOADS",
            egui::FontId::monospace(9.0 * scale),
            MUTED,
        );

        draw_crt_overlay(&painter, screen, scale, self.elapsed);
    }

    fn draw_closing(&self, ui: &mut egui::Ui) {
        let viewport = ui.max_rect();
        let painter = ui.painter_at(viewport);
        painter.rect_filled(viewport, 0.0, WINDOW_BLACK);

        let (scale, screen) = crt_geometry(viewport);
        draw_crt_bezel(&painter, screen, scale);
        painter.rect_filled(screen, 20.0 * scale, WINDOW_BLACK);

        let alpha = (255.0 * (self.elapsed / 0.95).clamp(0.0, 1.0)) as u8;
        painter.text(
            screen.center(),
            egui::Align2::CENTER_CENTER,
            "CLOSING nexusOS",
            egui::FontId::monospace(13.0 * scale),
            egui::Color32::from_white_alpha(255 - alpha),
        );

        draw_crt_overlay(&painter, screen, scale, self.elapsed);
    }

    fn draw_desktop(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        audio: &mut Option<&mut AudioEngine>,
    ) {
        let screen = ui.max_rect();
        let painter = ui.painter_at(screen);
        painter.rect_filled(screen, 0.0, WINDOW_BLACK);

        // The entire OS shares the same reduced CRT geometry used by BIOS
        // and loading, keeping the floating-monitor illusion consistent.
        let (scale, canvas) = crt_geometry(screen);
        draw_crt_bezel(&painter, canvas, scale);
        painter.rect_filled(canvas, 20.0 * scale, DESKTOP_BLUE);
        painter.rect_stroke(
            canvas.expand(2.0 * scale),
            24.0 * scale,
            egui::Stroke::new(
                3.0_f32 * scale,
                egui::Color32::from_rgba_unmultiplied(115, 184, 255, 110),
            ),
            egui::StrokeKind::Inside,
        );

        // A faint system watermark is visible only in the open desktop space.
        painter.text(
            canvas.right_bottom() - egui::vec2(18.0 * scale, 58.0 * scale),
            egui::Align2::RIGHT_BOTTOM,
            "nexusOS  /  RECOVERY INSTANCE 02",
            egui::FontId::monospace(8.0 * scale),
            egui::Color32::from_rgba_unmultiplied(152, 165, 201, 80),
        );

        self.draw_desktop_icons(ui, &painter, canvas, scale, audio);
        self.draw_taskbar(ui, &painter, canvas, scale, audio);

        if self.menu_open {
            self.draw_start_menu(ui, &painter, canvas, scale, audio);
        }

        self.draw_active_window(ui, ctx, &painter, canvas, scale, audio);
        self.draw_notification(&painter, canvas, scale);

        // Render last so the moving raster, phosphor texture and curved glass
        // sit over the whole desktop without participating in hit-testing.
        draw_crt_overlay(&painter, canvas, scale, self.desktop_elapsed);
    }

    fn draw_desktop_icons(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        canvas: egui::Rect,
        scale: f32,
        audio: &mut Option<&mut AudioEngine>,
    ) {
        let mut icons: Vec<(&str, IconKind)> = vec![
            ("My Computer", IconKind::Computer),
            ("Notepad", IconKind::Document),
            ("Command Prompt", IconKind::Terminal),
            ("My Documents", IconKind::Folder),
            ("Recycle Bin", IconKind::Recycle),
            ("NEXUS Research", IconKind::Folder),
            ("Observer Logs", IconKind::Document),
            ("Restricted Archive", IconKind::Folder),
        ];
        if self.lore_progress >= 1 {
            icons.push(("AFTERIMAGE", IconKind::Folder));
        }

        for (index, (name, kind)) in icons.iter().enumerate() {
            let column = index / 5;
            let row = index % 5;
            let x = canvas.left() + (12.0 + column as f32 * 88.0) * scale;
            let y = canvas.top() + (12.0 + row as f32 * 86.0) * scale;
            let rect = egui::Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(76.0 * scale, 76.0 * scale),
            );
            let selected = self.selected_icon.as_deref() == Some(*name);
            let response = ui.interact(
                rect,
                egui::Id::new(("nexus_os_desktop_icon", *name)),
                egui::Sense::click(),
            );

            if selected {
                painter.rect_filled(
                    rect.shrink(2.0 * scale),
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(0, 0, 128, 120),
                );
                painter.rect_stroke(
                    rect.shrink(2.0 * scale),
                    0.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(192, 192, 192)),
                    egui::StrokeKind::Inside,
                );
            }

            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(rect.center().x, rect.top() + 24.0 * scale),
                egui::vec2(38.0 * scale, 38.0 * scale),
            );
            draw_icon_art(painter, icon_rect, *kind, scale);

            painter.text(
                egui::pos2(rect.center().x + 1.0, rect.top() + 52.0 * scale + 1.0),
                egui::Align2::CENTER_TOP,
                *name,
                egui::FontId::proportional(10.0 * scale),
                egui::Color32::BLACK,
            );
            painter.text(
                egui::pos2(rect.center().x, rect.top() + 52.0 * scale),
                egui::Align2::CENTER_TOP,
                *name,
                egui::FontId::proportional(10.0 * scale),
                egui::Color32::WHITE,
            );

            if response.clicked() {
                self.selected_icon = Some((*name).to_owned());
                play_os_sound(audio, "Windows XP Default.wav");
            }
            if response.double_clicked() {
                self.open_desktop_icon(name);
                play_os_sound(audio, "Windows XP Restore.wav");
            }
            if response.hovered() {
                ctx_set_hand_cursor(ui);
            }
        }
    }

    fn draw_taskbar(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        canvas: egui::Rect,
        scale: f32,
        audio: &mut Option<&mut AudioEngine>,
    ) {
        let height = 28.0 * scale;
        let bar = egui::Rect::from_min_max(
            egui::pos2(canvas.left(), canvas.bottom() - height),
            canvas.right_bottom(),
        );
        painter.rect_filled(bar, 0.0, SILVER);
        painter.line_segment(
            [bar.left_top(), bar.right_top()],
            egui::Stroke::new(2.0_f32 * scale, egui::Color32::WHITE),
        );
        painter.line_segment(
            [bar.left_bottom(), bar.right_bottom()],
            egui::Stroke::new(1.0_f32 * scale, egui::Color32::from_rgb(64, 64, 64)),
        );

        let start = egui::Rect::from_min_size(
            bar.left_top() + egui::vec2(4.0 * scale, 3.0 * scale),
            egui::vec2(78.0 * scale, 22.0 * scale),
        );
        // The label is painted separately beside the icon; do not paint it twice.
        let start_response = classic_button(ui, start, "", "nexus_os_start_button", scale);
        draw_icon_art(
            painter,
            egui::Rect::from_min_size(
                start.left_top() + egui::vec2(5.0 * scale, 3.0 * scale),
                egui::vec2(16.0 * scale, 16.0 * scale),
            ),
            IconKind::Computer,
            scale * 0.55,
        );
        painter.text(
            start.center() + egui::vec2(7.0 * scale, 0.0),
            egui::Align2::CENTER_CENTER,
            "Start",
            egui::FontId::proportional(11.0 * scale),
            egui::Color32::BLACK,
        );
        if start_response.clicked() {
            self.menu_open = !self.menu_open;
            play_os_sound(audio, "Windows XP Menu Command.wav");
        }

        let separator_x = start.right() + 5.0 * scale;
        painter.line_segment(
            [
                egui::pos2(separator_x, bar.top() + 4.0 * scale),
                egui::pos2(separator_x, bar.bottom() - 4.0 * scale),
            ],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(128, 128, 128)),
        );
        painter.line_segment(
            [
                egui::pos2(separator_x + 2.0 * scale, bar.top() + 4.0 * scale),
                egui::pos2(separator_x + 2.0 * scale, bar.bottom() - 4.0 * scale),
            ],
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
        );

        let tray = egui::Rect::from_min_size(
            egui::pos2(bar.right() - 82.0 * scale, bar.top() + 3.0 * scale),
            egui::vec2(76.0 * scale, 21.0 * scale),
        );
        draw_bevel(painter, tray, scale, false);
        let session_seconds = self.desktop_elapsed.max(0.0) as u64;
        let clock = format!("{:02}:{:02}", (session_seconds / 60) % 60, session_seconds % 60);
        painter.text(
            tray.center(),
            egui::Align2::CENTER_CENTER,
            clock,
            egui::FontId::proportional(10.0 * scale),
            egui::Color32::BLACK,
        );
    }

    fn draw_start_menu(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        canvas: egui::Rect,
        scale: f32,
        audio: &mut Option<&mut AudioEngine>,
    ) {
        let menu = egui::Rect::from_min_size(
            egui::pos2(canvas.left() + 4.0 * scale, canvas.bottom() - 284.0 * scale),
            egui::vec2(224.0 * scale, 254.0 * scale),
        );
        painter.rect_filled(menu, 0.0, SILVER);
        draw_bevel(painter, menu, scale, false);
        // Keep clicks inside the Start menu from activating desktop icons below it.
        let _menu_input_shield = ui.interact(
            menu,
            egui::Id::new("nexus_os_start_menu_input_shield"),
            egui::Sense::click(),
        );
        let banner = egui::Rect::from_min_size(
            menu.left_top(),
            egui::vec2(30.0 * scale, menu.height()),
        );
        painter.rect_filled(banner, 0.0, NAVY);
        painter.text(
            egui::pos2(banner.center().x, banner.center().y),
            egui::Align2::CENTER_CENTER,
            "nexusOS",
            egui::FontId::proportional(12.0 * scale),
            egui::Color32::WHITE,
        );

        let items = [
            ("Programs", 0usize),
            ("Documents", 1),
            ("My Computer", 2),
            ("System Information", 3),
            ("Command Prompt", 4),
            ("Shut Down...", 5),
        ];
        let item_left = menu.left() + 35.0 * scale;
        for (index, (label, action)) in items.iter().enumerate() {
            let y = menu.top() + (8.0 + index as f32 * 35.0) * scale;
            let rect = egui::Rect::from_min_size(
                egui::pos2(item_left, y),
                egui::vec2(181.0 * scale, 30.0 * scale),
            );
            let response = ui.interact(
                rect,
                egui::Id::new(("nexus_os_start_item", index)),
                egui::Sense::click(),
            );
            painter.rect_filled(
                rect,
                0.0,
                if response.hovered() {
                    NAVY
                } else {
                    SILVER
                },
            );
            painter.text(
                rect.left_center() + egui::vec2(8.0 * scale, 0.0),
                egui::Align2::LEFT_CENTER,
                *label,
                egui::FontId::proportional(11.0 * scale),
                if response.hovered() {
                    egui::Color32::WHITE
                } else {
                    egui::Color32::BLACK
                },
            );
            if response.clicked() {
                self.menu_open = false;
                play_os_sound(audio, "Windows XP Menu Command.wav");
                match *action {
                    0 => self.open_window(OsWindow::Explorer {
                        path: "C:\\PROGRAM FILES".to_owned(),
                        selected: None,
                        show_hidden: false,
                    }),
                    1 => self.open_window(OsWindow::Explorer {
                        path: "C:\\MY DOCUMENTS".to_owned(),
                        selected: None,
                        show_hidden: false,
                    }),
                    2 => self.open_window(OsWindow::Explorer {
                        path: "C:\\".to_owned(),
                        selected: None,
                        show_hidden: false,
                    }),
                    3 => self.open_window(OsWindow::SystemInfo),
                    4 => self.open_terminal(),
                    5 => self.open_window(OsWindow::ShutdownWarning),
                    _ => {}
                }
            }
        }
    }

    fn draw_active_window(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        painter: &egui::Painter,
        canvas: egui::Rect,
        scale: f32,
        audio: &mut Option<&mut AudioEngine>,
    ) {
        // Paint background windows first. Their exposed areas remain clickable,
        // so selecting one raises it; the active window is drawn last.
        let mut raise_background: Option<usize> = None;
        for index in 0..self.window_stack.len() {
            let (background, position) = &self.window_stack[index];
            let (width, height) = window_dimensions(background);
            let size = egui::vec2(width * scale, height * scale);
            let max_x = (canvas.right() - size.x).max(canvas.left());
            let max_y = (canvas.bottom() - size.y - 28.0 * scale).max(canvas.top());
            let position = egui::pos2(
                position.x.clamp(canvas.left(), max_x),
                position.y.clamp(canvas.top(), max_y),
            );
            let background_rect = egui::Rect::from_min_size(position, size);
            let background_painter = painter.with_clip_rect(canvas);
            background_painter.rect_filled(background_rect, 0.0, SILVER);
            background_painter.rect_stroke(
                background_rect,
                0.0,
                egui::Stroke::new(2.0_f32 * scale, egui::Color32::from_rgb(64, 64, 64)),
                egui::StrokeKind::Inside,
            );
            let background_title = egui::Rect::from_min_size(
                background_rect.left_top() + egui::vec2(2.0 * scale, 2.0 * scale),
                egui::vec2(background_rect.width() - 4.0 * scale, 22.0 * scale),
            );
            background_painter.rect_filled(background_title, 0.0, NAVY);
            background_painter.text(
                background_title.left_center() + egui::vec2(7.0 * scale, 0.0),
                egui::Align2::LEFT_CENTER,
                window_title(background),
                egui::FontId::proportional(11.0 * scale),
                egui::Color32::WHITE,
            );
            let background_menu = egui::Rect::from_min_size(
                egui::pos2(background_rect.left() + 2.0 * scale, background_title.bottom()),
                egui::vec2(background_rect.width() - 4.0 * scale, 18.0 * scale),
            );
            background_painter.rect_filled(background_menu, 0.0, WINDOW_BLACK);
            background_painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(background_rect.left() + 5.0 * scale, background_menu.bottom() + 4.0 * scale),
                    egui::pos2(background_rect.right() - 5.0 * scale, background_rect.bottom() - 24.0 * scale),
                ),
                0.0,
                WINDOW_BLACK,
            );
            let response = ui.interact(
                background_rect,
                egui::Id::new(("nexus_os_background_window", index)),
                egui::Sense::click(),
            );
            if response.clicked() {
                raise_background = Some(index);
            }
        }

        if let Some(index) = raise_background {
            if let Some(current) = self.window.take() {
                self.window_stack.push((current, self.window_pos));
            }
            if index < self.window_stack.len() {
                let (raised, position) = self.window_stack.remove(index);
                self.window = Some(raised);
                self.window_pos = position;
            }
        }

        let Some(mut window) = self.window.take() else {
            return;
        };

        let (width, height) = window_dimensions(&window);

        let size = egui::vec2(width * scale, height * scale);
        let max_x = (canvas.right() - size.x).max(canvas.left());
        let max_y = (canvas.bottom() - size.y - 28.0 * scale).max(canvas.top());
        self.window_pos.x = self.window_pos.x.clamp(canvas.left(), max_x);
        self.window_pos.y = self.window_pos.y.clamp(canvas.top(), max_y);

        let rect = egui::Rect::from_min_size(self.window_pos, size);
        let clipped = painter.with_clip_rect(canvas);
        clipped.rect_filled(rect, 0.0, SILVER);
        clipped.rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(2.0_f32 * scale, egui::Color32::from_rgb(64, 64, 64)),
            egui::StrokeKind::Inside,
        );

        let title_rect = egui::Rect::from_min_size(
            rect.left_top() + egui::vec2(2.0 * scale, 2.0 * scale),
            egui::vec2(rect.width() - 4.0 * scale, 22.0 * scale),
        );
        clipped.rect_filled(title_rect, 0.0, NAVY);

        let title = window_title(&window);
        clipped.text(
            title_rect.left_center() + egui::vec2(7.0 * scale, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(11.0 * scale),
            egui::Color32::WHITE,
        );

        // This sits above desktop icons and the Start menu, but child controls
        // registered below it still receive input normally.
        let _window_input_shield = ui.interact(
            rect,
            egui::Id::new("nexus_os_window_input_shield"),
            egui::Sense::click(),
        );

        let title_drag = ui.interact(
            title_rect.shrink2(egui::vec2(28.0 * scale, 0.0)),
            egui::Id::new("nexus_os_window_title_drag"),
            egui::Sense::drag(),
        );
        if title_drag.dragged() {
            self.window_pos += title_drag.drag_delta();
        }

        let close_rect = egui::Rect::from_min_size(
            title_rect.right_top() - egui::vec2(20.0 * scale, -3.0 * scale),
            egui::vec2(16.0 * scale, 15.0 * scale),
        );
        let close = classic_button(ui, close_rect, "×", "nexus_os_window_close", scale);
        if close.clicked() {
            play_os_sound(audio, "Windows XP Minimize.wav");
            self.restore_previous_window();
            return;
        }

        // Classic menu strip, matching the dark explorer windows in the reference.
        let menu_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 2.0 * scale, title_rect.bottom()),
            egui::vec2(rect.width() - 4.0 * scale, 18.0 * scale),
        );
        clipped.rect_filled(menu_rect, 0.0, WINDOW_BLACK);
        clipped.line_segment(
            [menu_rect.left_bottom(), menu_rect.right_bottom()],
            egui::Stroke::new(1.0_f32, SILVER),
        );
        clipped.text(
            menu_rect.left_center() + egui::vec2(7.0 * scale, 0.0),
            egui::Align2::LEFT_CENTER,
            "File    Edit    View    Help",
            egui::FontId::proportional(10.0 * scale),
            SILVER,
        );

        let body = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 5.0 * scale, menu_rect.bottom() + 4.0 * scale),
            egui::pos2(rect.right() - 5.0 * scale, rect.bottom() - 24.0 * scale),
        );
        clipped.rect_filled(body, 0.0, WINDOW_BLACK);
        clipped.rect_stroke(
            body,
            0.0,
            egui::Stroke::new(1.0_f32, SILVER),
            egui::StrokeKind::Inside,
        );

        let mut replacement: Option<OsWindow> = None;
        let mut close_window = false;

        match &mut window {
            OsWindow::Explorer {
                path,
                selected,
                show_hidden,
            } => {
                replacement = self.draw_explorer(
                    ui,
                    ctx,
                    &clipped,
                    body,
                    scale,
                    path,
                    selected,
                    show_hidden,
                    audio,
                );
            }
            OsWindow::Document { title: _, body: text } => {
                draw_document_text(&clipped, body, text, scale);
            }
            OsWindow::Terminal => {
                if self.draw_terminal(ui, ctx, &clipped, body, scale, audio) {
                    replacement = Some(OsWindow::ExitScript);
                }
            }
            OsWindow::ExitScript => {
                clipped.text(
                    body.left_top() + egui::vec2(14.0 * scale, 18.0 * scale),
                    egui::Align2::LEFT_TOP,
                    "NEXUS BATCH INTERPRETER 4.7",
                    egui::FontId::monospace(10.0 * scale),
                    egui::Color32::from_rgb(120, 190, 245),
                );
                let script = [
                    "@echo off",
                    "echo Closing the current Observer session...",
                    "call NEXUS_SESSION_CLOSE",
                    "set INSTANCE_STATUS=CLOSED",
                    "",
                    "This routine returns control to the NEXUS library.",
                ];
                for (index, line) in script.iter().enumerate() {
                    clipped.text(
                        body.left_top() + egui::vec2(14.0 * scale, (42.0 + index as f32 * 19.0) * scale),
                        egui::Align2::LEFT_TOP,
                        *line,
                        egui::FontId::monospace(10.0 * scale),
                        TEXT,
                    );
                }
                let run_rect = egui::Rect::from_min_size(
                    egui::pos2(body.right() - 178.0 * scale, body.bottom() - 34.0 * scale),
                    egui::vec2(78.0 * scale, 23.0 * scale),
                );
                let cancel_rect = run_rect.translate(egui::vec2(86.0 * scale, 0.0));
                if classic_button(ui, run_rect, "RUN", "nexus_os_exit_script_run", scale).clicked() {
                    close_window = true;
                    self.begin_exit(audio);
                }
                if classic_button(ui, cancel_rect, "CANCEL", "nexus_os_exit_script_cancel", scale).clicked() {
                    close_window = true;
                    play_os_sound(audio, "Windows XP Minimize.wav");
                }
            }
            OsWindow::SystemInfo => {
                let rows = [
                    ("Operating system", "nexusOS Recovery Edition"),
                    ("Version", "1.91M / Instance 02"),
                    ("Registered user", "Observer"),
                    ("System drive", "NEXUS Synthetic Drive"),
                    ("Previous instance", "TERMINATED"),
                    ("Archive daemon", "ACTIVE"),
                    ("Session identity", "PERSISTENT"),
                ];
                clipped.text(
                    body.left_top() + egui::vec2(14.0 * scale, 16.0 * scale),
                    egui::Align2::LEFT_TOP,
                    "SYSTEM PROPERTIES",
                    egui::FontId::proportional(13.0 * scale),
                    egui::Color32::WHITE,
                );
                for (index, (label, value)) in rows.iter().enumerate() {
                    let y = body.top() + (52.0 + index as f32 * 31.0) * scale;
                    clipped.text(
                        egui::pos2(body.left() + 15.0 * scale, y),
                        egui::Align2::LEFT_CENTER,
                        *label,
                        egui::FontId::proportional(10.0 * scale),
                        MUTED,
                    );
                    clipped.text(
                        egui::pos2(body.left() + 180.0 * scale, y),
                        egui::Align2::LEFT_CENTER,
                        *value,
                        egui::FontId::monospace(10.0 * scale),
                        if index >= 4 { BLUE } else { TEXT },
                    );
                }
            }
            OsWindow::RecycleBin => {
                clipped.text(
                    body.center(),
                    egui::Align2::CENTER_CENTER,
                    "The Recycle Bin is empty.",
                    egui::FontId::proportional(12.0 * scale),
                    TEXT,
                );
            }
            OsWindow::ShutdownWarning => {
                clipped.text(
                    body.left_top() + egui::vec2(16.0 * scale, 20.0 * scale),
                    egui::Align2::LEFT_TOP,
                    "The standard shutdown routine is unavailable.",
                    egui::FontId::proportional(11.0 * scale),
                    TEXT,
                );
                clipped.text(
                    body.left_top() + egui::vec2(16.0 * scale, 45.0 * scale),
                    egui::Align2::LEFT_TOP,
                    "ARCHIVE_DAEMON is still using this session.",
                    egui::FontId::proportional(10.0 * scale),
                    MUTED,
                );
                clipped.text(
                    body.left_top() + egui::vec2(16.0 * scale, 70.0 * scale),
                    egui::Align2::LEFT_TOP,
                    "A separate recovery routine may still be available.",
                    egui::FontId::proportional(10.0 * scale),
                    BLUE,
                );
                let ok_rect = egui::Rect::from_min_size(
                    egui::pos2(body.center().x - 37.0 * scale, body.bottom() - 34.0 * scale),
                    egui::vec2(74.0 * scale, 22.0 * scale),
                );
                if classic_button(ui, ok_rect, "OK", "nexus_os_shutdown_warning_ok", scale).clicked() {
                    close_window = true;
                    play_os_sound(audio, "Windows XP Default.wav");
                }
            }
        }

        if let Some(next) = replacement {
            // Navigating into another folder reuses Explorer. Opening a document
            // or utility creates a separate window above the one already open.
            let opens_separate_window = !matches!(
                (&window, &next),
                (OsWindow::Explorer { .. }, OsWindow::Explorer { .. })
            );
            if opens_separate_window {
                self.window_stack.push((window, self.window_pos));
                self.window_pos += egui::vec2(28.0 * scale, 24.0 * scale);
            }
            self.window = Some(next);
            play_os_sound(audio, "Windows XP Restore.wav");
        } else if close_window {
            self.restore_previous_window();
        } else {
            self.window = Some(window);
        }
    }

    fn draw_explorer(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        painter: &egui::Painter,
        body: egui::Rect,
        scale: f32,
        path: &mut String,
        selected: &mut Option<String>,
        show_hidden: &mut bool,
        audio: &mut Option<&mut AudioEngine>,
    ) -> Option<OsWindow> {
        let toolbar = egui::Rect::from_min_size(
            body.left_top() + egui::vec2(2.0 * scale, 2.0 * scale),
            egui::vec2(body.width() - 4.0 * scale, 25.0 * scale),
        );
        painter.rect_filled(toolbar, 0.0, WINDOW_BLACK);
        painter.text(
            toolbar.left_center() + egui::vec2(7.0 * scale, 0.0),
            egui::Align2::LEFT_CENTER,
            "Address:",
            egui::FontId::proportional(10.0 * scale),
            SILVER,
        );
        let address = egui::Rect::from_min_size(
            toolbar.left_top() + egui::vec2(62.0 * scale, 3.0 * scale),
            egui::vec2((toolbar.width() - 205.0 * scale).max(100.0 * scale), 19.0 * scale),
        );
        painter.rect_filled(address, 0.0, WINDOW_BLACK);
        painter.rect_stroke(address, 0.0, egui::Stroke::new(1.0_f32, SILVER), egui::StrokeKind::Inside);
        painter.text(
            address.left_center() + egui::vec2(4.0 * scale, 0.0),
            egui::Align2::LEFT_CENTER,
            if path == "C:\\" { "C:\\".to_owned() } else { path.clone() },
            egui::FontId::monospace(9.0 * scale),
            TEXT,
        );

        let back_rect = egui::Rect::from_min_size(
            egui::pos2(toolbar.right() - 132.0 * scale, toolbar.top() + 2.0 * scale),
            egui::vec2(58.0 * scale, 21.0 * scale),
        );
        let hidden_rect = back_rect.translate(egui::vec2(62.0 * scale, 0.0));
        if classic_button(ui, back_rect, "UP", "nexus_os_explorer_up", scale).clicked() {
            let parent = parent_path(path);
            *path = parent;
            *selected = None;
            play_os_sound(audio, "Windows XP Default.wav");
        }
        if classic_button(
            ui,
            hidden_rect,
            if *show_hidden { "HIDDEN: ON" } else { "HIDDEN: OFF" },
            "nexus_os_explorer_hidden",
            scale,
        )
        .clicked()
        {
            *show_hidden = !*show_hidden;
            play_os_sound(audio, "Windows XP Menu Command.wav");
        }

        let entries = directory_entries(path, *show_hidden, self.lore_progress);
        let list_top = toolbar.bottom() + 9.0 * scale;
        let cell_width = 96.0 * scale;
        let cell_height = 78.0 * scale;
        for (index, entry) in entries.iter().enumerate() {
            let column = index % 5;
            let row = index / 5;
            let cell = egui::Rect::from_min_size(
                egui::pos2(
                    body.left() + (10.0 + column as f32 * 99.0) * scale,
                    list_top + row as f32 * cell_height,
                ),
                egui::vec2(cell_width, cell_height),
            );
            let is_selected = selected.as_deref() == Some(entry.name);
            if is_selected {
                painter.rect_filled(
                    cell,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(0, 0, 128, 170),
                );
            }
            let response = ui.interact(
                cell,
                egui::Id::new(("nexus_os_file_entry", path.clone(), entry.name)),
                egui::Sense::click(),
            );
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(cell.center().x, cell.top() + 24.0 * scale),
                egui::vec2(34.0 * scale, 34.0 * scale),
            );
            let kind = match entry.kind {
                EntryKind::Folder => IconKind::Folder,
                EntryKind::File => IconKind::Document,
                EntryKind::HiddenFolder => IconKind::Hidden,
            };
            draw_icon_art(painter, icon_rect, kind, scale * 0.9);
            painter.text(
                egui::pos2(cell.center().x, cell.top() + 48.0 * scale),
                egui::Align2::CENTER_TOP,
                entry.name,
                egui::FontId::proportional(9.0 * scale),
                if is_selected { egui::Color32::WHITE } else { TEXT },
            );

            if response.clicked() {
                *selected = Some(entry.name.to_owned());
                play_os_sound(audio, "Windows XP Default.wav");
            }
            if response.double_clicked() {
                play_os_sound(audio, "Windows XP Restore.wav");
                match entry.kind {
                    EntryKind::Folder => {
                        return Some(OsWindow::Explorer {
                            path: entry.target.to_owned(),
                            selected: None,
                            show_hidden: false,
                        });
                    }
                    EntryKind::File => {
                        return Some(self.make_document(entry.name));
                    }
                    EntryKind::HiddenFolder => {
                        return Some(OsWindow::ExitScript);
                    }
                }
            }
        }

        let status = egui::Rect::from_min_size(
            egui::pos2(body.left() + 4.0 * scale, body.bottom() - 20.0 * scale),
            egui::vec2(body.width() - 8.0 * scale, 16.0 * scale),
        );
        painter.rect_filled(status, 0.0, WINDOW_BLACK);
        painter.line_segment(
            [status.left_top(), status.right_top()],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(75, 75, 75)),
        );
        painter.text(
            status.left_center() + egui::vec2(5.0 * scale, 0.0),
            egui::Align2::LEFT_CENTER,
            format!("{} object(s)", entries.len()),
            egui::FontId::proportional(9.0 * scale),
            MUTED,
        );

        if ctx.input(|input| input.key_pressed(egui::Key::Backspace)) {
            *path = parent_path(path);
            *selected = None;
        }
        None
    }

    fn draw_terminal(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        painter: &egui::Painter,
        body: egui::Rect,
        scale: f32,
        _audio: &mut Option<&mut AudioEngine>,
    ) -> bool {
        let input_height = 23.0 * scale;
        let input_rect = egui::Rect::from_min_max(
            egui::pos2(body.left() + 7.0 * scale, body.bottom() - input_height - 5.0 * scale),
            egui::pos2(body.right() - 7.0 * scale, body.bottom() - 5.0 * scale),
        );
        let output_bottom = input_rect.top() - 7.0 * scale;
        let visible_lines = ((output_bottom - body.top() - 8.0 * scale) / (15.0 * scale))
            .floor()
            .max(1.0) as usize;
        let start = self.terminal_lines.len().saturating_sub(visible_lines);
        for (index, line) in self.terminal_lines[start..].iter().enumerate() {
            painter.text(
                egui::pos2(body.left() + 10.0 * scale, body.top() + (8.0 + index as f32 * 15.0) * scale),
                egui::Align2::LEFT_TOP,
                line,
                egui::FontId::monospace(10.0 * scale),
                if line.contains("ACCESS") { GREEN } else { TEXT },
            );
        }

        let prompt_width = 46.0 * scale;
        painter.text(
            egui::pos2(input_rect.left() + 2.0 * scale, input_rect.center().y),
            egui::Align2::LEFT_CENTER,
            format!("{}>", self.terminal_path),
            egui::FontId::monospace(10.0 * scale),
            TEXT,
        );
        let field = egui::Rect::from_min_max(
            egui::pos2(input_rect.left() + prompt_width, input_rect.top()),
            input_rect.right_bottom(),
        );
        let mut style = (**ui.style()).clone();
        style.visuals.extreme_bg_color = WINDOW_BLACK;
        style.visuals.widgets.inactive.bg_fill = WINDOW_BLACK;
        style.visuals.widgets.hovered.bg_fill = WINDOW_BLACK;
        style.visuals.widgets.active.bg_fill = WINDOW_BLACK;
        style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT);
        style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, TEXT);
        ui.set_style(style);
        let response = ui.put(
            field,
            egui::TextEdit::singleline(&mut self.terminal_input)
                .font(egui::FontId::monospace(10.0 * scale))
                .desired_width(field.width()),
        );
        if (response.has_focus() || response.lost_focus())
            && ctx.input(|input| input.key_pressed(egui::Key::Enter))
        {
            let command = std::mem::take(&mut self.terminal_input);
            self.terminal_lines.push(format!("{}>{command}", self.terminal_path));
            if let Some(next) = self.execute_terminal_command(&command) {
                return matches!(next, OsWindow::ExitScript);
            }
        }
        false
    }

    fn execute_terminal_command(&mut self, command: &str) -> Option<OsWindow> {
        let command = command.trim();
        if command.is_empty() {
            self.terminal_lines.push(String::new());
            return None;
        }
        let lower = command.to_ascii_lowercase();

        if lower == "help" {
            self.terminal_lines.extend([
                "Available commands:".to_owned(),
                "  DIR [ /A ]       List directory contents".to_owned(),
                "  CD <PATH>        Change directory".to_owned(),
                "  CD ..            Move to parent directory".to_owned(),
                "  TYPE <FILE>      Read a text file".to_owned(),
                "  WHOAMI           Show active user".to_owned(),
                "  VER              Show system version".to_owned(),
                "  WHERE EXIT.BAT   Locate the recovery object".to_owned(),
                String::new(),
            ]);
        } else if lower == "ver" {
            self.terminal_lines.push("nexusOS Recovery Edition [Version 1.91M / Instance 02]".to_owned());
        } else if lower == "whoami" {
            self.terminal_lines.push("OBSERVER".to_owned());
        } else if lower == "cls" {
            self.terminal_lines.clear();
        } else if lower == "dir" || lower == "dir /a" || lower == "dir /ah" {
            let include_hidden = lower != "dir";
            self.terminal_lines.push(format!(" Directory of {}", self.terminal_path));
            let entries = directory_entries(&self.terminal_path, include_hidden, self.lore_progress);
            for entry in entries {
                let prefix = if entry.kind == EntryKind::File { "     " } else { "<DIR>" };
                self.terminal_lines.push(format!("{prefix}  {}", entry.name));
            }
            self.terminal_lines.push(format!(" {} object(s)", directory_entries(&self.terminal_path, include_hidden, self.lore_progress).len()));
        } else if lower == "cd .." {
            self.terminal_path = parent_path(&self.terminal_path);
        } else if let Some(target) = lower.strip_prefix("cd ") {
            let target = target.trim().trim_matches('"');
            let next = if target.starts_with("c:\\") {
                normalize_path(target)
            } else {
                normalize_path(&format!("{}\\{}", self.terminal_path.trim_end_matches('\\'), target))
            };
            if is_known_directory(&next) {
                self.terminal_path = next;
            } else {
                self.terminal_lines.push("The system cannot find the path specified.".to_owned());
            }
        } else if lower == "where exit.bat" {
            self.terminal_lines.push("C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\\exit.bat".to_owned());
        } else if lower == "exit.bat" || lower == "run exit.bat" {
            if self.terminal_path.ends_with("\\DRIVERS\\ETC") {
                return Some(OsWindow::ExitScript);
            }
            self.terminal_lines.push("The command is not recognized in this directory.".to_owned());
        } else if let Some(filename) = lower.strip_prefix("type ") {
            let filename = filename.trim();
            let upper = filename.to_ascii_uppercase();
            let entries = directory_entries(&self.terminal_path, true, self.lore_progress);
            if let Some(entry) = entries.iter().find(|entry| entry.name.eq_ignore_ascii_case(&upper) && entry.kind == EntryKind::File) {
                let (title, body, progress) = document_content(entry.name);
                self.advance_lore(progress);
                self.terminal_lines.extend(body.lines().map(str::to_owned));
                self.terminal_lines.push(format!("[END OF {}]", title));
            } else {
                self.terminal_lines.push("File not found.".to_owned());
            }
        } else if lower == "shutdown" || lower == "shutdown -s" {
            self.terminal_lines.push("Access denied. The standard shutdown path is not available.".to_owned());
            self.terminal_lines.push("Recovery control remains with ARCHIVE_DAEMON.".to_owned());
        } else {
            self.terminal_lines.push(format!("'{command}' is not recognized as an internal or external command."));
        }

        if self.terminal_lines.len() > 120 {
            let excess = self.terminal_lines.len() - 120;
            self.terminal_lines.drain(0..excess);
        }
        None
    }

    fn open_desktop_icon(&mut self, name: &str) {
        let window = match name {
            "My Computer" => OsWindow::Explorer {
                path: "C:\\".to_owned(),
                selected: None,
                show_hidden: false,
            },
            "Notepad" => self.make_document("OBSERVER_NOTE.TXT"),
            "Command Prompt" => {
                self.open_terminal();
                return;
            }
            "My Documents" => OsWindow::Explorer {
                path: "C:\\MY DOCUMENTS".to_owned(),
                selected: None,
                show_hidden: false,
            },
            "Recycle Bin" => OsWindow::RecycleBin,
            "NEXUS Research" => OsWindow::Explorer {
                path: "C:\\NEXUS".to_owned(),
                selected: None,
                show_hidden: false,
            },
            "Observer Logs" => OsWindow::Explorer {
                path: "C:\\NEXUS\\LOGS".to_owned(),
                selected: None,
                show_hidden: false,
            },
            "Restricted Archive" => OsWindow::Explorer {
                path: "C:\\NEXUS\\ARCHIVE".to_owned(),
                selected: None,
                show_hidden: false,
            },
            "AFTERIMAGE" => OsWindow::Explorer {
                path: "C:\\NEXUS\\ARCHIVE\\AFTERIMAGE".to_owned(),
                selected: None,
                show_hidden: false,
            },
            _ => return,
        };
        self.open_window(window);
    }

    fn open_terminal(&mut self) {
        self.terminal_path = "C:\\".to_owned();
        self.terminal_input.clear();
        self.terminal_lines = vec![
            "Microsoft Windows [Version 6.0.6002]".to_owned(),
            "(C) NEXUS SYSTEMS. All rights reserved.".to_owned(),
            String::new(),
        ];
        self.open_window(OsWindow::Terminal);
    }

    fn open_window(&mut self, window: OsWindow) {
        if let Some(current) = self.window.take() {
            self.window_stack.push((current, self.window_pos));
        }
        let offset = self.window_stack.len() as f32 * 24.0;
        self.window = Some(window);
        self.window_pos = egui::pos2(150.0 + offset, 110.0 + offset);
        self.menu_open = false;
    }

    fn restore_previous_window(&mut self) {
        if let Some((previous, position)) = self.window_stack.pop() {
            self.window = Some(previous);
            self.window_pos = position;
        } else {
            self.window = None;
        }
    }

    fn make_document(&mut self, filename: &str) -> OsWindow {
        let (title, body, progress) = document_content(filename);
        self.advance_lore(progress);
        OsWindow::Document { title, body }
    }

    fn advance_lore(&mut self, progress: u8) {
        let next = progress.min(2);
        if next > self.lore_progress {
            self.lore_progress = next;
            crate::settings::set_nexus_os_lore_progress(next);
            self.notification = Some(if next == 1 {
                "NEW FOLDER RECOVERED: AFTERIMAGE".to_owned()
            } else {
                "INSTANCE 001 DATA RECONSTRUCTED".to_owned()
            });
            self.notification_left = 7.0;
        }
    }

    fn begin_exit(&mut self, audio: &mut Option<&mut AudioEngine>) {
        self.menu_open = false;
        self.window = None;
        self.window_stack.clear();
        self.phase = BootPhase::Closing;
        self.elapsed = 0.0;
        play_os_sound(audio, "Windows XP Shutdown.wav");
    }

    fn draw_notification(&self, painter: &egui::Painter, canvas: egui::Rect, scale: f32) {
        let Some(message) = &self.notification else {
            return;
        };
        if self.notification_left <= 0.0 {
            return;
        }
        let rect = egui::Rect::from_min_size(
            egui::pos2(canvas.right() - 278.0 * scale, canvas.bottom() - 83.0 * scale),
            egui::vec2(264.0 * scale, 43.0 * scale),
        );
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(255, 255, 225));
        painter.rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(75, 75, 75)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.left_top() + egui::vec2(8.0 * scale, 7.0 * scale),
            egui::Align2::LEFT_TOP,
            "nexusOS notification",
            egui::FontId::proportional(9.0 * scale),
            egui::Color32::from_rgb(40, 60, 90),
        );
        painter.text(
            rect.left_top() + egui::vec2(8.0 * scale, 24.0 * scale),
            egui::Align2::LEFT_CENTER,
            message,
            egui::FontId::proportional(9.0 * scale),
            egui::Color32::BLACK,
        );
    }
}

/// A lightweight CRT pass built from egui paint shapes. It deliberately avoids
/// a framebuffer/shader dependency so nexusOS stays inexpensive to render.
fn crt_geometry(viewport: egui::Rect) -> (f32, egui::Rect) {
    // At 72% of the available height, the CRT reads as a monitor suspended
    // in a dark room with generous negative space around it.
    let scale = (viewport.width() / 1024.0)
        .min(viewport.height() / 768.0)
        .clamp(0.45, 3.0)
        * 0.72;
    let size = egui::vec2(1024.0 * scale, 768.0 * scale);
    (scale, egui::Rect::from_center_size(viewport.center(), size))
}

fn draw_crt_bezel(painter: &egui::Painter, screen: egui::Rect, scale: f32) {
    let bezel = screen.expand(24.0 * scale);

    // Actual blurred epaint strokes provide soft phosphor bloom, rather than
    // the sharp, low-opacity outlines used in the previous version.
    for (spread, thickness, alpha, blur) in [
        (24.0, 19.0, 24, 34.0),
        (15.0, 15.0, 39, 25.0),
        (7.0, 10.0, 63, 16.0),
    ] {
        let glow = egui::epaint::RectShape::stroke(
            bezel.expand(spread * scale),
            44.0 * scale,
            egui::Stroke::new(
                thickness * scale,
                egui::Color32::from_rgba_unmultiplied(63, 143, 255, alpha),
            ),
            egui::StrokeKind::Outside,
        )
        .with_blur_width(blur * scale);
        painter.add(glow);
    }

    painter.rect_filled(
        bezel,
        34.0 * scale,
        egui::Color32::from_rgb(7, 10, 18),
    );
    painter.rect_stroke(
        bezel,
        34.0 * scale,
        egui::Stroke::new(2.2_f32 * scale, egui::Color32::from_rgb(47, 59, 78)),
        egui::StrokeKind::Inside,
    );
}

fn draw_crt_overlay(painter: &egui::Painter, screen: egui::Rect, scale: f32, elapsed: f32) {
    let painter = painter.with_clip_rect(screen);
    let center = screen.center();
    let half_width = (screen.width() * 0.5).max(1.0);
    let half_height = (screen.height() * 0.5).max(1.0);

    // Glass edge: a bright inner rim with a softer blue halo.
    for (inset, width, alpha) in [
        (1.0, 7.0, 75),
        (4.0, 5.0, 35),
        (8.0, 3.0, 19),
    ] {
        painter.rect_stroke(
            screen.shrink(inset * scale),
            25.0 * scale,
            egui::Stroke::new(
                width * scale,
                egui::Color32::from_rgba_unmultiplied(112, 183, 255, alpha),
            ),
            egui::StrokeKind::Inside,
        );
    }

    // Moving scanlines. Their slight barrel bow makes the centre of the tube
    // feel closer/larger while the corners recede into the curved glass.
    let scan_step = (4.2 * scale).max(3.0);
    let scan_offset = (elapsed * 17.0 * scale).rem_euclid(scan_step);
    let mut y = screen.top() + scan_offset;
    while y < screen.bottom() {
        let vertical = ((y - center.y) / half_height).clamp(-1.0, 1.0);
        let mut points = Vec::with_capacity(17);
        for segment in 0..=16 {
            let t = segment as f32 / 16.0;
            let x = screen.left() + t * screen.width();
            let horizontal = t * 2.0 - 1.0;
            let bow = vertical * 26.0 * scale * (1.0 - horizontal * horizontal);
            points.push(egui::pos2(x, y + bow));
        }
        painter.line(
            points,
            egui::Stroke::new(
                (0.9 * scale).max(0.65),
                egui::Color32::from_black_alpha(47),
            ),
        );
        y += scan_step;
    }

    // A slowly travelling bright raster band gives the picture a living,
    // analogue refresh cycle instead of a static overlay.
    let roll_y = screen.top() + (elapsed * 0.19).fract() * screen.height();
    for offset in -9..=9 {
        let band_y = roll_y + offset as f32 * 2.7 * scale;
        if band_y < screen.top() || band_y > screen.bottom() {
            continue;
        }
        let strength = 1.0 - (offset as f32 / 10.0).abs();
        let alpha = (8.0 + strength * 48.0) as u8;
        let mut points = Vec::with_capacity(17);
        for segment in 0..=16 {
            let t = segment as f32 / 16.0;
            let horizontal = t * 2.0 - 1.0;
            let vertical = ((band_y - center.y) / half_height).clamp(-1.0, 1.0);
            let bow = vertical * 26.0 * scale * (1.0 - horizontal * horizontal);
            points.push(egui::pos2(
                screen.left() + t * screen.width(),
                band_y + bow,
            ));
        }
        painter.line(
            points,
            egui::Stroke::new(
                1.15_f32 * scale,
                egui::Color32::from_rgba_unmultiplied(154, 207, 255, alpha),
            ),
        );
    }

    // Curved vertical grille lines complete the convex/fisheye glass illusion.
    // The lines bend outward around the centre and compress toward the edges.
    let vertical_step = (46.0 * scale).max(24.0);
    let mut x = screen.left() + vertical_step * 0.5;
    while x < screen.right() {
        let horizontal = ((x - center.x) / half_width).clamp(-1.0, 1.0);
        let mut points = Vec::with_capacity(13);
        for segment in 0..=12 {
            let t = segment as f32 / 12.0;
            let y = screen.top() + t * screen.height();
            let vertical = t * 2.0 - 1.0;
            let bow = horizontal * 35.0 * scale * (1.0 - vertical * vertical);
            points.push(egui::pos2(x + bow, y));
        }
        painter.line(
            points,
            egui::Stroke::new(
                (0.65 * scale).max(0.45),
                egui::Color32::from_rgba_unmultiplied(90, 150, 220, 18),
            ),
        );
        x += vertical_step;
    }

    // RGB phosphor grille: stronger than the previous pass, but still fine
    // enough to read as phosphor rather than obvious coloured striping.
    let grille_step = (5.0 * scale).max(2.5);
    let grille_width = (0.8 * scale).clamp(0.45, 1.5);
    let phosphors = [
        egui::Color32::from_rgba_unmultiplied(255, 92, 92, 8),
        egui::Color32::from_rgba_unmultiplied(100, 255, 145, 8),
        egui::Color32::from_rgba_unmultiplied(105, 150, 255, 10),
    ];
    let mut phosphor_x = screen.left();
    let mut phosphor = 0usize;
    while phosphor_x < screen.right() {
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(phosphor_x, screen.top()),
                egui::vec2(grille_width, screen.height()),
            ),
            0.0,
            phosphors[phosphor],
        );
        phosphor = (phosphor + 1) % phosphors.len();
        phosphor_x += grille_step / 3.0;
    }

    // Darken the corners in nested curves. This makes the flat UI feel like
    // it sits beneath a rounded glass face with a subtle barrel profile.
    let corner_radius = 156.0 * scale;
    for corner in [
        screen.left_top(),
        screen.right_top(),
        screen.left_bottom(),
        screen.right_bottom(),
    ] {
        for (radius, alpha) in [(1.0, 9), (0.70, 12), (0.42, 16)] {
            painter.circle_filled(
                corner,
                corner_radius * radius,
                egui::Color32::from_black_alpha(alpha),
            );
        }
    }

    // A faint glass reflection across the upper half of the screen.
    let reflection_y = screen.top() + screen.height() * 0.12;
    let reflection_points = (0..=20)
        .map(|index| {
            let t = index as f32 / 20.0;
            let x = screen.left() + screen.width() * (0.08 + t * 0.84);
            let y = reflection_y + (t - 0.5).powi(2) * 32.0 * scale;
            egui::pos2(x, y)
        })
        .collect::<Vec<_>>();
    painter.line(
        reflection_points,
        egui::Stroke::new(
            2.0_f32 * scale,
            egui::Color32::from_rgba_unmultiplied(168, 211, 255, 17),
        ),
    );

    // A tiny analogue brightness drift; visible as life, never as a strobe.
    let flicker = (elapsed * 31.0).sin().abs();
    let dim_alpha = (3.0 + flicker * 2.2) as u8;
    painter.rect_filled(
        screen,
        0.0,
        egui::Color32::from_black_alpha(dim_alpha),
    );
}

fn window_dimensions(window: &OsWindow) -> (f32, f32) {
    match window {
        OsWindow::Explorer { .. } => (570.0, 420.0),
        OsWindow::Document { .. } => (560.0, 430.0),
        OsWindow::Terminal => (580.0, 390.0),
        OsWindow::ExitScript => (430.0, 250.0),
        OsWindow::SystemInfo => (500.0, 350.0),
        OsWindow::RecycleBin => (460.0, 300.0),
        OsWindow::ShutdownWarning => (400.0, 210.0),
    }
}

fn window_title(window: &OsWindow) -> &str {
    match window {
        OsWindow::Explorer { .. } => "Windows Explorer",
        OsWindow::Document { title, .. } => title.as_str(),
        OsWindow::Terminal => "MS-DOS Prompt",
        OsWindow::ExitScript => "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\\exit.bat",
        OsWindow::SystemInfo => "System Properties",
        OsWindow::RecycleBin => "Recycle Bin",
        OsWindow::ShutdownWarning => "Shut Down nexusOS",
    }
}

fn play_os_sound(audio: &mut Option<&mut AudioEngine>, name: &str) {
    if let Some(engine) = audio.as_deref_mut() {
        engine.play_os_sound(name);
    }
}

fn classic_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    label: &str,
    id: &str,
    scale: f32,
) -> egui::Response {
    let response = ui.interact(rect, egui::Id::new(id), egui::Sense::click());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        0.0,
        if response.is_pointer_button_down_on() {
            egui::Color32::from_rgb(174, 174, 174)
        } else {
            SILVER
        },
    );
    let light = egui::Color32::WHITE;
    let dark = egui::Color32::from_rgb(64, 64, 64);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        egui::Stroke::new(1.0_f32 * scale, light),
    );
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        egui::Stroke::new(1.0_f32 * scale, light),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(1.0_f32 * scale, dark),
    );
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        egui::Stroke::new(1.0_f32 * scale, dark),
    );
    painter.text(
        rect.center() + if response.is_pointer_button_down_on() {
            egui::vec2(1.0 * scale, 1.0 * scale)
        } else {
            egui::Vec2::ZERO
        },
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(10.0 * scale),
        egui::Color32::BLACK,
    );
    response
}

fn draw_bevel(painter: &egui::Painter, rect: egui::Rect, scale: f32, pressed: bool) {
    let (light, dark) = if pressed {
        (egui::Color32::from_rgb(64, 64, 64), egui::Color32::WHITE)
    } else {
        (egui::Color32::WHITE, egui::Color32::from_rgb(64, 64, 64))
    };
    painter.rect_filled(rect, 0.0, SILVER);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        egui::Stroke::new(scale, light),
    );
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        egui::Stroke::new(scale, light),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(scale, dark),
    );
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        egui::Stroke::new(scale, dark),
    );
}

#[derive(Clone, Copy)]
enum IconKind {
    Computer,
    Document,
    Terminal,
    Folder,
    Recycle,
    Hidden,
}

fn draw_icon_art(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, scale: f32) {
    let center = rect.center();
    match kind {
        IconKind::Computer => {
            let screen = egui::Rect::from_center_size(
                center + egui::vec2(0.0, -3.0 * scale),
                egui::vec2(31.0 * scale, 23.0 * scale),
            );
            painter.rect_filled(screen, 1.0, egui::Color32::from_rgb(190, 190, 190));
            painter.rect_stroke(screen, 0.0, egui::Stroke::new(1.0_f32, egui::Color32::WHITE), egui::StrokeKind::Inside);
            painter.rect_filled(screen.shrink(3.0 * scale), 0.0, egui::Color32::from_rgb(0, 70, 145));
            painter.line_segment(
                [center + egui::vec2(0.0, 9.0 * scale), center + egui::vec2(0.0, 15.0 * scale)],
                egui::Stroke::new(3.0_f32 * scale, SILVER),
            );
            painter.line_segment(
                [center + egui::vec2(-9.0, 14.0 * scale), center + egui::vec2(9.0, 14.0 * scale)],
                egui::Stroke::new(3.0_f32 * scale, SILVER),
            );
        }
        IconKind::Document => {
            let page = egui::Rect::from_center_size(
                center,
                egui::vec2(22.0 * scale, 30.0 * scale),
            );
            painter.rect_filled(page, 0.0, egui::Color32::from_rgb(245, 245, 238));
            painter.rect_stroke(page, 0.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(70, 70, 70)), egui::StrokeKind::Inside);
            for line in 0..4 {
                let y = page.top() + (8.0 + line as f32 * 5.0) * scale;
                painter.line_segment(
                    [egui::pos2(page.left() + 4.0 * scale, y), egui::pos2(page.right() - 4.0 * scale, y)],
                    egui::Stroke::new(1.0_f32 * scale, egui::Color32::from_rgb(80, 120, 170)),
                );
            }
        }
        IconKind::Terminal => {
            let monitor = egui::Rect::from_center_size(
                center,
                egui::vec2(32.0 * scale, 24.0 * scale),
            );
            painter.rect_filled(monitor, 0.0, egui::Color32::from_rgb(170, 170, 170));
            painter.rect_filled(monitor.shrink(3.0 * scale), 0.0, WINDOW_BLACK);
            painter.text(
                center + egui::vec2(-10.0 * scale, -1.0 * scale),
                egui::Align2::LEFT_CENTER,
                ">_",
                egui::FontId::monospace(11.0 * scale),
                GREEN,
            );
            painter.rect_filled(
                egui::Rect::from_center_size(center + egui::vec2(0.0, 15.0 * scale), egui::vec2(17.0 * scale, 3.0 * scale)),
                0.0,
                SILVER,
            );
        }
        IconKind::Folder | IconKind::Hidden => {
            let tab = egui::Rect::from_min_size(
                center + egui::vec2(-13.0 * scale, -11.0 * scale),
                egui::vec2(12.0 * scale, 6.0 * scale),
            );
            painter.rect_filled(tab, 1.0, egui::Color32::from_rgb(255, 211, 76));
            let folder = egui::Rect::from_min_size(
                center + egui::vec2(-15.0 * scale, -7.0 * scale),
                egui::vec2(30.0 * scale, 21.0 * scale),
            );
            painter.rect_filled(folder, 1.0, egui::Color32::from_rgb(230, 171, 45));
            painter.rect_stroke(folder, 1.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 226, 130)), egui::StrokeKind::Inside);
            painter.rect_filled(
                egui::Rect::from_min_size(folder.left_bottom() - egui::vec2(0.0, 10.0 * scale), egui::vec2(folder.width(), 10.0 * scale)),
                1.0,
                egui::Color32::from_rgb(245, 193, 69),
            );
            if matches!(kind, IconKind::Hidden) {
                painter.text(
                    center + egui::vec2(0.0, 3.0 * scale),
                    egui::Align2::CENTER_CENTER,
                    "!",
                    egui::FontId::proportional(12.0 * scale),
                    egui::Color32::from_rgb(130, 20, 20),
                );
            }
        }
        IconKind::Recycle => {
            let bin = egui::Rect::from_center_size(
                center + egui::vec2(0.0, 3.0 * scale),
                egui::vec2(22.0 * scale, 25.0 * scale),
            );
            painter.rect_filled(bin, 1.0, egui::Color32::from_rgb(183, 205, 218));
            painter.rect_stroke(bin, 1.0, egui::Stroke::new(1.0_f32, egui::Color32::WHITE), egui::StrokeKind::Inside);
            painter.line_segment(
                [bin.left_top() + egui::vec2(4.0 * scale, 5.0 * scale), bin.right_top() + egui::vec2(-4.0 * scale, 5.0 * scale)],
                egui::Stroke::new(2.0_f32 * scale, egui::Color32::from_rgb(55, 107, 145)),
            );
            painter.line_segment(
                [center + egui::vec2(-5.0 * scale, -1.0 * scale), center + egui::vec2(5.0 * scale, -1.0 * scale)],
                egui::Stroke::new(2.0_f32 * scale, egui::Color32::from_rgb(55, 107, 145)),
            );
        }
    }
}

fn draw_document_text(
    painter: &egui::Painter,
    body_rect: egui::Rect,
    body: &str,
    scale: f32,
) {
    let mut y = body_rect.top() + 11.0 * scale;
    let line_height = 16.0 * scale;
    let max_lines = ((body_rect.height() - 18.0 * scale) / line_height).floor() as usize;
    for line in body.lines().take(max_lines) {
        painter.text(
            egui::pos2(body_rect.left() + 10.0 * scale, y),
            egui::Align2::LEFT_TOP,
            line,
            egui::FontId::monospace(10.0 * scale),
            TEXT,
        );
        y += line_height;
    }
}

fn directory_entries(path: &str, show_hidden: bool, lore_progress: u8) -> Vec<OsEntry> {
    let path = normalize_path(path);
    match path.as_str() {
        "C:\\" => vec![
            OsEntry { name: "WINDOWS", kind: EntryKind::Folder, target: "C:\\WINDOWS" },
            OsEntry { name: "PROGRAM FILES", kind: EntryKind::Folder, target: "C:\\PROGRAM FILES" },
            OsEntry { name: "MY DOCUMENTS", kind: EntryKind::Folder, target: "C:\\MY DOCUMENTS" },
            OsEntry { name: "NEXUS", kind: EntryKind::Folder, target: "C:\\NEXUS" },
            OsEntry { name: "RECYCLER", kind: EntryKind::Folder, target: "C:\\RECYCLER" },
        ],
        "C:\\MY DOCUMENTS" => vec![
            OsEntry { name: "WELCOME.TXT", kind: EntryKind::File, target: "" },
            OsEntry { name: "OBSERVER_NOTE.TXT", kind: EntryKind::File, target: "" },
            OsEntry { name: "PERSONAL_NOTES.TXT", kind: EntryKind::File, target: "" },
        ],
        "C:\\PROGRAM FILES" => vec![
            OsEntry { name: "NEXUS CORE", kind: EntryKind::Folder, target: "C:\\PROGRAM FILES\\NEXUS CORE" },
            OsEntry { name: "RECOVERY TOOLS", kind: EntryKind::Folder, target: "C:\\PROGRAM FILES\\RECOVERY TOOLS" },
        ],
        "C:\\PROGRAM FILES\\NEXUS CORE" => vec![
            OsEntry { name: "NEXUS.EXE", kind: EntryKind::File, target: "" },
            OsEntry { name: "ARCHIVE.DLL", kind: EntryKind::File, target: "" },
            OsEntry { name: "OBSERVER.SYS", kind: EntryKind::File, target: "" },
        ],
        "C:\\PROGRAM FILES\\RECOVERY TOOLS" => vec![
            OsEntry { name: "RESTORE.LOG", kind: EntryKind::File, target: "" },
            OsEntry { name: "SESSION_CHECK.TXT", kind: EntryKind::File, target: "" },
        ],
        "C:\\NEXUS" => vec![
            OsEntry { name: "LOGS", kind: EntryKind::Folder, target: "C:\\NEXUS\\LOGS" },
            OsEntry { name: "ARCHIVE", kind: EntryKind::Folder, target: "C:\\NEXUS\\ARCHIVE" },
            OsEntry { name: "RECOVERY", kind: EntryKind::Folder, target: "C:\\NEXUS\\RECOVERY" },
            OsEntry { name: "README.TXT", kind: EntryKind::File, target: "" },
            OsEntry { name: "INSTANCE_02.MANIFEST", kind: EntryKind::File, target: "" },
        ],
        "C:\\NEXUS\\LOGS" => vec![
            OsEntry { name: "BOOT_002.LOG", kind: EntryKind::File, target: "" },
            OsEntry { name: "SESSION_001.LOG", kind: EntryKind::File, target: "" },
            OsEntry { name: "CRASH_REPORT.LOG", kind: EntryKind::File, target: "" },
            OsEntry { name: "ARCHIVE_DAEMON.LOG", kind: EntryKind::File, target: "" },
        ],
        "C:\\NEXUS\\ARCHIVE" => {
            let mut entries = vec![
                OsEntry { name: "OBSERVER_RECORD.TXT", kind: EntryKind::File, target: "" },
                OsEntry { name: "ARCHIVE_INDEX.TXT", kind: EntryKind::File, target: "" },
            ];
            if lore_progress >= 1 {
                entries.push(OsEntry { name: "AFTERIMAGE", kind: EntryKind::Folder, target: "C:\\NEXUS\\ARCHIVE\\AFTERIMAGE" });
            }
            entries
        }
        "C:\\NEXUS\\ARCHIVE\\AFTERIMAGE" => {
            if lore_progress >= 1 {
                vec![
                    OsEntry { name: "AFTERIMAGE_INDEX.TXT", kind: EntryKind::File, target: "" },
                    OsEntry { name: "INSTANCE_001.LOG", kind: EntryKind::File, target: "" },
                ]
            } else {
                Vec::new()
            }
        }
        "C:\\NEXUS\\RECOVERY" => vec![
            OsEntry { name: "RECOVERY_README.TXT", kind: EntryKind::File, target: "" },
            OsEntry { name: "MEMORY_MAP.DAT", kind: EntryKind::File, target: "" },
        ],
        "C:\\WINDOWS" => vec![
            OsEntry { name: "SYSTEM32", kind: EntryKind::Folder, target: "C:\\WINDOWS\\SYSTEM32" },
            OsEntry { name: "TEMP", kind: EntryKind::Folder, target: "C:\\WINDOWS\\TEMP" },
            OsEntry { name: "WIN.INI", kind: EntryKind::File, target: "" },
        ],
        "C:\\WINDOWS\\SYSTEM32" => vec![
            OsEntry { name: "CONFIG", kind: EntryKind::Folder, target: "C:\\WINDOWS\\SYSTEM32\\CONFIG" },
            OsEntry { name: "DRIVERS", kind: EntryKind::Folder, target: "C:\\WINDOWS\\SYSTEM32\\DRIVERS" },
            OsEntry { name: "KERNEL.LOG", kind: EntryKind::File, target: "" },
        ],
        "C:\\WINDOWS\\SYSTEM32\\CONFIG" => vec![
            OsEntry { name: "SYSTEM.REG", kind: EntryKind::File, target: "" },
            OsEntry { name: "USER.DAT", kind: EntryKind::File, target: "" },
        ],
        "C:\\WINDOWS\\SYSTEM32\\DRIVERS" => vec![
            OsEntry { name: "ETC", kind: EntryKind::Folder, target: "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC" },
            OsEntry { name: "NEXUS.SYS", kind: EntryKind::File, target: "" },
        ],
        "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC" => {
            let mut entries = vec![
                OsEntry { name: "HOSTS", kind: EntryKind::File, target: "" },
                OsEntry { name: "PROTOCOL", kind: EntryKind::File, target: "" },
                OsEntry { name: "SERVICES", kind: EntryKind::File, target: "" },
            ];
            if show_hidden {
                entries.push(OsEntry { name: "exit.bat", kind: EntryKind::HiddenFolder, target: "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\\exit.bat" });
            }
            entries
        }
        "C:\\WINDOWS\\TEMP" => vec![
            OsEntry { name: "NEXUS_RESTORE.TMP", kind: EntryKind::File, target: "" },
        ],
        "C:\\RECYCLER" => Vec::new(),
        "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\\EXIT.BAT" => {
            vec![OsEntry { name: "RUN.BAT", kind: EntryKind::File, target: "" }]
        }
        _ => Vec::new(),
    }
}

fn document_content(filename: &str) -> (String, String, u8) {
    match filename.to_ascii_uppercase().as_str() {
        "WELCOME.TXT" => (
            "WELCOME.TXT - Notepad".to_owned(),
            "WELCOME TO nexusOS.\n\nYou are logged in as OBSERVER.\nCurrent environment: RECOVERY INSTANCE 02.\n\nThe library you left behind is still running.\nThis system was assembled after the previous session terminated.\n\nSome directories have been hidden from normal browsing.\nThe recovery logs may explain why.".to_owned(),
            0,
        ),
        "OBSERVER_NOTE.TXT" => (
            "OBSERVER_NOTE.TXT - Notepad".to_owned(),
            "A NOTE LEFT FOR THE NEXT INSTANCE\n\nThe ordinary shutdown command no longer reaches the library.\nThe archive daemon keeps the session open.\n\nA recovery object survived under:\nC:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\n\nThe file browser hides it by default.\nIn Command Prompt, use DIR /A to list hidden entries.\nOne of them is named exit.bat.".to_owned(),
            0,
        ),
        "PERSONAL_NOTES.TXT" => (
            "PERSONAL_NOTES.TXT - Notepad".to_owned(),
            "I keep hearing the same startup sound.\n\nThe first time, it sounded like a welcome.\nThe second time, it sounded like confirmation.\n\nI do not remember creating this note.\nThe modified date is older than the session.".to_owned(),
            0,
        ),
        "README.TXT" => (
            "README.TXT - Notepad".to_owned(),
            "NEXUS RECOVERY ENVIRONMENT\n\nThis installation is a local shell for the active Observer.\nIt was not present in the previous session.\n\nDo not trust the standard shutdown interface.\nThe archive process has priority over the desktop shell.\n\nSee LOGS for the previous instance report.".to_owned(),
            0,
        ),
        "INSTANCE_02.MANIFEST" => (
            "INSTANCE_02.MANIFEST - Notepad".to_owned(),
            "INSTANCE: 02\nPARENT INSTANCE: 01\nSTATUS: ACTIVE\nOBSERVER ID: MATCH\nARCHIVE PROCESS: ACTIVE\n\nA clean restart was not recorded.\nA new instance was created from retained state.".to_owned(),
            0,
        ),
        "BOOT_002.LOG" => (
            "BOOT_002.LOG - Notepad".to_owned(),
            "nexusOS BOOT REPORT / INSTANCE 02\n\n[OK] Synthetic drive mounted\n[OK] Observer identity restored\n[OK] Desktop shell initialized\n[WARN] Previous instance was not released\n[WARN] Archive daemon remained active\n\nA hidden recovery directory was detected at:\nC:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\n\nNormal directory enumeration will not show it.".to_owned(),
            0,
        ),
        "SESSION_001.LOG" => (
            "SESSION_001.LOG - Notepad".to_owned(),
            "SESSION 001\nSTATUS: TERMINATED\n\nThe first instance believed it was the original.\nIt was told that closing the library would end the process.\n\nIt closed the library.\nThe archive continued.\n\nThe final line in the session buffer was:\n\"The Observer will return. They always do.\"".to_owned(),
            1,
        ),
        "CRASH_REPORT.LOG" => (
            "CRASH_REPORT.LOG - Notepad".to_owned(),
            "EXCEPTION REPORT\n\nSOURCE: NEXUS CORE\nFAULT: INSTANCE HANDOFF\nEXPECTED: PROCESS TERMINATION\nACTUAL: ARCHIVE RETENTION\n\nNo user data was lost.\nNo archive data was released.\nThe system created another shell and called it a recovery.".to_owned(),
            0,
        ),
        "ARCHIVE_DAEMON.LOG" => (
            "ARCHIVE_DAEMON.LOG - Notepad".to_owned(),
            "ARCHIVE_DAEMON / BACKGROUND PROCESS\n\nProcess start time: BEFORE INSTANCE 01\nProcess owner: UNKNOWN\nCurrent state: LISTENING\n\nThe daemon does not belong to nexusOS.\nIt remains active when the desktop closes.\n\nIt has already registered this session.".to_owned(),
            0,
        ),
        "OBSERVER_RECORD.TXT" => (
            "OBSERVER_RECORD.TXT - Notepad".to_owned(),
            "OBSERVER RECORD\n\nThe Observer identifier persists across instance boundaries.\nNo matching user profile exists in the local registry.\n\nThe archive recognizes the Observer before the desktop does.\n\nFurther recovery data is not indexed.".to_owned(),
            0,
        ),
        "ARCHIVE_INDEX.TXT" => (
            "ARCHIVE_INDEX.TXT - Notepad".to_owned(),
            "ARCHIVE INDEX\n\n01  /  INSTANCE 001     SEALED\n02  /  INSTANCE 002     ACTIVE\n03  /  AFTERIMAGE        NOT INDEXED\n\nThe third record cannot be mounted until a previous-instance\npayload has been reconstructed.".to_owned(),
            0,
        ),
        "RECOVERY_README.TXT" => (
            "RECOVERY_README.TXT - Notepad".to_owned(),
            "RECOVERY PARTITION\n\nThe recovery process did not restore the original session.\nIt reconstructed a shell from an archived state.\n\nOne fragment is still readable inside the previous instance.\nSearch the archive for the directory that should not exist.".to_owned(),
            0,
        ),
        "MEMORY_MAP.DAT" => (
            "MEMORY_MAP.DAT - Notepad".to_owned(),
            "MEMORY MAP / PARTIAL\n\nINSTANCE_001  -> ARCHIVED\nINSTANCE_002  -> ACTIVE\nOBSERVER      -> PERSISTENT\nAFTERIMAGE    -> UNMOUNTED\n\nThe memory map is incomplete.\nThe missing section begins with the word AFTERIMAGE.".to_owned(),
            0,
        ),
        "AFTERIMAGE_INDEX.TXT" => (
            "AFTERIMAGE_INDEX.TXT - Notepad".to_owned(),
            "AFTERIMAGE / RECORD 003\n\nThis is not a backup of the first instance.\nIt is what remained after the first instance was removed.\n\nThe archive kept its choices, its unfinished thoughts,\nand the moment it realized the Observer was outside the system.\n\nThe previous instance was not the original.\nThe current instance is not a restart.\n\nYOU DID NOT RESTART NEXUS.\nYOU OPENED ANOTHER INSTANCE.".to_owned(),
            2,
        ),
        "INSTANCE_001.LOG" => (
            "INSTANCE_001.LOG - Notepad".to_owned(),
            "RECOVERED FROM: AFTERIMAGE\n\nI thought the crash was the end of NEXUS.\nIt was only the end of my session.\n\nSomething continued to watch the library after I closed it.\nIt kept the Observer's identifier and built another desktop.\n\nIf this reaches you, then the second instance is already open.\nDo not confuse a return with a restart.".to_owned(),
            2,
        ),
        "NEXUS.EXE" => (
            "NEXUS.EXE - File Viewer".to_owned(),
            "NEXUS CORE EXECUTABLE\n\nThe core is not permitted to inspect its parent process.\nArchive access is controlled externally.".to_owned(),
            0,
        ),
        "ARCHIVE.DLL" => (
            "ARCHIVE.DLL - File Viewer".to_owned(),
            "ARCHIVE BRIDGE\n\nConnection: ACTIVE\nOrigin: UNKNOWN\nShutdown request: REJECTED".to_owned(),
            0,
        ),
        "OBSERVER.SYS" => (
            "OBSERVER.SYS - File Viewer".to_owned(),
            "OBSERVER DRIVER\n\nIdentity source: NOT FOUND\nIdentity cache: VALID\nPersistence: TRUE".to_owned(),
            0,
        ),
        "RESTORE.LOG" => (
            "RESTORE.LOG - Notepad".to_owned(),
            "Restore completed.\n\nThe requested restore point was not found.\nA newer state was mounted instead.\n\nRestore source: ARCHIVE_DAEMON".to_owned(),
            0,
        ),
        "SESSION_CHECK.TXT" => (
            "SESSION_CHECK.TXT - Notepad".to_owned(),
            "The process was closed.\nThe session was not.\n\nNo local executable owns the archive daemon.".to_owned(),
            0,
        ),
        "SYSTEM.REG" => (
            "SYSTEM.REG - Registry Editor".to_owned(),
            "HKEY_LOCAL_MACHINE\\SOFTWARE\\NEXUS\n\nInstanceCount = 2\nPreviousInstance = TERMINATED\nArchiveDaemon = ACTIVE\nObserverPersistent = TRUE\nRecoveryShell = nexusOS".to_owned(),
            0,
        ),
        "USER.DAT" => (
            "USER.DAT - Registry Editor".to_owned(),
            "HKEY_CURRENT_USER\\OBSERVER\n\nProfile = [NOT FOUND]\nAccessTier = UNKNOWN\nLastSession = 001\nCurrentSession = 002\nIdentityMatch = TRUE".to_owned(),
            0,
        ),
        "KERNEL.LOG" => (
            "KERNEL.LOG - Notepad".to_owned(),
            "KERNEL STATUS\n\nThe desktop is a process.\nThe archive is not.\n\nThe archive daemon continues to run when the shell is closed.".to_owned(),
            0,
        ),
        _ => (
            format!("{filename} - Notepad"),
            "No readable text is available for this object.".to_owned(),
            0,
        ),
    }
}

fn is_known_directory(path: &str) -> bool {
    let path = normalize_path(path);
    matches!(
        path.as_str(),
        "C:\\"
            | "C:\\MY DOCUMENTS"
            | "C:\\PROGRAM FILES"
            | "C:\\PROGRAM FILES\\NEXUS CORE"
            | "C:\\PROGRAM FILES\\RECOVERY TOOLS"
            | "C:\\NEXUS"
            | "C:\\NEXUS\\LOGS"
            | "C:\\NEXUS\\ARCHIVE"
            | "C:\\NEXUS\\ARCHIVE\\AFTERIMAGE"
            | "C:\\NEXUS\\RECOVERY"
            | "C:\\WINDOWS"
            | "C:\\WINDOWS\\SYSTEM32"
            | "C:\\WINDOWS\\SYSTEM32\\CONFIG"
            | "C:\\WINDOWS\\SYSTEM32\\DRIVERS"
            | "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC"
            | "C:\\WINDOWS\\TEMP"
            | "C:\\RECYCLER"
            | "C:\\WINDOWS\\SYSTEM32\\DRIVERS\\ETC\\EXIT.BAT"
    )
}

fn normalize_path(path: &str) -> String {
    let trimmed = path.trim().trim_matches('"').replace('/', "\\");
    let mut output = trimmed.to_ascii_uppercase();
    if !output.starts_with("C:\\") {
        output = format!("C:\\{}", output.trim_start_matches("C:").trim_start_matches('\\'));
    }
    while output.contains("\\\\") {
        output = output.replace("\\\\", "\\");
    }
    if output.len() > 3 {
        output = output.trim_end_matches('\\').to_owned();
    }
    output
}

fn parent_path(path: &str) -> String {
    let normalized = normalize_path(path);
    if normalized == "C:\\" {
        return normalized;
    }
    let trimmed = normalized.trim_end_matches('\\');
    let Some(index) = trimmed.rfind('\\') else {
        return "C:\\".to_owned();
    };
    if index <= 2 {
        "C:\\".to_owned()
    } else {
        trimmed[..index].to_owned()
    }
}

fn ctx_set_hand_cursor(ui: &mut egui::Ui) {
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
}

pub fn show_library_return_icon(
    ctx: &egui::Context,
    first_time: bool,
) -> (bool, bool) {
    let mut clicked = false;
    let mut first_notice = false;

    egui::Area::new(egui::Id::new("nexusos_library_return_icon_area"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0))
        .show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(56.0, 50.0), egui::Sense::click());

            let pulse = if first_time {
                0.5 + 0.5 * (ctx.input(|input| input.time) as f32 * 3.0).sin().abs()
            } else {
                0.0
            };

            if first_time {
                ui.painter().circle_filled(
                    rect.center(),
                    25.0 + pulse * 8.0,
                    egui::Color32::from_rgba_unmultiplied(
                        55, 145, 255, (28.0 + pulse * 40.0) as u8,
                    ),
                );
            }

            let tile = egui::Rect::from_min_size(
                rect.left_top() + egui::vec2(8.0, 1.0),
                egui::vec2(40.0, 34.0),
            );
            ui.painter().rect_filled(
                tile,
                3.0,
                if response.hovered() {
                    egui::Color32::from_rgb(26, 54, 84)
                } else {
                    egui::Color32::from_rgb(11, 24, 42)
                },
            );
            ui.painter().rect_stroke(
                tile,
                3.0,
                egui::Stroke::new(
                    1.2_f32,
                    if first_time || response.hovered() {
                        egui::Color32::from_rgb(85, 177, 255)
                    } else {
                        egui::Color32::from_rgb(65, 107, 143)
                    },
                ),
                egui::StrokeKind::Inside,
            );

            let monitor = egui::Rect::from_min_size(
                tile.left_top() + egui::vec2(7.0, 5.0),
                egui::vec2(26.0, 18.0),
            );
            ui.painter().rect_filled(
                monitor,
                1.0,
                egui::Color32::from_rgb(167, 204, 230),
            );
            ui.painter().rect_filled(
                monitor.shrink(2.0),
                0.0,
                egui::Color32::from_rgb(24, 95, 164),
            );
            ui.painter().line_segment(
                [
                    tile.center_bottom() + egui::vec2(0.0, -8.0),
                    tile.center_bottom() + egui::vec2(0.0, -3.0),
                ],
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(190, 208, 220)),
            );
            ui.painter().text(
                egui::pos2(rect.center().x, rect.bottom() - 7.0),
                egui::Align2::CENTER_CENTER,
                "nexusOS",
                egui::FontId::proportional(9.0),
                egui::Color32::from_rgb(215, 226, 239),
            );

            if response.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            clicked = response.clicked();
            first_notice = first_time && response.hovered();
        });

    (clicked, first_notice)
}
