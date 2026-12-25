## Progress

- 2026-12-25. **Servers of `~/.ssh/config`** (`ade-services/src/ssh.rs`, `cockpit/ssh.rs`, `panel/new_tab.rs`). Usta reads the file itself and never starts `ssh` for the list: `ssh -G` runs what stands in `Match exec`. `Include` with patterns, `~`, `${NAME}`, relative places and 16 levels; the first value that fits wins; a `Match` that cannot be decided is never run and says "may change by conditions". `IdentityFile`, `ProxyCommand` and the rest are neither shown nor kept.
- They stand under the plus of the terminal (eight, then "All servers…") and in the palette, by name or by the word ssh. A tab runs `ssh -- 'name'`; the person types the password. When it ends the tab says "Connection closed" and "Connect again".
