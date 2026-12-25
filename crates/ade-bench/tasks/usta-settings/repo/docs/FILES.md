# Writing into the files of a person

Usta never writes into a file that is there. It writes the new text into a copy beside it and moves the copy into its place (`safe::replace`, `safe::replace_as`), so whoever reads the file sees the old text or the new one, never half of it.

- A file that is replaced keeps the permissions it had, exactly those, whatever is usual for new files of this person.
- When the caller names permissions, the file has the named ones.
- A file that was not there gets the permissions that are usual for new files of this person.
- At no moment is the new text open to somebody who could not read the old one. This holds for the copy as well.
- When it does not work out, the old file is as it was and no copy is left behind.
