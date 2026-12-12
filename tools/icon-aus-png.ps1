# Das Fenstericon der Rust-Oberfläche: liest eine quadratische PNG-Datei und
# schreibt die RGBA-Pixel als Rust-Konstante (crates\gui\src\icon.rs). Der Bau braucht
# deshalb keine Bildbibliothek – die Pixel liegen als Text im Quelltext.
#
# Quelle ist das Icon der C#-Fassung (assets\SbpUpDowngrade-32.png).
#
# Beispiele:
#   .\tools\icon-aus-png.ps1
#   .\tools\icon-aus-png.ps1 -Png assets\SbpUpDowngrade-32.png -Rust crates\gui\src\icon.rs
param(
    [string]$Png = (Join-Path (Split-Path -Parent $PSScriptRoot) 'assets\SbpUpDowngrade-32.png'),
    [string]$Rust = (Join-Path (Split-Path -Parent $PSScriptRoot) 'crates\gui\src\icon.rs'),
    [int]$Seite = 32,
    # 'deckend' malt durchsichtige Pixel mit einer Grundfarbe und setzt Alpha auf 255.
    # Grund: winit 0.30 baut aus den Alpha-Werten die Maskenebene des Windows-Icons
    # (CreateIcon, `winit-0.30.13\src\platform_impl\windows\icon.rs`) und überschreibt dabei
    # einen Teil der Farbfläche – mit gemischtem Alpha erschien am Fenster ein schwarzes
    # Quadrat mit hellem Zeichen statt des Vorbilds (Nachmessung: 613 von 1024 Pixeln schwarz).
    [ValidateSet('deckend', 'unverandert')]
    [string]$Alpha = 'deckend',
    [string]$Grundfarbe = '21,26,33'
)

$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

Add-Type -AssemblyName System.Drawing

if (-not (Test-Path -LiteralPath $Png)) {
    Write-Output ('FEHLER: PNG nicht gefunden: ' + $Png)
    Write-Output 'Ursache: Die Vorlage fehlt; sie liegt in der C#-Fassung unter assets\SbpUpDowngrade-32.png.'
    exit 1
}

$img = [System.Drawing.Image]::FromFile($Png)
$bmp = New-Object System.Drawing.Bitmap $img
if ($bmp.Width -ne $Seite -or $bmp.Height -ne $Seite) {
    Write-Output ('FEHLER: ' + (Split-Path $Png -Leaf) + ' ist ' + $bmp.Width + ' x ' + $bmp.Height + ', erwartet ' + $Seite + ' x ' + $Seite + ' (Quadrat).')
    Write-Output 'Ursache: egui verlangt für das Fenstericon ein quadratisches Bild mit durch 4 teilbarer Kantenlänge.'
    $img.Dispose(); $bmp.Dispose()
    exit 1
}

$zeilen = @()
$zeilen += '// Das Fenstericon der Oberfläche: ' + $Seite + ' x ' + $Seite + ' RGBA-Pixel, übernommen aus'
$zeilen += '// `assets\' + (Split-Path $Png -Leaf) + '` (dasselbe Icon wie die C#-Fassung). Erzeugt von'
$zeilen += '// `tools\icon-aus-png.ps1`, damit der Bau keine Bildbibliothek braucht.'
$zeilen += ''
$zeilen += 'pub const ICON_SEITE: u32 = ' + $Seite + ';'
$zeilen += ''
$zeilen += '/// RGBA in Zeilen von oben nach unten. Alpha ist hier überall 255 (die durchsichtigen'
$zeilen += '/// Ecken sind über die Grundfarbe ' + $Grundfarbe + ' gemalt), weil Windows aus den'
$zeilen += '/// Alpha-Werten die Maskenebene des Icons baut und sonst Farbbereiche überschreibt.'
$zeilen += ('pub const ICON_RGBA: [u8; {0}] = [' -f ($Seite * $Seite * 4))

$grund = $Grundfarbe.Split(',') | ForEach-Object { [int]$_ }

for ($y = 0; $y -lt $Seite; $y++) {
    $werte = @()
    for ($x = 0; $x -lt $Seite; $x++) {
        $c = $bmp.GetPixel($x, $y)
        if ($Alpha -eq 'deckend' -and $c.A -lt 255) {
            # Alpha über die Grundfarbe: mischen und vollständig undurchsichtig schreiben.
            $anteil = $c.A / 255.0
            $r = [int][Math]::Round($grund[0] + ($c.R - $grund[0]) * $anteil)
            $g = [int][Math]::Round($grund[1] + ($c.G - $grund[1]) * $anteil)
            $b = [int][Math]::Round($grund[2] + ($c.B - $grund[2]) * $anteil)
            $werte += ('{0}, {1}, {2}, 255' -f $r, $g, $b)
        } else {
            $werte += ('{0}, {1}, {2}, {3}' -f $c.R, $c.G, $c.B, $c.A)
        }
    }
    $zeilen += '    ' + ($werte -join ', ') + ','
}
$zeilen += '];'
$zeilen += ''
$zeilen += '#[cfg(test)]'
$zeilen += 'mod tests {'
$zeilen += '    use super::*;'
$zeilen += ''
$zeilen += '    #[test]'
$zeilen += '    fn icon_hat_genau_eine_pixelmenge_pro_kanal() {'
$zeilen += '        assert_eq!(ICON_RGBA.len(), (ICON_SEITE * ICON_SEITE * 4) as usize);'
$zeilen += '    }'
$zeilen += ''
$zeilen += '    #[test]'
$zeilen += '    fn icon_ist_quadratisch_und_durch_vier_teilbar() {'
$zeilen += '        assert_eq!(ICON_SEITE % 4, 0);'
$zeilen += '        assert_eq!(ICON_SEITE, 32);'
$zeilen += '    }'
$zeilen += ''
$zeilen += '    #[test]'
$zeilen += '    fn icon_ist_nicht_leer_und_nicht_einfarbig() {'
$zeilen += '        let alpha: u32 = ICON_RGBA.chunks(4).map(|p| p[3] as u32).sum();'
$zeilen += '        assert!(alpha > 0, "alle Pixel durchsichtig");'
$zeilen += '        let erste = &ICON_RGBA[..4];'
$zeilen += '        assert!(ICON_RGBA.chunks(4).any(|p| p != erste), "einfarbig");'
$zeilen += '    }'
if ($Alpha -eq 'deckend') {
    $zeilen += ''
    $zeilen += '    #[test]'
    $zeilen += '    fn jedes_pixel_ist_undurchsichtig() {'
    $zeilen += '        for pixel in ICON_RGBA.chunks(4) {'
    $zeilen += '            assert_eq!(pixel[3], 255, "Windows baut aus den Alpha-Werten die Icon-Maske");'
    $zeilen += '        }'
    $zeilen += '    }'
}
$zeilen += '}'
$zeilen += ''

# LF statt CRLF: .gitattributes verlangt eol=lf, und CRLF im Icon-Quelltext würde git add blockieren.
$RustPfad = if ([IO.Path]::IsPathRooted($Rust)) { $Rust } else { Join-Path (Get-Location).ProviderPath $Rust }
[IO.File]::WriteAllText($RustPfad, (($zeilen -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))

# Kurze Messung der Vorlage (für die Doku): wie viele Pixel undurchsichtig sind.
$undurchsichtig = 0
$färbig = [System.Collections.Generic.HashSet[string]]::new()
for ($y = 0; $y -lt $Seite; $y++) {
    for ($x = 0; $x -lt $Seite; $x++) {
        $c = $bmp.GetPixel($x, $y)
        if ($c.A -gt 0) { $undurchsichtig++ }
        [void]$färbig.Add(('{0},{1},{2}' -f $c.R, $c.G, $c.B))
    }
}
$img.Dispose(); $bmp.Dispose()

Write-Output ('Icon geschrieben: ' + $Rust)
Write-Output ('   Seite: ' + $Seite + ' x ' + $Seite + '  Pixel: ' + ($Seite * $Seite) + '  Bytes: ' + ($Seite * $Seite * 4))
Write-Output ('   undurchsichtige Pixel: ' + $undurchsichtig + '  verschiedene Farbwerte: ' + $färbig.Count)
Write-Output 'ERGEBNIS: Icon-Quelltext gelegt'
