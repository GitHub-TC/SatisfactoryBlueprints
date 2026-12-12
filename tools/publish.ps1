# Baut die Einzeldateien – für Windows und für Linux.
# Rust bringt keine Laufzeit mit: jede Ausgabe ist eine einzelne, lauffähige Datei.
#
#   pwsh tools\publish.ps1                        -> Kommandozeile: windows + linux + linux-static
#   pwsh tools\publish.ps1 -Target windows        -> nur Windows
#   pwsh tools\publish.ps1 -Target linux,linux-static
#   pwsh tools\publish.ps1 -Component cli,gui     -> zusätzlich die Oberfläche
#   pwsh tools\publish.ps1 -Check                 -> jede Datei aufrufen (Linux über WSL)
#
# linux      läuft gegen die glibc des Systems (die übliche Fassung für Ubuntu, Fedora, Debian)
# linux-static ist mit musl vollständig statisch gebunden und läuft daher auch auf alten
#            oder fremden Systemen – die sicherste Datei für Rechner ohne Rust oder Compiler
#
# Die beiden Linux-Fassungen brauchen cargo-zigbuild und zig als Übersetzer-Bindeglied:
#   cargo install cargo-zigbuild   und   winget install Zig.Zig   (oder zig über den Paketmanager)
#
# Oberfläche auf Linux: die Datei ist eine Einzeldatei, aber ein Fenster braucht die
# Fenster-Bibliotheken des Systems (X11 oder Wayland, EGL, libxkbcommon-x11). Die Linux-Fassung
# der Oberfläche wird deshalb mit dem Merkmal `wayland` gebaut – sie spricht beide Rückseiten an.
param(
    [string]$Project = (Split-Path -Parent $PSScriptRoot),
    [string]$Out = 'publish',
    [string[]]$Target = 'windows,linux,linux-static',
    [string[]]$Component = 'cli',
    [string]$Wsl = 'Ubuntu',
    [switch]$Check
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8

# Kommas und Leerzeichen sind als Trenner gleichgültig: `-Target linux,linux-static`
# (ohne Anführungszeichen) liefert PowerShell als zwei Argumente, mit Anführungszeichen als eins.
$targets = @($Target | ForEach-Object { $_ -split '[,\s]+' } | Where-Object { $_ })
$components = @($Component | ForEach-Object { $_ -split '[,\s]+' } | Where-Object { $_ })

# Zielname → Rust-Zieltripel
$plans = [ordered]@{
    'windows'      = [pscustomobject]@{ Triple = 'x86_64-pc-windows-msvc'; Cross = $false }
    'linux'        = [pscustomobject]@{ Triple = 'x86_64-unknown-linux-gnu'; Cross = $true }
    'linux-static' = [pscustomobject]@{ Triple = 'x86_64-unknown-linux-musl'; Cross = $true }
}

# Bauteil → Crate, Dateigrundname, Merkmale auf Linux
$parts = [ordered]@{
    'cli' = [pscustomobject]@{ Package = 'sbpupdowngrade-cli'; Base = 'sbpupdowngrade'; LinuxFeatures = @() }
    'gui' = [pscustomobject]@{ Package = 'sbpupdowngrade-gui'; Base = 'sbpupdowngrade-gui'; LinuxFeatures = @('wayland') }
}

$installed = rustup target list --installed
$produced = [Collections.Generic.List[object]]::new()

foreach ($name in $targets) {
    $plan = $plans[$name]
    if (-not $plan) { throw "Unbekanntes Ziel '$name' (erlaubt: windows, linux, linux-static)" }

    Write-Output "--- $name  ($($plan.Triple)) ---"

    if ($installed -notcontains $plan.Triple) {
        Write-Output "  Ziel fehlt im Rust-Werkzeugkasten: rustup target add $($plan.Triple)"
        continue
    }

    # Cross-Aufbau über zig: cargo-zigbuild bindet die Bibliothekssätze des Zielsystems.
    if ($plan.Cross) {
        $zigbuild = Get-Command cargo-zigbuild -ErrorAction SilentlyContinue
        $zig = Get-Command zig -ErrorAction SilentlyContinue
        if (-not $zigbuild -or -not $zig) {
            Write-Output '  Übersetzer-Bindeglied fehlt – Einbau:'
            Write-Output '    cargo install cargo-zigbuild'
            Write-Output '    winget install Zig.Zig'
            continue
        }
    }

    $dir = Join-Path $Project (Join-Path $Out $name)
    New-Item -ItemType Directory -Force -Path $dir | Out-Null

    foreach ($partName in $components) {
        $part = $parts[$partName]
        if (-not $part) { throw "Unbekanntes Bauteil '$partName' (erlaubt: cli, gui)" }

        # Nachgemessen 2026-12-12: eine vollständig statische (musl-)Oberfläche öffnet auf Linux kein
        # Fenster – winit lädt die Fenster-Bibliotheken (X11 und Wayland) zur Laufzeit per dlopen, und
        # das geht in einer statisch gebundenen Datei nicht (Meldung: NoWaylandLib, X11: „Dynamic
        # loading not supported“). Die Kommandozeile ist davon unberührt; für die Oberfläche ist auf
        # Linux die glibc-Fassung (`linux`) die brauchbare Einzeldatei.
        if ($partName -eq 'gui' -and $name -eq 'linux-static') {
            '  Oberfläche auf linux-static ausgelassen: eine statisch gebundene Datei kann die'
            '  Fenster-Bibliotheken nicht laden (gemessen: NoWaylandLib) – dafür ist `linux` gebaut.'
            continue
        }

        $binary = $part.Base
        if ($name -eq 'windows') { $binary += '.exe' }

        $arguments = @('--release', '-p', $part.Package, '--target', $plan.Triple)
        if ($plan.Cross -and $part.LinuxFeatures.Count -gt 0) {
            $arguments += @('--features', ($part.LinuxFeatures -join ','))
        }

        if ($plan.Cross) {
            & cargo-zigbuild zigbuild @arguments
        }
        else {
            & cargo build @arguments
        }
        if ($LASTEXITCODE -ne 0) { throw "publish für $name / $partName fehlgeschlagen" }

        $source = Join-Path $Project (Join-Path 'target' (Join-Path $plan.Triple (Join-Path 'release' $binary)))
        if (-not (Test-Path -LiteralPath $source)) { throw "Ausgabe nicht gefunden: $source" }

        Copy-Item -LiteralPath $source -Destination $dir -Force
        $file = Get-Item -LiteralPath (Join-Path $dir $binary)

        # Zur Einzeldatei gehört die reine Anwenderdoku (README.md / README.en.md aus dem
        # Projektordner) samt den Bildern, die sie inline zeigt – screenshots\ liegt daneben, weil
        # die relativen Bildpfade der README sonst ins Leere laufen. Die tiefergehende Doku im
        # Ordner docs\ wird nicht mehr mitgelegt: sie gehört in das Repository, nicht in den
        # Download (AGENTS.md Doku-Regel).
        foreach ($benutzerDoku in @('README.md', 'README.en.md')) {
            Copy-Item -LiteralPath (Join-Path $Project $benutzerDoku) -Destination (Join-Path $dir $benutzerDoku) -Force
        }

        $bildQuelle = Join-Path $Project 'screenshots'
        $bildZiel = Join-Path $dir 'screenshots'
        New-Item -ItemType Directory -Force -Path $bildZiel | Out-Null
        $bilder = @(Get-ChildItem -LiteralPath $bildQuelle -File)
        foreach ($bild in $bilder) {
            Copy-Item -LiteralPath $bild.FullName -Destination (Join-Path $bildZiel $bild.Name) -Force
        }
        # Was es in screenshots\ nicht mehr gibt, darf nicht als alter Stand herumliegen.
        $bildNamen = @($bilder | ForEach-Object { $_.Name })
        foreach ($alt in Get-ChildItem -LiteralPath $bildZiel -File) {
            if ($bildNamen -notcontains $alt.Name) { Remove-Item -LiteralPath $alt.FullName -Force }
        }

        # Die frühere Doku-Kopie darf nicht als Rest einer alten Veröffentlichung stehen bleiben.
        # Einzeltweise löschen: ein Remove-Item -Recurse -Force auf dem ganzen Ordner scheitert
        # schon an einer einzigen blockierten Datei ('Das Verzeichnis ist nicht leer').
        $alteDocs = Join-Path $dir 'docs'
        if (Test-Path -LiteralPath $alteDocs) {
            foreach ($alt in Get-ChildItem -LiteralPath $alteDocs -File) {
                Remove-Item -LiteralPath $alt.FullName -Force
            }
            Remove-Item -LiteralPath $alteDocs -Force
        }

        "  {0}  {1:N0} MB" -f $file.FullName, ($file.Length / 1MB)
        "  Anwenderdoku dazu: README.md, README.en.md und $($bilder.Count) Bilder in screenshots\"

        $produced.Add([pscustomobject]@{ Ziel = $name; Bauteil = $partName; Datei = $file.Name; Bytes = $file.Length })

        if ($Check) {
            if ($partName -eq 'gui' -and -not $plan.Cross) {
                # Das Fenster wird hier nicht gestartet – dafür existsiert tools\gui-test-rs.ps1.
                '  Prüflauf: Datei liegt; Fenstersuite ist tools\gui-test-rs.ps1'
            }
            elseif ($plan.Cross) {
                # Linux-Datei kann nur auf Linux geprüft werden: WSL, wenn vorhanden.
                # Der Projektordner enthält ein # – genau das kann WSL nicht übersetzen,
                # deshalb wandert die Datei für den Prüflauf in einen #-freien Ordner.
                # Nach Ziel getrennt: die gnu- und die musl-Fassung haben denselben Dateinamen.
                $checkDir = Join-Path 'T:\TEMP\opencode\publish-check' $name
                New-Item -ItemType Directory -Force -Path $checkDir | Out-Null
                Copy-Item -LiteralPath $file.FullName -Destination (Join-Path $checkDir $binary) -Force

                $wslDir = "/mnt/t/TEMP/opencode/publish-check/$name"
                Push-Location $checkDir
                if ($partName -eq 'cli') {
                    $lines = & wsl -d $Wsl -- bash -c "cd '$wslDir' && file $binary && ./$binary --help | head -2" 2>&1 | ForEach-Object { "$_" }
                }
                else {
                    # Oberfläche: nicht starten (ohne Bildschirm hängt ein Fenster), sondern nachlesen,
                    # welche Bibliotheken die Datei beim Start wirklich braucht. Fenster-Bibliotheken
                    # (X11/Wayland, EGL, libxkbcommon) werden von egui/eframe zur Laufzeit geladen.
                    $messung = 'cd "{0}" && file {1} && ldd {1} 2>&1 | head -3 && echo "gebunden: $(ldd {1} 2>&1 | grep -c ''=>'')  fehlen: $(ldd {1} 2>&1 | grep -c ''not found'')"' -f $wslDir, $binary
                    $lines = & wsl -d $Wsl -- bash -c $messung 2>&1 | ForEach-Object { "$_" }
                }
                Pop-Location
                "  Prüflauf über WSL: $($lines -join '  |  ')"
            }
            else {
                $help = & (Join-Path $dir $binary) --help 2>&1 | ForEach-Object { "$_" }
                "  Prüflauf: $($help.Count) Zeilen Hilfe, erste Zeile: $($help[0])"
            }
        }
    }
}

Write-Output ''
Write-Output 'ERGEBNIS: Einzeldateien gelegt (jede ohne Laufzeit, Linux statisch zusätzlich ohne Systembibliotheken).'
foreach ($p in $produced) {
    "  {0,-13} {1,-4} {2,-24} {3:N0} B" -f $p.Ziel, $p.Bauteil, $p.Datei, $p.Bytes
}
