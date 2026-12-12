# Rundlauf-Test: -N und danach +N (bzw. +N/-N) auf den Test-Blueprint, dann Body-Vergleich gegen das Original.
# Erwartung: ohne Klemmung (Mk1/Mk6-Grenze) ist der Body danach Byte für Byte identisch;
#           mit Klemmung unterscheiden sich ausschließlich die Stufen-Ziffern.
# -Tool zeigt in der Rust-Fassung auf target\release\sbpupdowngrade.exe.
param(
    [string]$Blueprint = (Join-Path (Split-Path -Parent $PSScriptRoot) 'test\4x Mixer Mk6.sbp'),
    [string]$Tool = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade.exe'),
    [string]$Out = 'T:\TEMP\opencode\sbpupdowngrade-test'
)
$ErrorActionPreference = 'Continue'

# UTF-8 für Kind-Ausgabe (sonst Umlaute als '?' in der Konsole / Umleitung).
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

$diff = Join-Path (Split-Path -Parent $PSCommandPath) 'sbp-diff-body.ps1'
Remove-Item -LiteralPath $Out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Out | Out-Null

$name = [IO.Path]::GetFileNameWithoutExtension($Blueprint)
$src = Join-Path $Out ([IO.Path]::GetFileName($Blueprint))
Copy-Item -LiteralPath $Blueprint -Destination $src -Force
$sidecarIn = $Blueprint -replace '\.sbp$', '.sbpcfg'
if (Test-Path -LiteralPath $sidecarIn) {
    Copy-Item -LiteralPath $sidecarIn -Destination ($src -replace '\.sbp$', '.sbpcfg') -Force
}

# Nur die automatisch benannten Ergebnis Dateien ("$name [MkN].sbp").
function Get-Newest([string]$base) {
    Get-ChildItem -LiteralPath $Out -File |
        Where-Object { $_.Name -match ('^' + [regex]::Escape($base) + ' \[Mk\d\]\.sbp$') } |
        Sort-Object LastWriteTime, Name |
        Select-Object -Last 1
}

# (Delta1, Delta2, Erwartung: 'identisch', 'stufen' oder 'anders', weitere Optionen)
# Der Fall mit --no-pipes prüft, dass die Rohre unberührt bleiben und der Rundlauf
# trotzdem byte-identisch zurückkommt; ohne ihn laufen Rohre + Pumpen durch die
# Längen-ändernde Klassenumbenennung (Mk2 -> Mk1 -> Mk2) und müssen ebenfalls exakt treffen.
# '+2 dann -2' endet bewusst ANDERS als das Original: die Rohre wechseln beim -2 von Mk2
# auf Mk1 (Untergrenze Mk1) und kehren nicht auf Mk2 zurück – andere Body-Länge ist hier korrekt.
$cases = @(
    @('-1', '+1', 'identisch', @()),
    @('-1', '+1', 'identisch', @('--no-pipes')),
    @('-3', '+3', 'identisch', @()),
    @('+2', '-2', 'anders', @()),
    @('-10', '+10', 'stufen', @())
)

$failures = 0
foreach ($case in $cases) {
    $d1 = $case[0]; $d2 = $case[1]; $expect = $case[2]

    # @() ist Pflicht: die Zuweisung aus einem if-Ausdruck löst ein ein-elementiges Array zu einem
    # String auf, und ein String wird beim Weiterreichen (@extra) zeichenweise zerlegt – die
    # Kommandozeile bekam dann statt '--no-pipes' nur ein '-' geliefert.
    $extra = @()
    if ($case.Count -gt 3) { $extra = @($case[3]) }

    # Alte Ergebnisse dieser Datei weg: sonst könnte ein Rest aus dem Fall zuvor als Treffer zählen.
    Get-ChildItem -LiteralPath $Out -File |
        Where-Object { $_.Name -match ('^' + [regex]::Escape($name) + ' \[Mk\d\]\.sbp$') } |
        Remove-Item -Force

    Write-Output "===== Rundlauf $d1 dann $d2 $(if ($extra) { "(Extras: $($extra -join ' '))" }) (erwartet: $expect) ====="

    & $Tool $src $d1 '--validate' @extra 2>&1 | ForEach-Object { "  $_" }
    $mid = Get-Newest $name
    if (-not $mid) { Write-Output "  FAIL: Zwischen Datei nicht gefunden"; $failures++; continue }

    & $Tool $mid.FullName $d2 '--validate' @extra 2>&1 | ForEach-Object { "  $_" }
    $end = Get-Newest $name
    if (-not $end) { Write-Output "  FAIL: Ergebnis Datei nicht gefunden"; $failures++; continue }

    Write-Output "  --- Body-Vergleich Original <-> $($end.Name) ---"
    $dout = & pwsh -NoProfile -File $diff -PathA $src -PathB $end.FullName -Show 6 2>&1
    $dout | ForEach-Object { "  $_" }

    $verdict = ($dout | Select-String -Pattern 'ERGEBNIS: ' | Select-Object -Last 1).Line
    $ok = ($expect -eq 'identisch' -and $verdict -match 'Body identisch') -or
         ($expect -eq 'stufen' -and $verdict -match 'nur Stufen-Ziffern') -or
         ($expect -eq 'anders' -and $verdict -notmatch 'Body identisch')
    if ($ok) { Write-Output "  OK" } else { Write-Output "  FAIL (erwartet: $expect)"; $failures++ }
    Write-Output ''
}

Write-Output "Rundlauf-Test: $(if ($failures -eq 0) { 'alle Fälle OK' } else { "$failures FAIL" })"
exit $failures
