# Astree

**Note taking application for social workers. Keep track of people, sessions and appointments, with one text file (Markdown) per person.**

Astree is a desktop application for Windows, It keeps a list of people, a calendar of appointments and face to face sessions, and a note for each person.

Everything stays on your computer, next to the program. The user interface is in French.


![Astree - Main window](Doc/screenshot01.png)

## Features

- **People list:** first name, last name, age, city, phone number and icon colour, with a search
  that ignores case and accents.
- **Calendar:** a small calendar with week numbers (weeks start on Monday) and a large month or
  week view.
- **Appointments and sessions:** an appointment is any activity; a session is an appointment with
  an identified person. Past sessions can no longer be changed or deleted.
- **Person records:** WYSIWYG Markdown editor, saved automatically. The session heading is added
  on the day of the session.
- **PDF export:** the displayed record, in A4 format.
- **Full export:** all records, people and calendar entries in a `.zip` file (`.md`, `.txt`,
  `.vcf`, `.csv`, `.ics`).
- **Dated backups:** one copy of the database at each launch, kept 30 days by default.
- **Customisation:** light, dark or system theme, background colour, and your own images in the
  top banner and behind the records.
- **Portable and offline:** a single executable, with its data in a folder next to it.

## Requirements

- Windows x64 with Microsoft Edge WebView2 (shipped with Windows 11).
- To build: Rust (edition 2024, `x86_64-pc-windows-msvc` toolchain) and the Microsoft C++ build
  tools. Neither Node.js nor the Tauri CLI is needed.

## Build

The app is written in Rust 2024 with Tauri 2.

```powershell
cargo build --release
```

The application is the single file `target\release\astree.exe`.

Run the unit tests with:

```powershell
cargo test -p astree-noyau
```

## Usage

Copy `astree.exe` into a folder you can write to (not `Program Files`), then start it. Only one
instance can use a given data folder at a time.

### Graphical interface

1. Press **+** above the people list to add a person. First name, age and city are required.
2. Click a person to open their record. Right-click to edit (**Modifier**) or delete
   (**Supprimer**) them. A person with sessions or with information in their record cannot be
   deleted.
3. Press **+** next to the calendar to add an appointment (**Rendez-vous**) or a session
   (**Séance**). Click a day to see its entries. Entering a session in the past asks for
   confirmation.
4. Use the banner at the top: **Personnes** (people), **Calendrier** (large calendar), **PDF**,
   **Export**, **Personnaliser** (settings), **Aide** (help) and **Crédits** (credits).

### Export

The **Export** button saves a `.zip` file containing:

```text
Fiches\       one .md record per person
Personnes\    personnes.txt, personnes.vcf, personnes.csv
Calendrier\   calendrier.txt, calendrier.ics
```

### Data and backups

Everything is stored in the `DATA` folder, created next to the executable:

```text
DATA\astree.db      SQLite database: people, records, calendar, settings
DATA\sauvegardes\   dated copies of the database
DATA\images\        copies of the banner and record background images
DATA\WebView2\      working files of the display engine
```

The number of days of backup history is set in **Personnaliser**; older copies are removed at the
next launch. To restore a backup, close Astree, then replace `DATA\astree.db` with the chosen
copy, renamed `astree.db`.

> `cargo clean` erases `target`, including the `DATA` folder of an executable started from there.
> For real use, copy `astree.exe` somewhere else.

## Project layout

```text
noyau\              database and business rules, with their tests
app\                Tauri program: window, commands, PDF export
app\build.rs        builds the executable icon from ui\icon\oiseau-FOSS.png
ui\                 interface in HTML, CSS and JavaScript
ui\vendor\vditor\   Markdown editor
Doc\                prompts used to create the program
```

The `ui` files are embedded in the executable: rebuild after changing them.

## Design notes

- Business rules live in `noyau`, which does not depend on the graphical interface.
- The interface has no bundling step: it is plain HTML, CSS and JavaScript modules.
- The editor is included in the sources, and nothing is loaded from the network.
- SQLite is compiled into the executable.
- Backups are made with `VACUUM INTO`, which produces a complete and readable database file.
- The PDF is printed by WebView2, on a white background even in dark mode.
- A record containing only the automatic headings counts as empty, so its owner can be deleted.

## Limitations

- Windows only, and the interface is in French only.
- **Nothing is encrypted:** the database, its backups and the exported `.zip` can be read by
  anyone who has access to them.
- No recurring appointments or sessions.
- No images inside records.
- The export cannot be imported back, and does not include settings or images.
- Backups do not include the images.
- Databases from earlier development versions are not migrated.

## License

Astree is © 2026 Julien AILHAUD and released under the GNU General Public License, version 3 or
later (GPL-3.0-or-later): see [LICENSE](LICENSE). Third-party components are listed in
[LICENCES-TIERCES.md](LICENCES-TIERCES.md) (in French).
