$ErrorActionPreference = 'Stop'

$source = Join-Path (Get-Location) 'assets\pictures\logo.ico'
$destination = Join-Path (Get-Location) 'assets\pictures\android-icon.png'

if (-not (Test-Path $source)) {
    throw "Can't find the existing NEXUS icon: $source. Run this from the NEXUS project root."
}

Add-Type -AssemblyName System.Drawing

$icon = $null
$sourceBitmap = $null
$outputBitmap = $null
$graphics = $null

try {
    # Read the existing Windows icon and rasterize a 512x512 Android launcher icon.
    $icon = [System.Drawing.Icon]::new($source, 512, 512)
    $sourceBitmap = $icon.ToBitmap()
    $outputBitmap = [System.Drawing.Bitmap]::new(512, 512)
    $graphics = [System.Drawing.Graphics]::FromImage($outputBitmap)
    $graphics.Clear([System.Drawing.Color]::Transparent)
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $graphics.DrawImage($sourceBitmap, 0, 0, 512, 512)
    $outputBitmap.Save($destination, [System.Drawing.Imaging.ImageFormat]::Png)
}
finally {
    if ($graphics) { $graphics.Dispose() }
    if ($outputBitmap) { $outputBitmap.Dispose() }
    if ($sourceBitmap) { $sourceBitmap.Dispose() }
    if ($icon) { $icon.Dispose() }
}

Write-Host "Created $destination (512 x 512) from the existing NEXUS logo." -ForegroundColor Green
