# Stapel-Test: ganze Verzeichnisse in einem Durchlauf - Fehlerisolierung, Kollisionsschutz,
# Testlauf ohne Schreiben, .sbpcfg mitnehmen, Unterordner an/aus.
# -Tool zeigt in der Rust-Fassung auf target\release\sbpupdowngrade.exe.
param(
    [string]$Blueprint = (Join-Path (Split-Path -Parent $PSScriptRoot) 'test\4x Mixer Mk6.sbp'),
    [string]$Tool = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade.exe'),
    [string]$Work = 'T:\TEMP\opencode\sbpupdowngrade-batch',
    [switch]$Full
)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

$failures = 0

function Check([string]$title, [bool]$ok, [string]$detail = '') {
    if ($ok) { Write-Output "  OK   $title" }
    else { Write-Output "  FEHLER  $title $detail"; $script:failures++ }
}

function RunDir([string]$title, [int]$expectExit, [array]$cmdArgs, [string]$expectText = '') {
    Write-Output "===== $title (erwarteter Exit-Code $expectExit) ====="
    $output = & $Tool @cmdArgs 2>&1
    $code = $LASTEXITCODE
    if ($Full) { $output | ForEach-Object { "  $_" } }
    else { $output | Select-String -Pattern 'Stapel|gefunden|Fehler|Warnung|übersprungen|Block|--dry-run' | ForEach-Object { "  $($_.Line.Trim())" } }
    $joined = ($output | Out-String)
    $textOk = ($expectText -eq '') -or ($joined -match [regex]::Escape($expectText))
    if ($code -eq $expectExit -and $textOk) { Write-Output "  OK (exit=$code)" }
    else { Write-Output "  FAIL (exit=$code, erwartet $expectExit, Text erwartet: '$expectText')"; $script:failures++ }
}

function Fresh([string]$name) {
    $dir = Join-Path $Work $name
    Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $dir | Out-Null

    foreach ($file in 'A', 'B') {
        Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir "$file.sbp") -Force
        Copy-Item -LiteralPath ($Blueprint -replace '\.sbp$', '.sbpcfg') -Destination (Join-Path $dir "$file.sbpcfg") -Force
    }

    $sub = Join-Path $dir 'unterordner'
    New-Item -ItemType Directory -Force -Path $sub | Out-Null
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $sub 'C.sbp') -Force
    Copy-Item -LiteralPath ($Blueprint -replace '\.sbp$', '.sbpcfg') -Destination (Join-Path $sub 'C.sbpcfg') -Force

    return $dir
}

function Written($dir) {
    Get-ChildItem -LiteralPath $dir -Recurse -Filter '*.sbp' |
        Where-Object { $_.Name -match '\[Mk\d\]' } | ForEach-Object { $_.Name }
}

Remove-Item -LiteralPath $Work -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Work | Out-Null

# ------------------------------------------------------------------ info auf Ordner
$dir = Fresh 'info'
Write-Output '===== info über Verzeichnis ====='
$infoOut = & $Tool info $dir 2>&1
$infoCode = $LASTEXITCODE
$infoText = $infoOut | Out-String
$infoOut | Select-String -Pattern 'Verzeichnis|gefunden|Bänder:' | ForEach-Object { "  $($_.Line.Trim())" }
Check 'infoExit-Code 0' ($infoCode -eq 0) "(exit=$infoCode)"
Check 'alle drei Blueprints aufgelistet' ($infoText -match 'A\.sbp' -and $infoText -match 'B\.sbp' -and $infoText -match 'unterordner' )

# ------------------------------------------------------------------ Stapel läuft
$dir = Fresh 'stapel'
RunDir 'Verzeichnis +1' 0 @($dir, '+1') 'geschrieben'
$targets = Written $dir
Check 'drei Ergebnisse geschrieben' ($targets.Count -eq 3) ($targets -join ', ')
Check 'Unterordner mitgenommen' (Test-Path -LiteralPath (Join-Path $dir 'unterordner\C [Mk6].sbp'))
Check '.sbpcfg mitgenommen' (Test-Path -LiteralPath (Join-Path $dir 'A.sbpcfg') -PathType Leaf)
Check 'Zielname trägt die Mark-Stufe' ($targets -notcontains 'A.sbp')

# Testlauf schreibt nichts
$dir = Fresh 'testlauf'
RunDir 'Verzeichnis +1 --dry-run' 0 @($dir, '+1', '--dry-run') '--dry-run'
Check 'Testlauf schreibt keine Blueprints' ((Written $dir).Count -eq 0)
Check 'Unterordner bleibt unverändert' ((Get-ChildItem -LiteralPath (Join-Path $dir 'unterordner') -Filter '*.sbp').Count -eq 1)

# ohne Unterordner
$dir = Fresh 'flach'
RunDir 'Verzeichnis -1 --no-recursive' 0 @($dir, '-1', '--no-recursive') 'Stapel'
Check 'nur oberste Ebene bearbeitet' ((Written $dir).Count -eq 2)
Check 'Unterordner unberührt' ((Get-ChildItem -LiteralPath (Join-Path $dir 'unterordner') -Filter '*.sbp').Count -eq 1)

# ------------------------------------------------------------------ kaputte Datei stoppt nichts
$dir = Fresh 'kaputt'
Set-Content -LiteralPath (Join-Path $dir 'kaputt.sbp') -Value 'kein Blueprint, nur Text' -Encoding ascii
RunDir 'kaputte Datei im Stapel' 2 @($dir, '+1') 'Fehler'
Check 'gute Dateien trotzdem geschrieben' ((Written $dir).Count -eq 3) ((Written $dir) -join ', ')

# ------------------------------------------------------------------ Kollisionen schützen Quellen
$dir = Fresh 'kollision'
Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir 'A [Mk6].sbp') -Force
$before = (Get-FileHash -LiteralPath (Join-Path $dir 'A [Mk6].sbp')).Hash
RunDir 'Zielname ist selbst eine Quelldatei' 0 @($dir, '+1') 'Stapel'
$after = (Get-FileHash -LiteralPath (Join-Path $dir 'A [Mk6].sbp')).Hash
Check 'Quelle mit Zielform nicht überschrieben' ($before -eq $after)
Check 'andere Dateien geschrieben' ((Written $dir).Count -ge 2) ((Written $dir) -join ', ')

# zwei Quellen, ein Zielname: eine Quelle darf nicht verdeckt werden
$dir = Fresh 'gleiches-ziel'
Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir 'A [Mk5].sbp') -Force
Copy-Item -LiteralPath ($Blueprint -replace '\.sbp$', '.sbpcfg') -Destination (Join-Path $dir 'A [Mk5].sbpcfg') -Force
Remove-Item -LiteralPath (Join-Path $dir 'B.sbp') -Force
RunDir 'zwei Quellen, ein Zielname' 0 @($dir, '+1') 'Stapel'
Check 'beide Quelldateien noch vorhanden' ((Test-Path -LiteralPath (Join-Path $dir 'A.sbp')) -and (Test-Path -LiteralPath (Join-Path $dir 'A [Mk5].sbp')))
Check 'Ziel nur einmal geschrieben' (Test-Path -LiteralPath (Join-Path $dir 'A [Mk6].sbp'))

# ------------------------------------------------------------------ vorhandene Ergebnisse in Ruhe lassen
$dir = Fresh 'ueberschreiben'
RunDir 'erster Durchlauf' 0 @($dir, '-3') 'geschrieben'
$firstHash = (Get-FileHash -LiteralPath (Join-Path $dir 'A [Mk3].sbp')).Hash

Write-Output '===== zweiter Durchlauf --no-overwrite ====='
$second = & $Tool $dir '-3' '--no-overwrite' 2>&1
$secondCode = $LASTEXITCODE
$secondText = $second | Out-String
$second | Select-String -Pattern 'Stapel|übersprungen' | ForEach-Object { "  $($_.Line.Trim())" }
Check 'Exit-Code 0 trotz Überspringen' ($secondCode -eq 0) "(exit=$secondCode)"
Check 'vorhandenes Ergebnis nicht erneut geschrieben' ((Get-FileHash -LiteralPath (Join-Path $dir 'A [Mk3].sbp')).Hash -eq $firstHash)
Check '--no-overwrite zählt als übersprungen' ($secondText -match 'übersprungen')

# ------------------------------------------------------------------ Sicherung bei Originale überschreiben
$dir = Fresh 'inplace'
RunDir 'Originale überschreiben' 0 @($dir, '-1', '--in-place') '.sbp.bak'
Check 'Sicherung .sbp.bak angelegt' (Test-Path -LiteralPath (Join-Path $dir 'A.sbp.bak'))
Check 'Original überschrieben (keine [MkN]-Kopie)' ((Written $dir).Count -eq 0)

# ------------------------------------------------------------------ -o ist im Stapel nicht erlaubt
$dir = Fresh 'option-o'
RunDir '-o bei Verzeichnis ablehnen' 2 @($dir, '+1', '-o', 'Ziel.sbp') 'nicht möglich'

Write-Output ''
if ($failures -eq 0) { Write-Output 'Stapel-Test: alle Fälle OK' } else { Write-Output "Stapel-Test: $failures Fehler" }
exit ([bool]$failures)
