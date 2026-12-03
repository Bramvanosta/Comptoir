# 21 Export and import

The data of the station is saved by a manual export to a file, read back by an import ([`../../decisions.md`](../../decisions.md), "A desktop application"; [`../../options.md`](../../options.md), "Backup"). It replaces the backups of a hosted database, dropped with the hosting, until the synchronisation (epic 22) keeps a second copy elsewhere.

Milestone: M1, recipes and material cost.

## Notes

The order: CPT-21.1 (the export and its format), CPT-21.2 (the import into an empty station), CPT-21.3 (the import onto a station that has data). The export and the import read every table of the database, not a context, so the export needs only the database and the journal of D0; the import is tried on a fixture of M1's data read back through the operations, so CPT-21.2 waits for the contexts' SQLite adapters, and every later migration is carried by them without a change of their code.

Claude's calls, which Bram can reverse:

- The file is a SQLite database (`.comptoir`), made by `VACUUM INTO`, which copies a consistent state of the database while it is in use, as the backups of the schema of CPT-19.5 are made. It holds the migrations it was written at and a table `export` with the version of the format (1), the version of the application, the time and the station. It was chosen over a JSON document because it carries every table, the journal included, without a serialisation of each, and because an older file is brought to the current schema by the migrations the application already has. Its cost: it is read by tools of SQLite rather than by a text editor.
- An import never adopts the file as it is: it builds a new database from the application's own migrations and copies the rows of the tables it knows into it, so every constraint of the current schema judges each row, and a file holding anything the migrations did not create is refused.
- An import never swaps the database file: the checked file is attached, and one unit begun with `BEGIN IMMEDIATE` deletes the station's rows and inserts the file's, so the WAL stays paired with its database and the MCP server reads the imported data without stopping (lead decision of 2026-12-02).
- The import replaces the data of the station; it never merges, which is the synchronisation's work. A restore into an empty station adopts the file's station identifier (CPT-21.2); an import onto a station that has data keeps the station's own (CPT-21.3). The journal keeps the station of each entry.
- In M1 both are items of the application's menu, with the dialogs of macOS (the dialog plugin of CPT-18.1), since the screen of the venue's settings, where the mockups place them, comes in M2 (CPT-12.4), which then calls the same operations.
