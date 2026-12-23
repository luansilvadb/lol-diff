# Draws the program icon (the split sun of src/app/BrandMark.tsx on a tile of the window's colour) and writes
# every file of src-tauri/icons. Each size is drawn at its own size, never scaled from a larger one.
# Needs only WPF, which ships with Windows. Run: npm run make-icon
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore, WindowsBase

# The only colours of the icon, copied from the tokens of src/styles/tokens.css with these names.
$Colors = @{
    'night-0' = '#080d13'   # window background: the tile
    'gold'    = '#dfbc78'   # upper half
    'ally'    = '#8bb4ea'   # lower half
}

$root = Split-Path $PSScriptRoot -Parent

function New-Brush([string]$token) {
    if (-not $Colors.ContainsKey($token)) { throw "No colour for --$token in this script." }
    New-Object System.Windows.Media.SolidColorBrush ([System.Windows.Media.ColorConverter]::ConvertFromString($Colors[$token]))
}

# Shapes and colour names come from the component the window draws, so the two cannot drift apart.
$tsx = Get-Content -Raw (Join-Path $root 'src\app\BrandMark.tsx')
$paths = [regex]::Matches($tsx, '<path d="([^"]+)" fill="var\(--([a-z0-9-]+)\)"')
if ($paths.Count -ne 2) { throw 'BrandMark.tsx no longer draws two halves: update this script.' }
$upper, $lower = foreach ($path in $paths) {
    @{ Shape = [System.Windows.Media.Geometry]::Parse($path.Groups[1].Value); Brush = New-Brush $path.Groups[2].Value }
}

# Set by hand (pixels): scaled ones would leave the halves too small to tell apart.
$SmallSizes = @{
    16 = @{ Upper = 12; Lower = 9; Gap = 2; Shift = 2 }
    20 = @{ Upper = 14; Lower = 11; Gap = 2; Shift = 2 }
}

function Round-Pixel([double]$value) { [Math]::Floor($value + 0.5) }

# Widths of the halves, gap and offset between their left ends, all in whole pixels so that the
# flat edges and the ends fall on pixel boundaries.
function Get-Measures([int]$size) {
    if ($SmallSizes.ContainsKey($size)) { return $SmallSizes[$size] }
    $u = $upper.Shape.Bounds
    $l = $lower.Shape.Bounds
    # The whole mark takes 68% of the canvas.
    $unit = 0.68 * $size / ($u.Right - $l.Left)
    @{
        Upper = Round-Pixel ($u.Width * $unit)
        Lower = Round-Pixel ($l.Width * $unit)
        Gap   = Round-Pixel (($l.Top - $u.Bottom) * $unit)
        Shift = Round-Pixel (($u.Left - $l.Left) * $unit)
    }
}

# Draws one half with its bounding box at (x, y), scaled to the given width.
function Add-Half($context, $half, [double]$x, [double]$y, [double]$width) {
    $bounds = $half.Shape.Bounds
    $scale = $width / $bounds.Width
    $matrix = New-Object System.Windows.Media.MatrixTransform $scale, 0, 0, $scale, ($x - $bounds.Left * $scale), ($y - $bounds.Top * $scale)
    $context.PushTransform($matrix)
    $context.DrawGeometry($half.Brush, $null, $half.Shape)
    $context.Pop()
}

function New-IconBitmap([int]$size) {
    $visual = New-Object System.Windows.Media.DrawingVisual
    $context = $visual.RenderOpen()

    $inset = [Math]::Floor($size / 32)
    $tile = New-Object System.Windows.Rect $inset, $inset, ($size - 2 * $inset), ($size - 2 * $inset)
    $radius = Round-Pixel ($size * 0.2)
    $context.DrawRoundedRectangle((New-Brush 'night-0'), $null, $tile, $radius, $radius)

    # Centred by visual weight, not by bounding box: the area-weighted centroid of the two half
    # disks (each 4r/3pi away from its flat edge) lands on the centre of the canvas.
    $m = Get-Measures $size
    $r1 = $m.Upper / 2
    $r2 = $m.Lower / 2
    $a1 = $r1 * $r1
    $a2 = $r2 * $r2
    $k = 4 / (3 * [Math]::PI)
    $cx = ($a1 * ($m.Shift + $r1) + $a2 * $r2) / ($a1 + $a2)
    $cy = ($a2 * ($m.Gap + $k * $r2) - $a1 * $k * $r1) / ($a1 + $a2)
    $left = Round-Pixel ($size / 2 - $cx)
    $flat = Round-Pixel ($size / 2 - $cy)   # y of the upper half's flat edge

    Add-Half $context $upper ($left + $m.Shift) ($flat - $r1) $m.Upper
    Add-Half $context $lower $left ($flat + $m.Gap) $m.Lower
    $context.Close()

    $target = New-Object System.Windows.Media.Imaging.RenderTargetBitmap $size, $size, 96, 96, ([System.Windows.Media.PixelFormats]::Pbgra32)
    $target.Render($visual)
    # Straight (not premultiplied) alpha, as PNG and ICO store it.
    New-Object System.Windows.Media.Imaging.FormatConvertedBitmap $target, ([System.Windows.Media.PixelFormats]::Bgra32), $null, 0
}

function Get-PngBytes($bitmap) {
    $encoder = New-Object System.Windows.Media.Imaging.PngBitmapEncoder
    $encoder.Frames.Add([System.Windows.Media.Imaging.BitmapFrame]::Create($bitmap))
    $stream = New-Object System.IO.MemoryStream
    $encoder.Save($stream)
    , $stream.ToArray()
}

# An ICO image as a bitmap: header with doubled height, BGRA rows bottom-up, 1-bit transparency mask.
function Get-DibBytes($bitmap) {
    $size = $bitmap.PixelWidth
    $stride = 4 * $size
    $pixels = New-Object byte[] ($stride * $size)
    $bitmap.CopyPixels($pixels, $stride, 0)
    $maskStride = 4 * [Math]::Ceiling($size / 32)
    $mask = New-Object byte[] ($maskStride * $size)
    for ($row = 0; $row -lt $size; $row++) {
        for ($x = 0; $x -lt $size; $x++) {
            if ($pixels[$row * $stride + 4 * $x + 3] -ne 0) { continue }
            $i = ($size - 1 - $row) * $maskStride + [Math]::Floor($x / 8)
            $mask[$i] = $mask[$i] -bor (0x80 -shr ($x % 8))
        }
    }

    $stream = New-Object System.IO.MemoryStream
    $writer = New-Object System.IO.BinaryWriter $stream
    foreach ($value in 40, $size, (2 * $size)) { $writer.Write([int]$value) }
    foreach ($value in 1, 32) { $writer.Write([int16]$value) }
    foreach ($value in 0, ($pixels.Length + $mask.Length), 0, 0, 0, 0) { $writer.Write([int]$value) }
    for ($row = $size - 1; $row -ge 0; $row--) { $writer.Write($pixels, $row * $stride, $stride) }
    $writer.Write($mask)
    , $stream.ToArray()
}

function Write-Ico([string]$file, [int[]]$sizes) {
    $images = foreach ($size in $sizes) {
        $bitmap = New-IconBitmap $size
        # Only the 256 px image is stored as PNG, the usual layout of Windows icons.
        if ($size -ge 256) { $data = Get-PngBytes $bitmap } else { $data = Get-DibBytes $bitmap }
        @{ Size = $size; Data = $data }
    }
    $stream = New-Object System.IO.MemoryStream
    $writer = New-Object System.IO.BinaryWriter $stream
    foreach ($value in 0, 1, $images.Count) { $writer.Write([int16]$value) }
    $offset = 6 + 16 * $images.Count
    foreach ($image in $images) {
        $side = [byte]($image.Size % 256)   # 0 means 256
        foreach ($value in $side, $side, 0, 0) { $writer.Write([byte]$value) }
        foreach ($value in 1, 32) { $writer.Write([int16]$value) }
        foreach ($value in $image.Data.Length, $offset) { $writer.Write([int]$value) }
        $offset += $image.Data.Length
    }
    foreach ($image in $images) { $writer.Write([byte[]]$image.Data) }
    [System.IO.File]::WriteAllBytes($file, $stream.ToArray())
}

$out = Join-Path $root 'src-tauri\icons'
# The PNGs listed in bundle.icon of tauri.conf.json, and icon.png, Tauri's default name.
$pngFiles = @{ '32x32.png' = 32; '128x128.png' = 128; '128x128@2x.png' = 256; 'icon.png' = 512 }
foreach ($name in $pngFiles.Keys) {
    [System.IO.File]::WriteAllBytes((Join-Path $out $name), (Get-PngBytes (New-IconBitmap $pngFiles[$name])))
}
# icon.ico goes into the exe, the installer (scripts/lib/pack.ts) and so the shortcuts.
# 32 px comes first, as Tauri's icon guide asks.
Write-Ico (Join-Path $out 'icon.ico') 32, 16, 20, 24, 40, 48, 64, 256
Write-Output "Icons saved in $out"
