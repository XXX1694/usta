## Progress

- `ade-small` calls a model of Ollama on this Mac for three small jobs: the title of a new session, the draft of a commit, the summary of a finished turn. Off by default, and while it is off no connection is made. Only a loopback address is ever called, no redirect is followed, a model that goes to a cloud is not offered.
- A title of the local model gives way to the person and to Claude. A draft is the placeholder of the message field, so typed words always win. A summary says "local model" and is never evidence.
- One job at a time, three wait, the oldest gives way. No answer in time, a refusal or nonsense leaves everything as it was.
- The demo has an invented project on the disk (`demo_ground.rs`, one folder `usta-demo` in the temporary folder), read by the same code as a real one. Pictures: `scripts/shots/knowledge*.txt`.

## Design

- Settings, "Small jobs on a local model": a switch, then the models of this Mac. The person picks; none is taken by itself.
