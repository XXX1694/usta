# Agent IDE review (design pass 2, 2026-12-20)

How other agent environments shape the composer, effort, commands, long-running goals and notices, and what Usta takes from them. Gathered by Aigerim (UI/UX) and Polina (UI/UX) and checked by the lead.

Marks: **[doc]** the claim is on the product's own page (opened, or its official snippet); **[unchecked]** only a search result, a forum or a third-party write-up. The lead re-read the Claude Code pages (`/goal`, model config) and the GPUI Kit sources; the rest is as the reviewers found it.

## Techniques

### Zed, agent panel
- Effort shows only when thinking is on, and lists only the levels the model supports (`agent.default_model.effort`). [doc] https://zed.dev/docs/ai/agent-settings
- Profiles (Write / Ask / Minimal) switch inside the panel, each with a plain name for what it allows. [doc] https://zed.dev/docs/ai/agent-profiles
- `/compact` and other commands are typed straight into the message field. [doc] https://zed.dev/docs/ai/agent-panel
- Messages queue while the agent works. [doc; exact behaviour unchecked] https://zed.dev/releases/stable/0.219.4
- The panel's text size is its own setting (`agent_ui_font_size`). [doc] https://zed.dev/docs/reference/all-settings

### VS Code + Copilot Chat
- Every session control sits in one row by the field: target, agent, model, permissions. [doc] https://code.visualstudio.com/docs/chat/chat-overview
- The model picker lives in the field and can be narrowed to favourites. [doc] https://code.visualstudio.com/docs/agent-customization/language-models
- Typing `/` lists commands, prompt files and skills. [doc] https://code.visualstudio.com/docs/agents/reference/ai-features-cheat-sheet
- The help says plainly that changing the model does not change the agent harness. [doc] same page

### Cursor
- While the agent works, Enter queues a message and Cmd+Enter sends it at once; the queue can be reordered. [doc] https://cursor.com/docs/agent/overview
- Cmd+/ cycles models, Shift+Tab cycles modes. [doc] same page
- Custom commands in `.cursor/commands` appear under `/`. [doc] same page
- A text-size setting for the agent chat. [unchecked] https://forum.cursor.com/t/text-size-setting-does-not-work/166586

### Claude Desktop, claude.ai and Claude Code desktop
- The model menu next to Send holds the model, Effort (a submenu) and a Thinking switch. [doc] https://support.claude.com/en/articles/8664678-change-the-model-effort-and-thinking-settings
- A `+` button by the field holds files, skills, connectors, the permission mode and slash commands. [doc] https://code.claude.com/docs/en/desktop
- Cmd+Shift+M mode, Cmd+Shift+I model, Cmd+Shift+E effort. [doc] same page
- In the CLI, `/effort` with no argument opens a slider: arrows move, Enter confirms. Levels are `low`, `medium`, `high`, `xhigh`, `max`; some models have no `xhigh`. [doc, re-read by the lead] https://code.claude.com/docs/en/model-config
- `/goal <condition>` sets a session-scoped Stop hook that a small model checks after every turn; one goal per session; `/goal` alone shows its state; `/goal clear` (also `stop`, `off`, `reset`, `none`, `cancel`) ends it, and so does `/clear`. [doc, re-read by the lead] https://code.claude.com/docs/en/goal

### Codex (CLI and app)
- One control for model and effort under the field; in the app the effort is a slider with an optional top level. [doc] https://learn.chatgpt.com/docs/models
- Softer names for people in the app ("Light"), the CLI keeps "Low". [doc] same page
- The help advises the lowest effort that does the job. [doc] same page
- Levels depend on the model. [unchecked] https://codex.danielvaughan.com/2026/03/26/codex-cli-model-selection/

### opencode (TUI and desktop)
- `!` at the start of an empty field switches to shell mode; Escape leaves it without running anything: a prefix mode with a clean exit. [doc] https://opencode.ai/docs/cli/tui/
- `/` lists commands and filters as you type; Ctrl+P opens the full action palette. [doc] https://opencode.ai/docs/cli/keybinds/
- While the agent answers, Enter steers the current turn and Ctrl+X Enter queues. [doc] https://opencode.ai/docs/cli/tui/
- Desktop: notices float over the microphone so the composer never changes height; sliders in Settings print their value as text for screen readers; soft shadows were replaced by crisp rings. [doc, changelog] https://opencode.ai/changelog/v2.6.4

### Void
- "Task-based, not chat-based": a board of tasks that orders itself; the swarm manager lifts only questions and proposals. [doc] https://voideditor.com
- Short chips under the field: chat mode, model, access in one word. [doc] same page

### Cline and Roo Code
- A context-window bar in the task header with tokens in and out and the model's limit. [doc] https://cline.bot/blog/understanding-the-new-context-window-progress-bar-in-cline
- Five slash commands, each with a one-line description in the list. [doc] https://docs.cline.bot/features/focus-chain
- Roo: the mode picker left of the field; `/code` at the start of a message switches the mode; each mode remembers its model. [doc] https://docs.roocode.com/basic-usage/using-modes
- Roo: approve and reject buttons sit right above the field and change with the context. [doc] https://docs.roocode.com/basic-usage/the-chat-interface

### Continue
- Chat / Plan / Agent under the field, Cmd+. cycles them, each explained in one sentence. [doc] https://docs.continue.dev/ide-extensions/agent/plan-mode
- Agent is shown disabled when the model cannot call tools. [unchecked]

### Goose
- `/` in the desktop app opens a pop-up command menu; custom commands are recipes. [doc] https://goose-docs.ai/docs/guides/context-engineering/slash-commands
- The CLI shows context as dots plus figures: `●○○○○○○○○○ 5% (9695/200000 tokens)`. [doc] same page

### Warp (agent mode)
- When the input is read as a shell command a separate frame appears around the field: the frame is the sign of the mode. [doc] https://docs.warp.dev/agents/local-agents/interacting-with-agents/terminal-and-agent-modes/
- The hint line under the field changes with the context. [doc] same page
- Approval cards and questions take the place of the field for a moment; options can be answered by number, one marked "recommended". [doc] https://docs.warp.dev/agents/cli/agent-conversations/

### opcode (formerly Claudia)
- Checkpoints, a branching timeline, one-click restore and diffs between checkpoints. [doc, README] https://github.com/winfunc/opcode

## What looked weak in Usta before this pass

1. Text was small: buttons and the composer wrote at 11.4 px (kit `text_sm` at a 13 px rem), body 13/20.
2. The composer row was dim and mixed: four ghost chips and a nameless SquareSlash icon for commands; typing `/` showed nothing.
3. "Until done" looked switched off on an empty field, though it is the one control that starts a long task.
4. The effort menu was a plain list with a check, no sense of a scale.
5. At the minimum window the composer row ran out of the box and the session title collapsed to "…" before the branch did.
6. Toasts stacked on top of each other (a Sonner deck) and covered New session on Home.
7. A disabled primary button kept a turquoise tint and its text read at 2.3:1.
8. Card paddings differed: Home 16/12, permission 12, question 12, the bubble 12/8.
9. "Codex · codex" repeated the agent name.

## Taken now

| Technique | From | In Usta |
| - | - | - |
| `/` opens a list right above the field, filtered as you type, arrows and Enter | VS Code, Cursor, Goose, opencode, Claude Code desktop | slash list (`session/slash_list.rs`) |
| A `+` menu by the field holding files and commands | Claude Code desktop | `+` replaces the paperclip (`session/controls.rs`) |
| Effort as a slider, arrows move, Enter confirms | Claude Code CLI, Codex app | effort popover (`session/effort.rs`) |
| A mode shown by a frame around the field, Escape leaves it | Warp, opencode | goal mode (`session/composer.rs`) |
| Each command with its plain-language name beside the `/text` | Cline | slash list and `+` menu rows |
| A contextual action when the context fills | Cline, Goose | Compact chip at 70 % context (`session/usage.rs`) |
| A larger text scale for the agent surface | Zed, Cursor | rem 14, body 14/22 (`tokens.rs`, `theme.rs`) |
| Notices that never cover a command | opencode desktop | own toast column (`toasts.rs`) |

## Left for later

Recorded in `docs/ROADMAP.md` (Later) and `docs/DESIGN.md` (Open):
- A message queue while the agent works (Cursor, Zed, opencode).
- Effort levels per model, hiding `xhigh` where the model lacks it (Zed, Claude Code).
- Keyboard shortcuts for mode, model and effort (Claude Code desktop, Cursor, Continue).
- A context bar with tokens instead of the percentage alone (Cline, Goose).
- An interface text-size setting (Zed, Cursor).
- Checkpoints before a goal (opcode).
