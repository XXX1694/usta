## Progress

- 2026-12-25. An open file follows what happens to it on the disk (C-05, the first half on the screen). `Disk` watches every open file (`ade_files::Watch`), a return to the window looks once more, and `Document::looks` meets what it finds: an edit elsewhere is joined at once, one step of undo; the same lines are left as the person has them (the choice comes next); a file that is gone says so and forgets it when it is back. A look that was overtaken by a save or by another basis is thrown away and taken again.
- Who wrote is known from the edits the agent reports (`Cockpit::hand_in`): the name stands in the line when the report is at most 5 s from the change. Another program has no name there.
- An edit of the disk moves neither the line of the cursor nor, when the cursor is out of view, the first line in view (`document::bringing`).

## Design

- An edit that came into a text without unsaved changes glows: 10 % of the accent, gone after 1.2 s; with Reduce motion it stands for that time and goes. An edit beside unsaved lines says so for 10 s: «Claude changed 2 other places here. Your edits are intact. · Show · Undo».
