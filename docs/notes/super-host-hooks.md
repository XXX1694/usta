## Progress

- 2026-12-25. **Hooks can reach the bridge through a Unix socket (decision 16).** `Bridge::start_at_a_socket` stands at a socket file (0600, in a folder 0700) instead of a port, for the host. The first line of `bridge/endpoint` is then the path of the socket, the hook script calls `curl --unix-socket`, and so does the tool proxy. The window's own bridge stays at its port. A program that took over the port of a dead Usta can no longer be asked: nobody else can stand in that folder.
- Retries, the number of a question, the silence that is counted and the frozen host work the same behind both; `sockets.rs` checks each through the real script. A bridge that leaves removes `endpoint` only if the key beside it is its own, since the next host stands at the same path.
