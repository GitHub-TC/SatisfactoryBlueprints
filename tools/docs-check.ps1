# Doku-Frische-Prüfung: sind die MD-Dateien noch aktuell?
# Prüft pro Datei: Doku-Regel-Banner, Stand-Datum, Index-Vollständigkeit, functionierende Querverweise,
# und ob das Stand-Datum jünger ist als die letzte Änderung an Code/Skripten.
# Erwartung nach jeder Änderung: "ERGEBNIS: Doku-Prüfung OK" (Exit 0).
param(
    [string]$Project = (Split-Path -Parent $PSScriptRoot)
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

$problems = [Collections.Generic.List[object]]::new()
function Add-Problem([string]$text) { $problems.Add($text) }

$docsDir = Join-Path $Project 'docs'
if (-not (Test-Path -LiteralPath $docsDir)) { "FEHLER: kein docs\ in $Project"; exit 2 }

# ---- 1) Code-/Skriptquellen: wann wurde zuletzt geändert? -------------------
# Alle Rust-Quellen (crates\**, Cargo.toml) und die Prüfskripte, aber ohne Bau-Ausgaben.
$sourceFiles = @(Get-ChildItem -LiteralPath $Project -Recurse -File -Include '*.rs', '*.toml', '*.ps1' |
    Where-Object { $_.FullName -notmatch '\\(target|publish|\.git|\.vs|bin|obj|TestResults)\\' })
$newestSource = ($sourceFiles | Sort-Object LastWriteTime -Descending | Select-Object -First 1)
"Projekt       = $Project"
"Quellen       = $($sourceFiles.Count) Dateien (Code + Projektdateien + Prüfskripte)"
foreach ($group in ($sourceFiles | Group-Object { $_.DirectoryName.Substring($Project.Length).TrimStart('\') } | Sort-Object Name)) {
    "  {0,-14} {1,3} Dateien" -f $(if ([string]::IsNullOrWhiteSpace($group.Name)) { 'ProjectRoot' } else { $group.Name }), $group.Count
}
"letzte Quellenänderung: $($newestSource.LastWriteTime.ToString('yyyy-MM-dd HH:mm'))  ($($newestSource.Name))"
$sourceDate = $newestSource.LastWriteTime.Date

# ---- 2) Doku-Dateien (docs\*.md + AGENTS.md + Root-README.md/README-Repo.md, je DE+EN) --
$standDates = [Collections.Generic.List[object]]::new()
$scan = @(Get-ChildItem -LiteralPath $docsDir -Filter '*.md' -File | Sort-Object Name)
foreach ($extra in 'AGENTS.md', 'README.md', 'README.en.md', 'README-Repo.md', 'README-Repo.en.md') {
    $extraPath = Join-Path $Project $extra
    if (Test-Path -LiteralPath $extraPath) { $scan += Get-Item -LiteralPath $extraPath }
}
foreach ($doc in $scan) {
    $inProjectRoot = ($doc.DirectoryName -eq $Project)
    $rel = $doc.FullName.Substring($Project.Length).TrimStart('\', '/')
    $text = Get-Content -LiteralPath $doc.FullName -Raw -Encoding UTF8
    $head = ($text -split "`r?`n" | Select-Object -First 6) -join "`n"

    if ($doc.Name -eq 'AGENTS.md') {
        if ($text -notmatch 'Doku-Regel') { Add-Problem("AGENTS.md: kein Abschnitt `"Doku-Regel (verbindlich)`"") }
    } elseif ($inProjectRoot) {
        # Root-README.md = Kurzfassung für Repo-Besucher: kein Banner nötig, aber der Zeiger auf docs\
        if ($text -notmatch 'docs[/\\]README\.md') {
            Add-Problem("${rel}: verweist nicht auf docs\README.md – ohne Zeiger wäre es eine zweite, unabhängige Doku")
        }
    } elseif ($head -notmatch 'Doku-Regel') {
        Add-Problem("${rel}: kein Doku-Regel-Banner in den ersten 6 Zeilen")
    }

    $m = [regex]::Match($text, '(?:Stand|As of):\s*(\d{4}-\d{2}-\d{2})')
    if (-not $m.Success) {
        Add-Problem("${rel}: kein Stand-Datum (Format **Stand: 2026-12-10**, englisch **As of: 2026-12-10**) gefunden")
        continue
    }
    $stand = [datetime]$m.Groups[1].Value
    $standDates.Add([pscustomobject]@{ Datei = $rel; Stand = $stand; Zeilen = ($text -split "`r?`n").Count })

    if ($stand.Date -lt $sourceDate) {
        Add-Problem("${rel}: Stand $($stand.ToString('yyyy-MM-dd')) ist älter als die letzte Quellenänderung $($sourceDate.ToString('yyyy-MM-dd')) ($($newestSource.Name))")
    }
    if ($stand.Date -gt (Get-Date).Date) {
        Add-Problem("${rel}: Stand $($stand.ToString('yyyy-MM-dd')) liegt in der Zukunft")
    }
}
"--- Doku-Dateien ---"
foreach ($s in $standDates) { "  {0,-26} Stand {1}  {2,5} Zeilen" -f $s.Datei, $s.Stand.ToString('yyyy-MM-dd'), $s.Zeilen }

$youngest = ($standDates | Sort-Object Stand -Descending | Select-Object -First 1).Stand
"jüngstes Stand-Datum = $($youngest.ToString('yyyy-MM-dd'))"
if ($youngest.Date -lt $sourceDate) {
    Add-Problem("keine Doku-Datei ist so frisch wie die Quellen (Stand $($youngest.ToString('yyyy-MM-dd')) < Quellen $($sourceDate.ToString('yyyy-MM-dd')))")
}

# ---- 3) AGENTS.md: Doku-Regel + alles Wesentliche erwähnt ------------------
$agentsPath = Join-Path $Project 'AGENTS.md'
if (-not (Test-Path -LiteralPath $agentsPath)) {
    Add-Problem('AGENTS.md fehlt (verbindliche Doku-Regel gehört in den Projektordner)')
} else {
    $agents = Get-Content -LiteralPath $agentsPath -Raw -Encoding UTF8
    foreach ($src in ($sourceFiles | Where-Object { $_.Extension -in '.rs', '.toml', '.ps1' } | Sort-Object Name)) {
        if ($agents -notmatch [regex]::Escape($src.Name)) {
            Add-Problem("AGENTS.md: $($src.Name) nicht in der Dateimap erwähnt")
        }
    }
}

# ---- 4) docs\README.md: Index vollständig, Querverweise gültig -------------
$readmePath = Join-Path $docsDir 'README.md'
if (-not (Test-Path -LiteralPath $readmePath)) {
    Add-Problem('docs\README.md fehlt (Einstieg/Index der Doku)')
} else {
    $readme = Get-Content -LiteralPath $readmePath -Raw -Encoding UTF8
    if ($readme -notmatch 'Doku-Index') { Add-Problem('docs\README.md: kein Abschnitt "Doku-Index"') }
    foreach ($doc in (Get-ChildItem -LiteralPath $docsDir -Filter '*.md' -File)) {
        if ($doc.Name -eq 'README.md') { continue }
        if ($readme -notmatch [regex]::Escape($doc.Name)) {
            Add-Problem("docs\README.md: $($doc.Name) nicht im Doku-Index")
        }
    }
}
"--- Querverweise ---"
$linkCount = 0
foreach ($doc in (Get-ChildItem -LiteralPath $docsDir -Filter '*.md' -File)) {
    $text = Get-Content -LiteralPath $doc.FullName -Raw -Encoding UTF8
    foreach ($link in [regex]::Matches($text, '\]\(([^)#?]+\.md)\)')) {
        $linkCount++
        $target = Join-Path $docsDir $link.Groups[1].Value
        if (-not (Test-Path -LiteralPath $target)) {
            Add-Problem("$($doc.Name): Link ins Leere -> $($link.Groups[1].Value)")
        }
    }
}
"  $linkCount Markdown-Links geprüft"

# ---- 4b) Bildverweise: jedes ![...] in der Doku muss eine Datei treffen ------
#      (README.md / README.en.md zeigen ihre Bilder aus screenshots\ – dieselben Dateien legt
#      tools\publish.ps1 neben die veröffentlichten Einzeldateien)
"--- Bildverweise ---"
$bildCount = 0
foreach ($doc in $scan) {
    $text = Get-Content -LiteralPath $doc.FullName -Raw -Encoding UTF8
    foreach ($bild in [regex]::Matches($text, '!\[[^\]]*\]\(([^)#?]+?\.(?:png|jpg|jpeg|ico))\)')) {
        $bildCount++
        $rel = $bild.Groups[1].Value -replace '/', '\'
        $ziel = Join-Path $doc.DirectoryName $rel
        if (-not (Test-Path -LiteralPath $ziel)) {
            Add-Problem("$($doc.Name): Bild ins Leere -> $($bild.Groups[1].Value)")
        }
    }
}
"  $bildCount Bildverweise geprüft"

# ---- 5) Testartefakte: gehören nicht ins Projekt ---------------------------
"--- Projektordner ---"
$leaks = @(Get-ChildItem -LiteralPath $Project -Recurse -File | Where-Object { $_.FullName -notmatch '\\target\\|\\publish\\' -and $_.Name -match '\[Mk\d\]\.sbp(cfg)?$' })
"  generierte .sbp im Repository: $($leaks.Count)"
foreach ($leak in $leaks) { Add-Problem("Testartefakt im Repository: $($leak.Name) (gehört nach T:\TEMP\opencode\sbpupdowngrade-*)") }
$blueprints = @(Get-ChildItem -LiteralPath (Join-Path $Project 'test') -File | Where-Object { $_.Extension -in '.sbp', '.sbpcfg' })
"  Test-Blueprints im Ordner test: $($blueprints.Count) ($($blueprints.Name -join ', '))"

# ---- Ergebnis ---------------------------------------------------------------
"--- Ergebnis ---"
if ($problems.Count -eq 0) {
    'ERGEBNIS: Doku-Prüfung OK'
    exit 0
}
foreach ($p in $problems) { "PROBLEM: $p" }
"ERGEBNIS: Doku-Prüfung - $($problems.Count) Problem(e)"
exit 1
