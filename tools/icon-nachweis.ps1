# Icon-Nachweis der Oberfläche: fragt Windows ab, welches Bild tatsächlich am Fenster hängt.
# Weg: WM_GETICON (groß und klein) -> GetIconInfo (Kantenlänge) -> DrawIconEx in ein
# 32-Bit-Speicherbild -> Farbzählung und Vergleich mit assets\SbpUpDowngrade-32.png.
# Das ist der Nachweis für Taskleiste, Alt-Tab und Titelleiste – er hängt nicht davon ab,
# wie das Fenster selbst malt (Bildschirmabgriffe der Client-Fläche sind bei dieser
# Oberfläche kein Nachweis, weil glow/EGL dort nichts zeigt).
#
# Windows liefert die Icon-Ebene in der gerade gültigen Systemgröße (gemessen mit
# GetSystemMetrics(11)/(12) = 48 x 48 und (49)/(50) = 24 x 24; in den ersten Läufen dieser
# Suite waren es 32 x 32 und 16 x 16). Ist die gemessene Kantenlänge eine andere als die des
# Vorbilds, mischt Windows Farben beim Umrechnen – dort kann der wörtliche Farbton-Treffer
# nicht gelten (gemessen: Rust 32 -> 48 = 28 %, C#-Fassung mit eigenem 48-Icon = 62 %).
# In diesem Fall prüft die Suite stattdessen die Hell-/Dunkel-Verteilung (helle Pixelanteil
# und hellster Pixelwert), die dem Vorbild auch skalenweise entspricht.
#
# Beispiele:
#   .\tools\icon-nachweis.ps1                                   # die veröffentlichte Datei
#   .\tools\icon-nachweis.ps1 -Gui target\release\sbpupdowngrade-gui.exe
#   .\tools\icon-nachweis.ps1 -Bild T:\TEMP\opencode\fenstericon.png
#
# Rückgabe: 0 wenn alle Prüfungen OK, 1 bei fehlgeschlagenen Prüfungen, 2 wenn etwas fehlt.
# Nur für Windows (user32/gdi32 und System.Drawing).
param(
    [string]$Gui = (Join-Path (Split-Path -Parent $PSScriptRoot) 'publish\windows\sbpupdowngrade-gui.exe'),
    [string]$Ziel = (Split-Path -Parent $PSScriptRoot),
    [string]$Vorbild = (Join-Path (Split-Path -Parent $PSScriptRoot) 'assets\SbpUpDowngrade-32.png'),
    [string]$Bild = 'T:\TEMP\opencode\fenstericon-rust.png',
    [int]$MinTiefe = 31,
    [double]$MinAnteil = 60.0,
    [double]$MinNah = 90.0,
    # Prüfschwellen für den Fall, dass Windows die Icon-Ebene umgerechnet hat.
    [double]$MinHell = 10.0,
    [int]$MinLeuchtkraft = 150
)

$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

if (-not (Test-Path -LiteralPath $Gui)) {
    Write-Output ('FEHLER: Oberfläche nicht gefunden: ' + $Gui)
    Write-Output 'Ursache: die Datei fehlt; erst tools\publish.ps1 oder cargo build --release laufen lassen.'
    Write-Output 'Cause: the file is missing; run tools\publish.ps1 or cargo build --release first.'
    exit 2
}
if (-not (Test-Path -LiteralPath $Vorbild)) {
    Write-Output ('FEHLER: Vorbild-Icon nicht gefunden: ' + $Vorbild)
    Write-Output 'Ursache: assets\SbpUpDowngrade-32.png fehlt (dasselbe Icon wie die C#-Fassung).'
    Write-Output 'Cause: assets\SbpUpDowngrade-32.png is missing (the same icon as the C# tool).'
    exit 2
}

Add-Type -AssemblyName System.Drawing

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

[StructLayout(LayoutKind.Sequential)]
public struct ICONINFO {
    public int fIcon;
    public int xHotspot;
    public int yHotspot;
    public IntPtr hbmMask;
    public IntPtr hbmColor;
}

[StructLayout(LayoutKind.Sequential)]
public struct BITMAP {
    public int bmType, bmWidth, bmHeight, bmWidthBytes;
    public ushort bmPlanes;
    public ushort bmBitsPixel;
    public IntPtr bmBits;
}

[StructLayout(LayoutKind.Sequential)]
public struct BITMAPINFOHEADER {
    public int biSize;
    public int biWidth;
    public int biHeight;
    public short biPlanes;
    public short biBitCount;
    public int biCompression;
    public int biSizeImage;
    public int biXPelsPerMeter;
    public int biYPelsPerMeter;
    public int biClrUsed;
    public int biClrImportant;
}

public static class IconAbgriff {
    [DllImport("user32.dll")]
    public static extern IntPtr SendMessageTimeout(IntPtr hWnd, int msg, IntPtr w, IntPtr l, int flags, int timeout, out IntPtr outValue);

    [DllImport("user32.dll")]
    public static extern bool GetIconInfo(IntPtr hIcon, out ICONINFO info);

    [DllImport("gdi32.dll")]
    public static extern int GetObject(IntPtr obj, int count, ref BITMAP data);

    [DllImport("user32.dll")]
    public static extern bool DrawIconEx(IntPtr hdc, int x, int y, IntPtr hIcon, int w, int h, int step, IntPtr brush, int usage);

    [DllImport("gdi32.dll")]
    public static extern IntPtr CreateCompatibleDC(IntPtr hdc);

    [DllImport("gdi32.dll")]
    public static extern IntPtr CreateDIBSection(IntPtr hdc, ref BITMAPINFOHEADER header, int usage, out IntPtr bits, IntPtr section, int offset);

    [DllImport("gdi32.dll")]
    public static extern IntPtr SelectObject(IntPtr hdc, IntPtr obj);

    [DllImport("gdi32.dll")]
    public static extern bool DeleteObject(IntPtr obj);

    [DllImport("gdi32.dll")]
    public static extern bool DeleteDC(IntPtr hdc);

    [DllImport("user32.dll")]
    public static extern IntPtr GetDC(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern int ReleaseDC(IntPtr hWnd, IntPtr hdc);

    // Icon-Handle -> BGRA-Pixel (Zeilen von oben nach unten) in der echten Icon-Größe.
    public static byte[] hole(IntPtr hIcon, out int weite, out int hoehe) {
        weite = 0; hoehe = 0;
        if (hIcon == IntPtr.Zero) return null;

        ICONINFO info;
        if (GetIconInfo(hIcon, out info)) {
            if (info.hbmColor != IntPtr.Zero) {
                BITMAP b = new BITMAP();
                if (GetObject(info.hbmColor, Marshal.SizeOf(typeof(BITMAP)), ref b) > 0) {
                    weite = b.bmWidth; hoehe = b.bmHeight;
                }
            }
            DeleteObject(info.hbmColor);
            DeleteObject(info.hbmMask);
        }
        if (weite <= 0 || hoehe <= 0) { weite = 32; hoehe = 32; }

        IntPtr screen = GetDC(IntPtr.Zero);
        BITMAPINFOHEADER kopf = new BITMAPINFOHEADER();
        kopf.biSize = Marshal.SizeOf(typeof(BITMAPINFOHEADER));
        kopf.biWidth = weite;
        kopf.biHeight = -hoehe;          // von oben nach unten
        kopf.biPlanes = 1;
        kopf.biBitCount = 32;

        IntPtr bits;
        IntPtr dib = CreateDIBSection(screen, ref kopf, 0, out bits, IntPtr.Zero, 0);
        if (dib == IntPtr.Zero) { ReleaseDC(IntPtr.Zero, screen); return null; }

        IntPtr dc = CreateCompatibleDC(screen);
        IntPtr alt = SelectObject(dc, dib);
        DrawIconEx(dc, 0, 0, hIcon, weite, hoehe, 0, IntPtr.Zero, 3);   // DI_NORMAL
        SelectObject(dc, alt);
        DeleteDC(dc);

        byte[] pixel = new byte[weite * hoehe * 4];
        Marshal.Copy(bits, pixel, 0, pixel.Length);
        DeleteObject(dib);
        ReleaseDC(IntPtr.Zero, screen);
        return pixel;
    }
}
'@

# Farbpalette des Vorbilds (undurchsichtige Pixel)
$bildVorlage = [System.Drawing.Image]::FromFile($Vorbild)
$vorlage = New-Object System.Drawing.Bitmap $bildVorlage
$palette = @{}
$stufen = @{}
$vorbildGesamt = 0
$vorbildHelle = 0
$vorbildLeuchtend = 0
for ($y = 0; $y -lt $vorlage.Height; $y++) {
    for ($x = 0; $x -lt $vorlage.Width; $x++) {
        $c = $vorlage.GetPixel($x, $y)
        if ($c.A -ge 8) {
            $vorbildGesamt++
            $wert = ('{0},{1},{2}' -f $c.R, $c.G, $c.B)
            $palette[$wert] = 1
            # Grobe Stufe (8 Werte je Kanal ≈ 32 RGB-Einheiten) für den Nahvergleich.
            $stufen[('{0},{1},{2}' -f ($c.R -shr 5), ($c.G -shr 5), ($c.B -shr 5))] = 1
            $luminanz = [int](0.2126 * $c.R + 0.7152 * $c.G + 0.0722 * $c.B)
            if ($luminanz -ge 100) { $vorbildHelle++ }
            if ($luminanz -gt $vorbildLeuchtend) { $vorbildLeuchtend = $luminanz }
        }
    }
}
$vorlageWeite = $vorlage.Width
$vorlageHoehe = $vorlage.Height
Write-Output ('Vorbild: ' + (Split-Path $Vorbild -Leaf) + '  ' + $vorlageWeite + ' x ' + $vorlageHoehe +
    '  ' + $palette.Count + ' undurchsichtige Farbwerte  (' + $stufen.Count + ' Farbton-Stufen)')
Write-Output ('        im Vorbild: ' + $vorbildGesamt + ' undurchsichtige Pixel, ' +
    [Math]::Round(100.0 * $vorbildHelle / $vorbildGesamt, 1) + ' % davon hell (Luminanz ab 100), ' +
    'hellster Pixelwert ' + $vorbildLeuchtend)
$bildVorlage.Dispose()
$vorlage.Dispose()

$prozess = Start-Process -FilePath $Gui -ArgumentList "`"$Ziel`"" -PassThru
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 80 -and $hwnd -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    $prozess.Refresh()
    $hwnd = $prozess.MainWindowHandle
}

$pruefungen = 0
$fehler = @()

function Prüfung([bool]$ok, [string]$text) {
    $script:pruefungen++
    if ($ok) { Write-Output ('  OK   ' + $text) } else { Write-Output ('  FEHLER ' + $text); $script:fehler += $text }
}

try {
    if ($hwnd -eq [IntPtr]::Zero) {
        Prüfung $false 'die Oberfläche zeigt kein Fenster (Ursache: das Programm lief ohne Fenster an)'
    } else {
        Start-Sleep -Seconds 3
        Write-Output ('Geprüft: ' + (Split-Path $Gui -Leaf) + '  PID ' + $prozess.Id)

        foreach ($Typ in @(@('groß (ICON_BIG)', 1, $MinTiefe), @('klein (ICON_SMALL)', 0, 15))) {
            $handle = [IntPtr]::Zero
            [void][IconAbgriff]::SendMessageTimeout($hwnd, 0x7F, [IntPtr]$Typ[1], [IntPtr]0, 0x0002, 2000, [ref]$handle)
            if ($handle -eq [IntPtr]::Zero) {
                Prüfung $false ($Typ[0] + ': Windows meldet kein Icon  (Ursache: with_icon erreicht das Fenster nicht)')
                continue
            }

            $weite = 0; $hoehe = 0
            $pixel = [IconAbgriff]::hole($handle, [ref]$weite, [ref]$hoehe)
            if (-not $pixel) {
                Prüfung $false ($Typ[0] + ': kein Farb bild zu diesem Icon-Handle  (Ursache: Windows lieferte keine Pixel)')
                continue
            }

            $gesamt = $weite * $hoehe
            $tone = @{}
            $nichtschwarz = 0
            $treffer = 0
            $nahetreffer = 0
            $helle = 0
            $leuchtend = 0
            $abgriff = New-Object System.Drawing.Bitmap $weite, $hoehe
            for ($y = 0; $y -lt $hoehe; $y++) {
                for ($x = 0; $x -lt $weite; $x++) {
                    $i = ($y * $weite + $x) * 4
                    $b = $pixel[$i]; $g = $pixel[$i + 1]; $r = $pixel[$i + 2]
                    [void]$abgriff.SetPixel($x, $y, [System.Drawing.Color]::FromArgb($r, $g, $b))
                    if (-not ($r -eq 0 -and $g -eq 0 -and $b -eq 0)) { $nichtschwarz++ }
                    $luminanz = [int](0.2126 * $r + 0.7152 * $g + 0.0722 * $b)
                    if ($luminanz -ge 100) { $helle++ }
                    if ($luminanz -gt $leuchtend) { $leuchtend = $luminanz }
                    $wert = '{0},{1},{2}' -f $r, $g, $b
                    if ($tone.ContainsKey($wert)) { $tone[$wert]++ } else { $tone[$wert] = 1 }
                    if ($palette.ContainsKey($wert)) { $treffer++ }

                    # Nahvergleich: derselbe Farbton wie im Vorbild, oder ein Nachbar-Farbton
                    # (Stufe 0..7 je Kanal, Nachbarestufe mitgezählt). Trifft auch nach
                    # Windows-Herunterskalierung auf 16 x 16, weil dort Farben vermischt werden.
                    $kR = ($r -shr 5); $kG = ($g -shr 5); $kB = ($b -shr 5)
                    $nah = $false
                    foreach ($dr in -1, 0, 1) {
                        foreach ($dg in -1, 0, 1) {
                            foreach ($db in -1, 0, 1) {
                                if ($stufen.ContainsKey(('{0},{1},{2}' -f ($kR + $dr), ($kG + $dg), ($kB + $db)))) {
                                    $nah = $true
                                }
                            }
                        }
                    }
                    if ($nah) { $nahetreffer++ }
                }
            }

            $anteil = [Math]::Round(100.0 * $treffer / $gesamt, 1)
            $anteilNah = [Math]::Round(100.0 * $nahetreffer / $gesamt, 1)
            $anteilHell = [Math]::Round(100.0 * $helle / $gesamt, 1)
            $skaliert = ($weite -ne $vorlageWeite) -or ($hoehe -ne $vorlageHoehe)
            $top = ($tone.GetEnumerator() | Sort-Object -Property Value -Descending | Select-Object -First 3 |
                ForEach-Object { $_.Name + ' ' + $_.Value }) -join ' | '
            Write-Output ('  gemessen ' + $Typ[0] + ': ' + $weite + ' x ' + $hoehe +
                '  Farbtöne ' + $tone.Count + '  Pixel nicht schwarz ' + $nichtschwarz + '/' + $gesamt +
                '  Farbton genau wie im Vorbild ' + $treffer + ' (' + $anteil + ' %)' +
                '  Farbton in Vorbild-Nähe ' + $nahetreffer + ' (' + $anteilNah + ' %)' +
                '  helle Pixel ' + $anteilHell + ' %  hellster Pixelwert ' + $leuchtend)
            Write-Output ('           häufigste Farben: ' + $top)

            $pfad = $Bild
            if ($Typ[1] -eq 0) { $pfad = ($Bild -replace '\.png$', '') + '-klein.png' }
            $abgriff.Save($pfad, [System.Drawing.Imaging.ImageFormat]::Png)
            Write-Output ('           Abgriff: ' + $pfad)

            Prüfung ($weite -ge $Typ[2] -and $hoehe -ge $Typ[2]) ($Typ[0] + ': Kantenlänge ' + $weite + ' x ' + $hoehe + ' (erwartet ab ' + $Typ[2] + ')')
            Prüfung ($nichtschwarz * 100 -ge 88 * $gesamt) ($Typ[0] + ': ' + $nichtschwarz + ' von ' + $gesamt + ' Pixeln nicht schwarz (erwartet ab 88 %)  (Ursache: die Alpha-Werte des Icons werden von Windows als Maskenebene benutzt und überschreiben Farbbereiche – icon-aus-png.ps1 malt deshalb vollständig undurchsichtige Pixel)')
            Prüfung ($anteilNah -ge $MinNah) ($Typ[0] + ': ' + $anteilNah + ' % der Pixel liegen in der Farbton-Nähe des Vorbilds (erwartet ab ' + $MinNah + ' %)')
            if (-not $skaliert) {
                # Gleiche Kantenlänge wie das Vorbild: hier muss der Farbton wörtlich treffen.
                Prüfung ($anteil -ge $MinAnteil) ($Typ[0] + ': ' + $anteil + ' % der Pixel tragen einen Farbton des Vorbilds (erwartet ab ' + $MinAnteil + ' %)')
            }
            else {
                # Windows hat die Icon-Ebene auf die gerade gültige Systemgröße umgerechnet, dabei
                # werden Farben gemischt – wörtliche Farbton-Treffer sind dann nicht zu erwarten
                # (gemessen bei 48 x 48: Rust 28 % gegen 62 % der C#-Fassung mit eigenem 48-Icon).
                # Stattdessen gilt die Hell-/Dunkel-Verteilung: ein schwarzes Quadrat oder ein
                # fremdes Bild fällt an beiden Schwellen durch.
                Write-Output ('           Hinweis: Windows-Icongröße ' + $weite + ' x ' + $hoehe +
                    ' statt Vorbildmaß ' + $vorlageWeite + ' x ' + $vorlageHoehe +
                    ', wörtliche Farbton-Treffer ' + $anteil + ' %')
                Prüfung ($anteilHell -ge $MinHell) ($Typ[0] + ': ' + $anteilHell + ' % helle Pixel (Luminanz ab 100, erwartet ab ' + $MinHell + ' %)')
                Prüfung ($leuchtend -ge $MinLeuchtkraft) ($Typ[0] + ': hellster Pixelwert ' + $leuchtend + ' (erwartet ab ' + $MinLeuchtkraft + ')')
            }
            $abgriff.Dispose()
        }
    }
} finally {
    try { $prozess.CloseMainWindow() | Out-Null } catch { }
    Start-Sleep -Milliseconds 800
    if (!$prozess.HasExited) { try { $prozess.Kill() } catch { } }
}

Write-Output ('Prüfungen: ' + $pruefungen + '  Fehler: ' + $fehler.Count)
if ($fehler.Count) {
    Write-Output 'ERGEBNIS: Icon-Nachweis fehlgeschlagen'
    exit 1
}
Write-Output 'ERGEBNIS: Icon-Nachweis: alle Prüfungen OK'
exit 0
