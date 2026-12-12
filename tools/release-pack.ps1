# Release-Paketierung: aus publish\ werden die ZIPs für GitHub-Releases gebaut.
#   pwsh tools\release-pack.ps1                      -> windows + linux + linux-static, Fassung aus Cargo.toml
#   pwsh tools\release-pack.ps1 -Out <ordner>        -> Zielordner für die ZIPs und SHA256SUMS
# Compress-Archive ist hier absichtlich nicht in Gebrauch: es kann kein ausführbares Bit
# (Unix-Modus) in den ZIP-Eintrag schreiben, und die Linux-Dateien müssen 755 tragen.
param(
    [string]$Publish = (Join-Path (Split-Path -Parent $PSScriptRoot) 'publish'),
    [string]$Out = 'T:\TEMP\opencode\release',
    [string]$Version = '',
    [string]$Zeit = '2026-12-12 12:00:00'
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

if (-not $Version) {
    $cargoPfad = Join-Path (Split-Path -Parent $PSScriptRoot) 'Cargo.toml'
    if (-not (Test-Path -LiteralPath $cargoPfad)) { throw "Cargo.toml nicht gefunden: $cargoPfad / Cause: missing Cargo.toml" }
    $cargo = Get-Content -LiteralPath $cargoPfad -Raw
    if ($cargo -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Keine Fassung in Cargo.toml. / Cause: no version in Cargo.toml' }
    $Version = $Matches[1]
}

$zeitWert = [DateTimeOffset]::new(([DateTime]::ParseExact($Zeit, 'yyyy-MM-dd HH:mm:ss', $null)), [TimeSpan]::Zero)

# Zielname im Release, Unterordner in publish\, enthaltene Programmdateien.
$ziele = [ordered]@{
    'windows-x86_64'       = @{ ordner = 'windows';      dateien = @('sbpupdowngrade.exe', 'sbpupdowngrade-gui.exe') }
    'linux-x86_64'         = @{ ordner = 'linux';        dateien = @('sbpupdowngrade', 'sbpupdowngrade-gui') }
    'linux-static-x86_64'  = @{ ordner = 'linux-static'; dateien = @('sbpupdowngrade') }
}

# Unix-Rechte im ZIP: Erzeugerseite + Rechte. PowerShell kennt kein `0o`-Präfix, deshalb hexadezimal
# (oktal 100644 = 0x81A4, oktal 100755 = 0x81ED).
$unixDatei = 0x81A4        # oktal 100644: lesbare Datei
$unixAusfuehrbar = 0x81ED  # oktal 100755: ausführbar

function SchreibEintrag($zip, [string]$name, [string]$quelle, [int]$modus) {
    $eintrag = $zip.CreateEntry($name, [System.IO.Compression.CompressionLevel]::Optimal)
    $eintrag.LastWriteTime = $zeitWert
    $stream = $eintrag.Open()
    try {
        $bytes = [IO.File]::ReadAllBytes($quelle)
        $stream.Write($bytes, 0, $bytes.Length)
    } finally { $stream.Dispose() }
    return $modus
}

# Unix-Modus in den Zentralverzeichnis-Eintrag schreiben (ZIP-Format, OFF 38 ab Eintragsanfang).
function SetzeModi([string]$zipPfad, [System.Collections.IDictionary]$modi) {
    $bytes = [IO.File]::ReadAllBytes($zipPfad)
    $ende = -1
    for ($i = $bytes.Length - 22; $i -ge 0; $i--) {
        if ($bytes[$i] -eq 0x50 -and $bytes[$i + 1] -eq 0x4B -and $bytes[$i + 2] -eq 0x05 -and $bytes[$i + 3] -eq 0x06) { $ende = $i; break }
    }
    if ($ende -lt 0) { throw 'ZIP-Endmarkenblock fehlt. / Cause: zip end-of-central-directory record missing' }

    $anzahl = [BitConverter]::ToUInt16($bytes, $ende + 10)
    $pos = [BitConverter]::ToUInt32($bytes, $ende + 16)
    $gesetzt = 0

    for ($lauf = 0; $lauf -lt $anzahl; $lauf++) {
        if ($bytes[$pos] -ne 0x50 -or $bytes[$pos + 1] -ne 0x4B -or $bytes[$pos + 2] -ne 0x01 -or $bytes[$pos + 3] -ne 0x02) {
            throw 'Zentralverzeichnis beschädigt. / Cause: corrupt central directory entry'
        }
        $nameLen = [BitConverter]::ToUInt16($bytes, $pos + 28)
        $extraLen = [BitConverter]::ToUInt16($bytes, $pos + 30)
        $kommentarLen = [BitConverter]::ToUInt16($bytes, $pos + 32)
        $name = [Text.Encoding]::UTF8.GetString($bytes, $pos + 46, $nameLen)

        # Erzeugerfeld: Unix (3) + ZIP-Format 2.0, damit unzip den Modus liest.
        $bytes[$pos + 4] = 20
        $bytes[$pos + 5] = 3

        $modus = if ($modi.Contains($name)) { $modi[$name] } else { $unixDatei }
        # Rechte in die oberen zwei Bytes des External-Attributes-Felds (uint32, Little Endian).
        $wert = [BitConverter]::GetBytes([uint32]([uint64]$modus * 65536))
        for ($k = 0; $k -lt 4; $k++) { $bytes[$pos + 38 + $k] = $wert[$k] }
        $gesetzt++

        $pos += 46 + $nameLen + $extraLen + $kommentarLen
    }

    [IO.File]::WriteAllBytes($zipPfad, $bytes)
    return $gesetzt
}

function Zip-Inhalte([string]$zipPfad) {
    $archiv = [IO.Compression.ZipFile]::OpenRead($zipPfad)
    try {
        $archiv.Entries | ForEach-Object {
            [PSCustomObject]@{
                Name   = $_.FullName
                Groesse = $_.Length
                Modus  = (($_.ExternalAttributes -shr 16) -band 0x1FF)
            }
        }
    } finally { $archiv.Dispose() }
}

New-Item -ItemType Directory -Force -Path $Out | Out-Null
$summen = @()

foreach ($tag in $ziele.Keys) {
    $ordner = Join-Path $Publish $ziele[$tag].ordner
    $name = "sbpupdowngrade-$Version-$tag.zip"
    $zipPfad = Join-Path $Out $name

    $modi = [ordered]@{}
    $archiv = [IO.Compression.ZipArchive]::new([IO.File]::Open($zipPfad, [IO.FileMode]::Create), [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($datei in $ziele[$tag].dateien) {
            $quelle = Join-Path $ordner $datei
            if (-not (Test-Path -LiteralPath $quelle)) { throw "Datei fehlt: $quelle / Cause: missing published file" }
            # `.exe` braucht unter Windows kein ausführbares Bit, die Linux-Dateien brauchen 755.
            $modus = if ($datei.EndsWith('.exe')) { $unixDatei } else { $unixAusfuehrbar }
            $null = SchreibEintrag $archiv $datei $quelle $modus
            $modi[$datei] = $modus
        }

        foreach ($datei in 'README.md', 'README.en.md') {
            $quelle = Join-Path $ordner $datei
            if (-not (Test-Path -LiteralPath $quelle)) { throw "Datei fehlt: $quelle / Cause: missing README" }
            $null = SchreibEintrag $archiv $datei $quelle $unixDatei
            $modi[$datei] = $unixDatei
        }

        foreach ($bild in 'oberflaeche-de.png', 'oberflaeche-en.png') {
            $quelle = Join-Path (Join-Path $ordner 'screenshots') $bild
            if (-not (Test-Path -LiteralPath $quelle)) { throw "Bild fehlt: $quelle / Cause: missing screenshot" }
            $null = SchreibEintrag $archiv "screenshots/$bild" $quelle $unixDatei
            $modi["screenshots/$bild"] = $unixDatei
        }
    } finally { $archiv.Dispose() }

    $gesetzt = SetzeModi $zipPfad $modi

    $hash = (Get-FileHash -LiteralPath $zipPfad -Algorithm SHA256).Hash.ToLower()
    $groesse = (Get-Item -LiteralPath $zipPfad).Length
    $summen += [PSCustomObject]@{ Name = $name; Groesse = $groesse; Hash = $hash }

    "=== $name ($groesse B, $gesetzt Einträge mit Modus) ==="
    foreach ($eintrag in (Zip-Inhalte $zipPfad)) {
        '   {0,-34} {1,10} B  modus={2}' -f $eintrag.Name, $eintrag.Groesse, [Convert]::ToString($eintrag.Modus, 8)
    }
    ''
}

$summenPfad = Join-Path $Out "SHA256SUMS-$Version.txt"
$zeilen = $summen | ForEach-Object { '{0}  {1}  {2} B' -f $_.Hash, $_.Name, $_.Groesse }
[IO.File]::WriteAllText($summenPfad, ($zeilen -join "`n") + "`n", (New-Object Text.UTF8Encoding($false)))

'Treffer: ' + $summen.Count + ' ZIP-Dateien'
$summen | ForEach-Object { '   {0}  {1,10} B  {2}' -f $_.Hash.Substring(0, 16), $_.Groesse, $_.Name }
"Summenliste: $summenPfad"
''
'ERGEBNIS: Release-Paketierung OK'
