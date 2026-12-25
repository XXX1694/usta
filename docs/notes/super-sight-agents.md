## Changelog

- The chat names the agents that work: "Builder 1, Builder 2, Reviewer at work". Whoever waits for you comes first, and the signs beside the line are of those it names.
- One number of agents on the whole screen, how many are at work: on the Team tab, in the panel, in the chat and in the list of sessions. Three helpers of one kind are three, not six. Claude itself is never counted, it is named: "Claude needs you".
- The line above the message box says who does it: "Claude is reading split_sheet.dart", "Claude is waiting for Builder 2 and Tester".
- The question before Usta quits speaks of sessions: "One session is still working".

## Progress

- `Picture::each_agent_once()` is the one way to count: the helpers, and one row for an agent that was launched under one key and heard under another. `at_work()`, the headline, the chat and the list of sessions stand on it. The chat takes its rows from the picture, so a nameless helper that was not placed has no row there, as in the panel. Once its launch is back, `Picture` remembers both keys as one (`also_heard_as`) and the steps stand in the row of the launch.
- `team_view::count` compares the tab, the headline and the chat at every step of the scene `team`, with three helpers of one kind, with two parties and when Claude itself asks.
- The words of the team, of the crew in the chat, of the roles and of the status line are in the catalogue (`team.toml`, `crew.toml`, `roles.toml`, `status.toml`), in English and Russian. Roles have Russian names ("Сборщик 2"), so a sentence never inflects them: "Claude ждёт: Сборщик 2 и Тестер".
- `Told::SubagentsWorking` says "3 agents at work", the old sentence is still recalled. `Told::SavedAgain` is a fact beside `PartNotSaved`.

## Design

- **An agent in a count is a helper, and the count is of those at work.** Waiting has no number: one or two awaited agents are named, more are "agents".
- The line of a team in the chat leaves out, in this order, when it does not fit: who waits for others, the names ("7 agents at work"), what is over, the name of the one that failed ("6 at work, 1 failed"). "At work" is never left out while somebody works. A part that does not fit whole is not drawn, in the headline of the panel too, whose room is measured by the words of its buttons. A failure is named in red at the end.
- When it is not known which helper asks, nobody is guessed: "Explorer needs you. 2 at work".
- Up to four signs stand before the line: of those who need you, else of those at work, else of those who wait; of everybody once all is over.
- "The question of the Mac" names sessions: "3 sessions stop when you log out". An agent is a helper inside a session.
