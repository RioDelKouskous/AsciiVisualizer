//! Borderless window support for NEXUS.
//!
//! The windowing backend (winit/eframe) remains responsible for changing
//! decorations, maximizing, minimizing, fullscreen and the native resize loop.
//! We deliberately do not patch GWL_STYLE directly: changing winit's window
//! styles behind its back can break hit-testing and window-state commands.
//!
//! On Windows, SetWindowRgn is used only for the rounded outline. Resizing is
//! initiated through egui's BeginResize viewport command on invisible edge
//! handles, while dragging uses StartDrag.

use eframe::egui;

#[derive(Default)]
pub struct BorderlessWindow {
    last_decorations_hidden: Option<bool>,
    #[cfg(target_os = "windows")]
    last_region_size: Option<(i32, i32)>,
    #[cfg(target_os = "windows")]
    region_applied: bool,
}

impl BorderlessWindow {
    /// Synchronize native decorations with the setting.
    ///
    /// `hide_decorations` controls the title bar. `round_corners` should be
    /// false while maximized/fullscreen so there are no gaps at the monitor
    /// edges.
    pub fn sync(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        hide_decorations: bool,
        round_corners: bool,
    ) {
        if self.last_decorations_hidden != Some(hide_decorations) {
            // Let eframe/winit update the native window itself. This keeps its
            // internal state in sync, unlike manually changing GWL_STYLE.
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!hide_decorations));
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
            self.last_decorations_hidden = Some(hide_decorations);
        }

        #[cfg(target_os = "windows")]
        self.sync_windows_region(ctx, frame, round_corners);

        #[cfg(not(target_os = "windows"))]
        let _ = (frame, round_corners);
    }

    #[cfg(target_os = "windows")]
    fn sync_windows_region(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        round_corners: bool,
    ) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::ffi::c_void;
        use std::ptr;

        #[repr(C)]
        struct WinRect {
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
        }

        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetWindowRect(hwnd: *mut c_void, rect: *mut WinRect) -> i32;
            fn SetWindowRgn(hwnd: *mut c_void, region: *mut c_void, redraw: i32) -> i32;
        }

        #[link(name = "gdi32")]
        unsafe extern "system" {
            fn CreateRoundRectRgn(
                left: i32,
                top: i32,
                right: i32,
                bottom: i32,
                ellipse_width: i32,
                ellipse_height: i32,
            ) -> *mut c_void;
            fn DeleteObject(object: *mut c_void) -> i32;
        }

        let Ok(window_handle) = frame.window_handle() else {
            return;
        };
        let hwnd = match window_handle.as_raw() {
            RawWindowHandle::Win32(handle) => handle.hwnd.get() as *mut c_void,
            _ => return,
        };

        let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
        let should_round = round_corners && !maximized;

        if !should_round {
            if self.region_applied {
                // A NULL region restores the normal rectangular window.
                unsafe {
                    SetWindowRgn(hwnd, ptr::null_mut(), 1);
                }
                self.region_applied = false;
                self.last_region_size = None;
            }
            return;
        }

        let mut rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
            return;
        }

        let width = (rect.right - rect.left).max(1);
        let height = (rect.bottom - rect.top).max(1);
        let size = (width, height);
        if self.region_applied && self.last_region_size == Some(size) {
            return;
        }

        // The radius is specified in physical pixels, so keep its apparent
        // size consistent on high-DPI displays.
        let scale = ctx.pixels_per_point().max(1.0);
        let radius = (12.0 * scale).round().clamp(8.0, 40.0) as i32;
        let region = unsafe {
            CreateRoundRectRgn(
                0,
                0,
                width + 1,
                height + 1,
                radius * 2,
                radius * 2,
            )
        };
        if region.is_null() {
            return;
        }

        // SetWindowRgn takes ownership of `region` only on success.
        let result = unsafe { SetWindowRgn(hwnd, region, 1) };
        if result != 0 {
            self.region_applied = true;
            self.last_region_size = Some(size);
        } else {
            unsafe {
                DeleteObject(region);
            }
        }
    }
}

/// Draw the app-owned title strip when borderless mode is active.
pub fn show_titlebar(ui: &mut egui::Ui, ctx: &egui::Context) {
    let width = ui.available_width().max(1.0);
    let (bar_rect, _) = ui.allocate_exact_size(
        egui::vec2(width, 34.0),
        egui::Sense::hover(),
    );

    let painter = ui.painter();
    painter.rect_filled(
        bar_rect,
        8.0,
        egui::Color32::from_rgb(5, 8, 14),
    );
    painter.line_segment(
        [bar_rect.left_bottom(), bar_rect.right_bottom()],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(24, 54, 69)),
    );

    painter.circle_filled(
        bar_rect.left_center() + egui::vec2(15.0, 0.0),
        3.0,
        egui::Color32::from_rgb(88, 218, 241),
    );
    painter.text(
        bar_rect.left_center() + egui::vec2(25.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "NEXUS",
        egui::FontId::monospace(9.0),
        egui::Color32::from_rgb(181, 220, 232),
    );
    painter.text(
        bar_rect.left_center() + egui::vec2(78.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "BORDERLESS MODE",
        egui::FontId::monospace(6.5),
        egui::Color32::from_rgb(75, 111, 129),
    );

    // Reserve the right side for the window controls.
    let controls_width = 108.0_f32;
    let drag_rect = egui::Rect::from_min_max(
        bar_rect.min,
        egui::pos2(
            (bar_rect.right() - controls_width).max(bar_rect.left()),
            bar_rect.bottom(),
        ),
    );
    let drag_response = ui.interact(
        drag_rect,
        egui::Id::new("nexus_borderless_title_drag"),
        egui::Sense::drag(),
    );
    if drag_response.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag_response.double_clicked_by(egui::PointerButton::Primary) {
        let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
    if drag_response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::Grab);
    }

    let button_width = 34.0_f32;
    let button_height = 26.0_f32;
    let button_y = bar_rect.center().y;
    let close_rect = egui::Rect::from_center_size(
        egui::pos2(bar_rect.right() - button_width * 0.5 - 2.0, button_y),
        egui::vec2(button_width, button_height),
    );
    let maximize_rect = close_rect.translate(egui::vec2(-button_width, 0.0));
    let minimize_rect = maximize_rect.translate(egui::vec2(-button_width, 0.0));

    let minimize = ui.interact(
        minimize_rect,
        egui::Id::new("nexus_borderless_minimize"),
        egui::Sense::click(),
    );
    let maximize = ui.interact(
        maximize_rect,
        egui::Id::new("nexus_borderless_maximize"),
        egui::Sense::click(),
    );
    let close = ui.interact(
        close_rect,
        egui::Id::new("nexus_borderless_close"),
        egui::Sense::click(),
    );

    for (rect, response, is_close) in [
        (minimize_rect, &minimize, false),
        (maximize_rect, &maximize, false),
        (close_rect, &close, true),
    ] {
        let fill = if is_close && response.hovered() {
            egui::Color32::from_rgb(126, 48, 57)
        } else if response.hovered() {
            egui::Color32::from_rgb(22, 53, 68)
        } else {
            egui::Color32::TRANSPARENT
        };
        painter.rect_filled(rect, 6.0, fill);
    }

    let icon_color = egui::Color32::from_rgb(165, 194, 207);
    painter.line_segment(
        [
            minimize_rect.center() + egui::vec2(-5.0, 3.0),
            minimize_rect.center() + egui::vec2(5.0, 3.0),
        ],
        egui::Stroke::new(1.4_f32, icon_color),
    );

    let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
    if maximized {
        let front = egui::Rect::from_center_size(
            maximize_rect.center() + egui::vec2(-1.5, 1.5),
            egui::vec2(9.0, 8.0),
        );
        painter.rect_stroke(
            front,
            1.0,
            egui::Stroke::new(1.2_f32, icon_color),
            egui::StrokeKind::Outside,
        );
        painter.line_segment(
            [
                front.left_top() + egui::vec2(2.0, -2.0),
                front.right_top() + egui::vec2(2.0, -2.0),
            ],
            egui::Stroke::new(1.0_f32, icon_color),
        );
    } else {
        painter.rect_stroke(
            egui::Rect::from_center_size(maximize_rect.center(), egui::vec2(10.0, 9.0)),
            1.0,
            egui::Stroke::new(1.2_f32, icon_color),
            egui::StrokeKind::Outside,
        );
    }

    let close_center = close_rect.center();
    let close_color = if close.hovered() {
        egui::Color32::WHITE
    } else {
        icon_color
    };
    painter.line_segment(
        [
            close_center + egui::vec2(-4.2, -4.2),
            close_center + egui::vec2(4.2, 4.2),
        ],
        egui::Stroke::new(1.4_f32, close_color),
    );
    painter.line_segment(
        [
            close_center + egui::vec2(4.2, -4.2),
            close_center + egui::vec2(-4.2, 4.2),
        ],
        egui::Stroke::new(1.4_f32, close_color),
    );

    if minimize.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
    if maximize.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
    if close.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// Add invisible resize hit zones around the outside of the client area.
/// The backend owns the actual resize operation, so native fullscreen and
/// maximize continue to work even though the title bar is hidden.
pub fn show_resize_handles(ctx: &egui::Context) {
    let screen = ctx.content_rect();
    if screen.width() < 120.0 || screen.height() < 120.0 {
        return;
    }

    let edge = 7.0_f32;
    let corner = 24.0_f32;
    let left = screen.left();
    let right = screen.right();
    let top = screen.top();
    let bottom = screen.bottom();

    let handles = [
        (
            "north",
            egui::Rect::from_min_max(
                egui::pos2(left + corner, top),
                egui::pos2(right - corner, top + edge),
            ),
            egui::ResizeDirection::North,
            egui::CursorIcon::ResizeVertical,
        ),
        (
            "south",
            egui::Rect::from_min_max(
                egui::pos2(left + corner, bottom - edge),
                egui::pos2(right - corner, bottom),
            ),
            egui::ResizeDirection::South,
            egui::CursorIcon::ResizeVertical,
        ),
        (
            "west",
            egui::Rect::from_min_max(
                egui::pos2(left, top + corner),
                egui::pos2(left + edge, bottom - corner),
            ),
            egui::ResizeDirection::West,
            egui::CursorIcon::ResizeHorizontal,
        ),
        (
            "east",
            egui::Rect::from_min_max(
                egui::pos2(right - edge, top + corner),
                egui::pos2(right, bottom - corner),
            ),
            egui::ResizeDirection::East,
            egui::CursorIcon::ResizeHorizontal,
        ),
        (
            "north_west",
            egui::Rect::from_min_size(screen.min, egui::vec2(corner, corner)),
            egui::ResizeDirection::NorthWest,
            egui::CursorIcon::ResizeNwSe,
        ),
        (
            "north_east",
            egui::Rect::from_min_size(
                egui::pos2(right - corner, top),
                egui::vec2(corner, corner),
            ),
            egui::ResizeDirection::NorthEast,
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            "south_west",
            egui::Rect::from_min_size(
                egui::pos2(left, bottom - corner),
                egui::vec2(corner, corner),
            ),
            egui::ResizeDirection::SouthWest,
            egui::CursorIcon::ResizeNeSw,
        ),
        (
            "south_east",
            egui::Rect::from_min_size(
                egui::pos2(right - corner, bottom - corner),
                egui::vec2(corner, corner),
            ),
            egui::ResizeDirection::SouthEast,
            egui::CursorIcon::ResizeNwSe,
        ),
    ];

    for (name, rect, direction, cursor) in handles {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            continue;
        }

        let response = egui::Area::new(egui::Id::new(("nexus_borderless_resize", name)))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(rect.size(), egui::Sense::drag());
                response
            })
            .inner;

        if response.hovered() {
            ctx.set_cursor_icon(cursor);
        }
        if response.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
        }
    }
}
