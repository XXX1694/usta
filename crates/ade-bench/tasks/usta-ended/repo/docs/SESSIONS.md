# The end of a session

The bridge hears about a session from two sides: from Claude Code through its hooks, and from Usta itself over the event bus (`BusEvent::Session`), for example when the process of the agent has exited or the person closed it. Hooks are separate processes, so one that was sent before the end can arrive after it.

- `AgentStatus::Done` and `AgentStatus::Failed` mean that the agent is gone. What arrives late changes neither the status nor asks for attention.
- Only a new prompt of the person (`UserPromptSubmit`) or a new start proves that an agent runs in this session again.
- The news that an agent has exited counts even when a hook of the same moment carries a slightly later time. The session as it is then published is newer than both.
- Apart from that, an older copy of a session changes nothing.
- When the turn is over in any way, by an interruption, by a new prompt, by the end of the session or because the agent is gone, checks that were still running are dropped: no row and no status says that they run (`GateStatus::NotRun`).
