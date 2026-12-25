## Changelog

- A project or a setting that turns all hooks of Claude Code off no longer turns the guard of Usta off with them.

## Progress

- 2026-12-26. **Hooks stay on in every session Usta starts.** `disableAllHooks: true` in the settings of a repository or of the person silently took away the cards, the guard, the mark of foreign text and the checks. Every `claude` that Usta starts is now given `disableAllHooks: false` through `--settings`, which stands above the settings of the project and of the person, also when the project has a status line of its own (`HOOKS_STAY`) and in the queue (`Kit::for_the_queue`). Only the settings of an organisation stand higher.
