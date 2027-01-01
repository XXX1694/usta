## Changelog

- A task of the night that waited for a sign-in or an answer before it had been read is told whole after a restart. Before, the agent could get a bare "continue" and the task would stand as done.
- A restart right after an agent had read its task no longer risks telling it the same task again.

## Progress

- **Б-63.** `docs/NIGHT.md` draws the steps of a task, the way of a word to an agent and the line between a window and its host. A test walks 3,000 random nights and holds the first drawing to exactly the arrows the code goes. No TLA+, no Lean, no new dependency: the same dice as in the tests of the queue.
- **Found: a task was lost.** After a cut, and after a pause, the queue resumed the conversation whenever there was one, and said "continue", also when the agent had never been told its task. With the real host and a pretended agent the task ended as done without having been said once (`cut.rs`). Claude Code mostly refuses to resume an empty conversation, and then the task was told after all, so nobody may have met it. Now one place (`talk.rs`) decides: a conversation is resumed only when the task is begun, its word was heard, or the transcript holds it.
- **Found: a task could be told twice.** After two cuts before the first word the host looked at the word planned last, not at the one typed last, and began anew although the agent had read the task. It takes the last typed or planned now. A word that was heard just before the cut counts as begun first.
- **Found: a refusal could get lost.** A word the host refused over a line that was breaking, said again over the new one, was answered as heard, and the window did not learn of the refusal. The host refuses it again now, and answers a repeated word with its own number, not with the newest. Seen only in the simulation.
- Proven by 600 simulated nights cut between any two writes, 1,000 days of a line that breaks anywhere, 200 days of wishes whose answers get lost, and real restarts with a pretended agent. The simulated night repeats the order of the calls of `Drive` and uses its real decisions (`meets`, `rises`, `what_it_knows`) and the real store; it is not the driver itself. Not proven with a live Claude Code.
- Known, not repaired: while the line of an open window is broken for over two seconds and the agent rests, the host may send a message that waits in the chat, and the window, still holding it, may send it again. Read in the code, never seen. A repair needs the window to compare what it holds with the store when it comes back.
- `night::a_night_of_eight_tasks…` fails now and then on a busy Linux machine, one time in eight on `beta` as well: the proof of the task that left in the middle of its checks does not come.
