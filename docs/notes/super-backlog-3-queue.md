## Changelog

- A task of the night that waited for a sign-in or an answer before it had been read is told whole after a restart. Before, the agent could get a bare "continue" and the task would stand as done.
- A restart right after an agent had read its task no longer risks telling it the same task again.

## Progress

- A task that was done fell out of Ready when its agent was ended from outside before Usta let it go, as when the Mac ends every program at once. A walk with 200 sessions showed it now and then, on a Mac and on Linux. Now it is let go and stays Ready; an agent that leaves by itself with no error is still over.
- **Found while the transitions of Б-63 were drawn: a task of the queue was lost.** After a cut, and after a pause, the queue resumed the conversation whenever there was one and said "continue", also when the agent had never been told its task. With the real host and a pretended agent the task ended as done without having been said once (`cut.rs`). Now one place (`talk.rs`) decides: a conversation is resumed only when the task is begun, its word was heard, or the transcript holds it.
- **A task could be told twice.** After two cuts before the first word the host looked at the word planned last, not at the one typed last. It takes the last typed or planned now.
- **A refusal could get lost.** A word the host refused over a line that was breaking, said again over the new one, was answered as heard. The host refuses it again and answers a repeated word with its own number.
- Not proven with a live Claude Code. Known, not repaired: while the line of an open window is broken for over two seconds and the agent rests, a waiting message may be sent by the host and again by the window; read in the code, never seen.
