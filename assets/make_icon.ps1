# Genera icon.ico (16 a 256 px) y el PNG grande para la web: carpeta índigo con una barra invertida.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$sizes = 16, 20, 24, 32, 48, 64, 256
$images = @()

function New-Png([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.Clear([System.Drawing.Color]::Transparent)
    $s = $size / 64.0
    $shape = New-Object System.Drawing.Drawing2D.GraphicsPath
    $r = 28 * $s
    $shape.AddArc(2 * $s, 2 * $s, $r, $r, 180, 90)
    $shape.AddArc(62 * $s - $r, 2 * $s, $r, $r, 270, 90)
    $shape.AddArc(62 * $s - $r, 62 * $s - $r, $r, $r, 0, 90)
    $shape.AddArc(2 * $s, 62 * $s - $r, $r, $r, 90, 90)
    $shape.CloseFigure()
    $fill = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(79, 70, 229))
    $g.FillPath($fill, $shape)
    $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), (8 * $s)
    $pen.StartCap = 'Round'; $pen.EndCap = 'Round'
    $g.DrawLine($pen, [single](19 * $s), [single](17 * $s), [single](33 * $s), [single](47 * $s))
    $dot = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::White)
    $g.FillEllipse($dot, [single](40 * $s), [single](40 * $s), [single](10 * $s), [single](10 * $s))
    $g.Dispose()
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    , $ms.ToArray()
}

foreach ($n in $sizes) { $images += , (New-Png $n) }
$out = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter $out
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $dim = [byte]($sizes[$i] % 256)
    $w.Write($dim); $w.Write($dim); $w.Write([byte]0); $w.Write([byte]0)
    $w.Write([uint16]1); $w.Write([uint16]32)
    $w.Write([uint32]$images[$i].Length); $w.Write([uint32]$offset)
    $offset += $images[$i].Length
}
foreach ($img in $images) { $w.Write([byte[]]$img) }
$w.Flush()
[System.IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'icon.ico'), $out.ToArray())
[System.IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'icon-256.png'), $images[$images.Count - 1])
