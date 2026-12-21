NEXUS — Android mobile UI patch
================================

This patch is designed to be applied on top of your CURRENT local NEXUS project.
It does not replace src/lib.rs, the audio engine, APK asset extraction, or the
Android Back-button logic that is already working on your phone.

What it changes
---------------
- Android starts at 82% interface scale; Windows keeps its existing 100% scale.
- Adds a persistent Android-only Interface Scale slider (70%–115%) and Reset.
- Makes library cards and spacing more compact on Android while leaving the
  desktop card sizing unchanged.
- Adds left/right touch swipes for library page navigation. Existing arrows stay.
- Reserves space above Android's top and bottom system bars so controls aren't
  hidden under the status/navigation bars.
- Converts your current assets/pictures/logo.ico into a 512x512 PNG and tells
  xbuild to use it as the Android launcher icon.
- Sets the installed app label to NEXUS. Cargo's Rust crate name remains
  ascii_visualizer; that name is internal and does not change the app label.

Apply
-----
1. Close NEXUS and make sure your current changes are committed or backed up.
2. Extract the ZIP into D:\AiFolder\AsciiVisualizer. Keep the
   nexus_android_ui_patch folder; do not move the files out of it.
3. In PowerShell, from D:\AiFolder\AsciiVisualizer, run:

   powershell -ExecutionPolicy Bypass -File .\nexus_android_ui_patch\make_android_icon.ps1
   py .\nexus_android_ui_patch\patch_android_mobile_ui.py

The Python patcher creates .pre-android-ui.bak backups of the files it changes.
It checks all expected source anchors before writing anything. If your local
files have diverged too far, it stops without modifying the project.

Build and install
-----------------
Keep your Android NDK/SDK variables loaded in this PowerShell window, then run:

   x run --device adb:RZGL80T865K

Notes
-----
- The first build may take longer because egui recompiles with the updated UI.
- Test portrait and landscape, plus the Android gesture/button navigation modes.
- If the system bar spacing looks excessive or insufficient, send a screenshot;
  the reserved top/bottom values can be tuned to the device's actual insets.
- The patch is not compiled against your local Windows checkout in this
  environment, so the final Cargo build on your PC is the verification step.
