## Changelog

- Showing a whole request or making the window larger no longer moves the keyboard from its text to Allow: a space while reading allows nothing.
- Edit message under a refused request brings that message back, not the last one of the queue.
- In the smallest window with large text a request shows who asks and what before anything else; its title is no longer under the edge of the chat.

## Design

- A request that is taller than the chat stands on its head (`cards/tall.rs`), not on its foot: title, command and the first answers are in sight, what widens the permission may lie under the foot, where a hairline says that there is more. The keyboard never stands on an answer out of sight: the chat goes down with it.
