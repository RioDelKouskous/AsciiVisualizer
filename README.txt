NEXUS Android fixes
===================

Based on the merged public GitHub master source inspected on 2026-12-21.

Extract this ZIP directly into the NEXUS project root and allow these files to
replace the existing files:
  build.rs
  src/lib.rs
  manifest.yaml

Then, from the NEXUS project root, run:
  powershell -ExecutionPolicy Bypass -File .\patch_android_back.ps1

The patch script updates src/app/mod.rs and creates a backup under
.android-backups. Cargo.toml does not need to change.

Changes:
- Android's BrowserBack key now follows the same return-to-library path as Escape.
- xbuild packages assets/music, assets/sfx, and assets/pictures into the APK.
- The Android build generates a list and revision hash for the packaged assets.
- On first launch or after assets change, the app extracts assets into its
  private NEXUS/assets directory and sets that directory as the working
  directory. Existing Kira paths such as assets/music/matrix/matrix.ogg then
  work on Android without changing the shared audio module.
- Windows icon-resource handling remains enabled only for Windows builds.

Storage note:
The assets currently in the GitHub repository total about 77.5 MB. The APK
will be substantially larger, and the first launch copies those assets into
private app storage. Later launches reuse the extracted copy unless the app
version or asset contents change.

This pack does not alter menu or animation rendering. Those need to be tuned
against actual phone screenshots and the names of the environments that look
wrong, rather than making unverified broad changes.
