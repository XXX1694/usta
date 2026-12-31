# Voice

Press ⌘D in any field of plain text and speak: the words appear in it as they are said, recognized on this Mac, in the language that is heard. Press again to end.

## Sub-features

- `voice-press`: one press begins, the next one ends: ⌘D, F4 or a click on the microphone. Esc ends too and keeps the words. A press while the first language pack is still coming calls the download off. A key that is kept down does not stop what it began. After thirty seconds without a new word, or when the window is left, the microphone goes off by itself.
- `voice-live`: the words stand in the field while the person speaks and are corrected as more is heard. Typing before or after them goes on; whoever changes the dictated words by hand ends the dictation, and the text stays as they made it.
- `voice-language`: English, Russian or Kazakh is found by the sound, sentence by sentence, and named in the line under the field. A language whose pack is not here yet is downloaded, with its progress and a way to call it off; what was said waits for it. Until a language is certain the last one that was heard counts, at first that of the window.
- `voice-forms`: the task of a new session and of the queue, the text of a pull request, a decision, a rule, a report have a microphone beside the text; nothing is sent by it.
- `voice-searches`: the command palette, the search of the settings, of the shortcuts, of a chat, of issues and of the phone's log hear it too; the full stop at the end of what was said is left out there.
- `voice-code`: the search in a file and in the project, the filter of Files and the name of a file hear it. In the text of the code editor ⌘D chooses the next same word, as before.
- `voice-why`: without a microphone, without permission, without a network or when nothing was heard, the reason stands under the field for eight seconds, and the field takes letters all the while.
- `voice-stays`: what was said belongs to the field it was said in, also when another session was opened meanwhile. A commit message, a comment and the text of an agent keep to the session, the line and the agent they were said for; a press in the next field ends the last one and speaks there.

## How to get to it (user POV)

- Press ⌘D in the field, or anywhere in the window to speak into the message; or click the microphone where a long text is written. The message box has its own, told in [message-box](message-box.md). The key can be changed in Settings, Shortcuts, under Dictate; F4 always works, on a laptop together with Fn.
- The first time macOS asks for the microphone and a language pack is downloaded, with its progress and a way to stop it.

## Driving it with the driver

No picture: a microphone and a language pack cannot be driven; the tests hold it with recorded sound and pretended words.

## Gotchas

- A field with a secret, a command or a path in the letters of code does not listen: the commands of checks, of the server and of an own agent, the files of a rule, the line of code that is edited in Changes.
- One microphone for the whole app. The door is `ade-ui/src/voice`; a field only names its place and its page: how its text is read and changed.
- The words come where the cursor stands and take the place of what is chosen.
- One sentence is one language: a Russian sentence with English words in it is written in Russian letters where the recognizer does so.
- A live microphone was seen by nobody but a person on a Mac.
