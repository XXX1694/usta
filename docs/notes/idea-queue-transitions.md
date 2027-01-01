## Progress

- **Б-63.** `docs/NIGHT.md` draws the steps of a task, the way of a word to an agent and the line between a window and its host. A test walks 3,000 random nights and holds the first drawing to exactly the arrows the code goes. No TLA+, no Lean, no new dependency: the same dice as in the tests of the queue. The three troubles found on the way are repaired in beta already.
- Proven by 600 simulated nights cut between any two writes, 1,000 days of a line that breaks anywhere, 200 days of wishes whose answers get lost, and real restarts with a pretended agent. The simulated night repeats the order of the calls of `Drive` and uses its real decisions (`meets`, `rises`, `what_it_knows`) and the real store; it is not the driver itself. Not proven with a live Claude Code.
- `night::a_night_of_eight_tasks…` fails now and then on a busy Linux machine, one time in eight on `beta` as well: the proof of the task that left in the middle of its checks does not come.
