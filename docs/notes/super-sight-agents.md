## Changelog

- The chat names the agents that work: "Builder 1, Builder 2, Reviewer at work". Whoever waits for you comes first.
- The number of agents is the same on the Team tab, in the panel and in the chat: it counts the helpers, never Claude itself.
- The line above the message box says who does it: "Claude is reading split_sheet.dart", "Waiting for Builder 2 and Tester".

## Progress

- `Picture::at_work()` is the one count. The headline, the tab and the chat are compared at every step of the scene `team` (`team_view::count::the_tab_the_headline_and_the_chat_count_the_same_agents`).
- The words of the team, of the crew in the chat, of the roles and of the status line are in the catalogue (`team.toml`, `crew.toml`, `roles.toml`, `status.toml`), in English and Russian. Roles have Russian names ("Сборщик 2"), so a sentence never inflects them: "Ждёт: Сборщик 2 и Тестер".

## Design

- **An agent in a count is a helper.** The main agent is called Claude and is not counted.
- The line of a team in the chat has three forms, from the widest that fits: names ("Builder 1, Builder 2 and 5 more at work, 3 done"), counts ("7 agents at work, 3 done"), the least ("7 agents at work"). "At work" is never left out while somebody works. A failure is named in red at the end.
- `Fact::of_claude` puts "Claude is" before a verb and leaves everything else as it is.
