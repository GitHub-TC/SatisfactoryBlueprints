# Vergleich der beiden Rust-Fassungen: Windows-EXE und Linux-Binary, dieselben Fälle,
# dieselben Dateien, zwei Zielordner. Der Lauf zeigt, ob der Port auf beiden Plattformen
# denselben Text schreibt, dieselben Exit-Codes liefert und byte-genau dieselben Dateien
# erzeugt – inklusive der Spielstand-Ausgabe.
#
# Sprache: beide Seiten mit --lang de, die Linux-Seite zusätzlich mit LANG=de_DE.UTF-8.
# Sonst brächten die Shell-Sprachen der beiden Systeme verschiedene Meldungen und
# Dezimaltrennzeichen – das gehört so und ist hier nicht die Frage.
#
# Vier Dinge werden überdeckt, weil sie nichts mit dem Programm zu tun haben:
#   Zielordner               – Windows T:\...\linux, Linux schreibt selbst /mnt/t/...\linux
#   Zeitstempel              – etwa „extractedUtc“ und die Extraktionszeit in den Meldungen
#   Zeilenenden der Dateien  – C# schreibt Environment.NewLine, also CRLF unter Windows und
#                              LF unter Linux; der Rust-Port hält sich daran. Dateien, die
#                              sich nur darin unterscheiden, gelten als gleich und werden
#                              gesondert gezählt gemeldet.
#   Zielpfade in der         – die Berichtdatei von --report nennt die absolute Zieldatei jedes
#   Berichtdatei             – umgebauten Blueprints. Ihr Ordnerpfad ist Lauf-Artefakt (Windows
#                            T:\… mit Rückstrichen, Linux /mnt/t/… mit Schrägstrichen); der Rest
#                            der Datei – Zeilenzahl, Kosten-, Warn- und Byteangaben – wird
#                            byte-genau verglichen.
#
#   pwsh -File tools\crossos-check.ps1
#   pwsh -File tools\crossos-check.ps1 -LinuxBuild musl
param(
    [string]$Blueprint = (Join-Path (Split-Path -Parent $PSScriptRoot) 'test\4x Mixer Mk6.sbp'),
    [string]$WindowsTool = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade.exe'),
    [string]$LinuxTool = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\x86_64-unknown-linux-gnu\release\sbpupdowngrade'),
    [ValidateSet('gnu', 'musl')] [string]$LinuxBuild = 'gnu',
    [string]$Wsl = 'Ubuntu',
    [string]$Save = 'T:\TEMP\opencode\sfresearch\savtest\sample.sav',
    [string]$Log = 'T:\TEMP\opencode\crossos'
)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

if ($LinuxBuild -eq 'musl') {
    $LinuxTool = $LinuxTool -replace 'x86_64-unknown-linux-gnu', 'x86_64-unknown-linux-musl'
}
foreach ($tool in @($WindowsTool, $LinuxTool)) {
    if (-not (Test-Path -LiteralPath $tool)) { Write-Host "Werkzeug fehlt: $tool"; exit 1 }
}

$root = "$Log-$(Get-Date -Format 'HHmmss')"
$winDir = Join-Path $root 'win'
$linuxDir = Join-Path $root 'linux'
New-Item -ItemType Directory -Force -Path $winDir, $linuxDir | Out-Null

# Linux-Seite: derselbe Ordner, aber in der Schreibweise, die WSL dafür kennt.
function Get-WslPath([string]$path) {
    $drive = $path.Substring(0, 1).ToLowerInvariant()
    "/mnt/$drive$($path.Substring(2).Replace('\', '/'))"
}
$linuxMnt = Get-WslPath $linuxDir

foreach ($dir in @($winDir, $linuxDir)) {
    Copy-Item -LiteralPath $Blueprint -Destination $dir -Force
    Copy-Item -LiteralPath ($Blueprint -replace '\.sbp$', '.sbpcfg') -Destination ($dir -replace '\.sbp$', '.sbpcfg') -Force
    Copy-Item -LiteralPath $Save -Destination (Join-Path $dir 'sample.sav') -Force
    New-Item -ItemType Directory -Force -Path (Join-Path $dir 'Regal\Kleinteile'), (Join-Path $dir 'Stapel'),
        (Join-Path $dir 'Gruppen'), (Join-Path $dir 'Gruppen2'), (Join-Path $dir 'Bericht') | Out-Null
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir 'Regal\Zusatz Bauplan.sbp') -Force
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir 'Regal\Kleinteile\Klein Bauplan.sbp') -Force
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir 'Stapel\Mixer.sbp') -Force
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $dir 'Bericht\Bericht Bauplan.sbp') -Force
}
Copy-Item -LiteralPath $LinuxTool -Destination (Join-Path $linuxDir 'sbpupdowngrade') -Force

# ------------------------------------------------------------------- Fälle
# Relative Pfade mit Schrägstrich: auf Linux ist ein Rückstrich kein Trennzeichen.
$bp = '4x Mixer Mk6.sbp'
$casesA = [System.Collections.Generic.List[object]]::new()
$casesB = [System.Collections.Generic.List[object]]::new()
function Add-CaseA([string]$name, [array]$arguments) { $casesA.Add([pscustomobject]@{ Name = $name; Args = $arguments }) }
function Add-CaseB([string]$name, [array]$arguments) { $casesB.Add([pscustomobject]@{ Name = $name; Args = $arguments }) }

Add-CaseA 'info'                      @('info', $bp)
Add-CaseA 'info --validate'           @('info', $bp, '--validate')
Add-CaseA 'info --verbose'            @('info', $bp, '--verbose')
Add-CaseA 'info --dump 13'            @('info', $bp, '--dump', '13')
Add-CaseA '+2 Standardname'           @($bp, '+2')
Add-CaseA '-5 -o Zieldatei'           @($bp, '-5', '-o', 'down.sbp')
Add-CaseA '-1 --no-pipes'             @($bp, '-1', '--no-pipes')
Add-CaseA '-1 --keep-cost'            @($bp, '-1', '--keep-cost')
Add-CaseA '+1 --in-place'             @($bp, '+1', '--in-place')
Add-CaseA 'info Ergebnis'             @('info', 'down.sbp')
Add-CaseA 'Stapelverzeichnis +1'      @('Stapel', '+1')
Add-CaseA 'Stapel -1 --no-recursive'  @('Stapel', '-1', '--no-recursive')
Add-CaseA 'Bericht +1 --report'       @('Bericht', '+1', '--report', 'bericht.txt')
Add-CaseA '--report ohne Stapel (Exit 2)' @($bp, '+1', '--report', 'bericht-abgelehnt.txt')
Add-CaseA 'Delta 0 (Exit 2)'          @($bp, '0')
Add-CaseA 'Datei fehlt (Exit 2)'      @('gibt-es-nicht.sbp', '+1')
Add-CaseA 'unbekannte Option'         @($bp, '+1', '--quatsch')
Add-CaseA '--help'                    @('--help')
Add-CaseA 'groups-extract'            @('groups-extract', 'Gruppen', '--save', 'sample.sav')

Add-CaseB 'groups-list'               @('groups-list', 'Gruppen')
Add-CaseB 'groups-apply (geändert)'   @('groups-apply', 'Gruppen', '--save', 'sample.sav', '-o', 'save-neu.sav')
Add-CaseB 'groups-extract zurück'     @('groups-extract', 'Gruppen2', '--save', 'save-neu.sav')
Add-CaseB 'groups-apply unverändert'  @('groups-apply', 'Gruppen', '--save', 'save-neu.sav')
Add-CaseB 'groups-sync'               @('groups-sync', 'Regal')
Add-CaseB 'Bauplan nach sync +1'      @('Regal/Zusatz Bauplan.sbp', '+1')

$winResults = [ordered]@{}
$linuxResults = [ordered]@{}

# ------------------------------------------------------- Windows-Seite (direkt)
function Invoke-Windows([object[]]$subset) {
    Push-Location $winDir
    foreach ($case in $subset) {
        $output = & $WindowsTool @($case.Args + @('--lang', 'de')) 2>&1 | ForEach-Object { "$_" }
        $winResults[$case.Name] = [pscustomobject]@{ Code = $LASTEXITCODE; Lines = @($output) }
    }
    Pop-Location
}

function Quote([string]$value) {
    # bash-Single-Quote: Anführungszeichen schließen, escaped neu öffnen.
    # Hier bewusst zusammengesetzt statt in einem Doppeltext – diese Mischung hat
    # in PowerShell schon einmal das schließende Anführungszeichen verschluckt.
    $escaped = $value.Replace("'", "'\''")
    return "'" + $escaped + "'"
}

# ---------------------------------------------------------- Linux-Seite (über WSL)
function Invoke-Linux([object[]]$subset, [string]$tag) {
    $script = [System.Collections.Generic.List[string]]::new()
    $script.Add('#!/bin/bash')
    $script.Add("cd '$linuxMnt'")
    $script.Add("# Nur LANG und LANGUAGE: bash warnt vor LC_ALL, wenn die Sprache im")
    $script.Add("# System nicht eingerichtet ist, und diese Warnung wäre eine Ausgabezeile mehr.")
    $script.Add('export LANG=de_DE.UTF-8 LANGUAGE=de')

    $index = 0
    foreach ($case in $subset) {
        $index++
        $quoted = ($case.Args + @('--lang', 'de')) | ForEach-Object { Quote $_ }
        $script.Add("echo '===CASE=== $index'")
        $script.Add("./sbpupdowngrade $($quoted -join ' ')")
        # In einzeln anführungszeichen gestelltem PowerShell-Text bleibt bashs $? unangetastet.
        $script.Add('echo "===EXIT=== $?"')
    }
    $script.Add('echo "===CASE=== done"')

    $scriptPath = Join-Path $root "cases-$tag.sh"
    [IO.File]::WriteAllText($scriptPath, ($script -join "`n") + "`n")
    $logPath = Join-Path $root "linux-$tag.log"

    # Der Grundordner liegt auf einem mitübersetzten Laufwerk: von dort startet WSL ohne
    # Übersetzungswarnung (Pfade mit # in der Startordner werden sonst angemerkt).
    Push-Location $root
    & wsl -d $Wsl -- bash -c "sed -e 's/\r\$//' '$(Get-WslPath $scriptPath)' > /tmp/cases-$tag.sh && bash /tmp/cases-$tag.sh" 2>&1 |
        ForEach-Object { "$_" } |
        Out-File -LiteralPath $logPath -Encoding UTF8
    Pop-Location

    $current = $null
    foreach ($line in (Get-Content -LiteralPath $logPath -Encoding UTF8)) {
        if ($line -match '^===CASE=== ') {
            $current = $null
            if ($line -match '^===CASE=== (\d+)$') {
                $current = $subset[[int]$Matches[1] - 1].Name
                $linuxResults[$current] = [pscustomobject]@{ Code = 0; Lines = [System.Collections.Generic.List[string]]::new() }
            }
            continue
        }
        if ($line -match '^===EXIT=== (-?\d+)$') {
            if ($current) { $linuxResults[$current].Code = [int]$Matches[1] }
            continue
        }
        if ($current) { $linuxResults[$current].Lines.Add($line) }
    }
}

# Phasen: nach der ersten wird die Gruppen-Datei auf beiden Seiten gleich verändert,
# damit groups-apply wirklich in den Spielstand schreibt.
Invoke-Windows $casesA
Invoke-Linux $casesA 'a'

foreach ($dir in @($winDir, $linuxDir)) {
    $groupFile = Join-Path $dir 'Gruppen\blueprint-groups.json'
    $text = [IO.File]::ReadAllText($groupFile)
    $text = $text.Replace('"category": "Zug"', '"category": "Zug Umbenannt"')
    $text = $text.Replace('"subCategory": "Bahnhof"', '"subCategory": "Bahnhof Neu"')
    [IO.File]::WriteAllText($groupFile, $text)
}

Invoke-Windows $casesB
Invoke-Linux $casesB 'b'

# ---------------------------------------------------------------- Vergleich
function Normalize([string[]]$lines, [string[]]$dirs) {
    $text = @($lines)
    foreach ($dir in $dirs) {
        if ($dir) { $text = $text -replace "(?i)$([regex]::Escape($dir))", '<DIR>' }
    }
    $text = $text -replace '\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}', '<ZEIT>'
    $text | ForEach-Object { $_.Replace('\', '/') }
}

function Get-ParityHash($path, [bool]$IsReport = $false) {
    $bytes = [IO.File]::ReadAllBytes($path)
    $latin = [Text.Encoding]::GetEncoding(28591).GetString($bytes)
    $latin = [regex]::Replace($latin, '"extractedUtc": "\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}"', '"extractedUtc": "<ZEIT>"')
    $latin = [regex]::Replace($latin, '"sourceSave": "[^"]*"', '"sourceSave": "<SPIELSTAND>"')

    if ($IsReport) {
        # --report nennt in der Berichtdatei die absolute Zieldatei jedes umgebauten Blueprints.
        # Ordnername und Trennzeichen sind Lauf-Artefakt (Windows T:\… / Linux /mnt/t/…): hier
        # wird nur dieser Pfad überdeckt, alles andere – Zeilenzahl, Stufen, Kosten, Warnungen,
        # Byteangaben – bleibt byte-genau verglichen.
        $latin = $latin.Replace($winDir, '<DIR>').Replace($linuxDir, '<DIR>').Replace($linuxMnt, '<DIR>')
        $latin = $latin.Replace('\', '/')
    }

    # Einmal byte-genau, einmal ohne die Zeilenenden (CRLF gegen LF).
    $exact = [Text.Encoding]::GetEncoding(28591).GetBytes($latin)
    $flat = [Text.Encoding]::GetEncoding(28591).GetBytes(($latin -replace "`r`n", "`n"))

    [pscustomobject]@{
        Exact = (Get-FileHash -InputStream ([IO.MemoryStream]::new($exact)) -Algorithm SHA256).Hash
        Flat  = (Get-FileHash -InputStream ([IO.MemoryStream]::new($flat)) -Algorithm SHA256).Hash
    }
}

function Get-Hashes($dir) {
    $table = [ordered]@{}
    foreach ($file in (Get-ChildItem -LiteralPath $dir -Recurse -File | Where-Object { $_.Name -ne 'sbpupdowngrade' } | Sort-Object FullName)) {
        $relative = $file.FullName.Substring($dir.Length).TrimStart('\', '/').Replace('\', '/')
        $table[$relative] = Get-ParityHash $file.FullName ($file.Name -eq 'bericht.txt')
    }
    $table
}

$report = [System.Collections.Generic.List[string]]::new()
$caseProblems = 0

foreach ($case in ($casesA + $casesB)) {
    $win = $winResults[$case.Name]
    $linux = $linuxResults[$case.Name]

    if (-not $win -or -not $linux) {
        $report.Add("$($case.Name): Lauf fehlt (Windows $(if ($win) { 'ja' } else { 'nein' }) / Linux $(if ($linux) { 'ja' } else { 'nein' }))")
        $caseProblems++
        continue
    }

    $winLines = Normalize $win.Lines @($winDir)
    $linuxLines = Normalize $linux.Lines @($linuxMnt, $linuxDir)

    $diff = @($winLines | Where-Object { $linuxLines -notcontains $_ }) +
            @($linuxLines | Where-Object { $winLines -notcontains $_ })

    if ($win.Code -ne $linux.Code) { $diff += "Exit-Code: Windows $($win.Code) / Linux $($linux.Code)" }
    $diff = @($diff | Select-Object -Unique)

    $report.Add("$($case.Name)  Exit Windows=$($win.Code) Linux=$($linux.Code)  Zeilen=$($winLines.Count)/$($linuxLines.Count)  Abweichungen: $($diff.Count)")
    foreach ($line in $diff) { $report.Add("     $line") }
    if ($diff.Count -gt 0) { $caseProblems++ }
}

$winFiles = Get-Hashes $winDir
$linuxFiles = Get-Hashes $linuxDir

$fileDiff = [System.Collections.Generic.List[string]]::new()
$lineEndings = 0
foreach ($name in ($winFiles.Keys + $linuxFiles.Keys | Sort-Object -Unique)) {
    $win = $winFiles[$name]
    $linux = $linuxFiles[$name]

    if (-not $win -or -not $linux) {
        $fileDiff.Add("     $name  nur auf einer Seite: win=$($win.Exact)  linux=$($linux.Exact)")
        continue
    }
    if ($win.Exact -eq $linux.Exact) { continue }
    if ($win.Flat -eq $linux.Flat) { $lineEndings++; continue }

    $fileDiff.Add("     $name  win=$($win.Exact)  linux=$($linux.Exact)")
}

$report.Add('')
$report.Add("Dateien: Windows $($winFiles.Count) / Linux $($linuxFiles.Count), Abweichungen: $($fileDiff.Count)" +
    $(if ($lineEndings -gt 0) { ", davon nur Zeilenenden (CRLF/LF): $lineEndings" } else { '' }))
foreach ($line in $fileDiff) { $report.Add($line) }

$report.Add('')
$report.Add("Grundordner: $root")
$verdict = if ($caseProblems -eq 0 -and $fileDiff.Count -eq 0) { 'Vergleich: Windows und Linux gleich' }
           else { "Vergleich: $caseProblems Fall/Fälle und $($fileDiff.Count) Datei(en) abweichend" }
$report.Add($verdict)

$report | Set-Content -LiteralPath (Join-Path $root 'crossos.txt') -Encoding UTF8
$report | ForEach-Object { Write-Host $_ }

if ($caseProblems -gt 0 -or $fileDiff.Count -gt 0) { exit 1 }
exit 0
