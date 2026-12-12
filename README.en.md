# SbpUpDowngrade – change belts, lifts and pipelines in blueprints

**As of: 2026-12-12** · **user documentation** (English) · Deutsch: [`README.md`](README.md)

This file is for everyone who wants to **use** the program: the window, the command line, groups, how
files are handled, and the messages. Building, testing and maintaining the project is described in
[`README-Repo.en.md`](README-Repo.en.md); background, measurements and details are in
[`docs/README.md`](docs/README.md).

---

## What the program does

`SbpUpDowngrade` changes **every conveyor belt, every lift and every pipeline (Mk1/Mk2) together with its
pumps by N mark levels** in Satisfactory blueprints (`.sbp`) – a single file or a whole folder. The
blueprints do **not** have to be rebuilt: the tool only rewrites the class names and the matching build
costs inside the file.

```
sbpupdowngrade "Belt Setup.sbp" +2   →   Belt Setup [Mk6].sbp     (belts/lifts +2, top end Mk6)
sbpupdowngrade "Belt Setup.sbp" -2   →   Belt Setup [Mk4].sbp     (belts/lifts −2, bottom end Mk1)
sbpupdowngrade "<folder>" +1           →   every blueprint in the folder in one run
sbpupdowngrade info "<file|folder>"    →   show what is inside – writes nothing
```

The **build costs and recipes in the file header move along** – otherwise the game's build menu would
calculate with the old materials. The sidecar file `.sbpcfg` (display name, icon) is carried over under
the same new name.

**Limits set by the game:** belts and lifts Mk1…Mk6, pipes and pumps only Mk1 and Mk2. There is no "Mk3
pipe"; pipes stay at Mk2 even when the belts climb higher.

---

## The two programs

| Program | Form | What for |
|---|---|---|
| `sbpupdowngrade.exe` (Windows) / `sbpupdowngrade` (Linux) | command line | single jobs, batches of whole folders, group work, automation |
| `sbpupdowngrade-gui.exe` (Windows) / `sbpupdowngrade-gui` (Linux) | native window | everything you want to see and click: table, filters, selection, progress, log |

Both call **the same core logic** – window and command line produce identical files.

Ready single files (no runtime, no DLL folders, no installer) are attached to this repository's **release**:
<https://github.com/GitHub-TC/SatisfactoryBlueprints/releases>. If you build it yourself you find them
afterwards in the folder `publish\` – the same sizes:

| Folder | File | Size (measured 2026-12-12) |
|---|---|---|
| `publish\windows\` | `sbpupdowngrade.exe` | 1,384,448 B |
| `publish\windows\` | `sbpupdowngrade-gui.exe` | 8,618,496 B |
| `publish\linux\` | `sbpupdowngrade` | 1,287,928 B |
| `publish\linux\` | `sbpupdowngrade-gui` | 13,223,688 B (built with the `wayland` feature; `linux-static` deliberately has no GUI) |
| `publish\linux-static\` | `sbpupdowngrade` | 1,289,776 B (fully static; runs without system libraries) |

The release packages are `sbpupdowngrade-0.9.1-windows-x86_64.zip`, `sbpupdowngrade-0.9.1-linux-x86_64.zip` and
`sbpupdowngrade-0.9.1-linux-static-x86_64.zip`, with the SHA256 list `SHA256SUMS-0.9.1.txt` beside them. Every
package holds the programs, `README.md`, `README.en.md` and the two window photos.

Every one of these folders holds **the same user documentation** beside the programs – `README.md`,
`README.en.md` and the folder `screenshots\` with the two window pictures. One folder is all you need to
hand the program on.

`linux-static` deliberately has **no window**: a fully static binary cannot load the Linux window
libraries (X11/Wayland). For Linux, `publish\linux\` is the right choice.

---

## Using the window

Start: double-click `sbpupdowngrade-gui.exe`, or
`sbpupdowngrade-gui.exe "T:\path\to\blueprints"` – the path is read in immediately.
**A target given as an argument wins** over the remembered target path and becomes the remembered target;
without an argument the remembered path applies.

The window is arranged in bands from top to bottom, each with a small caption:

| Band | What is there |
|---|---|
| **Head** | program name, note, flag button (German/English), **Open folder**, **Save log** |
| **Blueprints** | target field (file or folder path), **Folder …**, **File …**, **Scan** |
| **Groups** | savegame field, **Get groups**, **Apply groups**, the **Update groups** checkbox, plus the count "Groups … Blueprints …" |
| **Direction / stages** | **higher (+)** / **lower (−)**, stages 1…6, the checkboxes below them, on the right **Process** (accent colour) and **Cancel** |
| **Table** | twelve columns, the filter fields inside the column titles, a selection checkbox on the left of every row |
| **Warnings** (right) | summary of the blueprints read in ("4 blueprints · 76 belts · 44 lifts · 304 pipes · 8 pumps · changeable" – measured on the program's four demo blueprints) and the warnings of the selected row |
| **Progress** | bar with percentage and status line ("ready · *n* of *m* files selected") |
| **Log** | every message of the run, copyable, saved as a file with **Save log** |

![The filled window: the wide target field on top, the groups line and direction/stages below it, the
table with the example blueprints in the middle, the warnings on the right, progress bar and log at the
bottom](screenshots/oberflaeche-en.png)

*The window after reading 14 example blueprints – in English, 1240 × 820 window points. The target field
spans three quarters of the window width, the buttons sit under their field. The picture comes from the
window itself: `sbpupdowngrade-gui.exe <folder> --bild <path.bmp>` paints its own window into a file.*

**One run, step by step:**

1. **Blueprints**: pick a folder or file (**Folder …** / **File …**) and let **Scan** read it. The field
   also accepts a pasted path; the table fills up.
2. Choose the **direction** (higher/lower) and the **stage** 1…6.
3. On the first run keep **Dry run (write nothing)** on: the table then shows in the **Action** column
   (e.g. `Mk6→Mk4`) and **Status** what would happen, without writing anything.
4. Press **Process** to write. During a run only **Cancel** is active; the bar and the status line report
   the state.
5. Leave single files out with the **checkbox** in the row – the header checkbox sets every visible row.
   Deselected files stay deselected after a restart.
6. Done? The output name ends with the highest belt level present in the result, e.g.
   `Belt Setup [Mk6].sbp` (plus `.sbpcfg`). **Open folder** shows it in the file manager.

**The checkboxes** (preset in brackets):

| Field | Meaning |
|---|---|
| **Adjust costs** (on) | move the build costs and recipes in the file header |
| **Convert pipes and pumps** (on) | process pipes Mk2 ↔ Mk1 and their pumps |
| **Dry run (write nothing)** (off) | only plan and show – writes nothing |
| **Overwrite originals (.bak)** (off) | write the result under the old name, previous version as `<file>.sbp.bak` |
| **Include subfolders** (on) | in folder mode, also the blueprints inside subfolders |
| **Overwrite results** (on) | replace an already existing output file; off leaves it untouched (status "skipped") |
| **Verify objects** (off) | after writing, check every object structure again (slower, safer) |
| **Update groups** (on) | rename converted blueprints in the folder's group file |

Note on the re-read: in the **command line** it is the default for every write run – the balance is
printed with `--validate`, problems are reported without any flag (in every measured run: none), and
`--no-validate` switches the re-read off. In the **window** the check only runs when the checkbox is
ticked (off by default, as in the C# version); it then reports every deviation in the log.

**Filters and widths:** every column title row contains a filter field. Text fields expect a text part;
numeric fields take a number or a comparison (`>10`, `<=5`, `!=0`), sizes with a unit (`>48KB`). The
status line then reports "*sichtbare* von *Gesamtzahl* Zeilen sichtbar" ("… rows visible" in English).
**Clear filters** empties every field, **Reset widths**
restores the default column widths. Column widths are dragged at the header edges and remembered across
starts.

**Language:** the flag button in the head switches the whole window (captions immediately, row texts on
the next scan).

**Remembered settings:** target and savegame path, direction, stage, every checkbox, language, window
size and position, dragged column widths and the remembered deselections are there again at the next
start – in `%APPDATA%\SbpUpDowngrade\gui-settings.json` (Linux `$XDG_CONFIG_HOME` or `~/.config`). This
file contains no blueprint data.

**Icon:** the window carries the same symbol as the C# version – in the title bar, the taskbar and
Alt-Tab.

---

## Using the command line

```
sbpupdowngrade info <file.sbp|folder> [--validate] [--verbose] [--dump N]
sbpupdowngrade <file.sbp> <Delta> [options]
sbpupdowngrade <folder>    <Delta> [options]     ← batch: every blueprint in the folder
sbpupdowngrade groups-extract <folder> [--save <savegame>] [-o <group file>]
sbpupdowngrade groups-sync    <folder> [-o <group file>]
sbpupdowngrade groups-apply   <folder> [--save <savegame>] [-o <new savegame>] [--prune-missing]
sbpupdowngrade groups-list    <folder>
sbpupdowngrade --help
```

`<Delta>` is `+N` (N stages higher) or `-N` (N stages lower). `0` is an error.

| Option | Meaning |
|---|---|
| `info` | look at a blueprint, write nothing (belts, lifts, pipes, pumps, costs, recipes) |
| `--dry-run` | only show what would happen |
| `--in-place` | overwrite the original, previous version as `<file>.sbp.bak` |
| `-o <path>` / `--out <path>` | own output name instead of `… [MkN].sbp` (not available in folder mode) |
| `--keep-cost` | do **not** adjust the build costs in the header |
| `--pipes` / `--no-pipes` | process pipes and pumps (default) or leave them alone |
| `--validate` | print the blob re-check – the re-read itself runs by default in every write run |
| `--no-validate` | switch the object-blob re-read off (write runs only) |
| `--verbose` | every cost entry, every component, belts/lifts/pipes listed individually |
| `--no-recursive` | in folder mode only the files of that folder |
| `--no-overwrite` | in folder mode leave existing output files untouched |
| `--no-groups` | do not write the folder's group file |
| `--report <file>` | additionally write a report file for the batch |
| `--save <file\|folder>` | savegame for the group commands (default: the newest `.sav`) |
| `--prune-missing` | `groups-apply`: remove savegame entries without a matching `.sbp` |
| `--lang <de\|en>` | language of every message (also through `SBPUPDOWNGRADE_LANG`) |
| `--version`, `-V` | print the tool version (exit code `0`) |
| `-h`, `--help`, `?` | usage text |

```powershell
sbpupdowngrade info "Belt Setup.sbp" --verbose          # first look
sbpupdowngrade "Belt Setup.sbp" +2 --dry-run          # then plan
sbpupdowngrade "Belt Setup.sbp" +2                     # then write (every object is re-read)
sbpupdowngrade "<folder>" -1 --report report.txt      # batch with report
sbpupdowngrade "Pipe network.sbp" -1 --no-pipes       # without the pipes
```

**Exit codes:** `0` success · `1` usage text (`--help` itself is `0`) · `2` blueprint/input error ·
`3` file could not be read or written · `4` unexpected error. For a batch, `2` means: at least one
blueprint was faulty – the others were still processed.

---

## Blueprints and files: what gets written

| What | When | Where |
|---|---|---|
| output blueprint | every writing run | new name `… [MkN].sbp` (or `-o` or **Overwrite originals**) |
| sidecar `.sbpcfg` | automatically when the input has one | same base name as the output |
| backup of the input | only with **Overwrite originals** / `--in-place` | `<input>.sbp.bak` |
| group file | **Update groups**, `groups-extract`, `groups-sync`, `groups-apply` | `<blueprint folder>\blueprint-groups.json` |
| savegame | only **Apply groups** / `groups-apply` | in place, backup `<savegame>.sav.bak` |
| input blueprint | **never** changed (except with **Overwrite originals**) | – |

An existing `[MkN]` suffix in the input name is removed first – applying the tool repeatedly does not
stack brackets.

**Recommended order:** look first (`info` / dry run), then write, and keep an extra copy of the folder as
a safety net. Satisfactory does **not** have to run while the files are being worked on; for
`groups-apply` the game must be **closed**, otherwise the tool reports "savegame is locked" and leaves the
savegame untouched.

---

## Blueprint groups (folders in the game)

Satisfactory keeps blueprints in categories and subfolders. That grouping lives in the savegame; the tool
pulls it into a readable file, lets you edit it and writes it back:

1. **Get groups** (`groups-extract`): writes `blueprint-groups.json` into the **top** blueprint folder.
   Subfolders use the same file. The file is ordinary UTF-8 text and can be reordered in any editor.
2. Reorder the file as you like.
3. **Apply groups** (`groups-apply`): writes the grouping back into the savegame after backing it up as
   `.bak`. In the window a confirmation prompt comes first.

Missing blueprints are sorted in by the tool itself (`groups-sync`, catch-all group **"New"** named after
the folder); in the table they appear in the **Group** column as "New / no folder".

---

## Messages

Every error message carries the explanation right underneath – indented, German `Ursache:`, English
`Cause:`: which place is meant, why it fails and what to check next.

Numbers (decimal places for lengths, heights, material amounts) follow the **system language**, not the
message language: on a German system the comma stays even with `--lang en`.

Frequent cases:

| Symptom | Remedy |
|---|---|
| Output file seemingly missing although "written: …" is printed | always give PowerShell arguments containing `[Mk6]` with `-LiteralPath` – square brackets are wildcards there |
| Umlauts show up as `?` | set `[Console]::OutputEncoding = [Text.Encoding]::UTF8` before calling the program |
| A row reports "no changes" | the blueprint contains no belts, lifts or pipes – or everything already sits at the limit (pipes are Mk2 anyway with `+N`) |
| A batch reports "skipped" | the output name was already taken or two inputs want the same name: choose another stage or leave **Overwrite results** on |
| "savegame is locked" | Satisfactory is still running – close the game and try again |
| "HeaderVersion N not supported" | the file comes from a different savegame than expected (HeaderVersion 2 is supported) |
| Warning like "156 expected from geometry, the header only holds 147" | the header costs are game aggregates, not a geometry sum – clamping at the limit is normal |

---

## Verified in the game

**Importing into the game** (placing the finished `.sbp` **and** `.sbpcfg` in
`%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\<SAVEGAME>\` and reloading the game) and
**writing the grouping into a real savegame** are now verified in the game itself: the modified
savegame loads, and the blueprint menu shows the subgroups **filled** instead of the catch-all group.
Measured on the file the game wrote while doing that: **61 subgroups, none with an unusable menu
priority, 316 blueprints** – 25 newly entered names across nine subgroups (`Gleise` 4, `Bahnhof` 3,
`Strecke` 3, `Warenlager` 2 …), 283 remaining in the catch-all group. Protocols §4.25 and §4.27 in
[`docs/testing.md`](docs/testing.md), status in [`docs/status.md`](docs/status.md).

---

## Reading on

The documents below live in the **repository** (folder `docs\`, plus `README-Repo.en.md`) – a published
folder holds only `README.md`, `README.en.md` and `screenshots\` beside the programs.

| Document | Content |
|---|---|
| [`docs/README.md`](docs/README.md) | entry point of the whole documentation (German): requirements, quickstart, usage, troubleshooting |
| [`docs/blueprint-groups.md`](docs/blueprint-groups.md) | the group file in detail, `groups-extract` / `groups-sync` / `groups-apply` |
| [`docs/belts-and-costs.md`](docs/belts-and-costs.md) | levels, lengths, heights and the cost rules behind them |
| [`docs/blueprint-format.md`](docs/blueprint-format.md) | the structure of a `.sbp` file, field by field as measured |
| [`docs/gui-and-batch.md`](docs/gui-and-batch.md) | batch processing, publishing, how the surfaces are built |
| [`docs/status.md`](docs/status.md) | what stands, what does not, open points |
| [`README-Repo.en.md`](README-Repo.en.md) / [`README-Repo.md`](README-Repo.md) | build, test suites, project rules |
