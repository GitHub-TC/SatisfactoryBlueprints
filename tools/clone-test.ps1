# Klon-Nachweis: zeigt, dass Git dieses Repo so klont, wie es versioniert ist -
# Testdateien byte-identisch, Textdateien durchweg LF, Bau und alle Suiten im Klon genauso gruen.
# Noetig, weil dieser Rechner systemweit auf core.autocrlf = true steht: die lokale Repo-Config wirkt
# in einem Klon nicht, dort schuetzt nur die versionierte .gitattributes.
# Erwartung nach jedem Lauf: Exit 0 und "ERGEBNIS: Klon-Nachweis OK".
param(
    [string]$Repo  = (Split-Path -Parent $PSScriptRoot),
    [string]$Clone = 'T:\TEMP\opencode\git-clone-test-rs',
    [string]$Save  = 'T:\TEMP\opencode\sfresearch\savtest\sample.sav',
    [string]$Log   = ''
)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

# Der Name der Liste ist bewusst ein anderer als der des Parameters: PowerShell-Variablen sind
# case-insensitive, ein $log neben $Log waere dieselbe Variable.
$protokoll = [Collections.Generic.List[string]]::new()
function Say([string]$text) { $protokoll.Add($text); Write-Output $text }

$failures = 0
function Check([string]$title, [bool]$ok, [string]$detail = '') {
    if ($ok) { Say ("  OK   {0}" -f $title) }
    else { Say ("  FAIL {0}{1}" -f $title, $(if ($detail) { "  ($detail)" } else { '' })); $script:failures++ }
}
function Suite([string]$name, [string]$skript, [array]$cmdArgs) {
    Say "--- $name ---"
    $out = & pwsh -NoProfile -File $skript @cmdArgs 2>&1
    $code = $LASTEXITCODE
    $out | Select-String -Pattern ('Test:|ERGEBNIS:|Abweichungen|Fälle OK') | ForEach-Object { Say ("  " + $_.Line.Trim()) }
    Check "$name (Exit $code)" ($code -eq 0)
}

Say "Repo  = $Repo"
Say "Klon  = $Clone"

# ---- 1) Klon anlegen ---------------------------------------------------------
Remove-Item -LiteralPath $Clone -Recurse -Force -ErrorAction SilentlyContinue
git clone --quiet $Repo $Clone
Say "--- Klon ---"
$headRepo  = (git -C $Repo  log -1 --format='%h %s')
$headClone = (git -C $Clone log -1 --format='%h %s')
Say "  Original: $headRepo"
Say "  Klon:     $headClone"
Check 'Klon steht auf demselben Commit' ((git -C $Repo log -1 --format='%H') -eq (git -C $Clone log -1 --format='%H'))

# ---- 2) Testdateien byte-identisch -------------------------------------------
Say '--- Testdateien (SHA256 Original <-> Klon) ---'
foreach ($f in 'test\4x Mixer Mk6.sbp', 'test\4x Mixer Mk6.sbpcfg') {
    $a = (Get-FileHash -LiteralPath (Join-Path $Repo $f) -Algorithm SHA256).Hash
    $b = (Get-FileHash -LiteralPath (Join-Path $Clone $f) -Algorithm SHA256).Hash
    $sa = (Get-Item -LiteralPath (Join-Path $Repo $f)).Length
    $sb = (Get-Item -LiteralPath (Join-Path $Clone $f)).Length
    Check "$f ($sa B <-> $sb B, SHA256 gleich)" ($a -eq $b -and $sa -eq $sb)
    Say "       $a"
    Say "       $b"
}
$attr = git -C $Clone check-attr text binary -- 'test/4x Mixer Mk6.sbp'
Say ("  .gitattributes fuer die Testdatei: " + ($attr -join '  '))
Check '.gitattributes stuft die Testdatei als binary ein' (($attr -join ' ') -match 'binary: set')

# ---- 3) Zeilenenden und BOM im Klon ------------------------------------------
Say '--- Textdateien im Klon (Zeilenenden, BOM) ---'
$textFiles = @(git -C $Clone ls-files | Where-Object { $_ -match '\.(md|rs|toml|ps1|json|txt|gitignore|gitattributes|Lock)$' })
$crlfTotal = 0
$bomFiles = 0
foreach ($f in $textFiles) {
    $bytes = [IO.File]::ReadAllBytes((Join-Path $Clone ($f -replace '/', '\')))
    $crlf = 0
    for ($i = 1; $i -lt $bytes.Length; $i++) { if ($bytes[$i] -eq 10 -and $bytes[$i - 1] -eq 13) { $crlf++ } }
    if ($crlf -gt 0) { $crlfTotal += $crlf; Say ("  CRLF {0,5}  {1}" -f $crlf, $f) }
    if ($bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF) {
        $bomFiles++; Say ("  BOM        {0}" -f $f)
    }
}
Say ("  gepruefte Textdateien: {0}, CRLF-Zeilen gesamt: {1}, Dateien mit BOM: {2}" -f $textFiles.Count, $crlfTotal, $bomFiles)
Check 'Klon liefert ausschliesslich LF und kein BOM' ($crlfTotal -eq 0 -and $bomFiles -eq 0)

# ---- 4) Bau im Klon ----------------------------------------------------------
Say '--- Bau im Klon ---'
$buildLog = Join-Path (Split-Path -Parent $Clone) 'clone-build.txt'
Push-Location $Clone
& cargo build --release *> $buildLog
$buildExit = $LASTEXITCODE
Pop-Location
$warn = (Get-Content -LiteralPath $buildLog | Select-String -Pattern 'warning' | Measure-Object).Count
Say "  cargo build --release (Exit $buildExit), warning-Zeilen: $warn"
Check 'Bau im Klon ohne Warnungen' ($buildExit -eq 0 -and $warn -eq 0)
$exe = Join-Path $Clone 'target\release\sbpupdowngrade.exe'
$gui = Join-Path $Clone 'target\release\sbpupdowngrade-gui.exe'
foreach ($bin in $exe, $gui) {
    if (Test-Path -LiteralPath $bin) {
        Say ("  {0}  {1} B" -f (Split-Path -Leaf $bin), (Get-Item -LiteralPath $bin).Length)
    } else { Check "Bau erzeugte $(Split-Path -Leaf $bin)" $false }
}

# ---- 5) Suiten im Klon -------------------------------------------------------
Suite 'Rundlauf-Test' (Join-Path $Clone 'tools\roundtrip-test.ps1') @(
    '-Blueprint', (Join-Path $Clone 'test\4x Mixer Mk6.sbp'), '-Tool', $exe,
    '-Out', 'T:\TEMP\opencode\git-clone-test-rs-out-rt')
Suite 'CLI-Test' (Join-Path $Clone 'tools\cli-test.ps1') @(
    '-Blueprint', (Join-Path $Clone 'test\4x Mixer Mk6.sbp'), '-Tool', $exe,
    '-Out', 'T:\TEMP\opencode\git-clone-test-rs-out-cli')
Suite 'Gruppen-Test' (Join-Path $Clone 'tools\groups-test.ps1') @('-Tool', $exe, '-Blueprint', (Join-Path $Clone 'test\4x Mixer Mk6.sbp'), '-Save', $Save)
Suite 'Doku-Check' (Join-Path $Clone 'tools\docs-check.ps1') @()

Say '--- Ergebnis ---'
Say ("  Textdateien: {0}  |  CRLF-Zeilen: {1}  |  Pruefungen fehlgeschlagen: {2}" -f $textFiles.Count, $crlfTotal, $failures)
if ($failures -eq 0) { Say 'ERGEBNIS: Klon-Nachweis OK' } else { Say "ERGEBNIS: Klon-Nachweis FEHLERHAFT ($failures)" }
if ($Log) {
    [IO.File]::WriteAllLines($Log, $protokoll, [Text.UTF8Encoding]::new($false))
    Write-Output "Protokoll: $Log"
}
exit $failures
