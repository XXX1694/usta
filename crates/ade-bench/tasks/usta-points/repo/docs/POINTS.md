# Points to go back to

Before every message of the person Usta remembers the files of the project (`Checkpoints::take`). The person can go back to any of these points (`Checkpoints::go_back`); before that the present state is remembered as a point too. Everything lies in a hidden git folder of its own, `.git/usta/checkpoints`.

What the points promise:

1. **Nothing is lost.** Going back never overwrites or removes anything that no point holds. Such a file stays where it is, and `kept` names what could not be brought back because of it.
2. **A file comes back as it was**: the same bytes, the same name, the same permissions, whatever the person has told git to do with line endings, filters or attributes.
3. **The person's git stays as it is**: index, branch, stash and the flags of single files.
4. **Ignored files are left alone.** They are neither remembered nor touched. A file that is ignored from now on is not in the next point.
5. **What cannot be remembered is named** in `left_out`, by its path as the person knows it: files that are too large or cannot be read, and other repositories inside the project. It never keeps the rest from being remembered.
6. **One file that cannot be written does not hold up the others.** The rest comes back, and the state before going back can still be reached.
7. **A point stands on its own.** It can be read whatever becomes of the person's repository later: a dropped stash, a cleaned history.
8. **An interruption does no lasting harm.** Whatever a killed Usta or git left behind, the next point works.
9. **It is private.** Nobody else who uses this computer can read what is stored.
