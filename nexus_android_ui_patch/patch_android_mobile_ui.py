from __future__ import annotations

from pathlib import Path
import re
import shutil
import sys

ROOT = Path.cwd()
FILES = [
    ROOT / "src" / "settings.rs",
    ROOT / "src" / "app" / "mod.rs",
    ROOT / "src" / "app" / "menu.rs",
    ROOT / "manifest.yaml",
]


def require_file(path: Path) -> str:
    if not path.is_file():
        raise RuntimeError(f"Missing required file: {path.relative_to(ROOT)}")
    return path.read_text(encoding="utf-8")


def replace_once(text: str, old: str, new: str, label: str) -> str:
    count = text.count(old)
    if count != 1:
        raise RuntimeError(
            f"Expected exactly one occurrence of {label}, found {count}. "
            "No project files have been changed."
        )
    return text.replace(old, new, 1)


def patch_settings(text: str) -> str:
    if "pub ui_scale: f32" in text:
        print("- src/settings.rs: UI scale already present; skipping")
        return text

    text = replace_once(
        text,
        "pub struct Settings {\n    pub volume: f32,",
        "pub struct Settings {\n    pub volume: f32,\n    pub ui_scale: f32,",
        "Settings.ui_scale field",
    )
    text = replace_once(
        text,
        "            volume: 0.65,",
        "            volume: 0.65,\n            ui_scale: if cfg!(target_os = \"android\") { 0.82 } else { 1.0 },",
        "default UI scale",
    )
    text = replace_once(
        text,
        '            "volume" => {\n                if let Ok(volume) = value.parse::<f32>() {\n                    if volume.is_finite() {\n                        settings.volume = volume.clamp(0.0, 1.0);\n                    }\n                }\n            }',
        '            "ui_scale" => {\n                if let Ok(scale) = value.parse::<f32>() {\n                    if scale.is_finite() {\n                        settings.ui_scale = scale.clamp(0.70, 1.15);\n                    }\n                }\n            }\n            "volume" => {\n                if let Ok(volume) = value.parse::<f32>() {\n                    if volume.is_finite() {\n                        settings.volume = volume.clamp(0.0, 1.0);\n                    }\n                }\n            }',
        "UI scale settings parser",
    )
    text = replace_once(
        text,
        '            "volume"\n                | "sfx_enabled"',
        '            "volume"\n                | "ui_scale"\n                | "sfx_enabled"',
        "legacy settings-file recognition for UI scale",
    )
    text = replace_once(
        text,
        '        "volume={:.4}\\nsfx_enabled={}\\ndefault_muffled={}\\nalways_on_top={}\\nborderless={}\\ndiscord_rpc_enabled={}\\nboosted_spawns_enabled={}\\nstarfall_secret_message_enabled={}\\nmatrix_hack_unlocked={}\\nmatrix_hack_seen={}\\narchive_origin_knowledge_unlocked={}\\narchive_cityfall_record_unlocked={}\\narchive_hollow_record_unlocked={}\\narchive_interruption_record_unlocked={}\\narchive_singularity_record_unlocked={}\\n",\n        settings.volume.clamp(0.0, 1.0),',
        '        "volume={:.4}\\nui_scale={:.3}\\nsfx_enabled={}\\ndefault_muffled={}\\nalways_on_top={}\\nborderless={}\\ndiscord_rpc_enabled={}\\nboosted_spawns_enabled={}\\nstarfall_secret_message_enabled={}\\nmatrix_hack_unlocked={}\\nmatrix_hack_seen={}\\narchive_origin_knowledge_unlocked={}\\narchive_cityfall_record_unlocked={}\\narchive_hollow_record_unlocked={}\\narchive_interruption_record_unlocked={}\\narchive_singularity_record_unlocked={}\\n",\n        settings.volume.clamp(0.0, 1.0),\n        settings.ui_scale.clamp(0.70, 1.15),',
        "UI scale persistence",
    )
    return text


def patch_app(text: str) -> str:
    if "ui_scale: f32" in text and "ctx.set_zoom_factor(self.ui_scale" in text:
        print("- src/app/mod.rs: UI scale integration already present; skipping")
        return text

    text = replace_once(
        text,
        "    fullscreen: bool,\n\n    always_on_top: bool,",
        "    fullscreen: bool,\n    ui_scale: f32,\n\n    always_on_top: bool,",
        "Visualizer.ui_scale field",
    )
    text = replace_once(
        text,
        "            fullscreen: false,\n\n            always_on_top: saved_settings.always_on_top,",
        "            fullscreen: false,\n            ui_scale: saved_settings.ui_scale,\n\n            always_on_top: saved_settings.always_on_top,",
        "Visualizer UI scale initialization",
    )
    text = replace_once(
        text,
        "    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {\n        // Emergency toggle:",
        "    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {\n        ctx.set_zoom_factor(self.ui_scale.clamp(0.70, 1.15));\n\n        // Emergency toggle:",
        "apply persisted UI scale each frame",
    )
    text = replace_once(
        text,
        "                        if let Some(action) = menu::show(\n                            ui,\n                            self.audio.as_mut(),",
        "                        if let Some(action) = menu::show(\n                            ui,\n                            self.audio.as_mut(),\n                            &mut self.ui_scale,",
        "pass UI scale to library settings",
    )
    text = replace_once(
        text,
        '                ui.add_space(32.0);',
        '                ui.add_space(24.0);',
        "Android top safe-area padding",
    )
    text = replace_once(
        text,
        "                let content_size = ui.available_size();",
        "                #[cfg(target_os = \"android\")]\n                let content_size = egui::vec2(\n                    ui.available_width(),\n                    (ui.available_height() - 60.0).max(0.0),\n                );\n                #[cfg(not(target_os = \"android\"))]\n                let content_size = ui.available_size();",
        "Android bottom navigation safe-area padding",
    )
    return text


def patch_menu(text: str) -> str:
    if "fn detect_library_swipe" in text and "ui_scale: &mut f32" in text:
        print("- src/app/menu.rs: mobile UI changes already present; skipping")
        return text

    text = replace_once(
        text,
        "    mut audio: Option<&mut AudioEngine>,\n    always_on_top: &mut bool,",
        "    mut audio: Option<&mut AudioEngine>,\n    ui_scale: &mut f32,\n    always_on_top: &mut bool,",
        "menu UI scale parameter",
    )
    text = replace_once(
        text,
        "    let screen = ui.max_rect();\n    paint_background(ui, screen, time);",
        "    let screen = ui.max_rect();\n    #[cfg(target_os = \"android\")]\n    let swipe_direction = detect_library_swipe(&ctx, screen);\n    #[cfg(not(target_os = \"android\"))]\n    let swipe_direction: Option<f32> = None;\n    paint_background(ui, screen, time);",
        "Android swipe gesture detection call",
    )
    text = replace_once(
        text,
        "            let columns = if ui.available_width() >= 650.0 { 2 } else { 1 };\n            let viewport_height = screen.height();\n            let compact_layout = viewport_height < 1120.0;\n            let very_compact_layout = viewport_height < 780.0;",
        "            let columns = if ui.available_width() >= 650.0 { 2 } else { 1 };\n            let viewport_height = screen.height();\n            let is_android = cfg!(target_os = \"android\");\n            let compact_layout = is_android || viewport_height < 1120.0;\n            let very_compact_layout = is_android || viewport_height < 780.0;",
        "Android compact layout detection",
    )
    text = replace_once(
        text,
        "            let card_height = if very_compact_layout {\n                112.0_f32\n            } else if compact_layout {\n                124.0_f32\n            } else {\n                CARD_HEIGHT\n            };\n            let card_gap = if compact_layout { 10.0_f32 } else { CARD_GAP };",
        "            let card_height = if very_compact_layout {\n                if is_android { 104.0_f32 } else { 112.0_f32 }\n            } else if compact_layout {\n                124.0_f32\n            } else {\n                CARD_HEIGHT\n            };\n            let card_gap = if is_android { 8.0_f32 } else if compact_layout { 10.0_f32 } else { CARD_GAP };",
        "Android card dimensions",
    )
    text = replace_once(
        text,
        "            let available_width = ui.available_width();\n            let card_width = ((available_width.min(770.0)\n                - (columns - 1) as f32 * card_gap)\n                / columns as f32)\n                .clamp(240.0, 360.0);",
        "            let available_width = ui.available_width();\n            let card_width = if is_android {\n                ((available_width.min(900.0)\n                    - (columns - 1) as f32 * card_gap)\n                    / columns as f32)\n                    .clamp(180.0, 440.0)\n            } else {\n                ((available_width.min(770.0)\n                    - (columns - 1) as f32 * card_gap)\n                    / columns as f32)\n                    .clamp(240.0, 360.0)\n            };",
        "Android responsive card width",
    )
    text = replace_once(
        text,
        "                    transition_state = Some((\n                        start_time,\n                        direction,\n                        target_page,\n                        page_switched,\n                    ));\n                    ui.ctx().request_repaint();\n                }\n            }\n\n            let start = current_page * page_size;",
        "                    transition_state = Some((\n                        start_time,\n                        direction,\n                        target_page,\n                        page_switched,\n                    ));\n                    ui.ctx().request_repaint();\n                }\n            }\n\n            // Horizontal touch swipes mirror the arrow controls. A left swipe\n            // advances; a right swipe goes back. Arrows remain available.\n            if !page_is_animating {\n                if let Some(direction) = swipe_direction.filter(|_| page_count > 1) {\n                    let target = if direction > 0.0 {\n                        if current_page + 1 >= page_count { 0 } else { current_page + 1 }\n                    } else if current_page == 0 {\n                        page_count - 1\n                    } else {\n                        current_page - 1\n                    };\n                    requested_page = Some((target, direction));\n                    selected = None; // A swipe must never activate the card underneath it.\n                }\n            }\n\n            let start = current_page * page_size;",
        "page swipe navigation",
    )
    text = replace_once(
        text,
        "        let popup_width = 318.0_f32;\n        let has_key_reward = crate::settings::load().has_redeemed_code(\"8192KEY\");\n        let popup_height = if has_key_reward { 420.0_f32 } else { 246.0_f32 };",
        "        let popup_width = if cfg!(target_os = \"android\") {\n            (screen.width() - 24.0).clamp(220.0, 360.0)\n        } else {\n            318.0_f32\n        };\n        let has_key_reward = crate::settings::load().has_redeemed_code(\"8192KEY\");\n        let popup_height = if cfg!(target_os = \"android\") {\n            if has_key_reward { 500.0_f32 } else { 322.0_f32 }\n        } else if has_key_reward {\n            420.0_f32\n        } else {\n            246.0_f32\n        };",
        "mobile settings panel dimensions",
    )
    text = replace_once(
        text,
        "                        ui.add_space(10.0);\n                        if borderless_toggle_row(ui, *borderless) {",
        "                        let mut saved_settings = crate::settings::load();\n                        #[cfg(target_os = \"android\")]\n                        {\n                            ui.add_space(6.0);\n                            ui.label(\n                                egui::RichText::new(\"INTERFACE SCALE\")\n                                    .size(7.5)\n                                    .strong()\n                                    .color(MUTED),\n                            );\n                            let mut scale_reset = false;\n                            ui.horizontal(|ui| {\n                                ui.label(\n                                    egui::RichText::new(format!(\"{:.0}%\", *ui_scale * 100.0))\n                                        .size(9.0)\n                                        .strong()\n                                        .color(TEXT),\n                                );\n                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {\n                                    if ui.small_button(\"RESET\").clicked() {\n                                        *ui_scale = 0.82;\n                                        scale_reset = true;\n                                    }\n                                });\n                            });\n                            let scale_response = ui.add(\n                                egui::Slider::new(ui_scale, 0.70..=1.15)\n                                    .step_by(0.05)\n                                    .show_value(false),\n                            );\n                            if scale_response.changed() || scale_reset {\n                                *ui_scale = (*ui_scale).clamp(0.70, 1.15);\n                                saved_settings.ui_scale = *ui_scale;\n                                crate::settings::save(saved_settings.clone());\n                                ctx.set_zoom_factor(*ui_scale);\n                            }\n                            ui.label(\n                                egui::RichText::new(\"Changes apply immediately.\")\n                                    .size(6.5)\n                                    .color(MUTED),\n                            );\n                        }\n\n                        ui.add_space(10.0);\n                        if borderless_toggle_row(ui, *borderless) {",
        "Android display-scale control",
    )
    text = replace_once(
        text,
        "                        let saved_settings = crate::settings::load();\n                        if saved_settings.has_redeemed_code(\"8192KEY\") {",
        "                        if saved_settings.has_redeemed_code(\"8192KEY\") {",
        "reuse settings snapshot in system panel",
    )
    text = replace_once(
        text,
        "                            if settings_response.clicked() {\n                                settings_open = !settings_open;\n                            }\n                        });\n                    },",
        "                            if settings_response.clicked() {\n                                settings_open = !settings_open;\n                            }\n                        });\n                        if cfg!(target_os = \"android\") {\n                            ui.add_space(26.0);\n                        }\n                    },",
        "Android library footer end padding",
    )
    text = replace_once(
        text,
        "    if let Some((target_page, direction)) = requested_page {",
        "    // A horizontal swipe can finish on top of a card; don't also launch it.\n    if swipe_direction.is_some() {\n        selected = None;\n    }\n\n    if let Some((target_page, direction)) = requested_page {",
        "prevent a swipe from activating an underlying environment card",
    )

    # Add the touch tracker next to the library's other private helpers.
    helper_anchor = "fn show_matrix_access_denied_popup(ctx: &egui::Context, screen: egui::Rect, time: f32) {"
    helper = '''#[cfg(target_os = "android")]
fn detect_library_swipe(ctx: &egui::Context, screen: egui::Rect) -> Option<f32> {
    let state_id = egui::Id::new("nexus_library_swipe_origin");
    let mut origin = ctx
        .data(|data| data.get_temp::<Option<egui::Pos2>>(state_id))
        .unwrap_or(None);
    let mut direction = None;

    ctx.input(|input| {
        for event in &input.events {
            match event {
                egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    pos,
                    ..
                } => {
                    let swipe_top = screen.top() + screen.height() * 0.22;
                    let swipe_bottom = screen.bottom() - screen.height() * 0.14;
                    let swipe_area = egui::Rect::from_min_max(
                        egui::pos2(screen.left(), swipe_top),
                        egui::pos2(screen.right(), swipe_bottom.max(swipe_top)),
                    );
                    origin = swipe_area.contains(*pos).then_some(*pos);
                }
                egui::Event::Touch {
                    phase: egui::TouchPhase::End,
                    pos,
                    ..
                } => {
                    if let Some(start) = origin.take() {
                        let delta = *pos - start;
                        if delta.x.abs() >= 64.0 && delta.x.abs() >= delta.y.abs() * 1.25 {
                            // Direction matches the existing page-transition convention:
                            // +1 advances to the next page, -1 returns to the previous.
                            direction = Some(if delta.x < 0.0 { 1.0 } else { -1.0 });
                        }
                    }
                }
                egui::Event::Touch {
                    phase: egui::TouchPhase::Cancel,
                    ..
                } => origin = None,
                _ => {}
            }
        }
    });

    ctx.data_mut(|data| data.insert_temp(state_id, origin));
    direction
}

'''
    text = replace_once(text, helper_anchor, helper + helper_anchor, "Android swipe helper insertion point")
    return text


def patch_manifest(text: str) -> str:
    lines = text.splitlines()

    # xbuild reads the launcher icon from the top-level `icon` key.
    icon_line = 'icon: "assets/pictures/android-icon.png"'
    icon_matches = [i for i, line in enumerate(lines) if re.match(r"^icon\s*:", line)]
    if icon_matches:
        lines[icon_matches[0]] = icon_line
    else:
        lines.insert(0, icon_line)

    manifest_index = next((i for i, line in enumerate(lines) if line == "  manifest:"), None)
    if manifest_index is None:
        raise RuntimeError("manifest.yaml has no `android: / manifest:` section")

    application_index = next(
        (i for i in range(manifest_index + 1, len(lines)) if lines[i] == "    application:"),
        None,
    )
    sdk_index = next(
        (i for i in range(manifest_index + 1, len(lines)) if lines[i] == "    sdk:"),
        None,
    )

    if application_index is not None:
        label_index = next(
            (
                i
                for i in range(application_index + 1, len(lines))
                if lines[i].startswith("      ") and re.match(r"^      label\s*:", lines[i])
            ),
            None,
        )
        if label_index is not None:
            lines[label_index] = '      label: "NEXUS"'
        else:
            lines.insert(application_index + 1, '      label: "NEXUS"')
    else:
        insert_at = sdk_index if sdk_index is not None else manifest_index + 1
        lines[insert_at:insert_at] = ['    application:', '      label: "NEXUS"']

    return "\n".join(lines) + "\n"


def main() -> int:
    if not (ROOT / "Cargo.toml").is_file() or not (ROOT / "src").is_dir():
        print("Run this script from the NEXUS project root (D:\\AiFolder\\AsciiVisualizer).", file=sys.stderr)
        return 2

    original = {path: require_file(path) for path in FILES}
    updated = {
        FILES[0]: patch_settings(original[FILES[0]]),
        FILES[1]: patch_app(original[FILES[1]]),
        FILES[2]: patch_menu(original[FILES[2]]),
        FILES[3]: patch_manifest(original[FILES[3]]),
    }

    changed = [path for path in FILES if updated[path] != original[path]]
    if not changed:
        print("NEXUS Android UI patch is already applied; nothing to change.")
        return 0

    # Back up all affected files before writing any of them.
    for path in changed:
        backup = path.with_suffix(path.suffix + ".pre-android-ui.bak")
        if not backup.exists():
            shutil.copy2(path, backup)

    for path in changed:
        path.write_text(updated[path], encoding="utf-8", newline="\n")
        print(f"Updated {path.relative_to(ROOT)}")

    print("\nPatch applied. Existing audio extraction and Android Back handling were left untouched.")
    print("Next: run the icon conversion script, then build with `x run --device adb:RZGL80T865K`.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:
        print(f"PATCH FAILED: {exc}", file=sys.stderr)
        raise SystemExit(1)
