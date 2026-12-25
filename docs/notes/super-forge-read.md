## Progress

- `ade-forge` reads a pull request through the person's own `gh`: what it is, its checks, its review threads, the rules of merging. Three cheap questions with the marks of the last answer come first, the whole reading only when something is new. Types and the one decision "how does this PR stand" live in `ade-core::forge`.
- A check that GitHub calls failed or cancelled is looked into once: no failed step means that GitHub did not run it, and there is nothing to fix in the code.
- `gh` prints advice on stderr when it believes an agent asks (`hint: … gh event listen`). It is cut off before the words are understood.
