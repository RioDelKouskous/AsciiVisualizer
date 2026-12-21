$ErrorActionPreference = 'Stop'

$target = Join-Path (Get-Location) 'src\app\mod.rs'
if (-not (Test-Path $target)) {
    throw "Could not find src\app\mod.rs. Run this script from the NEXUS project root."
}

$content = [System.IO.File]::ReadAllText($target)
$old = 'ctx.input(|i| i.key_pressed(egui::Key::Escape))'
$new = 'ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::BrowserBack))'

if ($content.Contains($new)) {
    Write-Host 'Android BrowserBack is already handled. No change needed.' -ForegroundColor Green
    exit 0
}

$count = ([regex]::Matches($content, [regex]::Escape($old))).Count
if ($count -ne 1) {
    throw "Expected exactly one Escape-key check in src\app\mod.rs, found $count. No files were changed."
}

$backupDir = Join-Path (Get-Location) '.android-backups'
New-Item -ItemType Directory -Force -Path $backupDir | Out-Null
$backup = Join-Path $backupDir ("app_mod_before_back_fix_{0}.bak" -f (Get-Date -Format 'yyyyMMdd_HHmmss'))
Copy-Item $target $backup

$content = $content.Replace($old, $new)
$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText($target, $content, $utf8NoBom)

Write-Host 'Patched Android Back button to use the same return-to-library path as Escape.' -ForegroundColor Green
Write-Host "Backup: $backup"
