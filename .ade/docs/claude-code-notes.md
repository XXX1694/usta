# Claude Code facts the bridge relies on

Observed on Claude Code 2.1.353 on 2026-12-19 by recording a real session against a local listener, unless a line says "documented" (code.claude.com/docs hooks, settings, statusline, sessions pages). Re-check after a Claude Code upgrade.

## Settings and hooks

- Settings precedence, highest first: managed, `--settings <file-or-json>`, `.claude/settings.local.json`, `.claude/settings.json`, `~/.claude/settings.json` (documented). Hooks from every source run; settings files are watched and reloaded while a session runs (documented).
- `--settings <file>` hooks and status line work for an interactive session (observed). `--settings` is not restored by `--resume`; pass it again (documented).
- Hooks and the status line stay off until the folder is trusted (documented).
- Shape: `"hooks": { "<Event>": [ { "matcher": "...", "hooks": [ { "type": "command", "command": "...", "timeout": <s>, "async": true } ] } ] }`. A matcher is an exact name, a `|` list or a regex; omitted means all.
- Handler types: `command`, `http`, `mcp_tool`, `prompt`, `agent`. `SessionStart` takes only `command` and `mcp_tool` (documented).
- `type: "http"` sends `POST`, `Content-Type: application/json`, the event JSON as the body, the configured `headers` as they are (observed for `UserPromptSubmit`, `PreToolUse`, `Stop`, `MessageDisplay`). A non-2xx answer or a refused connection is a non-blocking error (documented).
- `type: "command"` gets the event JSON on stdin; exit 0 with one JSON object on stdout is the decision. The command inherits the environment Claude Code was started with, so a variable set on the PTY (`USTA_SESSION`) reaches the hook (observed). `CLAUDE_PROJECT_DIR` and `CLAUDECODE=1` are set (observed).
- `"async": true` on a command hook works; events from async hooks can arrive out of order by a few milliseconds (`Stop` before the last `MessageDisplay`) (observed).
- Default timeout 600 s for command hooks; `"timeout": 900` was accepted (observed, not exercised to the end).

## Fields in every event

`session_id`, `transcript_path`, `cwd`, `scratchpad_dir`, `hook_event_name`; most also `prompt_id`, `permission_mode`, `effort.level`, `model`, `context_window.context_window_size`. Subagent context adds `agent_id`, `agent_type`.

## Events seen, with their own fields

| Event | Fields |
| - | - |
| `SessionStart` | `source`: `startup`, `resume`, `clear` (also `compact`, `fork` documented); `model` on startup |
| `SessionEnd` | `reason`: `prompt_input_exit`, `clear` (also `resume`, `logout`, `other` documented) |
| `UserPromptSubmit` | `prompt` |
| `PreToolUse` | `tool_name`, `tool_input`, `tool_use_id`; `mcp_server {name, source}` for MCP tools |
| `PermissionRequest` | `tool_name`, `tool_input`, `permission_suggestions[]` (`{type: setMode, mode, destination}`, `{type: addDirectories, directories, destination}`); no `tool_use_id` |
| `PostToolUse` | `tool_name`, `tool_input`, `tool_response`, `tool_use_id`, `duration_ms` |
| `PostToolBatch` | `tool_calls[]` of `{tool_name, tool_input, tool_use_id, tool_response}` |
| `Notification` | `message`, `notification_type` (`permission_prompt` about 6 s into a prompt; documented others: `idle_prompt`, `agent_needs_input`, `agent_completed`, …) |
| `MessageDisplay` | `turn_id`, `message_id`, `index`, `final`, `delta` (text of the assistant message in pieces) |
| `Stop` | `stop_hook_active`, `last_assistant_message`, `background_tasks[]`, `session_crons[]` |
| `SubagentStop` | `agent_id`, `agent_type`, `agent_transcript_path`, `stop_hook_active` |

Names that exist in the binary but were not triggered: `PostToolUseFailure` (`error`, `is_interrupt`), `PermissionDenied`, `SubagentStart`, `TaskCreated` / `TaskCompleted` (`task_id`, `task_subject`, `task_description`), `StopFailure`, `PreCompact`, `PostCompact`, `CwdChanged`, `Interrupt`, `TeammateIdle`, `Elicitation`, `ConfigChange`, `FileChanged`, `InstructionsLoaded`, `WorktreeCreate`. `TaskCreate` / `TaskUpdate` tools were not offered to the model in the probe session.

`tool_response` shapes: Write `{type: "create"|"update", filePath, content, structuredPatch[], originalFile, userModified}`; Edit `{filePath, oldString, newString, originalFile, structuredPatch[{oldStart, oldLines, newStart, newLines, lines[]}], userModified, replaceAll}`; Bash `{stdout, stderr, interrupted, isImage, noOutputExpected}`; AskUserQuestion `{questions[], answers{question: label}}`.

## Decisions a hook can return

- `PermissionRequest`: `{"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}}` or `{"behavior": "deny", "message": "..."}`; `allow` may carry `updatedInput` and `updatedPermissions`. Held for 7 s and then allowed: the tool ran (observed). While the hook is pending the terminal shows its own prompt as well, so either side can answer (observed). An empty answer leaves the terminal prompt in charge (documented).
- `AskUserQuestion` is answered from a `PermissionRequest` hook (observed 2.1.358, 2026-12-25): the hook gets `{questions: [{question, header, options: [{label, description}], multiSelect}]}` as `tool_input`, no `tool_use_id` and no `permission_suggestions`, and answers `{"behavior": "allow", "updatedInput": {"questions": <same>, "answers": {"<question text>": "<option label>"}}}`. The terminal shows its dialog in the same moment and the phone gets the question, whoever answers first wins. It fires in `auto` mode too. An answer in the terminal ends the hook and brings `PostToolUse` with the answers; Escape ends the hook and brings `Interrupt` with `reason: "permission_denied"`, no `PostToolUse`. A hook on `PreToolUse` for this tool holds the question back from the terminal and the phone, so Usta does not use it any more.
- A question with `multiSelect: true` (observed 2.1.358, 2026-12-28, one live talk in auto mode, recorded in `crates/ade-bridge/tests/fixtures/several_answers.jsonl`): the terminal shows a box before every option, `space` turns it, `Submit` is the last row. `tool_response.answers[question]` is one string of the chosen labels joined by `, ` in the order they were chosen, not in the order of the options: Docs then Lint gave `"Docs, Lint"`. Text typed into "Type something else" is joined the same way: `"Tests, own words"`. A `PermissionRequest` hook that answers `updatedInput.answers = {question: "Lint, Tests"}` is taken as it is: the terminal says "Allowed by PermissionRequest hook", `PostToolUse` returns the same string (without the `annotations` key the terminal adds), the agent repeats `Lint, Tests`, and no check of the input fails. `PermissionRequest` comes in auto mode too.
- `PreToolUse` in general: `permissionDecision` `allow` / `deny` / `ask` / `defer`, `permissionDecisionReason`, `updatedInput`, `additionalContext` (documented).

- `ExitPlanMode` reaches `PermissionRequest` with `tool_input` `{plan, planFilePath?}` (documented). Usta answers it with allow, deny with a message, or allow with `updatedPermissions: [{"type": "setMode", "mode": "acceptEdits", "destination": "session"}]`. The last one follows the documented shape and has not been observed live for this tool.

## Sessions

- `--session-id <uuid>` is honoured for a new session (observed). `--resume <id>` continues with the same id and `SessionStart.source = "resume"` (observed).
- `/clear` ends the session (`SessionEnd.reason = "clear"`) and starts one with a new id (`SessionStart.source = "clear"`) in the same process (observed). The id to resume is the latest one seen.
- Transcript: `~/.claude/projects/<cwd with non-alphanumerics as ->/<session_id>.jsonl`, also given as `transcript_path`. Internal format; tolerate unknown lines. Useful lines: `user` (`message.content` string or blocks `tool_result` / `text`; flags `isMeta`, `isSidechain`, `isCompactSummary`; `toolUseResult`), `assistant` (`message.id`, `model`, `content` blocks `thinking` / `text` / `tool_use {id, name, input}`, `stop_reason`, `usage {input_tokens, cache_read_input_tokens, cache_creation_input_tokens, output_tokens}`), `ai-title {aiTitle}`, `permission-mode {permissionMode}`, `system {subtype}`.
- Shift-Tab (`ESC [ Z`) cycles the permission mode: default (shown as manual) → accept edits → plan → auto → default, with auto present because it is enabled for this account (observed). No event announces the change; the next hook event carries the new `permission_mode`.
- A prompt written into the PTY followed by `\r` is submitted (observed, single line).

## Status line

`"statusLine": {"type": "command", "command": "..."}`; the command gets JSON on stdin and its stdout is the line. Runs at start and after each assistant message, debounced 300 ms (documented). Fields seen: `session_id`, `session_name` (the AI title once it exists), `transcript_path`, `cwd`, `version`, `model {id, display_name}`, `workspace {current_dir, project_dir, added_dirs, repo}`, `cost {total_cost_usd, total_duration_ms, total_api_duration_ms, total_lines_added, total_lines_removed}`, `context_window {total_input_tokens, total_output_tokens, context_window_size, used_percentage, remaining_percentage, current_usage{…}}`, `exceeds_200k_tokens`, `prompt_cache{…}`, `fast_mode`, `effort.level`, `thinking.enabled`, `rate_limits {five_hour?, seven_day? {used_percentage, resets_at}}`. There is no permission mode in it.

In a git repository `.claude/settings.local.json` belongs to the main checkout, also for a session in a worktree or a folder inside. Claude Code still reads the file in the starting folder: lists such as `hooks` of both add up, but of a single value such as `statusLine` the main checkout's wins (documented on the settings page since 2.1.211; seen 2026-12-24 on 2.1.357: with a status line of another Usta in the main checkout ours stayed blank twice). `--settings` stands above both, so Usta passes its status line there at every start and resume.

## CLI

`claude --permission-mode <default|acceptEdits|plan|auto|dontAsk|bypassPermissions|manual>`, `--resume <id>`, `--continue`, `--session-id <uuid>`, `--fork-session`, `--settings <file-or-json>`, `--name <name>`, `--model <model>`.

## Seen in the live run through Usta (2026-12-20, 2.1.353)

- `--permission-mode` lists `acceptEdits`, `auto`, `bypassPermissions`, `manual`, `dontAsk`, `plan`; `default` is still accepted as a value (checked with `--help`, which is parsed after the option). Hook payloads say `default`; the terminal calls it `manual mode`.
- Without the flag a session starts in the user's own default mode (here `auto`), and nothing reports it before the first prompt: `SessionStart` arrived, the mode became known with `UserPromptSubmit`.
- One Shift-Tab from `auto` gave `default`, as the cycle in these notes says.
- A `PermissionRequest` answered by the hook prints `Allowed by PermissionRequest hook` in the terminal and removes Claude Code's own prompt.
- The terminal status line shows what the installed status line command prints; Usta's forwarder prints `<model> · <n>% context`.
- A resumed session (`--resume <id>`) fires `SessionStart` with `source: "resume"` and keeps the id.
- An MCP tool call arrives as an ordinary `PreToolUse` / `PostToolUse` pair with the tool name `mcp__<server>__<tool>`.
- Nothing reports a Shift-Tab when it happens. The status line input has no permission mode (keys seen: `context_window`, `cwd`, `effort`, `exceeds_200k_tokens`, `fast_mode`, `model`, `output_style`, `scratchpad_dir`, `session_id`, `thinking`, `transcript_path`, `version`, `workspace`). The transcript has `{"type":"permission-mode","permissionMode":…}` lines, but they are rewritten with the other per-turn lines and at exit, not at the key press: in the live run the mode changed before the second prompt and the transcript still said the old mode until the session ended. The first trustworthy signal is `permission_mode` of the next hook payload (`UserPromptSubmit` comes before any tool of the turn).
- While a `PermissionRequest` hook is held, Claude Code also shows its own dialog in the terminal with the first choice highlighted: an Enter typed into the terminal approves it. The same holds for the folder trust prompt at start, before any hook fires.
- `curl -H @file` (curl 7.55 and later, macOS ships 8.x) reads a header from a file, which keeps the token out of the process arguments.

## Background subagents (recorded 2026-12-22, 2.1.353, `claude -p`, one Haiku main agent, one background subagent)

The cleaned recording is `crates/ade-bridge/tests/fixtures/background_subagent.jsonl`. Lines marked "documented" are from the hooks and sub-agents pages, read the same day.

- Who an event belongs to: `agent_id` is present only inside a subagent (or an in-process teammate). `agent_type` alone is not a marker: it is also set when the session itself runs with `--agent` (documented). `PermissionRequest` inside a subagent carries both.
- Order seen: `PreToolUse(Agent)`, `PostToolUse(Agent)` 58 ms later, `SubagentStart` in the same millisecond, the main agent's own tools, `Stop`, then the subagent's tools, `SubagentStop`, and 71 ms later a `UserPromptSubmit` that wakes the main agent.
- `PostToolUse` of a background launch returns at once: `tool_response` is `{isAsync: true, status: "async_launched", agentId, description, resolvedModel, prompt, …}`. `agentId` ties the launch row to the subagent.
- `Stop.background_tasks[]` is `{id, type, status, description, agent_type}`; for a subagent `id` is its `agent_id` and `status` was `running`. Documented types: `shell`, `subagent`, `monitor`, `workflow`, `teammate`, `cloud session`, `MCP task`; the values of `status` are not documented. Usta counts a subagent, a workflow, a teammate and any later kind with an `agent_type` as at work unless the status is a known final word; a teammate that is `idle`, or that sent no event for 15 minutes, is not counted. A shell, a monitor, a cloud session and an MCP task never are.
- A report that comes back is a `UserPromptSubmit` whose whole `prompt` is `<task-notification>` … `</task-notification>` with `<task-id>`, `<tool-use-id>`, `<output-file>`, `<status>`, `<summary>`, `<note>`, `<result>`, `<usage>`; the text inside is escaped (`&amp;`, `&gt;`). No other field marks it. The same task can report more than once, because it can be resumed (`<note>`).
- `UserPromptSubmit` also fires for a `/loop` iteration, a scheduled task and a message from another session (documented), and no field marks those. Usta shows them as messages until one is recorded.
- After a permission was denied inside the subagent, neither `PostToolUse` nor `PostToolUseFailure` arrived for that `tool_use_id`. Documented: a denial and a cancelled tool fire neither; `Esc` on a background subagent's prompt denies that one call and the subagent goes on.
- The subagent of the recording had neither `TodoWrite` nor `TaskCreate`; the documentation lists `TodoWrite` among the tools background subagents keep.
- Claude Code runs helpers of its own that fire `SubagentStop` with an empty `agent_type` and no `SubagentStart` (seen in `edits.jsonl`).
- **A message into the running turn** (documented 2026-12, `interactive-mode` → "When Claude Code sends what you queued", `keybindings` → `chat:sendNow`): Enter during a turn only queues; Claude Code passes the message on after the running tool calls or at the end of the turn. `Ctrl+Enter` or `Ctrl+X Ctrl+S` sends the queued messages and the draft right away, since 2.1.275. `Ctrl+Enter` arrives as a plain Enter without extended keys, `Ctrl+X Ctrl+S` (bytes `18 13`) works in any terminal, so Usta types that one. Running commands and subagents move to the background and Claude reads the message in the same turn; while it only writes, the turn is interrupted and the message goes next (before 2.1.281 in both cases). With nothing running the key submits the draft. Commands wait for the end of the turn. A person can take the chord away in `~/.claude/keybindings.json`.
- `Interrupt` runs only when the main agent's turn is interrupted, with `source` and `reason`; it does not run for a queued message sent with `Ctrl+Enter` (documented).
- `PreCompact` and `PostCompact` carry `trigger`: `manual` for `/compact`, `auto` for a full context and for idle compaction (documented). Not known: whether a `Stop` follows a manual `/compact`, and what fires when a compaction fails.
- Events of the main agent carry `model` (the id) and `effort.level`.

## Seen live on 2026-12-22 (2.1.353, hooks recorded through a PTY and through Usta itself)

- **Approving a plan.** A `PermissionRequest` answer for `ExitPlanMode` must return the plan: `{"behavior":"allow","updatedInput":<tool_input>}`. A bare `{"behavior":"allow"}`, with or without `updatedPermissions`, is ignored and the CLI keeps its own dialog open. With `updatedInput` the session goes to `default`; adding `updatedPermissions: [{"type":"setMode","mode":"acceptEdits","destination":"session"}]` takes it to `acceptEdits`. `{"behavior":"deny","message":…}` keeps planning and the agent follows the message.
- **Escape** while the main agent works fires `Interrupt` (`reason: "stop"`, `source: "user"`), and no `Stop` follows. A dialog closed with Escape gives `Interrupt` with `reason: "permission_denied"`.
- **`/compact` on an idle session** fires `PreCompact` (`trigger: "manual"`), `SessionStart` (`source: "compact"`), `PostCompact`, and no `Stop`.
- **A subagent hands back** with the tool `SubagentHandback`; the main agent then gets a `UserPromptSubmit` whose prompt is `<agent-message from="<agent id>">\n[Subagent hand-back] … The report follows:\n` plus the report with every line indented by two spaces, closed by `</agent-message>` at column zero. The `<task-notification>` for the same agent does not always reach the hook.
- **Tools of an MCP memory server** fire `PreToolUse` and no `PostToolUse`.
- **Pieces of a message** (`MessageDisplay`) can arrive after the `Stop` of their turn and out of order.
- **Models.** `--model opus` means Opus 5.5 before 2.1.354. `ANTHROPIC_DEFAULT_OPUS_MODEL` and `ANTHROPIC_DEFAULT_SONNET_MODEL` move both aliases, for the main agent and for the `model` of the Agent tool.
- **Trust** follows the git root: a folder inside a trusted repository is trusted, a repository of its own inside it is not.

## Which agent makes an MCP call (2026-12-22, 2.1.355, the real CLI against a local stand-in for the API)

- **The match is exact.** Every `tools/call` that Claude Code sends to an MCP server carries `_meta: {"claudecode/toolUseId": "toolu_…", "progressToken": …}`. The same id is `tool_use_id` in the `PreToolUse` of that call, and inside a subagent that payload also has `agent_id` and `agent_type`. The main agent's payload has no `agent_id`.
- Seen with two subagents that called `mcp__usta__device_tap` with the same arguments in the same millisecond: each id led to its own agent. The recording is `crates/ade-bridge/tests/fixtures/two_subagents_tap.jsonl`.
- Usta's `PreToolUse` hook is `async`, so it can arrive after the call. Usta never waits for it: the act is told at once as not proven, and the agent is named when the hook comes. A call without the id, or an id no hook ever names, belongs to the session's agent.
- `_meta` is not documented by Claude Code. When the key is gone after an update, every act falls back to the session's agent; nothing breaks.

## Starts and failures seen in a terminal (2026-12-23, 2.1.357, signed out, an empty `CLAUDE_CONFIG_DIR`, no cost)

- **A Claude Code that was never set up** shows its choice of a look, then the ways to sign in. No hook fires until that is done. `.claude.json` has no `hasCompletedOnboarding: true` until then.
- **The question about trust** comes next, with "No, exit" chosen: an Enter typed into it closes Claude Code with exit code 1. No hook fires before a Yes.
- **After "No, exit"** it prints "Claude Code didn't start because this folder isn't trusted." and "Run claude again and choose Yes, or run it in another folder.", then exits with 1.
- **Every choice ends the screen with its way out:** "enter to confirm · esc to cancel" (trust), "↑/↓ to navigate · s to use this session only · enter to save · esc to cancel" (`/model`). Below the normal prompt stand a rule and the mode line. On a file permission prompt `shift+tab` "selects the option that allows the action for the rest of the session" (keybindings page, `confirm:cycleMode`), so a mode must never be typed into one.
- **`--resume` can ask first** ("Resume from summary (instant, recommended)", "Resume full session as-is", in the strings of 2.1.357). It did not come for a signed-out CLI with made-up old conversations of 180 000 and 650 000 tokens, so whether `SessionStart` fires before it is not known.
- **What is trusted:** a plain folder with any folder above it that is trusted; a repository only by its own root, or for a worktree by its main repository. A trusted folder above a repository does not count.
- **Signed out after the first setup** Claude Code starts as usual: `SessionStart` fires, the terminal says "Not logged in". A message fires `UserPromptSubmit`, then `StopFailure` with `authentication_failed` and `last_assistant_message: "Not logged in · Please run /login"`, and no `MessageDisplay`. The recording is `crates/ade-bridge/tests/fixtures/signed_out.jsonl`.
- **The transcript** gets the same words as an `assistant` line with `isApiErrorMessage: true`, the model `<synthetic>` and a usage of zero. Usta skips such lines.
- **`SessionStart` means it listens:** a message pasted 0 to 600 ms after it arrived was taken in 6 tries of 6, and in 3 of 3 after an Escape.
- **A session without a message leaves no transcript.** `--resume` of its id says "No conversation found with session ID", exits with 1 and fires only `SessionEnd`. Usta starts such a session anew.
- **At a plan limit** (documented, not seen) Claude Code waits in the open session and goes on by itself when the reset is within 24 hours; otherwise, and for an Opus or Sonnet limit, it opens a menu that takes the keyboard. After a sleep of more than about 30 minutes it waits for Enter (`quota_auto_resume_stale`).
- **Reset times in words** (documented): `resets 3:45pm`, `resets Mon 12:00am`, for a gateway `resets Dec 1`, which is midnight UTC.

## Failures, sign-in and messages between agents (2026-12-23, 2.1.357)

Documented (hooks, statusline, errors, agent-teams pages), unless a line says "seen".

- `StopFailure.error` is one of `rate_limit`, `authentication_failed`, `oauth_org_not_allowed`, `account_on_hold`, `billing_error`, `invalid_request`, `model_not_found`, `server_error`, `max_output_tokens`, `cloud_credential_error`, `unknown`. An overloaded server (529) comes as `server_error`. `error_details` is optional. `last_assistant_message` of this hook is the text of the error as the terminal shows it ("You've hit your session limit · resets 3:45pm"), not words of the agent. Claude Code has retried up to 10 times before it gives up.
- `Notification.notification_type` also: `auth_success`, `auth_storage_failure`, `elicitation_url_dialog`, `quota_auto_resume_fired`, `quota_auto_resume_stale`, `quota_auto_resume_disabled`, `plugin_notification`.
- `rate_limits.<window>.resets_at` of the status line is a number of Unix seconds. The whole object is absent for an API key or a company cloud and before the first answer; a window is dropped once its time has passed. `spend_limit` may stand beside `five_hour` and `seven_day`.
- Seen: `claude auth status --json` answers in 70 ms with `loggedIn`, `authMethod` (`claude.ai`, `none`), `apiProvider` (`firstParty`), `subscriptionType`, `loginExpiresAt` and more, among it the e-mail; signed out it exits with 1. With an empty folder in `CLAUDE_CONFIG_DIR` it is signed out and the person's own sign-in is untouched.
- Seen on 2.1.357 with made-up values in an empty `CLAUDE_CONFIG_DIR`: `ANTHROPIC_API_KEY` in the shell or in `env` of `settings.json` gives `loggedIn: true`, `authMethod: "api_key"`, `apiKeySource: "ANTHROPIC_API_KEY"`; `apiKeyHelper` gives `loggedIn: true`, `authMethod: "none"`, `apiKeySource: "apiKeyHelper"`; `CLAUDE_CODE_USE_BEDROCK`, `_VERTEX` and `_FOUNDRY` give `authMethod: "third_party"` and the name in `apiProvider`; `CLAUDE_CODE_OAUTH_TOKEN` gives `authMethod: "oauth_token"`. The key itself is not checked. **`ANTHROPIC_AUTH_TOKEN` (a gateway) gives `loggedIn: false` and exit 1**, in the shell and in `settings.json` alike, although such a session is meant to work.
- Changelog: a short command such as `claude auth status` could end in the middle of a token refresh and sign the person out (fixed in 2.1.301 and 2.1.317). `MessageDisplay` exists since 2.1.152, `background_tasks` in `Stop` since 2.1.145, `StopFailure` since 2.1.78, `claude auth login` and `status` since 2.1.41, `Interrupt` since 2.1.335. An unknown hook event no longer makes the whole settings file ignored since 2.1.101.
- Documented (setup page, read 2026-12-23): `curl -fsSL https://claude.ai/install.sh | bash` puts `claude` into `~/.local/bin`, shows no progress while it downloads, and that folder may not be on `PATH`. `claude update` updates; `claude auth login --console` signs in with a Console account, billed by use, and does not take a key.
- Trust is kept as `projects["<root>"].hasTrustDialogAccepted` in `.claude.json` of the configuration folder, or `~/.claude.json`. Usta only reads it.
- Seen in two `claude -p` probes: a message between agents is an ordinary call of the tool `SendMessage`. `PreToolUse` and `PostToolUse` carry the sender in `agent_id` (absent for the main agent), the addressee in `tool_input.to`, a line in `summary` and the text in `message`. `tool_response` says `success`, and `resumedAgentId` when a finished agent was woken; a new `SubagentStart` with the same `agent_id` follows, and later one more `SubagentStop` and one more notification of the same task.
- Seen: a name works only with `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`. Then the `Agent` tool takes `name`, and its `PostToolUse` ties the name to `tool_response.agentId`. Without it a message to a name ends with `success: false` and "No agent named …"; a message to the id of an agent arrives.

## Rounds of a subagent and nested ones (2026-12-23, from the two probes above, unless a line says "documented")

- **A subagent works in rounds.** A finished one that gets a message fires a new `SubagentStart` with the same `agent_id`, works, and fires `SubagentStop` again. `<tool-use-id>` of a `<task-notification>` names the round: it is the call of `Agent` that launched it, or the call of `SendMessage` that woke it.
- **A notification can be late.** Seen: the note of the second round of an agent came after `SubagentStart` of its third. Usta takes the cost from such a note and does not end the agent.
- `SendMessage` answers `queuedForAgent: true` for an agent at work, `resumedAgentId` for one that slept, `success: false` with a `message` when nobody was found. `pin {id, name}` ties a name to an id. The order of `SubagentStart` and `PostToolUse(SendMessage)` differs from call to call.
- `<subagent_tokens>` is the size of the last request, not a sum: the later figure of an agent replaces the earlier one.
- `SubagentStop.last_assistant_message` is the report. For a nested agent it is the only one that reaches a hook: its notification goes to the agent that launched it. An agent also fires `SubagentStop` while its own background agents still work; Usta does not take that for a report.
- Documented (agent-teams, tools pages): there is no broadcast, one message goes to one agent. With agent teams on, a named agent in an interactive terminal starts as a teammate; with `-p` it stays an ordinary subagent. A teammate that goes idle has already sent its last words to the lead. How a subagent addresses the main agent is not documented.
- `TeammateIdle` is not among the hooks Usta installs. The bridge understands it.

## Read and seen on 2026-12-23 (2.1.357)

What the harness relies on is in `docs/HARNESS.md`, Facts about Claude Code. Beside it:

- **Prices.** The bill of `claude -p` (`total_cost_usd`) is met to the cent in 29 runs of 30 with, for a million tokens of input, output, cache read and cache write: Opus 5.6 4 / 20 / 0.20 / 8 dollars, Sonnet 5.6 2 / 10 / 0.10 / 2.50. The main agent writes the cache for an hour, a subagent for five minutes. `usage` of the result leaves subagents out, `modelUsage` and `total_cost_usd` count them.
- **The first request** of a session is about 20,500 tokens in `claude -p` and about 33,800 in the terminal, where more tools are loaded. The first request of a subagent is about 15,900 tokens; with `tools: Bash, Read, Edit, Write` in its file it is 8,500.
- **Sending a finished subagent back to its work** with `SendMessage` needs its transcript. With `--no-session-persistence` it failed for two of two that were waited for (`run_in_background: false`) and for one of three that ran in the background: "No transcript found for agent ID". In an ordinary session transcripts are kept.
- **A command in the background** (`run_in_background` of Bash) finishes its tool call at once; `tool_response.backgroundTaskId` tells it from one that has really ended.
- **A worktree inside a trusted repository** is trusted: a session started in one asked nothing.

## Mentions of a file in a message (2026-12-30, 2.1.358, `claude -p` against a local stand-in for the API)

What the CLI put into the first request beside the words. "Read" means that a call of the Read tool and its result were already in it.

| Written | In the request |
| - | - |
| `@src/lib.rs#L12 …` | read, `offset` 12, `limit` 1 |
| `@"my docs/release notes.md#L12" …` | read, `offset` 12, `limit` 1: the lines stand inside the quotes |
| `@"my docs/release notes.md":12 …` | read whole, the line is lost |
| `@"my docs/release notes.md:12" …` | nothing |
| `@src/lib.rs:12 …` | nothing, the agent sees the words only |
| `"my docs/release notes.md":12 …` | nothing |

## What the tools of MCP servers weigh (2026-12-30, 2.1.358, the real CLI against a local stand-in for the API)

- `claude -p "/context"` asks no model: it calls only `/v1/messages/count_tokens` and prints Markdown. `### MCP Tools` holds one row for each tool: `| mcp__alpha__tool_0 | alpha | 235 |`. Without an answer of the API the numbers are an estimate of the CLI and still come. Whether a plan counts these calls against its limit was not seen.
- `### Estimated usage by category` tells what goes into a request: `MCP tools` is sent every time, `MCP tools (deferred)` only when a tool is looked for. By default all of them are deferred.
- **`-p` starts servers of `.mcp.json` that nobody approved, also in a folder that is not trusted.** `--settings '{"disabledMcpjsonServers":["name"]}'` keeps one from starting. Usta names every server that was not approved and does not count at all in a folder that is not trusted.
- `--settings '{"disableAllHooks":true}'` keeps the hooks of the person and of Usta silent, `--no-session-persistence` leaves no conversation behind.
- On disk Claude Code keeps no list of the tools of a server: transcripts name the tools that were called, not their descriptions.
