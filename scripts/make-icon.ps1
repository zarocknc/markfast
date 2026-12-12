# Generates the MarkFast icon: a dark rounded square with a white "M" and a
# down arrow (the Markdown mark), written as an .ico with PNG payloads.
# Output: assets/icon-256.png (for docs) and assets/markfast.ico.
param([string]$OutDir = "$PSScriptRoot\..\assets")

Add-Type -AssemblyName System.Drawing

function New-IconBitmap([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $s = $size / 256.0

    # Rounded background with a subtle vertical gradient.
    $radius = 56 * $s
    $rect = New-Object System.Drawing.Rectangle 0, 0, $size, $size
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $radius * 2
    $path.AddArc($rect.X, $rect.Y, $d, $d, 180, 90)
    $path.AddArc($rect.Right - $d, $rect.Y, $d, $d, 270, 90)
    $path.AddArc($rect.Right - $d, $rect.Bottom - $d, $d, $d, 0, 90)
    $path.AddArc($rect.X, $rect.Bottom - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    $top = [System.Drawing.Color]::FromArgb(255, 82, 96, 120)
    $bottom = [System.Drawing.Color]::FromArgb(255, 53, 63, 82)
    $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, $top, $bottom, 90
    $g.FillPath($brush, $path)

    # The "M", on the left.
    $style = [System.Drawing.FontStyle]::Bold
    $unit = [System.Drawing.GraphicsUnit]::Pixel
    $font = New-Object System.Drawing.Font ('Segoe UI', (104 * $s), $style, $unit)
    $white = [System.Drawing.Brushes]::White
    $g.DrawString('M', $font, $white, (44 * $s), (58 * $s))

    # The down arrow, on the right: a bar and a triangle head.
    $penW = 22 * $s
    $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), $penW
    $pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $ax = 186 * $s
    $g.DrawLine($pen, $ax, 74 * $s, $ax, 140 * $s)
    $head = @(
        (New-Object System.Drawing.Point ([int](($ax - 44 * $s))), ([int](140 * $s))),
        (New-Object System.Drawing.Point ([int](($ax + 44 * $s))), ([int](140 * $s))),
        (New-Object System.Drawing.Point ([int]$ax), ([int](184 * $s)))
    )
    $g.FillPolygon($white, $head)

    $g.Dispose()
    return $bmp
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$sizes = 256, 48, 32, 16
$pngs = @{}
foreach ($size in $sizes) {
    $bmp = New-IconBitmap $size
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngs[$size] = $ms.ToArray()
    if ($size -eq 256) {
        [System.IO.File]::WriteAllBytes("$OutDir\icon-256.png", $pngs[$size])
    }
    $bmp.Dispose()
}

# Wrap the PNGs into an .ico: 6-byte header, 16-byte entry per size, payloads.
$ico = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter $ico
$w.Write([uint16]0)          # reserved
$w.Write([uint16]1)          # type: icon
$w.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
foreach ($size in $sizes) {
    $w.Write([byte]($(if ($size -ge 256) { 0 } else { $size })))   # width (0 = 256)
    $w.Write([byte]($(if ($size -ge 256) { 0 } else { $size })))   # height
    $w.Write([byte]0)        # palette
    $w.Write([byte]0)        # reserved
    $w.Write([uint16]1)      # planes
    $w.Write([uint16]32)     # bits per pixel
    $w.Write([uint32]$pngs[$size].Length)
    $w.Write([uint32]$offset)
    $offset += $pngs[$size].Length
}
foreach ($size in $sizes) {
    $w.Write($pngs[$size])
}
$w.Flush()
[System.IO.File]::WriteAllBytes("$OutDir\markfast.ico", $ico.ToArray())
Write-Output ("wrote " + (Get-Item "$OutDir\markfast.ico").Length + " bytes to $OutDir\markfast.ico")
