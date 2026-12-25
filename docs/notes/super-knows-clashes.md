## Progress

- `knowledge::clashes` finds nine kinds of quarrels between the rules of a project without a model. Only what loads together is compared. The rules that guess are tried on twenty public repositories, listed with their commits in `crates/ade-project/tests/corpus/files.txt`: push a branch `corpus/<name>` and GitHub fetches them (`scripts/corpus.sh`) and prints every finding. A finding nobody has judged in `judged.txt` fails the run, and so does a rule that is wrong once in five.
- Words that keep a rule quiet stand at the top of its file under `clash/`. A new false finding is answered there, not by a softer message.
