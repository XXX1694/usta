## Changelog

- Nothing on the screen yet: the services of a project stand behind the door of the links.

## Progress

- 2026-12-25. **Services in Preview** (`ade-ui/src/panel/services/`, `cockpit/services.rs`). They are the last word of the second row of Preview, only when the project has a compose file, and never choose themselves. Docker is asked while they are in view and only then: a hidden view holds no program. The order of the rows stands while the pointer is over them.
- **The log** opens under the row, follows its end until somebody scrolls, and shows "Errors" alone on demand. A line, a drag or ⇧ and a press choose lines.
- **Acts** run in a terminal tab "Services" of the open session, always from the main folder of the project. Start asks first: the names of the services and, in bold, what is dangerous in the file (the socket of Docker, full rights, a folder outside the project, the network of the Mac, a `provider` that runs a program here). What was allowed is a print of the whole resolved file, so `include`, `extends` and `env_file` ask again too; a comment does not. Stop and Restart need no approval, and ask when another session works.
- Before Start the ports of the service and of all it depends on are compared with Docker and `lsof`; who holds one is named and nothing runs.
- Docker is asked with the environment of the person's own terminal, the one the command runs in: a `DOCKER_CONTEXT` or a variable of the file from `.zshrc` counts for both. For an act it is read anew; without an answer of the shell nothing starts.
- A project of the same name in another folder is never touched: Compose would replace its containers. Usta names the folder instead.
- A start that makes a running service anew asks when another session works. Nothing far is fetched while a file is read (`COMPOSE_EXPERIMENTAL_GIT_REMOTE`, `…_OCI_REMOTE` are off).
- `down`, `rm`, volumes and images have no button.

## Design

- **A service**: `ROW_XL`, a sign, the name in 104, the state in quiet ink, the port, one word for the act, ⋯ under the pointer. Green dot up, ring starting, red cross failed, unhealthy or restarting, empty circle stopped, dash paused. A service without a health check is "running", never "healthy".
- **What stands in the way of a service** is said under its row: the fact in medium, the way out in quiet ink.
- **The question about a file** is a card under the list, its button neutral: "Allow and start", then "Open the file".
