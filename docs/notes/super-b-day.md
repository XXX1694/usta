## Changelog

- Home names checked work that was not sent, and `Push` on its row opens the way to send it.
- A session row keeps working until the verdict on its turn is there, so "not checked" no longer flashes before "tests passed".
- A working copy held by a session that only answered no longer makes the next session fail: it gets one more copy.
- After an edit is undone, the queue on Home says "not checked", the same as the rest of the window.
- The count over the list of commits is the count of the list.
- Two files of one name are told apart by the task of their working copy, not by `slot-1`.
- The line with the files of a pull request shows that it opens in the browser.

## Progress

- The cockpit waits up to 3 s for the proof of a turn that edited or ran something (`cockpit/settling.rs`); the bridge takes 400 ms plus the time of git.
- A copy of an idle session is never handed over: its agent may still sit in that folder. The pool gets one more place instead, up to four of them.

## Design

- On Home a row of checked, unsent work has `Push` in place of `Review`; the sentence of Home says it instead of "Nothing needs you". No amber.
- An arrow to the right opens something here; what opens in the browser has the external sign.
