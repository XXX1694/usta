## Progress

- The catalogue now holds the chat, the right panel, the head of the window, its buttons, troubles, readiness, about, publish, quit, projects, cockpit, project, the digest line of a chat ("Edited 1 file, ran 1 command"), the verbs of tools, the names of modes, efforts and statuses, and the first tasks. Nothing of `ade-ui` stands outside any more. Outside are `ade-board`, `ade-bridge`, `ade-devices`, `ade-draw`, `ade-git`, `ade-project` and one text of `ade-core`.
- What is written stays English, what is shown speaks: the bridge, the board and the demo say a deed inside `said_in(Tongue::English, ..)`, because the database is read back by its English (`deeds::recalled`). `deeds::written_step` is the written form of `deeds::told_step`.
- The title "New session" is stored and compared, so it stays English in the store. `TaskSession::shown_title` is what a person sees.
- A first task is known in every tongue it can be offered in, so the hint disappears whatever language the person sends it in.
