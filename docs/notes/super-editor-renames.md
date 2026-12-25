## Progress

- 2026-12-25. `ade_files::write_all` changes many files as one: every stamp is looked at first, a file that changed meanwhile is left and named, a full disk puts everything back, `put_back` undoes it without touching later work. `CodePage::sweeps` is the same for the open tabs: a tab with unsaved text is changed and not written.
- F2 renames a symbol where it stands; when it stands in more than one file, the files and their counts are shown first and nothing is written until the second Enter. The line above the text undoes all of it.
- «Format the file» is a command of the palette without a key.
