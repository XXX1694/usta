## Changelog

- In the opened list of agents everyone stands under the agent that sent it.
- The question of an empty chat stands on the left edge of the text. In a narrow window the name of the session keeps to one line, with the project and the branch under it.
- The opened list of agents stays in sight: the chat goes up with it.
- Commits of a project whose folder is gone offers to find the folder, not to set up git.
- The bar over a phone says who has it: "Agent is using it", "You have it".

## Progress

- `crew/order.rs` puts the members in the order of the tree, the indent (`depth_of`) already spoke of it.
- `GitError::NoFolder` parts a folder that is gone from a folder without git: Commits offered "Set up git" for a project that was moved, now it offers to find the folder.
- `crew/sight.rs`: while the list of agents opens, the chat goes up with it, until the list ends 12 over the foot or its head stands on top.
