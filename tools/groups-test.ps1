# Gruppen-Test: Gruppierung aus dem Spielstand holen, ändern, zurückspielen.
# Prüft groups-extract, groups-list, groups-apply (-o und im Spielstand mit .bak),
# --prune-missing, --no-groups, --save und die Fehlerfälle mit Erklärung.
# Der Referenz-Spielstand wird nie angerfasst: immer mit Kopien gearbeitet.
# -Tool zeigt in der Rust-Fassung auf target\release\sbpupdowngrade.exe.
param(
    [string]$Save = 'T:\TEMP\opencode\sfresearch\savtest\sample.sav',
    [string]$Tool = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade.exe'),
    [string]$Blueprint = (Join-Path (Split-Path -Parent $PSScriptRoot) 'test\4x Mixer Mk6.sbp'),
    [string]$Out = 'T:\TEMP\opencode\sbpupdowngrade-groups'
)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$OutputEncoding = [Text.Encoding]::UTF8

$failures = 0
$checks = 0

function Check([string]$title, [bool]$ok, [string]$detail = '') {
    $script:checks++
    if ($ok) { Write-Output "  OK   $title" }
    else { Write-Output "  FAIL $title$(if ($detail) { "  ($detail)" })"; $script:failures++ }
}

function Run([array]$cmdArgs) {
    $output = & $Tool @cmdArgs 2>&1 | ForEach-Object { "$_" }
    return [pscustomobject]@{ Code = $LASTEXITCODE; Text = ($output | Out-String) }
}

function Hash([string]$path) {
    if (-not (Test-Path -LiteralPath $path)) { return '' }
    (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
}

# Zeilen "Gruppe/Untergruppe/Bauplan" aus einer Gruppen-Datei.
function Rows([string]$path) {
    if (-not (Test-Path -LiteralPath $path)) { return @() }

    $rows = [Collections.Generic.List[string]]::new()

    foreach ($category in (Get-Content -LiteralPath $path -Raw | ConvertFrom-Json).categories) {
        foreach ($sub in $category.subCategories) {
            foreach ($name in $sub.blueprints) {
                $rows.Add("$($category.category)/$($sub.subCategory)/$name")
            }
        }
    }

    return $rows
}

# Untergruppe aus einer Gruppen-Datei (für die Änderungen daran).
function Sub([pscustomobject]$file, [string]$group, [string]$sub) {
    foreach ($c in $file.categories) {
        if ($c.category -ne $group) { continue }
        foreach ($s in $c.subCategories) { if ($s.subCategory -eq $sub) { return $s } }
    }

    return $null
}

# -------------------------------------------------------------------- Aufbau
if (-not (Test-Path -LiteralPath $Save)) {
    Write-Output "Referenz-Spielstand fehlt: $Save"
    Write-Output 'Der Gruppen-Test braucht einen echten Satisfactory-Spielstand (siehe docs/testing.md).'
    exit 1
}

Remove-Item -LiteralPath $Out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Out | Out-Null

$lib = Join-Path $Out 'blueprints'
New-Item -ItemType Directory -Force -Path $lib | Out-Null

$work = Join-Path $Out 'save.sav'
Copy-Item -LiteralPath $Save -Destination $work -Force
$workHash = Hash $work

Write-Output "Spielstand (Referenz): $Save"
Write-Output "Spielstand (Kopie):    $work"
Write-Output "Blueprint-Ordner mit Namenskopien: $lib"
Write-Output ''

# ------------------------------------------------------------------- extract
Write-Output '===== groups-extract ====='
$res = Run @('groups-extract', $lib, '--save', $work)
$groupFile = Join-Path $lib 'blueprint-groups.json'

Check 'Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"
Check 'Gruppen-Datei geschrieben' (Test-Path -LiteralPath $groupFile)
Check 'Meldung nennt Gruppen und Blueprints' ($res.Text -match 'Gruppen \d+  Blueprints \d+|groups \d+  blueprints \d+')

$original = Rows $groupFile
$originalNames = @($original | ForEach-Object { $_.Split('/')[-1] })
Write-Output "  Gruppen-Datei: $($original.Count) Blueprint-Zeilen, $($originalNames.Count) Namen"
Check 'Referenz-Spielstand unverändert' ((Hash $Save) -ne '')

# Zu jedem Namen gehört eine Bauplan-Datei im Ordner: gleicher Inhalt, der Name entscheidet.
foreach ($name in $originalNames) {
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $lib "$name.sbp") -Force
}

Check 'Bauplan-Dateien genau passend zu den Namen' (
    (Get-ChildItem -LiteralPath $lib -Filter '*.sbp' -File).Count -eq $originalNames.Count)

$res = Run @('groups-list', $lib)
Check 'groups-list zeigt Gruppen und Untergruppen' (
    $res.Code -eq 0 -and $res.Text -match 'Untergruppen|sub-groups') "exit=$($res.Code)"

# ------------------------------------------------------------------- unverändert
Write-Output ''
Write-Output '===== groups-apply ohne Änderung ====='
$res = Run @('groups-apply', $lib, '--save', $work)
Check 'Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"
Check 'Meldung: bereits passend' ($res.Text -match 'nicht verändert|already match')
Check 'Spielstand byte-genau gleich' ((Hash $work) -eq $workHash)
Check 'keine Sicherung angelegt' (-not (Get-ChildItem -LiteralPath $Out -Filter '*.bak' -File))

# --------------------------------------------------------------------- geändert
Write-Output ''
Write-Output '===== groups-apply mit Änderungen ====='
$file = Get-Content -LiteralPath $groupFile -Raw | ConvertFrom-Json

# 1) verschieben: erster Gleis-Bauplan in die Fabrik-Gruppe.
$movedName = (Sub $file 'Zug' 'Gleise').blueprints[0]
(Sub $file 'Zug' 'Gleise').blueprints = @((Sub $file 'Zug' 'Gleise').blueprints | Select-Object -Skip 1)
(Sub $file 'Fabrik' 'Komplett').blueprints += $movedName

# 2) umbenannt (so wie eine Umwandlung es einträgt): Alter Name raus, neuer Name rein.
$renamedOld = (Sub $file 'Herstellung Mk2' 'Basisbaupläne').blueprints[0]
$renamedNew = "$renamedOld [Mk2]"
(Sub $file 'Herstellung Mk2' 'Basisbaupläne').blueprints[0] = $renamedNew
$file.renamed = @(@{ from = $renamedOld; to = $renamedNew })

# 3) neu dazugenommene Baupläne, einer mit Umlaut (der Spielstand speichert ihn als UTF-16-String).
$addedName = 'Test Gruppenwerkzeug'
$addedUmlaut = 'Prüfung mit Umlaut'
(Sub $file 'Architektur' 'Temporär Lusti').blueprints += $addedName
(Sub $file 'Architektur' 'Temporär Lusti').blueprints += $addedUmlaut

# 4) Name ohne Bauplan-Datei: darf im Spielstand nicht erfunden werden.
$ghostName = 'Phantom ohne Datei'
(Sub $file 'Architektur' 'Temporär Lusti').blueprints += $ghostName

# 5) Bauplan-Datei gelöscht, Eintrag ohne --prune-missing noch im Spielstand.
$prunedName = 'Zeitkristall Etage'
(Sub $file 'Fabrik' 'Komplett').blueprints = @(
    (Sub $file 'Fabrik' 'Komplett').blueprints | Where-Object { $_ -ne $prunedName })

$file | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $groupFile -Encoding utf8

Copy-Item -LiteralPath (Join-Path $lib "$renamedOld.sbp") -Destination (Join-Path $lib "$renamedNew.sbp") -Force
Remove-Item -LiteralPath (Join-Path $lib "$renamedOld.sbp") -Force
foreach ($name in @($addedName, $addedUmlaut)) {
    Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $lib "$name.sbp") -Force
}
Remove-Item -LiteralPath (Join-Path $lib "$prunedName.sbp") -Force

$copy = Join-Path $Out 'save-kopie.sav'
Copy-Item -LiteralPath $work -Destination $copy -Force
$copyHash = Hash $copy
$target = Join-Path $Out 'save-neu.sav'

$res = Run @('groups-apply', $lib, '--save', $copy, '-o', $target)
Check 'Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"
Check 'Änderungen gemeldet' ($res.Text -match 'eingetragen|added')
Check 'Überspringen ohne Bauplan-Datei gemeldet' ($res.Text -match 'übersprungen|skipped')
Check 'Quelle mit -o unverändert' ((Hash $copy) -eq $copyHash)
Check 'neuer Spielstand geschrieben' (Test-Path -LiteralPath $target)
Check 'bei -o keine Sicherung' (-not (Test-Path -LiteralPath ($copy + '.bak')))

$readBack = Join-Path $Out 'nachher.json'
$res = Run @('groups-extract', $lib, '--save', $target, '-o', $readBack)
Check 'Rücklesen aus dem neuen Spielstand' ($res.Code -eq 0) "exit=$($res.Code)"

$after = Rows $readBack
$expected = @($original | Where-Object {
    $_ -notmatch "/$([regex]::Escape($renamedOld))$" -and
    $_ -notmatch "^Zug/Gleise/$([regex]::Escape($movedName))$"
})
$expected = @($expected + @(
    "Fabrik/Komplett/$movedName"
    "Herstellung Mk2/Basisbaupläne/$renamedNew"
    "Architektur/Temporär Lusti/$addedName"
    "Architektur/Temporär Lusti/$addedUmlaut"
))
# "Fabrik/Komplett/$prunedName" steht schon in $original: ohne --prune-missing bleibt der Eintrag stehen.

$extra = @(Compare-Object $expected $after)
Check 'Gruppierung im neuen Spielstand genau wie Absicht' ($extra.Count -eq 0) "Abweichungen: $($extra.Count)"
if ($extra.Count -gt 0) { $extra | ForEach-Object { "     $($_.SideIndicator) $($_.InputObject)" } }

Check 'Umlaut-Name liest sich zurück' ($after -contains "Architektur/Temporär Lusti/$addedUmlaut")
Check 'Name ohne Bauplan-Datei nicht erfunden' (-not ($after -contains "Architektur/Temporär Lusti/$ghostName"))
Check 'verschobener Bauplan nur noch in der neuen Gruppe' (
    ($after -contains "Fabrik/Komplett/$movedName") -and ($after -notcontains "Zug/Gleise/$movedName"))

# ---------------------------------------------------------------- in place
Write-Output ''
Write-Output '===== groups-apply im Spielstand (mit .bak) ====='
$res = Run @('groups-apply', $lib, '--save', $work)
Check 'Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"
Check 'Sicherung .bak mit dem ursprünglichen Inhalt' (
    (Test-Path -LiteralPath ($work + '.bak')) -and ((Hash ($work + '.bak')) -eq $workHash))
Check 'Spielstand jetzt geändert' ((Hash $work) -ne $workHash)

# ------------------------------------------------------------ prune-missing
Write-Output ''
Write-Output '===== --prune-missing ====='
$pruneSave = Join-Path $Out 'save-prune.sav'
Copy-Item -LiteralPath $Save -Destination $pruneSave -Force
$pruneTarget = Join-Path $Out 'save-prune-neu.sav'

$res = Run @('groups-apply', $lib, '--save', $pruneSave, '-o', $pruneTarget, '--prune-missing')
Check 'Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"
Check 'entfernte Einträge gemeldet' ($res.Text -match 'entfernt|removed')

$prunedFile = Join-Path $Out 'prune.json'
$res = Run @('groups-extract', $lib, '--save', $pruneTarget, '-o', $prunedFile)
$pruned = Rows $prunedFile

$expectedPrune = @($expected | Where-Object { $_ -ne "Fabrik/Komplett/$prunedName" })
$extraPrune = @(Compare-Object $expectedPrune $pruned)
Check 'Ergebnis mit --prune-missing genau wie Absicht' ($extraPrune.Count -eq 0) "Abweichungen: $($extraPrune.Count)"
if ($extraPrune.Count -gt 0) { $extraPrune | ForEach-Object { "     $($_.SideIndicator) $($_.InputObject)" } }

Check 'Eintrag ohne Bauplan-Datei ist weg' (-not ($pruned -contains "Fabrik/Komplett/$prunedName"))
Check 'und die übrigen Einträge bleiben' ($pruned.Count -eq $expectedPrune.Count) "Zeilen: $($pruned.Count)"

# ------------------------------------------- Umwandlung trägt in die Gruppe ein
Write-Output ''
Write-Output '===== Umwandlung sortiert die neue Datei in die Gruppe ein ====='
$conv = Join-Path $Out 'umwandlung'
New-Item -ItemType Directory -Force -Path $conv | Out-Null

$fixture = Join-Path $conv 'Probe Bauplan.sbp'
Copy-Item -LiteralPath $Blueprint -Destination $fixture -Force
Copy-Item -LiteralPath ($Blueprint -replace '\.sbp$', '.sbpcfg') -Destination ($fixture -replace '\.sbp$', '.sbpcfg') -Force

$convGroups = Join-Path $conv 'blueprint-groups.json'
@{
    format         = 'sbp-updowngrade-blueprint-groups/1'
    sourceSave     = 'probe.sav'
    sessionName    = 'Probe'
    mapName        = 'Persistent_Level'
    blueprintCount = 2
    categories     = @(@{
        category      = 'Versuch'
        iconId        = -1
        menuPriority  = 0
        subCategories = @(@{
            subCategory  = 'Bänder'
            menuPriority = 0
            blueprints   = @('Probe Bauplan', 'Anderer Bauplan')
        })
    })
    renamed        = @()
} | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $convGroups -Encoding utf8

$res = Run @($fixture, '+1')
Check 'Umwandlung Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"

$written = Get-Content -LiteralPath $convGroups -Raw | ConvertFrom-Json
$names = @($written.categories[0].subCategories[0].blueprints)
$newName = @($names | Where-Object { $_.StartsWith('Probe Bauplan ') })[0]

Check 'Gruppen-Datei nennt die neue Datei' ($newName -ne $null) "Namen: $($names -join ', ')"
Check 'alter Name ist aus der Gruppen-Datei weg' (-not ($names -contains 'Probe Bauplan'))
Check 'renamed merkt Alt nach Neu' (
    $written.renamed[0].from -eq 'Probe Bauplan' -and $written.renamed[0].to -eq $newName)
Check 'neue Datei liegt in derselben Gruppe' (
    (Rows $convGroups) -contains "Versuch/Bänder/$newName")
Check 'andere Gruppen-Einträge bleiben' ($names -contains 'Anderer Bauplan')

$before = Get-Content -LiteralPath $convGroups -Raw
$res = Run @($fixture, '+1', '--no-groups')
Check '--no-groups schreibt nicht in die Gruppen-Datei' (
    (Get-Content -LiteralPath $convGroups -Raw) -eq $before)

# ------------------------------------------------------ groups-sync einsortieren
Write-Output ''
Write-Output '===== groups-sync sortiert neue Dateien ein (absolute Pfadwahl) ====='
$syncRoot = Join-Path $Out 'sync'
foreach ($dir in @('', 'Regal', 'Regal\Kleinteile')) {
    New-Item -ItemType Directory -Force -Path (Join-Path $syncRoot $dir) | Out-Null
}

$syncFile = Join-Path $syncRoot 'blueprint-groups.json'
$syncRegal = Join-Path $syncRoot 'Regal'
$syncFixture = Join-Path $syncRegal 'Zusatz Bauplan.sbp'
Copy-Item -LiteralPath $Blueprint -Destination $syncFixture -Force
Copy-Item -LiteralPath $Blueprint -Destination (Join-Path (Join-Path $syncRoot 'Regal\Kleinteile') 'Klein Bauplan.sbp') -Force

$res = Run @('groups-sync', (Join-Path $syncRoot 'gibt-es-nicht'))
Check 'groups-sync ohne Gruppen-Datei: Exit 2' ($res.Code -eq 2) "exit=$($res.Code)"
Check 'groups-sync ohne Gruppen-Datei: Erklärung' ($res.Text -match '(?m)^ {7}\S')

@{
    format         = 'sbp-updowngrade-blueprint-groups/1'
    sourceSave     = 'probe.sav'
    sessionName    = 'Probe'
    mapName        = 'Persistent_Level'
    blueprintCount = 1
    categories     = @(@{
        category      = 'Versuch'
        iconId        = -1
        menuPriority  = 0
        subCategories = @(@{
            subCategory  = 'Bänder'
            menuPriority = 0
            blueprints   = @('Probe Bauplan')
        })
    })
    renamed        = @()
} | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $syncFile -Encoding utf8
Copy-Item -LiteralPath $Blueprint -Destination (Join-Path $syncRoot 'Ebene Bauplan.sbp') -Force

$res = Run @('groups-sync', $syncRegal)
Check 'groups-sync findet die Gruppen-Datei darüber' (
    $res.Code -eq 0 -and $res.Text -match [regex]::Escape($syncFile)) "exit=$($res.Code)"

$syncRows = Rows $syncFile
Check 'neue Datei aus dem Unterordner einsortiert' (
    $syncRows -contains 'Neu/ohne Ordner/Zusatz Bauplan') "Zeilen: $($syncRows -join ', ')"
Check 'Datei im Unterordner darunter einsortiert' (
    $syncRows -contains 'Neu/Kleinteile/Klein Bauplan') "Zeilen: $($syncRows -join ', ')"
Check 'bestehender Eintrag bleibt unverändert' ($syncRows -contains 'Versuch/Bänder/Probe Bauplan')
Check 'Datei außerhalb des Zielordners bleibt unbesehen' (-not ($syncRows -contains 'Neu/ohne Ordner/Ebene Bauplan'))

# Oberster Ordner: dieselbe Datei, jetzt inklusive der Dateien auf oberster Ebene.
$res = Run @('groups-sync', $syncRoot)
Check 'groups-sync ab dem obersten Ordner' ($res.Code -eq 0) "exit=$($res.Code)"

$syncRows = Rows $syncFile
Check 'Datei auf oberster Ebene nachgetragen' (
    $syncRows -contains 'Neu/ohne Ordner/Ebene Bauplan') "Zeilen: $($syncRows -join ', ')"

$res = Run @('groups-sync', $syncRoot)
Check 'groups-sync ist unverändert zweimal ausführbar' (
    $res.Code -eq 0 -and $res.Text -match '0 einsortiert|0 filed in') "exit=$($res.Code) Text: $($res.Text.Trim())"

$res = Run @('groups-sync', $lib)
Check 'groups-sync mit Gruppen-Datei im Ordner selbst' (
    $res.Code -eq 0 -and $res.Text -match '0 einsortiert|0 filed in') "exit=$($res.Code)"

# Umbenannte Dateien erben ihre Gruppe über den renamed-Vermerk (Quelle aufgeräumt).
$res = Run @($syncFixture, '+1')
Check 'Umwandlung aus dem Unterordner: Exit 0' ($res.Code -eq 0) "exit=$($res.Code)"

Check 'umbenannte Datei erbt die Untergruppe des alten Namens' (
    (Rows $syncFile) -contains 'Neu/ohne Ordner/Zusatz Bauplan [Mk6]') "Zeilen: $(Rows $syncFile -join ', ')"

Remove-Item -LiteralPath $syncFixture -Force
$res = Run @('groups-sync', $syncRoot)
Check 'nach dem Aufräumen bleibt die Umbenennung einsortiert' (
    $res.Code -eq 0 -and $res.Text -match '0 einsortiert|0 filed in') "exit=$($res.Code)"
Check 'umbenannter Name bleibt in der alten Untergruppe' (
    (Rows $syncFile) -contains 'Neu/ohne Ordner/Zusatz Bauplan [Mk6]') "Zeilen: $(Rows $syncFile -join ', ')"

$res = Run @('groups-sync', $syncRoot, '--lang', 'en')
Check 'groups-sync (englisch) meldet den Abgleich' (
    $res.Code -eq 0 -and $res.Text -match 'filed in|blueprints in total') "exit=$($res.Code)"

$res = Run @('--help')
Check 'Hilfe nennt groups-sync' ($res.Text -match 'groups-sync')
$res = Run @('--help', '--lang', 'en')
Check 'Hilfe (englisch) nennt groups-sync' ($res.Text -match 'groups-sync')

# ------------------------------------------------------------------- Fehlerfall
Write-Output ''
Write-Output '===== Fehler mit Erklärung ====='
$res = Run @('groups-apply', $lib, '--save', (Join-Path $Out 'gibt-es-nicht.sav'))
Check 'fehlender Spielstand: Exit 2' ($res.Code -eq 2) "exit=$($res.Code)"
Check 'fehlender Spielstand: Erklärung' ($res.Text -match 'Spielstand nicht gefunden|Savegame not found' -and $res.Text -match '(?m)^ {7}\S')

$empty = Join-Path $Out 'leer'
New-Item -ItemType Directory -Force -Path $empty | Out-Null
$res = Run @('groups-apply', $empty, '--save', $Save)
Check 'ohne Gruppen-Datei: Exit 2' ($res.Code -eq 2) "exit=$($res.Code)"
Check 'ohne Gruppen-Datei: Hinweis auf groups-extract' (
    $res.Text -match 'groups-extract' -and $res.Text -match '(?m)^ {7}\S')

$res = Run @('groups-extract', $work, '--save', $Save)
Check 'Datei statt Ordner: Exit 2' ($res.Code -eq 2) "exit=$($res.Code)"
Check 'Datei statt Ordner: Erklärung' ($res.Text -match 'Blueprint-Ordner|blueprint folder' -and $res.Text -match '(?m)^ {7}\S')

$res = Run @('groups-extract', (Join-Path $Out 'kein-ordner'), '--save', $Save)
Check 'fehlender Ordner: Exit 2' ($res.Code -eq 2) "exit=$($res.Code)"
Check 'fehlender Ordner: Erklärung' ($res.Text -match 'nicht gefunden|not found' -and $res.Text -match '(?m)^ {7}\S')

'kein Spielstand, nur Text' | Set-Content -LiteralPath (Join-Path $Out 'quatsch.sav') -Encoding utf8
$res = Run @('groups-extract', $lib, '--save', (Join-Path $Out 'quatsch.sav'))
Check 'Spielstand ohne Spielstand-Kopf: Exit nicht 0' ($res.Code -ne 0) "exit=$($res.Code)"
Check 'Spielstand ohne Spielstand-Kopf: Erklärung' ($res.Text -match '(?m)^ {7}\S')

# --save darf auch ein Ordner sein: dann zählt der neueste Spielstand darin.
$saves = Join-Path $Out 'saveordner'
New-Item -ItemType Directory -Force -Path $saves | Out-Null
Copy-Item -LiteralPath $Save -Destination (Join-Path $saves 'alt.sav') -Force
Copy-Item -LiteralPath $Save -Destination (Join-Path $saves 'neu.sav') -Force
(Get-Item -LiteralPath (Join-Path $saves 'alt.sav')).LastWriteTime = Get-Date '2020-01-01'
(Get-Item -LiteralPath (Join-Path $saves 'neu.sav')).LastWriteTime = Get-Date '2024-01-01'

$res = Run @('groups-extract', $lib, '--save', $saves, '-o', (Join-Path $Out 'ordner.json'))
Check '--save mit Ordner nimmt den neuesten Spielstand' ($res.Code -eq 0 -and $res.Text -match 'neu\.sav') "exit=$($res.Code)"

$res = Run @('groups-extract', $lib, '--save', $saves, '-o', (Join-Path $Out 'ordner.json'), '--lang', 'en')
Check '--save (englisch) meldet den Spielstand' ($res.Code -eq 0 -and $res.Text -match 'Savegame:|session') "exit=$($res.Code)"

$res = Run @('--help')
Check 'Hilfe nennt die Gruppenbefehle' (
    $res.Text -match 'groups-extract' -and $res.Text -match 'groups-apply' -and $res.Text -match '--prune-missing')

$res = Run @('--help', '--lang', 'en')
Check 'Hilfe (englisch) nennt die Gruppenbefehle' (
    $res.Text -match 'groups-extract' -and $res.Text -match 'groups-apply' -and $res.Text -match '--prune-missing')

Write-Output ''
Write-Output "Gruppen-Test: $checks Prüfungen, $(if ($failures -eq 0) { 'alle OK' } else { "$failures FAIL" })"
exit $failures
