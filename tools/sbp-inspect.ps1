# Unabhängiger Struktur-Check für .sbp-Dateien – liest die Datei ohne das C#-Tool.
# Prüft Header, Chunks, Body-TOC und zählt Mk-Stufen im dekomprimierten Body.
param(
    [Parameter(Mandatory = $true)][string]$Path
)
$ErrorActionPreference = 'Stop'
$d = [IO.File]::ReadAllBytes($Path)
$ok = $true
function Check([bool]$cond) { if (-not $cond) { $script:ok = $false } }
"file = $Path"
"file size = $($d.Length)"

function Get-Str([byte[]]$d, [int]$o) {
    $len = [BitConverter]::ToInt32($d, $o)
    if ($len -eq 0) { return @{ value = ''; next = $o + 4 } }
    if ($len -gt 0) {
        $s = [Text.Encoding]::UTF8.GetString($d, $o + 4, $len - 1)
        return @{ value = $s; next = $o + 4 + $len }
    }
    $bytes = -$len * 2
    $s = [Text.Encoding]::Unicode.GetString($d, $o + 4, $bytes - 2)
    return @{ value = $s; next = $o + 4 + $bytes }
}

# ---------------- Dateikopf ----------------
$o = 0
$hdrVersion = [BitConverter]::ToUInt32($d, $o); $o += 4
$saveVersion = [BitConverter]::ToUInt32($d, $o); $o += 4
$buildVersion = [BitConverter]::ToUInt32($d, $o); $o += 4
$dimX = [BitConverter]::ToUInt32($d, $o); $o += 4
$dimY = [BitConverter]::ToUInt32($d, $o); $o += 4
$dimZ = [BitConverter]::ToUInt32($d, $o); $o += 4
"headerVersion=$hdrVersion saveVersion=$saveVersion buildVersion=$buildVersion dims=$dimX,$dimY,$dimZ"

$count = [BitConverter]::ToUInt32($d, $o); $o += 4
$ingredients = @()
for ($i = 0; $i -lt $count; $i++) {
    $lvl = Get-Str $d $o; $o = $lvl.next
    $p = Get-Str $d $o; $o = $p.next
    $qty = [BitConverter]::ToUInt32($d, $o); $o += 4
    $ingredients += , @{ qty = $qty; path = $p.value }
}
"ingredients: $count"
foreach ($ing in $ingredients) { "  {0,5} x {1}" -f $ing.qty, (($ing.path -split '\.')[-1]) }
"ingredient sum: $(($ingredients | Measure-Object -Property qty -Sum).Sum)"

$count = [BitConverter]::ToUInt32($d, $o); $o += 4
$recipes = @()
for ($i = 0; $i -lt $count; $i++) {
    $lvl = Get-Str $d $o; $o = $lvl.next
    $p = Get-Str $d $o; $o = $p.next
    $recipes += $p.value
}
"buildableRecipes: $count"
foreach ($r in ($recipes | Where-Object { $_ -match 'Conveyor(Belt|Lift)Mk' })) { "  $(($r -split '\.')[-1])" }
"recipe duplicates: $(($recipes | Group-Object | Where-Object Count -gt 1).Count)"

$svdVersion = [BitConverter]::ToUInt32($d, $o); $o += 4
$ue4 = [BitConverter]::ToUInt32($d, $o); $o += 4
$ue5 = [BitConverter]::ToUInt32($d, $o); $o += 4
$licensee = [BitConverter]::ToUInt32($d, $o); $o += 4
$engMajor = [BitConverter]::ToUInt16($d, $o); $o += 2
$engMinor = [BitConverter]::ToUInt16($d, $o); $o += 2
$engPatch = [BitConverter]::ToUInt16($d, $o); $o += 2
$engChange = [BitConverter]::ToUInt32($d, $o); $o += 4
$branch = Get-Str $d $o; $o = $branch.next
"engine UE4=$ue4 UE5=$ue5 licensee=$licensee engine=$engMajor.$engMinor.$engPatch changelist=$engChange branch=$($branch.value)"
$cvCount = [BitConverter]::ToUInt32($d, $o); $o += 4
for ($i = 0; $i -lt $cvCount; $i++) { $o += 8 + 8 + 4 }
"header ends at $o"

# ---------------- Chunks ----------------
$all = New-Object IO.MemoryStream
while ($o -lt $d.Length) {
    $tag = [BitConverter]::ToUInt32($d, $o); $o += 4
    $chunkVer = [BitConverter]::ToUInt32($d, $o); $o += 4
    $maxChunk = [BitConverter]::ToUInt32($d, $o); $o += 4
    $reserved = [BitConverter]::ToUInt32($d, $o); $o += 4
    $algo = $d[$o]; $o += 1
    $c1 = [BitConverter]::ToUInt64($d, $o); $o += 8
    $u1 = [BitConverter]::ToUInt64($d, $o); $o += 8
    $c2 = [BitConverter]::ToUInt64($d, $o); $o += 8
    $u2 = [BitConverter]::ToUInt64($d, $o); $o += 8
    $consistent = ($c1 -eq $c2) -and ($u1 -eq $u2)
    Check $consistent
    "  tag={0:x8} ver={1:x8} maxChunk={2} reserved={3} algo={4} compressed={5} uncompressed={6} consistent={7}" -f `
        $tag, $chunkVer, $maxChunk, $reserved, $algo, $c1, $u1, $consistent
    $slice = [byte[]]$d[$o..($o + $c1 - 1)]
    $ms = New-Object IO.MemoryStream (, $slice)
    $zs = New-Object IO.Compression.ZLibStream ($ms, [IO.Compression.CompressionMode]::Decompress)
    $zs.CopyTo($all)
    $zs.Dispose(); $ms.Dispose()
    $o += $c1
}
$body = $all.ToArray()
$consumedOk = ($o -eq $d.Length); Check $consumedOk
"body size = $($body.Length) (decompressed), file consumed to offset $o of $($d.Length) consumedOk=$consumedOk"

# ---------------- Body-TOC ----------------
$bo = 0
$fullSize = [BitConverter]::ToUInt32($body, $bo); $bo += 4
$objectHeadersSize = [BitConverter]::ToUInt32($body, $bo); $bo += 4
$objectTotal = [BitConverter]::ToUInt32($body, $bo); $bo += 4
$fullSizeOk = ($fullSize + 4 -eq $body.Length); Check $fullSizeOk
"fullSize=$fullSize objectHeadersSize=$objectHeadersSize count=$objectTotal fullSizeOk=$fullSizeOk"

$headers = @()
for ($i = 0; $i -lt $objectTotal; $i++) {
    $type = [BitConverter]::ToUInt32($body, $bo); $bo += 4
    $h = @{ kind = $type }
    $a = Get-Str $body $bo; $bo = $a.next; $h.typePath = $a.value
    $a = Get-Str $body $bo; $bo = $a.next; $h.rootObject = $a.value
    $a = Get-Str $body $bo; $bo = $a.next; $h.instanceName = $a.value
    $h.flags = [BitConverter]::ToUInt32($body, $bo); $bo += 4
    if ($type -eq 1) {
        $bo += 4 + 4 * 4 + 3 * 4 + 3 * 4 + 4      #/classIndex, +/netId, Import/Export+ExportFlags
    }
    else {
        $a = Get-Str $body $bo; $bo = $a.next; $h.parentActor = $a.value
    }
    $headers += $h
}
$headersExpected = 8 + $objectHeadersSize
$headersOk = ($bo -eq $headersExpected); Check $headersOk
"headers end at $bo expected $headersExpected headersOk=$headersOk"

$allObjectsSize = [BitConverter]::ToUInt32($body, $bo); $bo += 4
$objectCount = [BitConverter]::ToUInt32($body, $bo); $bo += 4
"allObjectsSize=$allObjectsSize objectCount=$objectCount"
# allObjectsSize zählt das objectCount-Feld mit (analog zu objectHeadersSize, das objectCount ebenfalls enthält).
$objectsStart = $bo - 4
for ($i = 0; $i -lt $objectCount; $i++) {
    $size = [BitConverter]::ToUInt32($body, $bo); $bo += 4
    $bo += $size
}
$sizesOk = (($bo - $objectsStart) -eq $allObjectsSize)
$bodyEndOk = ($bo -eq $body.Length)
Check $sizesOk; Check $bodyEndOk
"object walk end=$bo sizesOk=$sizesOk bodyEndOk=$bodyEndOk"

# ---------------- Inhalt ----------------
"--- Band-/Aufzug-Klassen (Objektköpfe) ---"
$headers | Where-Object { $_.typePath -match 'Conveyor(Belt|Lift)Mk' } |
    Group-Object { ($_.typePath -split '\.')[-1] } | Sort-Object Name |
    ForEach-Object { "  {0,4} x {1}" -f $_.Count, $_.Name }

"--- Mk-Token im dekomprimierten Body ---"
$text = [Text.Encoding]::UTF8.GetString($body)
foreach ($tier in 1..6) {
    $belt = ([regex]::Matches($text, "ConveyorBeltMk$tier")).Count
    $lift = ([regex]::Matches($text, "ConveyorLiftMk$tier")).Count
    if ($belt -or $lift) { "  Mk$tier : Belt $belt, Lift $lift" }
}
foreach ($tier in 1..6) {
    $recipes = ([regex]::Matches($text, "Recipe_Conveyor(?:Belt|Lift)Mk$tier")).Count
    if ($recipes) { "  Recipe_*Mk$tier im Body: $recipes" }
}
$unknownTier = ([regex]::Matches($text, 'Conveyor(?:Belt|Lift)Mk[7-9]')).Count
Check ($unknownTier -eq 0)
"unbekannte Stufen 7..9: $unknownTier"

if ($ok) { 'ERGEBNIS: Struktur-Prüfung OK'; exit 0 }
'ERGEBNIS: Struktur-Prüfung FEHLER (siehe Ok-Flags oben)'; exit 1
