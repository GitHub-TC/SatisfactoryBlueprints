# Body-Vergleich: zerlegt zwei .sbp-Dateien und vergleicht den dekomprimierten Body Byte für Byte.
# Erwartung nach einer Band-Bearbeitung: nur die Ziffer in ConveyorBeltMkN / ConveyorLiftMkN weicht ab.
param(
    [Parameter(Mandatory = $true)][string]$PathA,
    [Parameter(Mandatory = $true)][string]$PathB,
    [int]$Show = 20
)
$ErrorActionPreference = 'Stop'

function Get-Str([byte[]]$d, [int]$p) {
    $len = [BitConverter]::ToInt32($d, $p)
    if ($len -eq 0) { return $p + 4 }
    if ($len -gt 0) { return $p + 4 + $len }
    return $p + 4 + (-$len * 2)
}

function Get-Body([string]$path) {
    $d = [IO.File]::ReadAllBytes($path)
    $o = 24                                   # 6 x uint32: Header-/Save-/BuildVersion, Design X/Y/Z
    $count = [BitConverter]::ToUInt32($d, $o); $o += 4
    for ($i = 0; $i -lt $count; $i++) { $o = Get-Str $d $o; $o = Get-Str $d $o; $o += 4 }
    $count = [BitConverter]::ToUInt32($d, $o); $o += 4
    for ($i = 0; $i -lt $count; $i++) { $o = Get-Str $d $o; $o = Get-Str $d $o }
    $o += 4 + 4 + 4 + 4 + 6 + 4              # SaveObjectVersionData: Versionen + Engine-Nummer + Changelist
    $o = Get-Str $d $o                       # Branch
    $cvCount = [BitConverter]::ToUInt32($d, $o); $o += 4
    for ($i = 0; $i -lt $cvCount; $i++) { $o += 8 + 8 + 4 }
    $headerEnd = $o
    $all = New-Object IO.MemoryStream
    while ($o -lt $d.Length) {
        $o += 4 + 4 + 4 + 4 + 1              # Tag, Chunk-Version, maxChunk, reserviert, Algorithmus
        $c1 = [BitConverter]::ToUInt64($d, $o); $o += 8
        $o += 8 + 8 + 8                      # komprimiert/unkomprimiert, je doppelt
        $slice = [byte[]]$d[$o..($o + $c1 - 1)]
        $ms = New-Object IO.MemoryStream (, $slice)
        $zs = New-Object IO.Compression.ZLibStream ($ms, [IO.Compression.CompressionMode]::Decompress)
        $zs.CopyTo($all)
        $zs.Dispose(); $ms.Dispose()
        $o += $c1
    }
    if ($o -ne $d.Length) { throw "Dateiende nicht erreicht (Offset $o von $($d.Length)): $path" }
    return @{ headerEnd = $headerEnd; body = $all.ToArray() }
}

$a = Get-Body $PathA
$b = Get-Body $PathB
"A = $PathA  Body $($a.body.Length) Bytes (Dateikopf bis $($a.headerEnd))"
"B = $PathB  Body $($b.body.Length) Bytes (Dateikopf bis $($b.headerEnd))"

if ($a.body.Length -ne $b.body.Length) {
    "ERGEBNIS: UNTERSCHIEDLICHE BODY-LAENGE"
    exit 1
}

$diffs = New-Object Collections.Generic.List[object]
for ($i = 0; $i -lt $a.body.Length; $i++) {
    if ($a.body[$i] -ne $b.body[$i]) { $diffs.Add($i) }
}

$onlyTierDigits = $true
foreach ($i in $diffs) {
    $ca = $a.body[$i]; $cb = $b.body[$i]
    $isTierDigit = ($ca -ge 0x31 -and $ca -le 0x36) -and ($cb -ge 0x31 -and $cb -le 0x36) -and
        ([Text.Encoding]::UTF8.GetString($a.body, [Math]::Max(0, $i - 8), 8) -match 'Mk$')
    if (-not $isTierDigit) { $onlyTierDigits = $false }
}

"Byte-Abweichungen im Body: $($diffs.Count) / $($a.body.Length)"
"Alle Abweichungen sind Mk-Stufen-Ziffern: $onlyTierDigits"

foreach ($i in ($diffs | Select-Object -First $Show)) {
    $from = [Math]::Max(0, $i - 28)
    $ctxA = [Text.Encoding]::UTF8.GetString($a.body, $from, 60) -replace '[^\x20-\x7E]', '.'
    $ctxB = [Text.Encoding]::UTF8.GetString($b.body, $from, 60) -replace '[^\x20-\x7E]', '.'
    "  offset $i"
    "    A: $ctxA"
    "    B: $ctxB"
}

if ($diffs.Count -eq 0) { "ERGEBNIS: Body identisch" }
elseif ($onlyTierDigits) { "ERGEBNIS: nur Stufen-Ziffern unterschieden sich" }
else { "ERGEBNIS: Abweichungen über die Stufen-Ziffern hinaus – prüfen!" ; exit 1 }
