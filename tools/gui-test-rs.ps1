# GUI-Prüfung für die Rust-Oberfläche (Phase 2): startet sbpupdowngrade-gui.exe, treibt das
# Fenster über UI-Automation an (Einlesen, Gruppierung holen und einsetzen, Spaltenfilter,
# Häkchen, Umwandeln, ziehbare Breiten, Sprachwechsel) und prüft, was auf der Scheibe landet –
# einschließlich des zweiten und dritten Starts: Filter, gezogene Breiten und abgewählte Dateien
# müssen dann noch da sein.
#
# Die Suite ist das Gegenstück zu tools\gui-test.ps1 (Maßstab aus dem C#-Projekt): derselbe Ablauf,
# dieselben Prüfpunkte, dieselben Demodateien. Die Rust-Oberfläche hat keine AutomationId, aber ihre
# Felder tragen zugängliche Namen (TargetBox, SavePathBox, LogBox, ScanButton, RunButton,
# GroupsExtractButton, GroupsApplyButton, LanguageButton, ClearFiltersButton, ResetWidthsButton,
# SelectAllCheckBox, FileSelectCheckBox, FilterBox<Date>, StatusText). Schlüssel der Prüfung ist
# immer dieser Name – die sichtbare Beschriftung wechselt mit der Sprache, der Name nicht.
#
# egui-Eigenheiten, die die Suite trägt:
#   · Tabellenzeilen haben keinen eigenen Steuerungstyp – gezählt wird das Zeilenhäkchen, und ein
#     Häkchen wird über das waagerechte Band des Dateinamens derselben Zeile zugeordnet.
#   · Das Kopf-Häkchen gilt für die sichtbaren Zeilen und kennt nur An und Aus – wie in der WPF-Fassung.
#   · Ohne Filter steht über der Tabelle der Hinweistext, erst mit Filter erscheinen Zahlen.
#   · Die Rückfrage „Gruppen einsetzen“ ist kein eigenes Fenster, sondern ein Fenster im Hauptfenster.
#
# Die Suite verändert nichts an den Demodateien des Projekts: gearbeitet wird mit Kopien im
# Ausgabeordner, und der Spielstand wird als Kopie behandelt.
#
# Beispiele:
#   .\tools\gui-test-rs.ps1
#   .\tools\gui-test-rs.ps1 -Gui target\debug\sbpupdowngrade-gui.exe -Cli target\debug\sbpupdowngrade.exe
#   .\tools\gui-test-rs.ps1 -Shot T:\TEMP\opencode\SbpUpDowngrade-rs-gui.png
param(
    [string]$Blueprint = (Join-Path (Split-Path -Parent $PSScriptRoot) 'test\4x Mixer Mk6.sbp'),
    [string]$Gui = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade-gui.exe'),
    [string]$Cli = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\release\sbpupdowngrade.exe'),
    [string]$Work = 'T:\TEMP\opencode\sbpupdowngrade-gui-rs',
    [string]$Save = 'T:\TEMP\opencode\sfresearch\savtest\sample.sav',
    [int]$WaitSeconds = 20,
    [string]$Shot = ''
)
$ErrorActionPreference = 'Continue'

# Die Rust-Fassungen schreiben UTF-8; ohne Umstellung liest PowerShell die Ausgabe in der
# OEM-Codepage und Umlaute werden zu '?'.
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

Add-Type @"
using System;
using System.Runtime.InteropServices;

public class Win32Gui {
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, int extra);
    public const uint LEFT_DOWN = 0x0002, LEFT_UP = 0x0004;
}
"@

$Results = [Collections.Generic.List[PSObject]]::new()

function Check([string]$name, [bool]$ok, [string]$detail = '') {
    $Results.Add([pscustomobject]@{ Name = $name; Ok = $ok; Detail = $detail })
    $mark = if ($ok) { 'ok' } else { 'FEHLER' }
    $tail = if ($detail) { " ($detail)" } else { '' }
    Write-Output "[$mark] $name$tail"
}

# Erste Zeile eines Musters, für die Prüfpunkte mit Klartext in der Klammer.
function Snippet([string]$text, [string]$pattern) {
    if ($text -match $pattern) { return (($matches[0] -replace '\r', '') -replace '\n', ' / ') }
    return '–'
}

# ---------------------------------------------------------------- Fenster und Elemente

function Get-Window([int]$processId) {
    $byPid = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $processId)

    # Die Rust-Oberfläche hat genau ein Fenster; gefunden wird trotzdem das größte, damit
    # Hilfefenster oder Nachzügler nicht als Hauptfenster durchgehen.
    $best = $null
    $bestArea = 0.0

    foreach ($candidate in @([System.Windows.Automation.AutomationElement]::RootElement.FindAll(
        [System.Windows.Automation.TreeScope]::Children, $byPid))) {
        $rect = $candidate.Current.BoundingRectangle
        $area = [double]$rect.Width * [double]$rect.Height
        if ($rect.Width -ge 400 -and $rect.Height -ge 300 -and $area -gt $bestArea) { $best = $candidate; $bestArea = $area }
    }

    return $best
}

function Wait-Window([int]$processId, [int]$seconds) {
    for ($i = 0; $i -lt ($seconds * 4); $i++) {
        $window = Get-Window $processId
        if ($null -ne $window) { return $window }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

function Find-ByName([int]$processId, [string]$name) {
    $window = Get-Window $processId
    if ($null -eq $window) { return $null }

    $cond = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, $name)

    return $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
}

function Get-ByName([int]$processId, [string]$name) {
    $window = Get-Window $processId
    if ($null -eq $window) { return @() }

    $cond = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, $name)

    return @($window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond))
}

function Get-ByType([int]$processId, $type) {
    $window = Get-Window $processId
    if ($null -eq $window) { return @() }

    $cond = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $type)

    return @($window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond))
}

function Find-Text([int]$processId, [string]$regex) {
    foreach ($candidate in Get-ByType $processId ([System.Windows.Automation.ControlType]::Text)) {
        if ([string]$candidate.Current.Name -match $regex) { return $candidate }
    }
    return $null
}

function Match-Text([int]$processId, [string]$regex) {
    return @(Get-ByType $processId ([System.Windows.Automation.ControlType]::Text) |
        Where-Object { [string]$_.Current.Name -match $regex })
}

function Count-Text([int]$processId, [string]$name) {
    return @(Match-Text $processId ([regex]::Escape($name))).Count
}

function Text-Names($elements) {
    return @($elements | ForEach-Object { [string]$_.Current.Name })
}

# Die Tabelle hat keine DataItem-Knoten: gezählt werden die Zeilenhäkchen. Weil nur sichtbare
# Zeilen gezeichnet werden, ist das zugleich die Zahl der Zeilen, die der Filter durchlässt.
function Row-Count([int]$processId) {
    return @(Get-ByName $processId 'FileSelectCheckBox').Count
}

function Invoke-Element([int]$processId, [string]$name) {
    $el = Find-ByName $processId $name
    if ($null -eq $el) { return $false }

    try {
        $el.GetCurrentPattern([System.Windows.Automation.InvokePatternIdentifiers]::Pattern).Invoke()
        Start-Sleep -Milliseconds 350
        return $true
    } catch {
        return $false
    }
}

function Bring-Front([int]$processId) {
    $window = Get-Window $processId
    if ($null -eq $window) { return }
    try { [void][Win32Gui]::SetForegroundWindow([IntPtr]$window.Current.NativeWindowHandle) } catch { }
}

# ---------------------------------------------------------------- Felder

function Get-FieldText([int]$processId, [string]$name) {
    $el = Find-ByName $processId $name
    if ($null -eq $el) { return '' }

    try {
        return [string]$el.GetCurrentPattern([System.Windows.Automation.ValuePatternIdentifiers]::Pattern).Current.Value
    } catch {
        return ''
    }
}

# Ein Feld schreiben: ValuePattern, ersatzweise LegacyIAccessible. Die Rust-Oberfläche meldet
# zugängliche Werte erst beim nächsten Bildaufbau, deshalb wird nachgelesen.
function Set-FieldText([int]$processId, [string]$name, [string]$text) {
    for ($try = 0; $try -lt 6; $try++) {
        $el = Find-ByName $processId $name
        if ($null -eq $el) { return "$($name) nicht gefunden" }

        try {
            $el.GetCurrentPattern([System.Windows.Automation.ValuePatternIdentifiers]::Pattern).SetValue($text)
        } catch {
            try {
                $el.GetCurrentPattern([System.Windows.Automation.LegacyIAccessiblePatternIdentifiers]::Pattern).SetValue($text)
            } catch {
                return "$($name): SetValue nicht möglich"
            }
        }

        for ($i = 0; $i -lt 8; $i++) {
            Start-Sleep -Milliseconds 250
            if ((Get-FieldText $processId $name) -eq $text) { return '' }
        }

        Bring-Front $processId
    }

    return "Text in $($name) wurde nicht übernommen"
}

# ---------------------------------------------------------------- Protokoll, Status, Zahlen

function Log-Text([int]$processId) { return Get-FieldText $processId 'LogBox' }

function Log-Line-Count([int]$processId) {
    $text = Log-Text $processId
    if (-not $text) { return 0 }
    return @($text -split "`n" | Where-Object { $_.Trim() }).Count
}

# Die Statuszeile sitzt über dem Fortschrittsbalken: gesucht wird der Text in dessen Band, und
# zwar zuerst nach den bekannten Statusworten – Zellen der Tabelle liegen nicht in diesem Band.
function Status-Text([int]$processId) {
    $bars = Get-ByType $processId ([System.Windows.Automation.ControlType]::ProgressBar)
    if ($bars.Count -eq 0) { return '' }

    $band = $bars[0].Current.BoundingRectangle
    $candidates = @()

    foreach ($candidate in Get-ByType $processId ([System.Windows.Automation.ControlType]::Text)) {
        $rect = $candidate.Current.BoundingRectangle
        if ($rect.Top -lt $band.Bottom -and $rect.Bottom -gt $band.Top -and [string]$candidate.Current.Name) {
            $candidates += [string]$candidate.Current.Name
        }
    }

    foreach ($candidate in $candidates) {
        if ($candidate -match 'Dateien ausgewählt|files selected|sichtbar|visible') { return $candidate }
    }

    foreach ($candidate in $candidates) {
        if ($candidate -match '^(bereit|ready|verarbeite|Gruppen|Start|Spielstand|abgebrochen|Nichts|Filter|Spaltenbreiten|Sprache|Language|Columns)') { return $candidate }
    }

    if ($candidates.Count -gt 0) { return $candidates[0] }
    return ''
}

function Wait-Status([int]$processId, [string]$regex, [int]$seconds) {
    for ($i = 0; $i -lt ($seconds * 3); $i++) {
        $text = Status-Text $processId
        if ($text -match $regex) { return $text }
        Start-Sleep -Milliseconds 350
    }
    return (Status-Text $processId)
}

function Wait-Ready([int]$processId, [int]$seconds) {
    return Wait-Status $processId '^(bereit|ready)' $seconds
}

function Wait-Log([int]$processId, [string]$pattern, [int]$seconds) {
    for ($i = 0; $i -lt ($seconds * 2); $i++) {
        $text = Log-Text $processId
        if ($text -match $pattern) { return $text }
        Start-Sleep -Milliseconds 500
    }
    return (Log-Text $processId)
}

# Was der gerade ausgelöste Lauf zusätzlich gemeldet hat: das Protokoll ab einer vorher geholten
# Zeilenzahl. Ohne diese Grenze gewinnt ein alter Protokollsatz das Warten.
function Log-Tail([int]$processId, [int]$from) {
    $lines = @((Log-Text $processId) -split "`r?`n" | Where-Object { $_.Trim() })
    if ($from -ge $lines.Count) { return '' }
    return ($lines[$from..($lines.Count - 1)] -join "`n")
}

function Wait-Log-New([int]$processId, [int]$from, [string]$pattern, [int]$seconds) {
    for ($i = 0; $i -lt ($seconds * 2); $i++) {
        $tail = Log-Tail $processId $from
        if ($tail -match $pattern) { return $tail }
        Start-Sleep -Milliseconds 500
    }

    return (Log-Tail $processId $from)
}

# Auf eine Scheibe-Änderung warten (Schreiben braucht einen Moment, UI-Automation meldet nur die Oberfläche).
function Wait-For([scriptblock]$test, [int]$seconds) {
    for ($i = 0; $i -lt ($seconds * 4); $i++) {
        if (& $test) { return $true }
        Start-Sleep -Milliseconds 250
    }

    return (& $test)
}

# Die Zeilenzusammenfassung über der Tabelle: „N von M Zeilen sichtbar“. Ohne Filter steht dort
# der Hinweistext – dann gibt es keine Zahlen, und das gilt hier als „alle Zeilen stehen“.
function Filter-Summary([int]$processId) {
    $el = Find-Text $processId '(\d+)\s+(von|of)\s+(\d+)\s+(Zeilen sichtbar|rows visible)'
    if ($null -eq $el) { return '' }
    return [string]$el.Current.Name
}

function Summary-Counts([int]$processId) {
    $text = Filter-Summary $processId
    if (-not $text) { return $null }

    $visible = 0
    $total = 0

    foreach ($match in [regex]::Matches($text, '(\d+)\s+(von|of)\s+(\d+)\s+(Zeilen sichtbar|rows visible)')) {
        $visible += [int]$match.Groups[1].Value
        $total = [int]$match.Groups[3].Value
    }

    return [pscustomobject]@{ visible = $visible; total = $total }
}

function Wait-Summary([int]$processId, [int]$expectVisible, [int]$expectTotal) {
    for ($i = 0; $i -lt 24; $i++) {
        $counts = Summary-Counts $processId
        if ($counts -and $counts.visible -eq $expectVisible -and $counts.total -eq $expectTotal) { return $counts }
        Start-Sleep -Milliseconds 250
    }
    return (Summary-Counts $processId)
}

function Wait-NoFilter([int]$processId) {
    for ($i = 0; $i -lt 24; $i++) {
        if ($null -eq (Summary-Counts $processId)) { return $true }
        Start-Sleep -Milliseconds 250
    }
    return $false
}

function Fmt-Summary($counts) {
    if ($null -eq $counts) { return 'keine Angabe' }
    return "$($counts.visible)/$($counts.total)"
}

# ---------------------------------------------------------------- Häkchen (Kopf und Zeilen)

function Switch-State($el) {
    if ($null -eq $el) { return 'kein Schalter' }
    try { return [string]$el.GetCurrentPattern([System.Windows.Automation.TogglePatternIdentifiers]::Pattern).Current.ToggleState }
    catch { return 'kein Schalter' }
}

function Get-HeadState([int]$processId) { return Switch-State (Find-ByName $processId 'SelectAllCheckBox') }

function Press-HeadSwitch([int]$processId) {
    $el = Find-ByName $processId 'SelectAllCheckBox'
    if ($null -eq $el) { return $false }

    try {
        $el.GetCurrentPattern([System.Windows.Automation.TogglePatternIdentifiers]::Pattern).Toggle()
        Start-Sleep -Milliseconds 500
        return $true
    } catch {
        return $false
    }
}

# Das Häkchen einer Zeile: alle Zeilen-Häkchen tragen denselben Namen, also ordnet die Geometrie
# sie zu – das Häkchen liegt im Band des Dateinamens und links von ihm (Häkchen- dann Dateispalte).
function Find-RowSwitch([int]$processId, [string]$fileName) {
    $window = Get-Window $processId
    if ($null -eq $window) { return $null }

    $nameCond = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, $fileName)
    $nameEl = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $nameCond)
    if ($null -eq $nameEl) { return $null }

    $rowRect = $nameEl.Current.BoundingRectangle
    if ($rowRect.Height -le 0) { return $null }

    $boxCond = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, 'FileSelectCheckBox')

    foreach ($candidate in @($window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $boxCond))) {
        $rect = $candidate.Current.BoundingRectangle
        if ($rect.Height -le 0) { continue }
        if ($rect.Top -lt $rowRect.Bottom -and $rect.Bottom -gt $rowRect.Top -and $rect.Right -le ($rowRect.Left + 40)) {
            return $candidate
        }
    }

    return $null
}

function Get-RowState([int]$processId, [string]$fileName) { return Switch-State (Find-RowSwitch $processId $fileName) }

function Set-RowState([int]$processId, [string]$fileName, [string]$want) {
    for ($try = 0; $try -lt 4; $try++) {
        if ((Get-RowState $processId $fileName) -eq $want) { return $true }

        $el = Find-RowSwitch $processId $fileName
        if ($null -eq $el) { return $false }

        try {
            $el.GetCurrentPattern([System.Windows.Automation.TogglePatternIdentifiers]::Pattern).Toggle()
        } catch {
            return $false
        }

        Start-Sleep -Milliseconds 550
    }

    return (Get-RowState $processId $fileName) -eq $want
}

# ---------------------------------------------------------------- Gruppen, Breite, Rückfrage

function Read-Groups([string]$path) {
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    try { return (Get-Content -LiteralPath $path -Raw -Encoding UTF8 | ConvertFrom-Json) } catch { return $null }
}

function Group-Names([string]$path, [string]$subCategory) {
    $json = Read-Groups $path
    if ($null -eq $json) { return @() }

    $names = @()
    foreach ($category in @($json.categories)) {
        foreach ($sub in @($category.subCategories)) {
            if ($sub.subCategory -eq $subCategory) { $names += @($sub.blueprints) }
        }
    }

    return $names
}

# Eine Untergruppe in der Gruppen-Datei umziehen – so, wie es auch von Hand oder per KI gemacht
# würde, bevor die Gruppierung in den Spielstand geschrieben wird.
function Move-GroupEntry([string]$path, [string]$name, [string]$from, [string]$to) {
    $json = Read-Groups $path
    if ($null -eq $json) { return $false }

    $target = $null
    foreach ($category in @($json.categories)) {
        foreach ($sub in @($category.subCategories)) {
            if ($sub.subCategory -eq $to) { $target = $sub }
        }
    }

    if ($null -eq $target) { return $false }

    $moved = $false
    foreach ($category in @($json.categories)) {
        foreach ($sub in @($category.subCategories)) {
            if ($sub.subCategory -ne $from) { continue }

            $list = @($sub.blueprints)
            if ($list -notcontains $name) { continue }

            $sub.blueprints = @($list | Where-Object { $_ -ne $name })
            $moved = $true
        }
    }

    if (-not $moved) { return $false }

    $target.blueprints = @(@($target.blueprints) + $name)

    $text = $json | ConvertTo-Json -Depth 8
    [IO.File]::WriteAllText($path, $text, [Text.UTF8Encoding]::new($false))

    return ((Group-Names $path $to) -contains $name)
}

# Spaltenbreite ziehen: für die Spaltengrenze bietet die Rust-Oberfläche kein Muster an, also wird
# mit der echten Maus gefasst und geschoben. Der Griff liegt fünf Gerätepixel rechts des Filterfelds.
function Resize-Column([int]$processId, [string]$filterName, [int]$delta) {
    $el = Find-ByName $processId $filterName
    if ($null -eq $el) { return $false }

    $before = [int]$el.Current.BoundingRectangle.Width
    $want = $before + $delta

    for ($try = 0; $try -lt 3; $try++) {
        $el = Find-ByName $processId $filterName
        if ($null -eq $el) { return $false }

        $rect = $el.Current.BoundingRectangle
        $grabX = [int][Math]::Round($rect.Right + 5)
        $grabY = [int][Math]::Round($rect.Top + $rect.Height / 2)
        $targetX = $grabX + $delta

        Bring-Front $processId
        Start-Sleep -Milliseconds 350

        [void][Win32Gui]::SetCursorPos($grabX, $grabY)
        Start-Sleep -Milliseconds 220
        [Win32Gui]::mouse_event([Win32Gui]::LEFT_DOWN, 0, 0, 0, 0)
        Start-Sleep -Milliseconds 150

        for ($step = 1; $step -le 24; $step++) {
            $x = [int][Math]::Round($grabX + $delta * $step / 24)
            [void][Win32Gui]::SetCursorPos($x, $grabY)
            Start-Sleep -Milliseconds 30
        }

        [Win32Gui]::mouse_event([Win32Gui]::LEFT_UP, 0, 0, 0, 0)
        Start-Sleep -Milliseconds 900

        $after = Find-ByName $processId $filterName
        if ($null -ne $after -and [int]$after.Current.BoundingRectangle.Width -ge ($want - 20)) { return $true }

        $delta = $delta + 40
    }

    return $false
}

# Die Rückfrage ist kein eigenes Fenster, sondern ein egui-Fenster im Hauptfenster: gesucht wird
# nach dem Knopf „Ja“ / „Yes“, und beantwortet gilt sie erst, wenn sie verschwunden ist.
function Dialog-IsOpen([int]$processId) {
    return ($null -ne (Find-ByName $processId 'Ja')) -or ($null -ne (Find-ByName $processId 'Yes'))
}

function Press-Dialog-Yes([int]$processId) {
    $button = Find-ByName $processId 'Ja'
    if ($null -eq $button) { $button = Find-ByName $processId 'Yes' }
    if ($null -eq $button) { return $false }

    try {
        $button.GetCurrentPattern([System.Windows.Automation.InvokePatternIdentifiers]::Pattern).Invoke()
    } catch {
        return $false
    }

    Start-Sleep -Milliseconds 900
    return (-not (Dialog-IsOpen $processId))
}

# ---------------------------------------------------------------- Fenster schließen, Foto, Einstellungen

function Close-Window([int]$processId) {
    $window = Get-Window $processId
    if ($null -ne $window) {
        try { $window.GetCurrentPattern([System.Windows.Automation.WindowPatternIdentifiers]::Pattern).Close() }
        catch { Stop-Process -Id $processId -Force -ErrorAction SilentlyContinue }
    }

    for ($i = 0; $i -lt 60; $i++) {
        if ($null -eq (Get-Window $processId)) { Start-Sleep -Milliseconds 800; return $true }
        Start-Sleep -Milliseconds 250
    }

    Stop-Process -Id $processId -Force -ErrorAction SilentlyContinue
    return $true
}

function Take-Shot([int]$processId, [string]$path, [string]$bildPath = '') {
    # Weg 1: die Oberflaeche hat ihre eigene Bildphase auf Verlangen herausgegeben (--bild).
    # Auf diesem Rechner ist das der einzige Weg, der die gemalten Pixel wirklich zeigt:
    # CopyFromScreen und PrintWindow liefern fuer dieses Fenster nur Weiss und Schwarz.
    if ($bildPath -ne '') {
        for ($warten = 0; $warten -lt 40; $warten++) {
            if ((Test-Path -LiteralPath $bildPath) -and ((Get-Item -LiteralPath $bildPath).Length -gt 1000)) { break }

            Start-Sleep -Milliseconds 500
        }

        if (-not (Test-Path -LiteralPath $bildPath)) {
            # Die Oberflaeche konnte (oder wollte) kein Bild herausgeben: es folgt Weg 2.
        }
        else {
            try {
                Add-Type -AssemblyName System.Drawing
                New-Item -ItemType Directory -Force -Path (Split-Path $path) | Out-Null
                $bild = [System.Drawing.Image]::FromFile((Get-Item -LiteralPath $bildPath).FullName)
                $bild.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
                $bild.Dispose()
            } catch {
                return $false
            }

            return (Test-Path -LiteralPath $path)
        }
    }

    Bring-Front $processId
    Start-Sleep -Milliseconds 900

    $window = Get-Window $processId
    if ($null -eq $window) { return $false }

    $rect = $window.Current.BoundingRectangle
    if ($rect.Width -le 1 -or $rect.Height -le 1) { return $false }

    $left = [Math]::Max(0, [int]$rect.Left)
    $top = [Math]::Max(0, [int]$rect.Top)
    $width = [Math]::Max(1, [int]$rect.Width)
    $height = [Math]::Max(1, [int]$rect.Height)

    # Weg 2: Bildschirmabgriff der Fensterlage.
    try {
        Add-Type -AssemblyName System.Drawing

        $bitmap = New-Object System.Drawing.Bitmap $width, $height
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($left, $top, 0, 0, $bitmap.Size)
        $graphics.Dispose()

        New-Item -ItemType Directory -Force -Path (Split-Path $path) | Out-Null
        $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        $bitmap.Dispose()
    } catch {
        return $false
    }

    return (Test-Path -LiteralPath $path)
}

function Settings-Json() {
    if (-not (Test-Path -LiteralPath $settingsFile)) { return $null }
    try { return (Get-Content -LiteralPath $settingsFile -Raw -Encoding UTF8 | ConvertFrom-Json) } catch { return $null }
}

function Deselected-Names($settings) {
    if ($null -eq $settings -or $null -eq $settings.deselected) { return @() }

    $names = @()
    foreach ($entry in $settings.deselected.PSObject.Properties) { $names += @($entry.Value) }

    return $names
}

function Width-Of($settings, [string]$key) {
    if ($null -eq $settings -or $null -eq $settings.columnWidths) { return $null }
    return $settings.columnWidths.$key
}

function Write-Settings([hashtable]$values) {
    New-Item -ItemType Directory -Force -Path (Split-Path $settingsFile) | Out-Null
    $json = $values | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText($settingsFile, $json, [Text.UTF8Encoding]::new($false))
}

function Written-Blueprints([string]$directory) {
    return @(Get-ChildItem -LiteralPath $directory -Recurse -File | Where-Object { $_.Name -match '\[Mk\d\]\.sbp$' })
}

function Stop-Gui() {
    Get-Process -Name sbpupdowngrade-gui -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

# ===================================================================== Vorbereitung

if (-not (Test-Path -LiteralPath $Gui)) {
    throw "Rust-GUI fehlt: $Gui (zuerst: cargo build --release -p sbpupdowngrade-gui)"
}

if (-not (Test-Path -LiteralPath $Blueprint)) {
    throw "Demobauplan fehlt: $Blueprint"
}

Stop-Gui

New-Item -ItemType Directory -Force -Path $Work | Out-Null

$cliPath = $null
if (Test-Path -LiteralPath $Cli) { $cliPath = $Cli }

$demo = Join-Path $Work 'demos'
Remove-Item -LiteralPath $demo -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path (Join-Path $demo 'unterordner') | Out-Null

# Die Oberfläche sucht die Gruppen-Datei auch in den Ordern über dem Ziel: liegt dort eine, wäre
# das ein anderes Blatt als das, was die Suite prüft.
foreach ($ancestor in @($demo, (Split-Path $demo), (Split-Path (Split-Path $demo)))) {
    $stray = Join-Path $ancestor 'blueprint-groups.json'
    if ((Test-Path -LiteralPath $stray) -and -not ($stray -like "$demo*")) {
        throw "Gruppen-Datei im Ordner über dem Ziel: $stray (anderes -Work wählen)"
    }
}

# Drei Baupläne aus einem Demobauplan – dieselben Namen wie in der C#-Suite, damit sich beide
# Suiten Punkt für Punkt vergleichen lassen. „Kreisverkehr“ ist absichtlich ein Name des
# Spielstands: daran wird die Gruppenspalte geprüft.
$demoFiles = @()

$cfg = $Blueprint -replace '\.sbp$', '.sbpcfg'

foreach ($name in @('A', 'Kreisverkehr')) {
    $copy = Join-Path $demo "$name.sbp"
    Copy-Item -LiteralPath $Blueprint -Destination $copy -Force
    if (Test-Path -LiteralPath $cfg) { Copy-Item -LiteralPath $cfg -Destination (Join-Path $demo "$name.sbpcfg") -Force }

    $demoFiles += [pscustomobject]@{ Path = $copy; Name = "$name.sbp"; Hash = (Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash }
}

$copy = Join-Path $demo 'unterordner\Bodenlatten.sbp'
Copy-Item -LiteralPath $Blueprint -Destination $copy -Force
if (Test-Path -LiteralPath $cfg) { Copy-Item -LiteralPath $cfg -Destination (Join-Path $demo 'unterordner\Bodenlatten.sbpcfg') -Force }

$demoFiles += [pscustomobject]@{ Path = $copy; Name = 'Bodenlatten.sbp'; Hash = (Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash }

# Ein umgewandelter Bauplan liegt gleich zu Beginn auf der Scheibe: an ihm wird geprüft, dass die
# Oberfläche eine gemerkte Abwahl auch über den umbenannten Namen hält, und dass eine abgewählte
# Datei wirklich unberührt bleibt.
$premade = Join-Path $demo 'A [Mk6].sbp'
if ($cliPath) {
    $null = & $cliPath (Join-Path $demo 'A.sbp') '+1' '-o' $premade 2>&1
}

$premadeHash = ''
if (Test-Path -LiteralPath $premade) { $premadeHash = (Get-FileHash -LiteralPath $premade -Algorithm SHA256).Hash }

# Spielstand-Kopie: die Oberfläche darf den echten Spielstand nicht anfassen.
$gameSave = Join-Path $Work 'sample-gui.sav'
$gameBackup = $gameSave + '.bak'
$saveKnown = (Test-Path -LiteralPath $Save)

if ($saveKnown) {
    Copy-Item -LiteralPath $Save -Destination $gameSave -Force
    Remove-Item -LiteralPath $gameBackup -Force -ErrorAction SilentlyContinue
    $saveHash = (Get-FileHash -LiteralPath $gameSave -Algorithm SHA256).Hash
} else {
    $saveHash = ''
    Write-Output "  Hinweis: Test-Spielstand fehlt ($Save) – die Gruppenspalte bleibt leer."
}

$groupFile = Join-Path $demo 'blueprint-groups.json'
Remove-Item -LiteralPath $groupFile -Force -ErrorAction SilentlyContinue

$settingsFile = Join-Path $env:APPDATA 'SbpUpDowngrade\gui-settings.json'
$guiError = Join-Path $Work 'gui-stderr.txt'

Write-Output "Rust-GUI:      $Gui"
Write-Output "CLI:           $($cliPath)"
Write-Output "Demobauplan:   $Blueprint"
Write-Output "Demo-Kopien:   $demo"
Write-Output "Spielstand:    $gameSave"
Write-Output "Gruppen-Datei: $groupFile"
Write-Output "Einstellungen: $settingsFile"
Write-Output ''

# ===================================================================== Start mit vorgegebenen Werten
# Die Einstellungsdatei wird vor dem Start geschrieben: die Oberfläche soll beim Start genau diese
# Werte zeigen und beim Schließen ihre eigenen (Häkchen, Abwahlen, Breiten, Filter) ergänzen.

Write-Output '===== Start mit vorgegebenen Werten ====='

Write-Settings @{
    language      = 'de'
    recursive     = $true
    savePath      = $gameSave
    target        = $demo
    columnFilters = @{}
    columnWidths  = @{}
    windowWidth   = 1240
    windowHeight  = 820
    deselected    = @{}
}

$proc = Start-Process -FilePath $Gui -ArgumentList $demo, '--lang', 'de' -PassThru -RedirectStandardError $guiError
Start-Sleep -Seconds 1

$seedCheck = Settings-Json
Check 'Einstellungsdatei mit Startwerten lesbar' ($null -ne $seedCheck -and $seedCheck.language -eq 'de' -and $seedCheck.savePath -eq $gameSave) "language=$($seedCheck.language)"
Check 'Fenster erscheint' ($null -ne (Wait-Window $proc.Id ($WaitSeconds + 8))) "Prozess $($proc.Id)"
Check 'Zielordner steht im Feld TargetBox' ((Get-FieldText $proc.Id 'TargetBox') -eq $demo) "($(Get-FieldText $proc.Id 'TargetBox'))"

$scanStatus = Wait-Ready $proc.Id ($WaitSeconds + 12)
Check 'Startpfad wird eingelesen' ($scanStatus -match '^(bereit|ready)') "($scanStatus)"
Check 'Protokoll meldet das Einlesen' ((Log-Text $proc.Id) -match 'Blueprints gelesen aus|blueprints read from') "$(Snippet (Log-Text $proc.Id) '\d+ Blueprints gelesen aus[^\r\n]*')"
Check 'Protokoll startet mit mindestens drei Zeilen' ((Log-Line-Count $proc.Id) -ge 3) "$(Log-Line-Count $proc.Id) Zeilen"
Check 'Start zeigt die vier Baupläne' ((Row-Count $proc.Id) -eq 4) "$(Row-Count $proc.Id) Zeilen"

$summaryText = Snippet ((Text-Names (Match-Text $proc.Id 'Blueprints . \d+ B'))[0]) '.*'
Check 'Kenndaten der vier Demobaupläne' ((Match-Text $proc.Id '4 Blueprints · 76 Bänder · 44 Aufzüge · 304 Rohre · 8 Pumpen').Count -ge 1) $summaryText

Check 'Gruppenspalte ist vor der Gruppenabfrage nicht gefüllt' ((Count-Text $proc.Id 'Zug / Gleise') -eq 0) "$(Count-Text $proc.Id 'Zug / Gleise') Zellen"
Check 'Gruppenzeile meldet fehlende Gruppen-Datei' ($null -ne (Find-Text $proc.Id 'keine Gruppen-Datei')) "$(if (Find-Text $proc.Id 'keine Gruppen-Datei') { (Find-Text $proc.Id 'keine Gruppen-Datei').Current.Name } else { '–' })"
Check 'Statuszeile zählt die Auswahl' ((Status-Text $proc.Id) -match '4 von 4 Dateien ausgewählt') "($(Status-Text $proc.Id))"
Check 'Ohne Filter stehen alle Zeilen' (Wait-NoFilter $proc.Id) "($(Filter-Summary $proc.Id))"
Check 'Abwahlen des Starts bleiben leer' ((Deselected-Names $seedCheck).Count -eq 0) "$(Deselected-Names $seedCheck -join ', ')"

# ---- Gruppenspalte: Gruppen des Spielstands holen -------------------------------------
Check 'Feld für den Spielstand gefunden' ($null -ne (Find-ByName $proc.Id 'SavePathBox'))
Check 'Test-Spielstand steht im Spielstandfeld' ((Get-FieldText $proc.Id 'SavePathBox') -eq $gameSave) "($(Get-FieldText $proc.Id 'SavePathBox'))"
Check 'Knopf Gruppen holen gefunden' ($null -ne (Find-ByName $proc.Id 'GroupsExtractButton'))
Check 'Knopf Gruppen holen lässt sich betätigen' (Invoke-Element $proc.Id 'GroupsExtractButton')

$deadline = (Get-Date).AddSeconds(90)
while ((Get-Date) -lt $deadline -and -not (Test-Path -LiteralPath $groupFile)) { Start-Sleep -Milliseconds 400 }

Check 'Gruppen-Datei im Blueprint-Ordner geschrieben' (Test-Path -LiteralPath $groupFile) $groupFile

$groups = Read-Groups $groupFile
Check 'Gruppen-Datei trägt die Spielstand-Kopie' ($null -ne $groups -and $groups.sourceSave -eq (Split-Path -Leaf $gameSave)) "$(if ($groups) { $groups.sourceSave } else { '–' })"
Check 'Gruppen-Datei zählt die 147 Baupläne des Spielstands plus drei neue' ($null -ne $groups -and $groups.blueprintCount -eq 150) "$(if ($groups) { $groups.blueprintCount } else { '–' })"
Check 'Gruppen-Datei legt die Sammelgruppe Neu an' ($null -ne $groups -and @($groups.categories | Where-Object { $_.category -eq 'Neu' }).Count -eq 1) "$(if ($groups) { Text-Names $groups.categories | Out-String } else { '–' })"

Check 'Spielstand-Gruppe Zug/Gleise bleibt unangetastet' ((Group-Names $groupFile 'Gleise') -contains 'Kreisverkehr') "$(Group-Names $groupFile 'Gleise' -join ', ')"

$groupsLog = Wait-Log $proc.Id 'Gruppen \d+\s+Blueprints \d+' 40
$groupsMatch = [regex]::Match($groupsLog, 'Gruppen (\d+)\s+Blueprints (\d+)')
Check 'Protokoll meldet Gruppen und Baupläne' $groupsMatch.Success "$(Snippet $groupsLog 'Gruppen \d+\s+Blueprints \d+[^\r\n]*')"
Check 'Protokoll meldet das Einsortieren der fehlenden Dateien' ($groupsLog -match '\d+ einsortiert') "$(Snippet $groupsLog '\d+ einsortiert[^\r\n]*')"
Check 'Protokoll warnt vor der Sammelgruppe Neu' ($groupsLog -match 'Neu') "$(Snippet $groupsLog 'neu einsortierte[^\r\n]*')"

$hint = Find-Text $proc.Id 'Gruppen \d+\s+Blueprints \d+'
Check 'Gruppenzeile zählt mit' ($null -ne $hint) "$(if ($hint) { $hint.Current.Name } else { '–' })"

Check 'Gruppenspalte ist nach der Gruppenabfrage gefüllt' ((Count-Text $proc.Id 'Zug / Gleise') -ge 1) "$(Count-Text $proc.Id 'Zug / Gleise') Zellen"
Check 'Einsortierte Datei zeigt ihre Sammelgruppe' ((Count-Text $proc.Id 'Neu / ohne Ordner') -ge 1) "$(Count-Text $proc.Id 'Neu / ohne Ordner') Zellen"
Check 'Datei aus dem Unterordner zeigt den Ordnernamen' ((Count-Text $proc.Id 'Neu / unterordner') -ge 1) "$(Count-Text $proc.Id 'Neu / unterordner') Zellen"

Check 'Gruppen-Datei ist nach dem Holen bereit' ((Wait-Ready $proc.Id ($WaitSeconds + 8)) -match '^(bereit|ready)') "($(Status-Text $proc.Id))"

# ---- Filter der Tabelle ---------------------------------------------------------------
Check 'Filterfeld der Gruppenspalte gefunden' ($null -ne (Find-ByName $proc.Id 'FilterBoxGroup'))
Check 'Filterfeld schreiben' ((Set-FieldText $proc.Id 'FilterBoxGroup' 'Gleise') -eq '')

$groupCounts = Wait-Summary $proc.Id 1 4
Check 'Gruppenfilter zeigt die Datei aus Zug/Gleise' ($null -ne $groupCounts -and $groupCounts.visible -eq 1) "$(Fmt-Summary $groupCounts)"
Check 'Zeilenzähler meldet die Filterung' ((Filter-Summary $proc.Id) -match '1 von 4 Zeilen sichtbar') "($(Filter-Summary $proc.Id))"
Check 'Datei Zug/Gleise bleibt übrig' ((Count-Text $proc.Id 'Kreisverkehr.sbp') -eq 1) "$(Count-Text $proc.Id 'Kreisverkehr.sbp') Zellen"
Check 'Gefilterte Zeilen zählen in der Auswahl mit' ((Wait-Status $proc.Id 'sichtbar|visible' 12) -match 'sichtbar|visible') "($(Status-Text $proc.Id))"

Check 'Filterfeld wieder leeren' ((Set-FieldText $proc.Id 'FilterBoxGroup' '') -eq '')
Check 'Leeres Filterfeld blendet nichts aus' (Wait-NoFilter $proc.Id) "($(Filter-Summary $proc.Id))"

Check 'Filter ohne Treffer schreiben' ((Set-FieldText $proc.Id 'FilterBoxGroup' 'kein Treffer') -eq '')
Check 'Filter ohne Treffer blendet alle aus' ($null -ne (Wait-Summary $proc.Id 0 4)) "($(Filter-Summary $proc.Id))"
[void](Set-FieldText $proc.Id 'FilterBoxGroup' '')

Check 'Filterfeld der Objektespalte gefunden' ($null -ne (Find-ByName $proc.Id 'FilterBoxObjects'))
Check 'Objektfilter <100 schreiben' ((Set-FieldText $proc.Id 'FilterBoxObjects' '<100') -eq '')
Check 'Objektfilter <100 blendet alle aus' ($null -ne (Wait-Summary $proc.Id 0 4)) "($(Filter-Summary $proc.Id))"
Check 'Objektfilter <=802 blendet alle aus' ((Set-FieldText $proc.Id 'FilterBoxObjects' '<=802') -eq '')
Check 'Objektfilter <=802 blendet alle aus' ($null -ne (Wait-Summary $proc.Id 0 4)) "($(Filter-Summary $proc.Id))"
Check 'Objektfilter >=803 schreiben' ((Set-FieldText $proc.Id 'FilterBoxObjects' '>=803') -eq '')
Check 'Objektfilter >=803 lässt alle Zeilen stehen' (Wait-NoFilter $proc.Id) "($(Filter-Summary $proc.Id))"
[void](Set-FieldText $proc.Id 'FilterBoxObjects' '')

Check 'Filterfeld der Größenspalte gefunden' ($null -ne (Find-ByName $proc.Id 'FilterBoxSize'))
Check 'Größenfilter >=1KB schreiben' ((Set-FieldText $proc.Id 'FilterBoxSize' '>=1KB') -eq '')
Check 'Größenfilter >=1KB lässt alle Zeilen stehen' (Wait-NoFilter $proc.Id) "($(Filter-Summary $proc.Id))"
Check 'Größenfilter <1KB schreiben' ((Set-FieldText $proc.Id 'FilterBoxSize' '<1KB') -eq '')
Check 'Größenfilter <1KB blendet alle aus' ($null -ne (Wait-Summary $proc.Id 0 4)) "($(Filter-Summary $proc.Id))"
[void](Set-FieldText $proc.Id 'FilterBoxSize' '')

$actionCells = @(Match-Text $proc.Id '→Mk').Count
Check 'Aktionsspalte zeigt die geplante Umwandlung' ($actionCells -ge 4) "$actionCells Zellen"
Check 'Aktionsfilter schreiben' ((Set-FieldText $proc.Id 'FilterBoxAction' 'kein Treffer') -eq '')
Check 'Aktionsfilter ohne Treffer blendet alle aus' ($null -ne (Wait-Summary $proc.Id 0 4)) "($(Filter-Summary $proc.Id))"
[void](Set-FieldText $proc.Id 'FilterBoxAction' '')

Check 'Filterfeld der Warnungsspalte gefunden' ($null -ne (Find-ByName $proc.Id 'FilterBoxWarnings'))
Check 'Warnungsfilter 0 lässt alle Zeilen stehen' ((Set-FieldText $proc.Id 'FilterBoxWarnings' '0') -eq '')
Check 'Warnungsfilter 0 blendet nichts aus' (Wait-NoFilter $proc.Id) "($(Filter-Summary $proc.Id))"
Check 'Warnungsfilter !=0 blendet alle aus' ((Set-FieldText $proc.Id 'FilterBoxWarnings' '!=0') -eq '')
Check 'Warnungsfilter !=0 blendet alle aus' ($null -ne (Wait-Summary $proc.Id 0 4)) "($(Filter-Summary $proc.Id))"
[void](Set-FieldText $proc.Id 'FilterBoxWarnings' '')

Check 'Knopf Filter löschen gefunden' ($null -ne (Find-ByName $proc.Id 'ClearFiltersButton'))
[void](Set-FieldText $proc.Id 'FilterBoxGroup' 'Zug')
Check 'Knopf Filter löschen lässt sich betätigen' (Invoke-Element $proc.Id 'ClearFiltersButton')
Check 'Filter löschen setzt die Filterfelder zurück' ((Get-FieldText $proc.Id 'FilterBoxGroup') -eq '') "($(Get-FieldText $proc.Id 'FilterBoxGroup'))"
Check 'Filter löschen meldet im Statusfeld' ((Wait-Status $proc.Id 'Filter gelöscht|Filters cleared' 12) -match 'Filter gelöscht|Filters cleared') "($(Status-Text $proc.Id))"
Check 'Nach dem Filterlöschen stehen alle Zeilen' (Wait-NoFilter $proc.Id) "($(Filter-Summary $proc.Id))"

# ---- Häkchen in der Tabelle ----------------------------------------------------------
Check 'Kopf-Häkchen gesetzt' ((Get-HeadState $proc.Id) -eq 'On') "($(Get-HeadState $proc.Id))"
$switchCount = @(Get-ByType $proc.Id ([System.Windows.Automation.ControlType]::CheckBox)).Count
Check 'Häkchen in der Tabelle gefunden' ($switchCount -ge 5) "$switchCount Schalter"
Check 'Zeilenhäkchen gefunden' ($null -ne (Find-RowSwitch $proc.Id 'A.sbp') -and $null -ne (Find-RowSwitch $proc.Id 'Bodenlatten.sbp')) "$(Get-RowState $proc.Id 'A.sbp') / $(Get-RowState $proc.Id 'Bodenlatten.sbp')"

Check 'Datei A.sbp abwählen' (Set-RowState $proc.Id 'A.sbp' 'Off') "$(Get-RowState $proc.Id 'A.sbp')"
Check 'Kopf-Häkchen ist bei Teilauswahl nicht gesetzt' ((Get-HeadState $proc.Id) -eq 'Off') "($(Get-HeadState $proc.Id))"
Check 'Zusammenfassung der Auswahl nach der Abwahl' ((Status-Text $proc.Id) -match '3 von 4 Dateien ausgewählt') "($(Status-Text $proc.Id))"
Check 'Abgewählte Datei bleibt in der Tabelle stehen' ((Count-Text $proc.Id 'A.sbp') -eq 1) "$(Count-Text $proc.Id 'A.sbp') Zellen"

Check 'Kopf-Häkchen wählt alle an' ((Press-HeadSwitch $proc.Id) -and (Get-HeadState $proc.Id) -eq 'On' -and (Get-RowState $proc.Id 'A.sbp') -eq 'On') "($(Get-HeadState $proc.Id))"
Check 'Kopf-Häkchen wählt alle ab' ((Press-HeadSwitch $proc.Id) -and (Get-HeadState $proc.Id) -eq 'Off' -and (Get-RowState $proc.Id 'A.sbp') -eq 'Off') "($(Get-HeadState $proc.Id))"
Check 'Kopf-Häkchen wählt wieder alle an' ((Press-HeadSwitch $proc.Id) -and (Get-HeadState $proc.Id) -eq 'On') "($(Get-HeadState $proc.Id))"

Check 'Umwandeln-Knopf gefunden' ($null -ne (Find-ByName $proc.Id 'RunButton'))
# Die Abwahl meldet die Rust-Oberfläche erst im Moment des Umwanddens – vorher steht sie nur in der Tabelle.
Check 'Abwahl meldet im Protokoll erst beim Umwandeln' (-not ((Log-Text $proc.Id) -match 'abgewählt')) "$(Snippet (Log-Text $proc.Id) 'abgewählt[^\r\n]*')"

# ---- Umwandeln: nur der Kreisverkehr wird verarbeitet ---------------------------------
Check 'Umwandeln: Datei A.sbp abgewählt' (Set-RowState $proc.Id 'A.sbp' 'Off') "$(Get-RowState $proc.Id 'A.sbp')"
Check 'Umwandeln: umgebaute Datei A [Mk6].sbp abgewählt' (Set-RowState $proc.Id 'A [Mk6].sbp' 'Off') "$(Get-RowState $proc.Id 'A [Mk6].sbp')"
Check 'Umwandeln: Datei im Unterordner abgewählt' (Set-RowState $proc.Id 'Bodenlatten.sbp' 'Off') "$(Get-RowState $proc.Id 'Bodenlatten.sbp')"
Check 'Umwandeln: eine von vier Dateien ausgewählt' ((Wait-Status $proc.Id '1 von 4 Dateien ausgewählt' 12) -match '1 von 4 Dateien ausgewählt') "($(Status-Text $proc.Id))"

$linesBefore = Log-Line-Count $proc.Id
Check 'Umwandeln: Knopf lässt sich betätigen' (Invoke-Element $proc.Id 'RunButton')

$runDone = Wait-Ready $proc.Id ($WaitSeconds + 12)
$runLog = Log-Tail $proc.Id $linesBefore
Check 'Protokoll nach dem Umwandeln gewachsen' ((Log-Line-Count $proc.Id) -gt $linesBefore) "$linesBefore -> $(Log-Line-Count $proc.Id) Zeilen"
Check 'Protokoll nennt die Auswahl (1 von 4)' ($runLog -match '1 von 4 Blueprints') "$(Snippet $runLog 'Start: [^\r\n]*')"
Check 'Protokoll meldet die drei Abwahlen' ($runLog -match '3 Blueprints sind abgewählt') "$(Snippet $runLog '\d+ Blueprints sind abgewählt[^\r\n]*')"
Check 'Protokoll meldet geschriebene Dateien' ($runLog -match '\d+ geschrieben') "$(Snippet $runLog '\d+ geschrieben[^\r\n]*')"
Check 'Protokoll nach dem Umwandeln bereit' ($runDone -match '^(bereit|ready)') "($runDone)"

Check 'Umwandeln schreibt den ausgewählten Bauplan' (Wait-For { Test-Path -LiteralPath (Join-Path $demo 'Kreisverkehr [Mk6].sbp') } 30)
Check '.sbpcfg mitgenommen' (Test-Path -LiteralPath (Join-Path $demo 'Kreisverkehr [Mk6].sbpcfg'))
Check 'Abgewählte Datei bleibt unberührt' ((Get-FileHash -LiteralPath $premade -Algorithm SHA256).Hash -eq $premadeHash)
Check 'Blueprint aus der abgewählten Unterordner-Datei nicht geschrieben' (-not (Test-Path -LiteralPath (Join-Path $demo 'unterordner\Bodenlatten [Mk6].sbp')))
Check 'Quellen bleiben unverändert' ((Get-FileHash -LiteralPath (Join-Path $demo 'Kreisverkehr.sbp') -Algorithm SHA256).Hash -eq $demoFiles[1].Hash)

Check 'Zeile der umgewandelten Datei zeigt das Ergebnis' ((Count-Text $proc.Id 'geschrieben') -ge 1) "$(Count-Text $proc.Id 'geschrieben') Zellen"

# ---- Nachträgliche Auswahl: die Datei im Unterordner kommt im zweiten Durchlauf ------
Check 'Nachträgliche Auswahl: Unterordner-Datei anhaken' (Set-RowState $proc.Id 'Bodenlatten.sbp' 'On') "$(Get-RowState $proc.Id 'Bodenlatten.sbp')"
Check 'Nachträgliche Auswahl: zwei von vier Dateien' ((Wait-Status $proc.Id '2 von 4 Dateien ausgewählt' 12) -match '2 von 4 Dateien ausgewählt') "($(Status-Text $proc.Id))"

$linesBeforeSecond = Log-Line-Count $proc.Id
Check 'Nachträgliche Auswahl: Umwandeln' (Invoke-Element $proc.Id 'RunButton')

Check 'Zweiter Umwandeln ist durch' ((Wait-Ready $proc.Id ($WaitSeconds + 12)) -match '^(bereit|ready)') "($(Status-Text $proc.Id))"
$secondRunLog = Wait-Log-New $proc.Id $linesBeforeSecond 'geschrieben|übersprungen|Fehler' 90

Check 'Nachträgliche Auswahl wird verarbeitet' (Wait-For { Test-Path -LiteralPath (Join-Path $demo 'unterordner\Bodenlatten [Mk6].sbp') } 30) "$(Snippet $secondRunLog '\d+ geschrieben[^\r\n]*')"
Check 'Drei Ergebnisse auf der Scheibe' (@(Written-Blueprints $demo).Count -eq 3) "$(Written-Blueprints $demo | ForEach-Object Name | Out-String)"
Check 'Abgewählte Datei immer noch unberührt' ((Get-FileHash -LiteralPath $premade -Algorithm SHA256).Hash -eq $premadeHash)

# ---- Oberfläche und CLI schreiben dieselben Bytes -------------------------------------
Write-Output ''
Write-Output '===== Oberfläche und CLI im Bytevergleich ====='

if (-not $cliPath) {
    Write-Output '  Hinweis: Die CLI-Fassung fehlt – der Byte-Vergleich entfällt.'
} else {
    $cliOut = Join-Path $Work 'cli'
    Remove-Item -LiteralPath $cliOut -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $cliOut | Out-Null

    foreach ($item in $demoFiles) {
        $target = Join-Path $cliOut (($item.Name -replace '\.sbp$', '') + ' [Mk6].sbp')
        $null = & $cliPath $item.Path '+1' '-o' $target 2>&1
    }

    $cliFiles = @(Get-ChildItem -LiteralPath $cliOut -File | Where-Object { $_.Name -match '\[Mk\d\]\.sbp$' })
    $cliCount = @($cliFiles).Count
    Check 'CLI schreibt dieselben drei Blueprints' ($cliCount -eq 3) "$cliCount Dateien"

    $guiFiles = Written-Blueprints $demo
    foreach ($cliFile in $cliFiles) {
        $guiFile = @($guiFiles | Where-Object { $_.Name -eq $cliFile.Name }) | Select-Object -First 1
        $same = ($null -ne $guiFile) -and ($guiFile.Hash -eq $cliFile.Hash)
        $detail = 'keine Datei in der Oberfläche'
        if ($null -ne $guiFile) { $detail = "GUI $([int]$guiFile.Length) B / CLI $([int]$cliFile.Length) B" }
        Check "Oberfläche und CLI schreiben identische Bytes: $($cliFile.Name)" $same $detail
    }
}

# ---- Gruppierung beim Umbauen: die umbenannte Datei rutscht in der Gruppen-Datei mit --
Write-Output ''
Write-Output '===== Gruppierung beim Umbauen ====='

$groups = Read-Groups $groupFile
$gleise = Group-Names $groupFile 'Gleise'

Check 'Umgewandelte Datei bleibt in Zug/Gleise' (@($gleise) -contains 'Kreisverkehr [Mk6]') "($($gleise -join ', '))"
Check 'Gruppen-Datei nennt den alten Namen nicht mehr' (-not (@($gleise) -contains 'Kreisverkehr')) "($($gleise -join ', '))"

$renamedEntries = @()
if ($null -ne $groups) { $renamedEntries = @($groups.renamed | Where-Object { $_.to -eq 'Kreisverkehr [Mk6]' }) }
$renamedCount = @($renamedEntries).Count
Check 'Gruppen-Datei merkt die Umbenennung' ($renamedCount -eq 1) "$renamedCount Einträge"
Check 'Gruppen-Datei nennt den Ausgangsnamen der Umbenennung' (@($renamedEntries).Count -eq 1 -and $renamedEntries[0].from -eq 'Kreisverkehr') "$(if (@($renamedEntries).Count -ge 1) { $renamedEntries[0].from } else { '–' })"

Check 'Unterordner-Datei bleibt in ihrer Sammelgruppe' ((Group-Names $groupFile 'unterordner') -contains 'Bodenlatten [Mk6]') "$(Group-Names $groupFile 'unterordner' -join ', ')"

Check 'Umgewandelte Datei behält ihre Gruppe in der Tabelle' ((Count-Text $proc.Id 'Zug / Gleise') -ge 1) "$(Count-Text $proc.Id 'Zug / Gleise') Zellen"

# ---- Neu einlesen: die Umbauten erscheinen als eigene Zeilen --------------------------
Write-Output ''
Write-Output '===== Blueprints neu einlesen ====='

Check 'Knopf Neu einlesen gefunden' ($null -ne (Find-ByName $proc.Id 'ScanButton'))
Check 'Knopf Neu einlesen lässt sich betätigen' (Invoke-Element $proc.Id 'ScanButton')
Check 'Neu einlesen ist bereit' ((Wait-Ready $proc.Id ($WaitSeconds + 16)) -match '^(bereit|ready)') "($(Status-Text $proc.Id))"

Check 'Neu einlesen zeigt die sechs Baupläne' ((Row-Count $proc.Id) -eq 6) "$(Row-Count $proc.Id) Zeilen"

$renamedRows = Match-Text $proc.Id '\[Mk\d\]\.sbp$'
Check 'Umgewandelte Blueprints stehen in der Liste' (@($renamedRows).Count -eq 3) "$(Text-Names $renamedRows -join ', ')"
Check 'Kenndaten nach dem Neulesen zählen sechs Baupläne' ((Match-Text $proc.Id '6 Blueprints · 114 Bänder').Count -ge 1) "$(Snippet ((Text-Names (Match-Text $proc.Id 'Blueprints . \d+ B'))[0]) '.*')"

Check 'Gemerkte Abwahl hält über das Neueinlesen' ((Get-RowState $proc.Id 'A.sbp') -eq 'Off') "$(Get-RowState $proc.Id 'A.sbp')"
Check 'Gemerkte Abwahl gilt auch für den umgewandelten Namen' ((Get-RowState $proc.Id 'A [Mk6].sbp') -eq 'Off') "$(Get-RowState $proc.Id 'A [Mk6].sbp')"
Check 'Andere Dateien bleiben angehakt' ((Get-RowState $proc.Id 'Bodenlatten.sbp') -eq 'On' -and (Get-RowState $proc.Id 'Kreisverkehr.sbp') -eq 'On') "$(Get-RowState $proc.Id 'Bodenlatten.sbp') / $(Get-RowState $proc.Id 'Kreisverkehr.sbp')"
Check 'Auswahl nach dem Neulesen gezählt' ((Status-Text $proc.Id) -match '4 von 6 Dateien ausgewählt') "($(Status-Text $proc.Id))"

# ---- Sprachwechsel -------------------------------------------------------------------
Write-Output ''
Write-Output '===== Sprachwechsel in der Oberfläche ====='

Check 'Sprachknopf gefunden' ($null -ne (Find-ByName $proc.Id 'LanguageButton'))
Check 'Sprachknopf betätigen' (Invoke-Element $proc.Id 'LanguageButton')

$english = Find-Text $proc.Id 'Filter fields sit in the column headers'
Check 'Oberfläche beschriftet nach dem Umschalten' ($null -ne $english) "$(if ($english) { $english.Current.Name } else { '–' })"
Check 'Protokoll meldet den Sprachwechsel' ((Log-Text $proc.Id) -match 'Language:|Sprache:') "$(Snippet (Log-Text $proc.Id) '(Language|Sprache): [^\r\n]*')"
Check 'Gruppenzeile übersetzt nach dem Umschalten' ($null -ne (Find-Text $proc.Id 'groups \d+\s+blueprints \d+')) "$(if (Find-Text $proc.Id 'groups \d+\s+blueprints \d+') { (Find-Text $proc.Id 'groups \d+\s+blueprints \d+').Current.Name } else { '–' })"

# Die Blueprints werden nach dem Sprachwechsel neu eingelesen – dann stehen Zeilentexte und
# Statuszeile in der neuen Sprache da.
Check 'Sprachwechsel liest neu ein' ((Wait-Status $proc.Id 'files selected' 25) -match 'files selected') "($(Status-Text $proc.Id))"
Check 'Tabelle nach dem Sprachwechsel gefüllt' ((Row-Count $proc.Id) -eq 6) "$(Row-Count $proc.Id) Zeilen"

Check 'Filterfeld schreiben (englisch)' ((Set-FieldText $proc.Id 'FilterBoxGroup' 'Gleise') -eq '')
$englishCounts = Wait-Summary $proc.Id 1 6
Check 'Zeilenzähler übersetzt mit' ($null -ne $englishCounts -and $englishCounts.visible -eq 1) "($(Filter-Summary $proc.Id))"
[void](Set-FieldText $proc.Id 'FilterBoxGroup' '')

Check 'Sprachknopf zurücksetzen' ((Invoke-Element $proc.Id 'LanguageButton') -and ((Wait-Status $proc.Id 'Dateien ausgewählt' 25) -match 'Dateien ausgewählt')) "($(Status-Text $proc.Id))"

# ---- Breite ziehen -------------------------------------------------------------------
Write-Output ''
Write-Output '===== Spaltenbreite ziehen ====='

Check 'Filterfeld der Dateispalte gefunden' ($null -ne (Find-ByName $proc.Id 'FilterBoxFile'))

$fileBox = Find-ByName $proc.Id 'FilterBoxFile'
$widthBefore = 0
if ($null -ne $fileBox) { $widthBefore = [int]$fileBox.Current.BoundingRectangle.Width }

Check 'Spaltengrenze lässt sich über UI-Automation ziehen' (Resize-Column $proc.Id 'FilterBoxFile' 120)

$fileBox = Find-ByName $proc.Id 'FilterBoxFile'
$widthAfter = 0
if ($null -ne $fileBox) { $widthAfter = [int]$fileBox.Current.BoundingRectangle.Width }

Check 'Dateispalte ist nach dem Ziehen breiter' ($widthAfter -ge ($widthBefore + 40)) "$widthBefore -> $widthafter px"

$live = Settings-Json
$liveWidth = Width-Of $live 'File'
$liveValue = 0.0
if ($null -ne $liveWidth) { $liveValue = [double]$liveWidth.value }
$liveText = 'keine Breite gemerkt'
if ($null -ne $liveWidth) { $liveText = "$($liveWidth.kind) $([Math]::Round($liveValue, 1))" }

Check 'Gezogene Breite in der Einstellungsdatei' ($null -ne $liveWidth -and $liveWidth.kind -eq 'pixel' -and [Math]::Abs($liveValue - $widthAfter) -le 25) $liveText

$otherWidth = Width-Of $live 'Group'
Check 'Nur gezogene Breiten werden gemerkt' ($null -eq $otherWidth) "$(if ($null -ne $otherWidth) { "Group=$($otherWidth.kind)" } else { 'Group nicht gemerkt' })"

# ---- Gruppierung einsetzen: die Spielerdatei bekommt die Gruppierung ----------------
Write-Output ''
Write-Output '===== Gruppierung einsetzen ====='

Check 'Untergruppe in der Gruppen-Datei verschoben' (Move-GroupEntry $groupFile 'Kreisverkehr [Mk6]' 'Gleise' 'Bahnhof') "$(Group-Names $groupFile 'Bahnhof' -join ', ')"

Check 'Knopf Gruppierung einsetzen gefunden' ($null -ne (Find-ByName $proc.Id 'GroupsApplyButton'))
Check 'Gruppierung einsetzen: Knopf betätigen' (Invoke-Element $proc.Id 'GroupsApplyButton')
Check 'Gruppierung einsetzen: Rückfrage erscheint' (Dialog-IsOpen $proc.Id)
Check 'Gruppierung einsetzen: Rückfrage nennt Ordner und Spielstand' ($null -ne (Find-Text $proc.Id 'Gruppierung in den Spielstand schreiben|Write the grouping into the savegame')) "$(if (Find-Text $proc.Id 'Gruppierung in den Spielstand schreiben|Write the grouping into the savegame') { (Find-Text $proc.Id 'Gruppierung in den Spielstand schreiben|Write the grouping into the savegame').Current.Name } else { '–' })"

$applyLogBefore = (Log-Text $proc.Id).Length

$answered = Press-Dialog-Yes $proc.Id
Check 'Gruppierung einsetzen: Rückfrage wird beantwortet' $answered
Check 'Gruppierung einsetzen: Rückfrage ist danach geschlossen' (-not (Dialog-IsOpen $proc.Id))

$deadline = (Get-Date).AddSeconds(240)
$applyLog = ''
while ((Get-Date) -lt $deadline) {
    $applyLog = Log-Text $proc.Id
    if ($applyLog.Length -gt $applyLogBefore) {
        $fresh = $applyLog.Substring($applyLogBefore)
        if ($fresh -match 'geschrieben|bereits passend|Fehler') { break }
    }
    Start-Sleep -Milliseconds 800
}

$fresh = ''
if ($applyLog.Length -gt $applyLogBefore) { $fresh = ($applyLog.Substring($applyLogBefore) -replace '\r', '' -replace '\n', ' / ') }

Check 'Gruppierung einsetzen: Protokoll meldet den Spielstand' ($fresh -match 'Spielstand|Savegame') "$(Snippet $fresh 'Spielstand[^\r\n]*')"
Check 'Gruppierung einsetzen: Protokoll meldet das Ergebnis' ($fresh -match 'geschrieben|bereits passend') "($fresh)"
Check 'Gruppierung einsetzen: Leibgröße im Protokoll' ($fresh -match 'Leib|body') "$(Snippet $fresh 'Leib[^\r\n]*')"
Check 'Gruppierung einsetzen: Spielstand vorher als .bak gesichert' (Test-Path -LiteralPath $gameBackup) $gameBackup
Check 'Sicherung ist der unveränderte Spielstand' (
    (Test-Path -LiteralPath $gameBackup) -and ((Get-FileHash -LiteralPath $gameBackup -Algorithm SHA256).Hash -eq $saveHash))
Check 'Gruppierung einsetzen: Spielstand geändert' (
    (Get-FileHash -LiteralPath $gameSave -Algorithm SHA256).Hash -ne $saveHash)
Check 'Gruppierung einsetzen ist bereit' ((Wait-Ready $proc.Id ($WaitSeconds + 12)) -match '^(bereit|ready)') "($(Status-Text $proc.Id))"

if ($cliPath -and (Test-Path -LiteralPath $gameSave)) {
    $readBack = Join-Path $Work 'nachher.json'
    Remove-Item -LiteralPath $readBack -Force -ErrorAction SilentlyContinue
    $null = & $cliPath groups-extract $demo --save $gameSave -o $readBack 2>&1

    Check 'Spielstand-Kopie trägt den Bauplan jetzt in Zug/Bahnhof' ((Group-Names $readBack 'Bahnhof') -contains 'Kreisverkehr [Mk6]') "$(Group-Names $readBack 'Bahnhof' -join ', ')"
    Check 'Spielstand-Kopie: alte Untergruppe nicht mehr belegt' (-not ((Group-Names $readBack 'Gleise') -contains 'Kreisverkehr [Mk6]')) "$(Group-Names $readBack 'Gleise' -join ', ')"
    Check 'Spielstand-Kopie trägt die einsortierten Dateien' (
        (Group-Names $readBack 'ohne Ordner') -contains 'A [Mk6]' -and (Group-Names $readBack 'unterordner') -contains 'Bodenlatten [Mk6]') `
        "($(Group-Names $readBack 'ohne Ordner' -join ', ') | $(Group-Names $readBack 'unterordner' -join ', '))"
    Check 'Gruppen-Datei nach dem Einspielen unverändert' ((Group-Names $groupFile 'Bahnhof') -contains 'Kreisverkehr [Mk6]') "$(Group-Names $groupFile 'Bahnhof' -join ', ')"
} else {
    Write-Output '  Hinweis: Spielstand oder CLI fehlen – die Rückprüfung der Gruppierung entfällt.'
}

# ---- Abwahl über die Starts ----------------------------------------------------------
Write-Output ''
Write-Output '===== Abwahl über die Starts ====='

[void](Set-RowState $proc.Id 'A.sbp' 'Off')
Check 'Datei A.sbp abgewählt' ((Get-RowState $proc.Id 'A.sbp') -eq 'Off') "$(Get-RowState $proc.Id 'A.sbp')"
Check 'Umgebaute Datei A [Mk6].sbp abgewählt' ((Get-RowState $proc.Id 'A [Mk6].sbp') -eq 'Off') "$(Get-RowState $proc.Id 'A [Mk6].sbp')"

[void](Set-FieldText $proc.Id 'FilterBoxGroup' 'Zug')
Check 'Filter vor dem Schließen gesetzt' ((Get-FieldText $proc.Id 'FilterBoxGroup') -eq 'Zug') "$(Get-FieldText $proc.Id 'FilterBoxGroup')"

Check 'Fenster schließen' (Close-Window $proc.Id)
Stop-Gui

$saved = Settings-Json
Check 'Einstellungsdatei geschrieben' ($null -ne $saved) $settingsFile
Check 'Abwahl bleibt über den Start hinaus gemerkt' ((Deselected-Names $saved) -contains 'A') "$(Deselected-Names $saved -join ', ')"
Check 'Zielordner gemerkt' ($null -ne $saved -and $saved.target -eq $demo) "$($saved.target)"
Check 'Spielstandpfad gemerkt' ($null -ne $saved -and $saved.savePath -eq $gameSave) "$($saved.savePath)"
Check 'Sprache gemerkt' ($null -ne $saved -and $saved.language -eq 'de') "$($saved.language)"

$savedWidth = Width-Of $saved 'File'
$savedWidthValue = 0.0
if ($null -ne $savedWidth) { $savedWidthValue = [double]$savedWidth.value }
$savedWidthText = 'keine Breite gemerkt'
if ($null -ne $savedWidth) { $savedWidthText = "$($savedWidth.kind) $([Math]::Round($savedWidthValue, 1))" }
Check 'Gezogene Breite bleibt erhalten' ($null -ne $savedWidth -and [Math]::Abs($savedWidthValue - $liveValue) -le 1) $savedWidthText

# Zweiter Start: keine Argumente – Filter, Breiten und Abwahlen müssen noch stehen.
$second = Start-Process -FilePath $Gui -PassThru
Check 'Zweiter Start ohne Argumente' ($null -ne (Wait-Window $second.Id ($WaitSeconds + 10))) "Prozess $($second.Id)"
Check 'Zweiter Start liest denselben Ordner ein' ((Get-FieldText $second.Id 'TargetBox') -eq $demo) "$(Get-FieldText $second.Id 'TargetBox')"

$secondStatus = Wait-Ready $second.Id ($WaitSeconds + 18)
Check 'Zweiter Start ist bereit' ($secondStatus -match '^(bereit|ready)') "($secondStatus)"

Check 'Filter bleibt über den Start erhalten' ((Get-FieldText $second.Id 'FilterBoxGroup') -eq 'Zug') "$(Get-FieldText $second.Id 'FilterBoxGroup')"
Check 'Zweiter Start zeigt die gefilterte Tabelle' ((Row-Count $second.Id) -eq 1) "$(Row-Count $second.Id) Zeilen"
$secondCounts = Wait-Summary $second.Id 1 6
Check 'Gefilterte Tabelle zeigt die Datei in Zug/Bahnhof' ($null -ne $secondCounts -and $secondCounts.visible -eq 1) "$(Fmt-Summary $secondCounts)"
Check 'Gruppe der umgewandelten Datei folgt der Gruppen-Datei' ((Count-Text $second.Id 'Zug / Bahnhof') -ge 1) "$(Count-Text $second.Id 'Zug / Bahnhof') Zellen"
[void](Set-FieldText $second.Id 'FilterBoxGroup' '')
Check 'Filter nach dem Öffnen wieder offen' (Wait-NoFilter $second.Id) "($(Filter-Summary $second.Id))"
Check 'Nach dem Öffnen stehen die sechs Baupläne' ((Row-Count $second.Id) -eq 6) "$(Row-Count $second.Id) Zeilen"

Check 'Gruppenzeile steht nach dem Neustart' ($null -ne (Find-Text $second.Id 'Gruppen \d+\s+Blueprints \d+')) "$(if (Find-Text $second.Id 'Gruppen \d+\s+Blueprints \d+') { (Find-Text $second.Id 'Gruppen \d+\s+Blueprints \d+').Current.Name } else { '–' })"
Check 'Gemerkte Abwahl lässt den Kopf-Häkchen ungesetzt' ((Get-HeadState $second.Id) -eq 'Off') "($(Get-HeadState $second.Id))"
# Die gemerkte Abwahl steht still in der Tabelle: gemeldet wird sie erst, wenn umgewandelt wird.
Check 'Gemerkte Abwahl meldet erst beim Umwandeln' (-not ((Log-Text $second.Id) -match 'abgewählt')) "$(Snippet (Log-Text $second.Id) 'abgewählt[^\r\n]*')"
Check 'Gemerkte Abwahl gilt für den Originalnamen' ((Get-RowState $second.Id 'A.sbp') -eq 'Off') "$(Get-RowState $second.Id 'A.sbp')"
Check 'Gemerkte Abwahl gilt für den umgewandelten Namen' ((Get-RowState $second.Id 'A [Mk6].sbp') -eq 'Off') "$(Get-RowState $second.Id 'A [Mk6].sbp')"
Check 'Andere Datei bleibt angehakt' ((Get-RowState $second.Id 'Bodenlatten.sbp') -eq 'On') "$(Get-RowState $second.Id 'Bodenlatten.sbp')"
Check 'Auswahl nach dem Neustart gezählt' ((Wait-Status $second.Id '4 von 6 Dateien ausgewählt' 12) -match '4 von 6 Dateien ausgewählt') "($(Status-Text $second.Id))"

Check 'Gezogene Breite wirkt im zweiten Start' ($null -ne (Find-ByName $second.Id 'FilterBoxFile'))
$secondBox = Find-ByName $second.Id 'FilterBoxFile'
$secondWidth = 0
if ($null -ne $secondBox) { $secondWidth = [int]$secondBox.Current.BoundingRectangle.Width }
Check 'Dateispalte behält die gezogene Breite' ([Math]::Abs($secondWidth - $widthAfter) -le 15) "$widthAfter -> $secondWidth px"

Check 'Zweiten Start schließen' (Close-Window $second.Id)
Stop-Gui

# ---- Dritter Start: Breiten zurücksetzen ---------------------------------------------
Write-Output ''
Write-Output '===== Breiten zurücksetzen ====='

$third = Start-Process -FilePath $Gui -PassThru
Check 'Dritter Start' ($null -ne (Wait-Window $third.Id ($WaitSeconds + 10))) "Prozess $($third.Id)"
Check 'Dritter Start ist bereit' ((Wait-Ready $third.Id ($WaitSeconds + 18)) -match '^(bereit|ready)') "($(Status-Text $third.Id))"

$beforeReset = Settings-Json
$beforeResetWidth = Width-Of $beforeReset 'File'
$beforeResetText = 'keine Breite gemerkt'
if ($null -ne $beforeResetWidth) { $beforeResetText = "$($beforeResetWidth.kind) $([Math]::Round([double]$beforeResetWidth.value, 1))" }
Check 'Gezogene Breite bleibt über die Starts erhalten' ($null -ne $beforeResetWidth -and $beforeResetWidth.kind -eq 'pixel') $beforeResetText

Check 'Knopf Breiten zurücksetzen gefunden' ($null -ne (Find-ByName $third.Id 'ResetWidthsButton'))
Check 'Knopf Breiten zurücksetzen betätigen' (Invoke-Element $third.Id 'ResetWidthsButton')
Check 'Breiten zurücksetzen meldet im Statusfeld' ((Wait-Status $third.Id 'Spaltenbreiten auf Standard|Column widths reset' 16) -match 'Spaltenbreiten auf Standard|Column widths reset') "($(Status-Text $third.Id))"

$resetBox = Find-ByName $third.Id 'FilterBoxFile'
$resetWidth = 0
if ($null -ne $resetBox) { $resetWidth = [int]$resetBox.Current.BoundingRectangle.Width }
Check 'Tabelle steht nach dem Zurücksetzen wieder auf Standard' ($resetWidth -lt $widthAfter) "$widthAfter -> $resetWidth px"

Check 'Dritten Start schließen' (Close-Window $third.Id)
Stop-Gui

$reset = Settings-Json
$resetWidthEntry = Width-Of $reset 'File'
$resetText = 'keine Breiten gemerkt'
if ($null -ne $resetWidthEntry) { $resetText = "File=$($resetWidthEntry.kind) $([Math]::Round([double]$resetWidthEntry.value, 1))" }
Check 'Breiten nach dem Zurücksetzen nicht mehr gemerkt' ($null -eq $resetWidthEntry) $resetText
Check 'Abwahl überlebt das Zurücksetzen' ((Deselected-Names $reset) -contains 'A') "$(Deselected-Names $reset -join ', ')"

# ---- Foto ---------------------------------------------------------------------------
if ($Shot -ne '') {
    Write-Output ''
    Write-Output '===== Foto ====='

    Write-Settings @{
        language      = 'de'
        recursive     = $true
        savePath      = $gameSave
        target        = $demo
        columnFilters = @{}
        columnWidths  = @{}
        windowWidth   = 1240
        windowHeight  = 820
        deselected    = @{}
    }

    $shotBild = [IO.Path]::ChangeExtension($Shot, '.bmp')
    if (Test-Path -LiteralPath $shotBild) { Remove-Item -LiteralPath $shotBild -Force }

    $shotProc = Start-Process -FilePath $Gui -ArgumentList $demo, '--lang', 'de', '--bild', $shotBild -PassThru
    if ($null -ne (Wait-Window $shotProc.Id ($WaitSeconds + 10))) {
        $null = Wait-Ready $shotProc.Id ($WaitSeconds + 18)
        Start-Sleep -Seconds 2

        Write-Output "  Foto-Fenster: $(Row-Count $shotProc.Id) Zeilen, Kopf-Häkchen $(Get-HeadState $shotProc.Id)"
        Check 'Foto geschrieben' (Take-Shot $shotProc.Id $Shot $shotBild) "$Shot (Bild der gemalten Pixel: $shotBild)"
    }

    Check 'Foto-Start schließen' (Close-Window $shotProc.Id)
    Stop-Gui
}

# ===================================================================== Ergebnis

$fail = @($Results | Where-Object { -not $_.Ok })
Write-Output ''
Write-Output "Prüfungen: $($Results.Count)  Fehler: $($fail.Count)"

if ($fail.Count -gt 0) {
    $fail | ForEach-Object { Write-Output "FEHLER: $($_.Name) $($_.Detail)" }

    if (Test-Path -LiteralPath $guiError) {
        $tail = @(Get-Content -LiteralPath $guiError -ErrorAction SilentlyContinue) | Select-Object -Last 12
        if ($tail.Count -gt 0) {
            Write-Output '  --- letzte Meldungen der Oberfläche ---'
            $tail | ForEach-Object { Write-Output "  $_" }
        }
    }

    exit 1
}

exit 0
