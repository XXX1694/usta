# How a task goes through the night

What may happen to a task of the queue, what is written down before a word reaches an agent, and how a window and its host lose nothing between them. The code decides; tests hold these drawings to it.

## The steps of a task

```mermaid
stateDiagram-v2
    [*] --> Waiting
    [*] --> Skipped: a run of a routine that was missed
    Waiting --> Preparing: its turn has come
    Waiting --> Skipped: the one before did not end well
    Waiting --> Stopped: by the person
    Preparing --> Starting: the folder is ready
    Preparing --> Failed: no folder, setup, hooks or space
    Preparing --> Stopped: by the person
    Starting --> Working: the agent heard its words
    Starting --> Asked: trust, sign-in, a menu
    Starting --> Limited: network or server gone
    Starting --> Failed: not heard after all tries
    Starting --> Stopped: by the person, or fell twice
    Working --> Asked: a question, or the person stopped the turn
    Working --> Limited: limit, reserve, pause, network
    Working --> Starting: the agent fell once
    Working --> Checking: the turn ended, checks run
    Working --> Done: the turn ended
    Working --> Failed: a trouble nobody can wait out
    Working --> Stopped: by the person, or fell twice
    Asked --> Working: answered
    Asked --> Starting: answered before the first word, or fell once
    Asked --> Limited: limit, pause, network
    Asked --> Checking: the turn ended, checks run
    Asked --> Done: the turn ended
    Asked --> Failed: a trouble nobody can wait out
    Asked --> Stopped: by the person, or fell twice
    Limited --> Working: goes on, its agent lives
    Limited --> Starting: goes on with a new agent
    Limited --> Stopped: by the person
    Checking --> Working: a check sent it back
    Checking --> Asked: the person stopped the turn
    Checking --> Limited: pause
    Checking --> Starting: the agent fell once
    Checking --> Done: passed
    Checking --> Failed: did not pass or could not run
    Checking --> Stopped: by the person, or fell twice
    Done --> [*]
    Failed --> [*]
    Stopped --> [*]
    Skipped --> [*]
```

`QueuedTask::meets` in `ade-core` is the only place that moves a task, and refuses everything else. `Again` makes a new task; none comes back from an end.

## A word on its way to an agent

```mermaid
stateDiagram-v2
    [*] --> Planned: written with the step that owes it
    Planned --> Typed: written before the first key
    Typed --> Typed: not heard, typed once more
    Typed --> Heard: the hook or the conversation says so
    Heard --> [*]
```

Every word has a key: `task:<id>`, `mend:<id>` and `reset:<id>:<stop>` for a task, `said:<key>` for a message of a chat, `repair:<pull request>:<head>` for the repair of a pull request. A key that was heard is never typed again. `ByClaude` and `GaveUp` stand in the type and are written by nobody today.

When a host stands up after a cut, `rises` decides from the step and from the word that was planned or typed last:

| What is known | What happens |
| - | - |
| Planned | The word goes out |
| Typed | The conversation is asked. If it holds the word, the word counts as heard; if not, it goes out again |
| Heard | The task counts as begun, and the agent is told to go on |

An agent is told to `continue` only in a conversation that holds the task: one that was begun, whose word was heard, or whose transcript says so (`talk.rs`). Otherwise it gets the whole task in a new conversation.

## A window and its host

```mermaid
sequenceDiagram
    participant W as Window
    participant H as Host
    participant S as Store
    W->>H: Hello (id of the window)
    H->>W: Welcome (last number heard, numbers refused)
    W->>H: Publish 7
    H->>W: Heard 7
    W->>H: Publish 8
    Note over W,H: the line breaks
    W->>H: Hello (the same id)
    H->>W: Welcome (last number heard: 7)
    W->>H: Publish 8, once more
    H->>W: Heard 8
    W->>H: Queue (request r, a new task)
    H->>S: the task, under the request r
    Note over W,H: the line breaks before the answer
    W->>H: Queue (request r), once more
    H->>S: r is known, nothing is added
    H->>W: Queued r
```

- A window numbers what it says and keeps it until the host has heard or refused it. The host passes over a number it has already taken, and refuses again a number it refused, also when the first one came late over the broken line.
- A wish for the queue carries a request. The store keeps it with the task, so asking twice adds one task.
- A write (`Write`) is said again after a break and done again. Every one of them sets a state and may be done twice.

## What holds this

| What | Test |
| - | - |
| Every step and every arrow of the first drawing, and no other | `ade-core`, `queue::tests::drawn` |
| Every arrow of the second drawing, and no other, in 600 simulated nights. Such a night writes the states of a word itself, in the order the sender calls the store, and reads the store before and after each write. The sender is not in it | `ade-host`, `queue::rise::nights` |
| The sender itself: `Typed` is written before the first key, a word that may have been heard is looked for before it is typed once more, and a heard one is typed never again | `ade-host`, `queue::deliver::tests::a_text_is_typed_once_however_often_it_is_asked_for` |
| The store takes no step back: what was heard is never planned again | `ade-core`, `store_queue::what_was_heard_is_never_planned_again` |
| No key twice, one continuation, an end is an end | `ade-core`, `queue::tests` |
| 600 simulated nights cut between any two writes: no task lost, none told twice. They run the real `rises`, the real `meets` and the real store | `ade-host`, `queue::rise::nights` |
| Five chosen cuts with a real host, a terminal and a pretended agent: a task asked about before its first word, and a word typed or heard in `Starting` and in `Asked`. Not a night cut anywhere | `ade-host`, `cut` |
| 1,000 days of a line that breaks anywhere: every word once and in order, every refusal told once | `ade-host`, `windows::tests` |
| 200 days of wishes whose answers get lost: every task once | `ade-host`, `link::queue::tests` |

## What is not held

- No test runs the sender through a whole night: the nights are simulated, and the sender is held for one word at a time.
- That every `Write` may be done twice is read in the code and held by no test.
- A conversation Claude Code no longer has is begun anew with the whole task: that is the one time a task is told twice, on purpose.
- Messages that wait in a chat are sent by the window while one is open and by the host when none is. A window whose line is broken for longer than two seconds while an agent rests still holds a message the host may have sent meanwhile. Read in the code, never seen.
