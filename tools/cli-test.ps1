# CLI-Test: alle Aufrufformen inklusive Fehlerfälle, mit erwartetem Exit-Code.
# Seit 1.1 zusätzlich: Sprachumschaltung (--lang / Umgebungsvariable), Fehlererklärungen, Rohr-Optionen.
# In der Rust-Fassung zeigt -Tool standardmäßig auf target\release\sbpupdowngrade.exe;
# -Tool <C#-exe> fährt dieselben Fälle gegen die C#-Fassung (für Vergleiche siehe parity-check.ps1).
param(
    [string]$Blueprint = (Join-Path (Split-Path -Parent $PSScriptRoot) 'test\4x Mixer Mk6.sbp'),
    [string]$Tool = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade.exe'),
    [string]$Out = 'T:\TEMP\opencode\sbpupdowngrade-cli',
    [switch]$Full
)
$ErrorActionPreference = 'Continue'

# Das Tool schreibt UTF-8; ohne Umstellung liest PowerShell Kind-Ausgabe in der OEM-Codepage
# und Umlaute werden zu '?'.
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

Remove-Item -LiteralPath $Out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$src = Join-Path $Out ([IO.Path]::GetFileName($Blueprint))
Copy-Item -LiteralPath $Blueprint -Destination $src -Force
Copy-Item -LiteralPath ($Blueprint -replace '\.sbp$', '.sbpcfg') -Destination ($src -replace '\.sbp$', '.sbpcfg') -Force

$failures = 0

function Case([string]$title, [int]$expectExit, [array]$cmdArgs, [string]$expectText = '') {
    Write-Output "===== $title (erwarteter Exit-Code $expectExit) ====="
    $output = & $Tool @cmdArgs 2>&1
    $code = $LASTEXITCODE
    if ($Full) { $output | ForEach-Object { "  $_" } }
    else {
        $output | Select-String -Pattern ('geschrieben|überschrieben|Nachkontrolle|Fehler|Verwendung|WARN|Warnung|' +
            'written|skipped|blob check|Error:|Usage|Warning|Rohre|Pipes|Pumpen|Pumps') | ForEach-Object { "  $($_.Line.Trim())" }
    }
    $joined = ($output | Out-String)
    $textOk = ($expectText -eq '') -or ($joined -match [regex]::Escape($expectText))
    if ($code -eq $expectExit -and $textOk) { Write-Output "  OK (exit=$code)" }
    else { Write-Output "  FAIL (exit=$code, erwartet $expectExit, Text erwartet: '$expectText')"; $script:failures++ }
}

Case 'info' 0 @('info', $src) 'Header:'
Case 'info: Rohr- und Pumpen-Katalog' 0 @('info', $src) 'Rohre nach Mark'
Case 'info --validate' 0 @('info', $src, '--validate') 'Blob-Prüfung'
Case 'info --verbose' 0 @('info', $src, '--verbose') 'Desc_FicsiteMesh'
Case 'info --dump 13' 0 @('info', $src, '--dump', '13') 'mSplineData'
Case '+2 (Standardname)' 0 @($src, '+2') '[Mk6].sbp'
Case '+2 --dry-run' 0 @($src, '+2', '--dry-run') '--dry-run'
Case '-2 --validate' 0 @($src, '-2', '--validate') 'Blob-Prüfung'
Case '-10 (Klemmung auf Mk1)' 0 @($src, '-10') '[Mk1].sbp'
Case '+10 (Klemmung auf Mk6)' 0 @($src, '+10') '[Mk6].sbp'
Case '-M (Platzhalter für -1)' 0 @($src, '-M', '--dry-run') 'Mk5'
Case '-1 --no-pipes (Rohre bleiben)' 0 @($src, '-1', '--no-pipes') '[Mk5].sbp'
Case '--keep-cost' 0 @($src, '-1', '--keep-cost') '--keep-cost: Kostenliste bleibt unverändert.'
Case '-o eigene Zieldatei' 0 @($src, '-1', '-o', (Join-Path $Out 'custom.sbp')) 'custom.sbpcfg'
Case '--in-place (mit .bak)' 0 @($src, '+1', '--in-place') '.sbp.bak'
Case 'Delta 0' 2 @($src, '0') 'Delta 0'
Case 'Delta unsinnig' 2 @($src, '++') 'ist keine Zahl'
Case 'Datei fehlt' 2 @((Join-Path $Out 'gibt-es-nicht.sbp'), '+1') 'Datei nicht gefunden'
Case 'unbekannte Option' 2 @($src, '+1', '--quatsch') 'Unbekannte Option'
Case '-o ohne Dateinamen' 2 @($src, '+1', '-o') 'erwartet einen Dateinamen'
Case 'ohne Argumente (Hilfe)' 1 @() 'Verwendung:'
Case '--help' 0 @('--help') 'Verwendung:'
Case '--version (Fassung)' 0 @('--version') 'sbpupdowngrade 0.9.0'
Case '-V (Kurzform)' 0 @('-V') 'sbpupdowngrade 0.9.0'

# ---- Sprache -----------------------------------------------------------------

Case 'info --lang en' 0 @('info', $src, '--lang', 'en') 'Pipes by mark'
Case '--help --lang en' 0 @('--help', '--lang', 'en') 'Usage:'
Case '--lang=en (Kurzform)' 0 @('info', $src, '--lang=en') 'Pipes by mark'
Case 'Fehler auf Englisch (--lang en)' 2 @((Join-Path $Out 'gibt-es-nicht.sbp'), '+1', '--lang', 'en') 'Error:'
Case 'ungültige Sprache' 2 @('info', $src, '--lang', 'russisch') 'Sprache'

Write-Output '===== Sprache über SBPUPDOWNGRADE_LANG ====='
$env:SBPUPDOWNGRADE_LANG = 'en'
$envOut = & $Tool (Join-Path $Out 'gibt-es-nicht.sbp') '+1' 2>&1
Remove-Item -LiteralPath 'Env:SBPUPDOWNGRADE_LANG' -ErrorAction SilentlyContinue
if (($envOut | Out-String) -match 'Error:') { Write-Output '  OK (englische Meldung ohne --lang)' }
else { Write-Output '  FAIL (keine englische Meldung)'; $failures++ }

# ---- Fehler mit Erklärung -----------------------------------------------------

# Absichtliche Beschädigung: ein Byte mitten in den Chunk-Daten kippen; das Werkzeug
# muss dann Fehlermeldung UND eingerückte Erklärung (7 Leerzeichen) zeigen.
$broken = Join-Path $Out 'kaputt.sbp'
$bytes = [IO.File]::ReadAllBytes($src)
$at = [int]($bytes.Length * 0.6)
$bytes[$at] = $bytes[$at] -bxor 0xA5
[IO.File]::WriteAllBytes($broken, $bytes)

Write-Output '===== kaputte Datei: Fehler + Erklärung (deutsch) ====='
# 2>&1 liefert Fremd-stderr als ErrorRecord – zuerst in reine Texte verwandeln.
$brokenOut = & $Tool $broken '+1' 2>&1 | ForEach-Object { "$_" }
$brokenCode = $LASTEXITCODE
$explLines = @($brokenOut | Where-Object { $_ -match '^ {7}\S' })
$textJoined = ($brokenOut | Out-String)
if ($brokenCode -ne 0 -and $textJoined -match 'Fehler:') {
    if ($explLines.Count -gt 0) { Write-Output "  OK (exit=$brokenCode, Erklärung: $($explLines[0].Trim()))" }
    else { Write-Output "  FAIL: Erklärungszeile fehlt (exit=$brokenCode)"; $failures++ }
}
else { Write-Output "  FAIL (exit=$brokenCode – Beschädigung wurde nicht bemerkt?)"; $failures++ }

Write-Output '===== kaputte Datei: Fehler + Erklärung (englisch) ====='
$brokenEn = & $Tool $broken '+1' '--lang' 'en' 2>&1 | ForEach-Object { "$_" }
$brokenEnCode = $LASTEXITCODE
$explEn = @($brokenEn | Where-Object { $_ -match '^ {7}\S' })
$textEn = ($brokenEn | Out-String)
if ($brokenEnCode -ne 0 -and $textEn -match 'Error:') {
    if ($explEn.Count -gt 0) { Write-Output "  OK (exit=$brokenEnCode, cause line present)" }
    else { Write-Output "  FAIL: explanation line missing (exit=$brokenEnCode)"; $failures++ }
}
else { Write-Output "  FAIL (exit=$brokenEnCode)"; $failures++ }

Write-Output ''
Write-Output 'Dateien im Testordner:'
Get-ChildItem -LiteralPath $Out -File | ForEach-Object { "  $($_.Name)  $($_.Length) Bytes" }
Write-Output ''
Write-Output "CLI-Test: $(if ($failures -eq 0) { 'alle Fälle OK' } else { "$failures FAIL" })"
exit $failures
