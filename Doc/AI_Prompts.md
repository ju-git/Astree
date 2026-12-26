# Commands Used to Create the Program

**Dates:** December 7, 8 and 10, 2026  
**LLM:** Claude Sonnet 5.5 (Claude Code, desktop app)

*Note: the program was not created with a single prompt. The one below gathers all the author's requests after the fact, in their final state and keeping the author's way of writing. The prompts were written in French; they are translated here, and the application itself is in French. Requests dropped along the way (database encryption, password at startup, "Change password") are no longer in it, nor are the messages that only steered the session ("GOGOGO" signal, confirmations, "Rescan the project"). It has not been replayed as is.*

*Before using it: put the icon image in `Astree\ui\icon\oiseau-FOSS.png`.*

---

## Prompt

> We are going to work on a new application in Rust 2024, in the folder "Astree". This application will run on Windows x64.
>
> The application has a main window, maximized. If possible, propose an adaptive layout so that the display stays correct even in windowed mode.
>
> The application is in French.
>
> Do not plan for internationalisation.
>
> License = GPL-3.0-or-later ("version 3 or later"). Author: Julien AILHAUD.
>
> The information to persist will be stored in a DATA folder, next to the executable.
>
> The data will be split between:
>
> * An SQLITE3 database.
> * The images chosen in the customisation.
>
> Do not implement encryption.
>
> Make a dated copy of the database at each launch, and keep the history of changes for 30 days (duration adjustable in the settings).
>
> Do not plan for migrating old databases.
>
> Technical
> =========
>
> * GUI framework: Tauri 2
> * Node.js: No.
> * Markdown editor: try Vditor
>
> Main window
> ===========
>
> Plan an icon banner at the top, tall and comfortable (150% of an ordinary icon banner).
>
> * "Personnes" (People) icon: puts the list of people in the left column, with the calendar at the bottom.
> * "Calendrier" (Calendar) icon: same behaviour, and also shows a large calendar (month and week) on the right.
> * "PDF" icon. Disabled by default. See the behaviour further down. The behaviour may change depending on the context.
> * "Export" icon: exports all the data. See the "Export" description.
> * "Personnaliser" (Customise) icon: puts a settings screen in the main area. See the description further down.
> * "Aide" (Help) icon: shows a help dialog box
> * "Crédits" (Credits) icon: shows a credits dialog box
>
> Use system or unicode icons, do not generate new icons.
>
> Add the icon ui\icon\oiseau-FOSS.png as the icon of the .exe program, on a light background with rounded corners.
> Also add it at the top right of the Credits dialog box.
>
> Main area (right)
> =================
>
> Content according to the instructions elsewhere in this prompt.
>
> Left column
> ===========
>
> A list of "People" on the left.
>
> A "+" button adds new people. People are described by:
>
> * a first name (required)
> * a last name (optional)
> * an age (required, integer. A stored age becomes wrong over time, but store this value that way anyway)
> * a city (required, place of the session)
> * a phone number
> * an icon colour
>
> People are stored in the SQLITE3 database.
>
> * Right-clicking a person offers a context menu with the following entries:
>    * Edit
>    * Delete: asks for confirmation.
>       * If the person has sessions or associated information, deletion is refused.
>       * A record containing only the automatic headings counts as empty.
> * Clicking a person opens the person's record in the main area. See the "Person record" description
>
> Add a magnifying glass that shows a search field.
>
> * The value typed is searched among the information of all the people.
>    * Only the people who match are shown.
>    * An icon removes the filter and shows all the people again
>
> Calendar
> ========
>
> A calendar at the bottom of the left column.
>
> * Contains the week numbers
> * First day of the week: Monday
> * Days with an appointment or a session are highlighted.
> * A + button to add an "appointment" (arbitrary event) or a "session" (event linked to a person).
> * Clicking a day: show its events, with editing and deletion.
> * Fields: date, time and duration (60 min by default), plus a title for an appointment, or a person and their city for a session. No repetition.
> * Past sessions (end time passed): can be neither deleted nor edited, otherwise they could be moved to the future and then deleted.
> * Entering a session in the past is allowed, with a warning.
> * On the "Nouvel événement" (New event) screen, add tooltips on the "appointment" and "session" choices, saying:
>    * An appointment is any activity
>    * A session is an appointment with an identified person
>
> Person record
> =============
>
> * The record is a Markdown document, in a WYSIWYG editor.
> * If the record is empty, add the person's first name as a heading.
> * On the day of a session for this person, add a new separator and the heading "Séance du <day> <month> <year>" (example: "Séance du 1er décembre 2026").
>    * The heading is added only once, at the end of the record, when it is opened that day.
> * Automatic saving.
> * Formatting: headings, bold, italic, lists, tables and links, no images.
> * The "PDF" icon is active and generates a PDF from this document.
>    * A4 format, record content only, location chosen through "Save as".
>
> Export
> ======
>
> Add an export function (with an "Export" icon), which exports all the data as a .zip file containing:
>
> * A "Fiches" folder containing the session records in .md format
> * A "Personnes" folder containing the person records
>    * In .txt format (1 single file with 1 piece of information per line, and a "=============" line between each person)
>    * In vCard format (1 single file)
>    * In .csv format (1 single file)
> * A "Calendrier" folder containing the calendar items (sessions and appointments)
>    * In .txt format (1 single file with 1 piece of information per line, and a "=============" line between each item)
>    * In .ics format (1 single file)
>
> Settings screen
> ===============
>
> Allows various settings to be changed:
>
> * the background colour of the application (color picker)
> * the number of days of backup history
> * an image in the icon banner (accepts the JPG, PNG and BMP formats).
>    * A slider chooses the opacity of the image.
> * an image in the background of the Person record (accepts the JPG, PNG and BMP formats).
>    * A slider chooses the opacity of the image.
> * a dark mode (ON/Off/System). Adapt the various assets harmoniously.
>
> The settings are saved in a Parametres table in the SQLITE3 database. The images are saved in the DATA folder.
>
> To finish
> =========
>
> * Check that all the components are under GPL3-compatible licenses, and include the license texts of the components copied into the sources (including Lute, bundled in Vditor).
> * Describe to me the content of the SQLITE3 database.
>
> Do not run tests until I tell you to with the keyword TEST.
>
> Limit what you tell me to the questions essential to development.
>
> Ask me any useful question.

---

## Result

* **Program:** a single file, `target\release\astree.exe` (about 13 MB), which creates its `DATA` folder next to itself. WebView2 is required (shipped with Windows 11).
* **Layout:** `noyau` (database and business rules, with their tests), `app` (Tauri program: window, commands, PDF export), `ui` (HTML, CSS and JavaScript, with no bundling step and no Node.js), `ui\vendor\vditor` (Markdown editor copied into the sources, no network access).
* **Checks:** 21 unit tests, `cargo fmt` and `cargo clippy` with no remarks. The interface was tried with scripted scenarios, on test data. Importing the `.vcf` and `.ics` files into other software was not tried.

## Useful commands

```powershell
cargo build --release
```

```powershell
cargo test -p astree-noyau
```

The `ui` files are embedded in the executable: rebuild after changing them. Close Astree before building, otherwise the executable is locked.

## Content of the SQLite3 database

| Table | Columns |
|---|---|
| `Personnes` | `id`, `prenom`, `nom`, `age`, `ville`, `couleur_icone`, `fiche` (Markdown), `telephone` |
| `Evenements` | `id`, `genre` (`rdv` or `seance`), `titre`, `personne_id`, `ville`, `date`, `heure`, `duree` |
| `TitresAjoutes` | `personne_id`, `date`: days on which the session heading was already added to a record |
| `Parametres` | `cle`, `valeur`: dark mode, background colours, images and opacities, days of history |

## Decisions made along the way

* **Encryption dropped:** it failed to build with the Perl shipped with Git, and the author preferred to do without rather than install Strawberry Perl. **The database and its backups can therefore be read by anyone with access to the `DATA` folder.**
* **Editor:** Vditor was kept; TOAST UI Editor, also examined, has been abandoned by its authors.
* **Search:** it covers first name, last name, age, city, phone and the text of the records, ignoring case and accents. All the words typed must be found.
* **Dark mode:** "System" by default, with one background colour per mode. The PDF stays on a white background, without the record's background image.
* **Images:** 50 MB at most. They are not part of the backups.
* **Old data:** after "colour" was renamed to "icon colour", an older database is refused at opening, without being modified. The `DATA` folder has to be renamed.
* **History:** after more days without a launch than the chosen duration, only that day's copy remains. A change of duration applies at the next launch.
* **Export:** "session records" was understood as one `.md` record per person, and the vCard file has the `.vcf` extension. The `.zip` is neither compressed nor encrypted, and contains neither the settings nor the images.
* **`cargo clean`** erases `target`, and therefore also the `DATA` of an executable run from there: for real use, copy `astree.exe` elsewhere.

## To settle before distributing

Details in [LICENCES-TIERCES.md](../LICENCES-TIERCES.md) (in French; a technical review, not legal advice):

* the right to distribute the `oiseau-FOSS.png` image, generated with ChatGPT, still has to be checked;
* Microsoft's WebView2 loader is linked into the executable without its source code;
* Lute (Mulan PSL v2) is probably compatible with the GPL 3, with no confirmation from the FSF;
* the license texts of the Rust libraries still have to be gathered.
