# SbpUpDowngrade.rs – upgrade and downgrade blueprint belts, lifts and pipelines (Rust port)

**As of: 2026-12-12** · Rust (Cargo workspace; core and command line with one dependency: `flate2` with
the `zlib-rs` backend; window with egui/eframe 0.38) · **command line and native window** (`crates\gui\`) ·
**native single files for Windows and Linux** · **German / English**

**This file is the repository documentation** (build, test suites, project routine). To **use** the
program, read the pure user documentation: [`README.en.md`](README.en.md) (Deutsch:
[`README.md`](README.md)).

German version of this repository doc: [`README-Repo.md`](README-Repo.md) · full documentation:
[`docs/`](docs/README.md) · project rules: [`AGENTS.md`](AGENTS.md)

C# original (reference case, with WPF window): a separate reference repository

---

`SbpUpDowngrade` moves **every conveyor belt, lift and pipeline (Mk1/Mk2), including the pipeline pumps,
by N mark levels** up or down inside a Satisfactory blueprint (`.sbp`) – one file or a whole folder.
The Rust build is the port of the C# tool: it writes **the very same bytes** (measured in the earlier
comparison runs, `docs\testing.md` §2.1
measures this) and needs **no runtime** on Windows or Linux.

```
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2     →  4x Mixer Mk6 [Mk6].sbp     (ceiling Mk6)
sbpupdowngrade "test\4x Mixer Mk6.sbp" -2     →  4x Mixer Mk6 [Mk4].sbp     (floor Mk1)
sbpupdowngrade "<folder>" +2             →  every blueprint in the folder, one run
sbpupdowngrade "Pipes.sbp" -1            →  pipelines Mk2 → Mk1, pumps Mk2 → Mk1
sbpupdowngrade info "<folder>"           →  inventory, writes nothing
sbpupdowngrade groups-extract "<folder>" →  blueprint groups from the savegame, as blueprint-groups.json
sbpupdowngrade groups-sync    "<folder>" →  file missing blueprints in that file (catch-all group "New")
sbpupdowngrade groups-apply   "<folder>" →  write that grouping back into the savegame
```

The **cost list and recipe list in the file header** move with them – otherwise the build menu in the
game would calculate with the wrong materials. The output name ends with the highest belt mark present in
the result, and the sidecar file `.sbpcfg` is copied under the same name.

The same work exists as a **native Rust window** (`crates\gui\`, egui/eframe): target folder, direction
and target level, seven check boxes in the settings band (among them "Re-read every object") plus the
groups check box, Process/Cancel, twelve columns with filter fields and draggable
widths, per-file selection, progress, status line and log, **"read groups" / "apply groups"**,
German/English and remembered settings – checked through UI automation (`tools\gui-test-rs.ps1`,
192 checks without the picture branch, 194 with) – and the **same window icon** as the C# version
(`crates\gui\src\icon.rs`, proven with `tools\icon-nachweis.ps1`: 10 checks, 0 failures; Windows
currently hands over the icon plane at 48 × 48 / 24 × 24, at the earlier 32 × 32 / 16 × 16 the same
check reported 7 items, §4.21 in `docs\testing.md`). The window calls **the same core**: window and
command-line results are byte-identical.

Pipes and pumps only have two tiers: `Build_Pipeline` (Mk1) and `Build_PipelineMK2`, plus
`Build_PipelinePump` (22 m head) and `Build_PipelinePumpMK2` (55 m). They stay within Mk1…Mk2 even when
belts climb past Mk2; `--no-pipes` leaves them untouched.

Blueprint grouping: `groups-extract` reads the savegame's blueprint folders (`category / subcategory` per
blueprint) and writes them as `blueprint-groups.json` into the **top-level** blueprint folder – the file
is always read and written with an absolute path, so subfolders share one file. Blueprints the file does
not know yet are filed automatically (`groups-sync`, catch-all group "New", one sub-group per folder) so
they can be re-sorted before they are applied. `groups-apply` puts them back (the savegame is kept as a
`.bak` first). When a blueprint is converted and renamed, the group file moves that entry to the right
subcategory on its own ([`docs/blueprint-groups.md`](docs/blueprint-groups.md)).

The trick: **no re-serialization**. The file is decompressed, the class tokens inside the body are
renamed (`ConveyorBeltMk5` → `Mk4`, `Build_PipelineMK2` → `Build_Pipeline`), every length change is
written into each enclosing size field (`propertySize`, `BlobSize`, `AllObjectsSize`,
`ObjectHeadersSize`, `BodyFullSize`), the header gains or loses its cost/recipe rows and the chunks are
compressed again. Object properties are only read, never rewritten.

## Build

```powershell
cd SatisfactoryBlueprints
cargo build --release                     # core + command line + window
target\release\sbpupdowngrade.exe info "test\4x Mixer Mk6.sbp" --validate
target\release\sbpupdowngrade-gui.exe "T:\path\to\blueprints"   # the native window
cargo run -p sbpupdowngrade-cli --release -- "test\4x Mixer Mk6.sbp" '+2'
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli   # 65 unit checks: 48 core, 6 integration, 11 CLI
cargo test -p sbpupdowngrade-gui                         # 52 unit checks in the window package
cargo test --workspace                                   # 129 checks in total
cargo clippy --workspace --all-targets                    # style check: 0 messages

# Linux builds of the command line (needs cargo-zigbuild + zig)
cargo zigbuild --release --target x86_64-unknown-linux-gnu    # glibc
cargo zigbuild --release --target x86_64-unknown-linux-musl   # fully static
```

Without a Rust toolchain: `pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui` places the finished
single files **together with the user documentation** (`README.md`, `README.en.md`) and the two window
screenshots in `screenshots\` that those READMEs show inline; the deeper documentation in `docs\` stays in
the repository – `publish\windows\` (`sbpupdowngrade.exe`
1,384,448 B + `sbpupdowngrade-gui.exe` 8,618,496 B), `publish\linux\` (`sbpupdowngrade` 1,287,928 B +
`sbpupdowngrade-gui` 13,223,688 B) and `publish\linux-static\` (command line 1,289,776 B, **no window**:
a fully statically linked file cannot load the window libraries). `-Check` measures every file (help run
for the command line, Linux through WSL). Details: [`docs/gui-and-batch.md`](docs/gui-and-batch.md).

Exit codes: `0` success · `1` usage text · `2` input/file error · `3` file error · `4` unexpected error.

## See what would happen

```powershell
sbpupdowngrade info "test\4x Mixer Mk6.sbp" --verbose   # inventory, writes nothing
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --dry-run     # the plan, without writing
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --validate    # real result, prints the blob re-check balance
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --no-validate # switch the re-read off (default: on)
sbpupdowngrade "<folder>" +2 --dry-run             # batch as a plan (nothing written)
sbpupdowngrade "<folder>" -1 --report report.txt    # batch, report also written as a file
sbpupdowngrade "Pipes.sbp" -1 --no-pipes           # leaving the pipelines alone
sbpupdowngrade groups-list "<folder>"              # show this folder's group file
sbpupdowngrade groups-extract "<folder>" --save "…\SaveGames\<session>.sav"   # read groups
sbpupdowngrade groups-sync    "<folder>"            # file missing blueprints (group "New")
```

In write runs the command line re-reads the object blobs by itself: silently without a flag, with the
balance printed on `--validate` (`Blob check: 803/803 objects read byte-exact`), switched off entirely on
`--no-validate` – the last flag given wins. In batch mode the per-file balance appears in the report text
(`--verbose` or `--report`); without those switches it appears only when the re-check finds something.
Measured cost (465 processed files, median): 3,697 ms without against 3,988 ms with the re-read (§4.23 in
`docs\testing.md`).

Every error carries its **explanation** right below it (indented, "Cause: …"): which part of the file is
meant, why it fails, and what to check next.

## Language

Messages and plan texts follow the system language; the switch works the same everywhere:

```powershell
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --lang en     # English messages
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --lang de     # German messages
$env:SBPUPDOWNGRADE_LANG = "en"                    # for every start
```

Numbers keep following the **system** culture – on a German system the comma stays even with
`--lang en`, exactly as in the C# build. `SBPUPDOWNGRADE_DEBUG=1` shows the details of an unexpected
error.

## Checks (this part is tested)

```powershell
pwsh -NoProfile -File tools\roundtrip-test.ps1   # −N/+N round trip: the body must come back byte-identical
pwsh -NoProfile -File tools\cli-test.ps1         # CLI cases including error cases and languages
pwsh -NoProfile -File tools\batch-test.ps1       # batches over whole folders
pwsh -NoProfile -File tools\groups-test.ps1      # grouping: read, apply, savegame byte work
pwsh -NoProfile -File tools\gui-test-rs.ps1      # Rust window: 192/194 checks through UI automation
pwsh -NoProfile -File tools\icon-nachweis.ps1 -Gui target\release\sbpupdowngrade-gui.exe   # window icon: 10 checks

pwsh -NoProfile -File tools\crossos-check.ps1    # Windows Rust against Linux Rust (WSL)
pwsh -NoProfile -File tools\sbp-inspect.ps1      # independent structure check of a .sbp
pwsh -NoProfile -File tools\clone-test.ps1       # clone proof: test file byte-identical, LF only, suites run in the clone
pwsh -NoProfile -File tools\docs-check.ps1       # is the documentation still current?
```

`tools\gui-test-rs.ps1` drives the **Rust window itself** through UI automation (194 checks with the
picture branch, 192 without: filters,
selection, converting, read groups/apply groups, language switch, dragged column widths across three
starts, deselections across starts, the byte comparison of window results against the command line, and a
picture of the **painted pixels** through the window-only switch `--bild <path>`).
`tools\icon-nachweis.ps1` checks the **window icon** the way Windows carries it (`WM_GETICON` →
`GetIconInfo` → `DrawIconEx`): 10 checks, 0 failures at today's state – Windows hands the icon plane over
at 48 × 48 / 24 × 24, so the suite demands a bright share (17.9 % bright pixels, brightest value 233) and
hue proximity (100 %) instead of literal hue matches (28 %). At the earlier icon size 32 × 32 / 16 × 16 the
same check reported 7 items with 87.9 % literal hue matches from the template
`assets\SbpUpDowngrade-32.png` (§4.21 in `docs\testing.md`).
The C# suite `gui-test.ps1` drove the **WPF window of the C# project** (119 checks) and was the
yardstick; its protocol is `docs\testing.md` §4.12 and the script lives outside the repository.
On top of that the window package carries **52 unit checks** of its own (`rows.rs` 10, `table.rs` 14,
`settings.rs` 10, `app.rs` 5 start path, `strings.rs` 6, `icon.rs` 4, `bild.rs` 3): row colours and status texts, the width and filter logic,
the settings file through a full write/read round trip, the start path of the window, every label pair, the
icon grid (pixel count, opaque pixels) and the BMP writer behind
`--bild` — each one expecting what the C# version does.

## Documentation

| Document | Contents |
|---|---|
| [`docs/README.md`](docs/README.md) | entry point: prerequisites, quick start, usage, troubleshooting |
| [`docs/status.md`](docs/status.md) | what exists, what does not, deliberate decisions, backlog |
| [`docs/testing.md`](docs/testing.md) | how things are checked, tools, test logs, Rust/C# and platform comparison |
| [`docs/blueprint-format.md`](docs/blueprint-format.md) | `.sbp` and `.sbpcfg` layout, measured field by field |
| [`docs/belts-and-costs.md`](docs/belts-and-costs.md) | tiers, geometry, cost rules, cost adjustment |
| [`docs/gui-and-batch.md`](docs/gui-and-batch.md) | batch processing, publishing (Windows/Linux/static), the window: Rust build (`crates\gui\`) modelled on the C# WPF window |
| [`docs/blueprint-groups.md`](docs/blueprint-groups.md) | blueprint grouping from the savegame: group file (absolute, one per folder tree), `groups-extract` / `groups-sync` / `groups-apply`, catch-all group "New", savegame rewrite |
| [`AGENTS.md`](AGENTS.md) | project rules, file map, critical traps, test workflow |

## What is verified in the game – and what is not

Importing **into the game** (copying a blueprint into
`%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\<SESSION>\` and reloading the save) and
**applying a grouping to a real savegame** are verified in the game: the modified savegame loads, and
the blueprint menu shows the subgroups filled (§4.27 in [`docs/testing.md`](docs/testing.md)). The
scripts check the same paths on copies beforehand – `tools\groups-test.ps1` (68 checks) and the window in
`tools\gui-test-rs.ps1`. Still open: **driving the window under Linux**. Publishing it as a single file
is done (`publish\windows\` and `publish\linux\`, each with the user documentation `README.md` /
`README.en.md` and the window screenshots; `linux-static` deliberately has no window, because a fully
statically linked file cannot load the window libraries), but a UI-automation run through the Linux
window is not – WSLg offers no such bridge. Details: [`docs/status.md`](docs/status.md).
