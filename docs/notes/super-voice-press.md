# super/voice-press

## Changelog

- Dictation begins with one press and ends with the next: ⌘D, F4 or a click on the microphone. Nothing has to be held any more. ⌘D works from anywhere in the window and speaks into the message; Esc ends the dictation and keeps the words.
- The words stand in the field while you speak and are corrected as more is heard. You can type beside them meanwhile.
- The language is heard by itself, sentence by sentence: English, Russian or Kazakh, whatever the window speaks. A pack that is missing is downloaded when its language is first heard, and what you said waits for it.
- A short click on the microphone no longer passes without a word, and when nothing was heard Usta says so.
- The microphone goes off by itself after thirty seconds without a new word and when you leave the window.
- macOS is asked for the microphone before the first dictation, and a refusal is told under the field.

## Progress

**Dictation by one press, with the words and the language as they are heard** (`super/voice-press`)

- Why holding worked badly (0.13.0, beta.40, by the code): a click on the microphone is a press and a release, and a release while the microphone still opened gave a recording of nothing, without a word about it. F4 alone is Spotlight on the keyboard of a Mac laptop, so the key was Fn and F4, both held. Losing the window ended the hold, and the question of macOS about the microphone takes the window. The first press had to be held through a download of 30 MB, otherwise nothing began. The recognizer was loaded from the disk after every release, and the last buffer of the microphone was cut.
- One press begins, one ends; holding is gone instead of standing beside it, because a slow click cannot be told from a short hold. A chord that is kept down repeats itself, and macOS sends no key up while ⌘ is held, so presses within 600 ms of the last one count as the same.
- ⌘D and not F4 as the first key: it is free outside the code editor, needs one hand, and is a command, so the person can change it in the shortcuts. F4 stays.
- The recognizer already could do both other things and was only asked for the finished recording: `tinyasr::Session` gives words while one speaks, `tinyasr::lid` (tinylid, 3.7 MiB, the same pinned revision of the weights) the language. `ade-voice` has a thread of its own for a dictation (`listen.rs`), `follow.rs` decides the language of a sentence and starts the sentence anew in the right one, `shelf.rs` holds the loaded models for as long as the dictation lasts.
- The language counts from a probability of 0.5, asked again with every half second of speech up to eight seconds, and 0.3 when the sentence is over; otherwise the last language stays. Only English, Russian and Kazakh are offered: with Ukrainian and Kyrgyz beside them 9 of 60 Russian phrases were taken for Ukrainian. A pack of 38 MB is downloaded only from 0.5 and two seconds of speech on.
- The hash of `tinylid.bin.gz` on Hugging Face was checked twice: named by the site, and equal to `gzip -9 -n` of the file in the repository of TinyASR.
- Measured on Linux, 4 cores, 160 recordings the project does not keep: 60 Russian and 20 English phrases by RHVoice, 80 Kazakh sentences of real speakers. With a Russian window the language was right 155 times: Russian 60 of 60, English 17 of 20 (the three wrong ones are "Fix this bug" and "Keep going"), Kazakh 78 of 80. With an English window Russian was right 59 of 60, English 20 of 20.
- Measured in real time on 7 recordings: the first words stood in the field 1.1 s after the voice began (median), 2.7 s when the other pack had to be loaded first; after that they changed about every 0.3 s. From the second press to the last text 0.4 s (median), 0.2 s of it are kept for the last word on purpose.
- Two things the measuring found: the recognizer writes "..." after a dictation that ends at once (cut off now), and its last pass can come back empty although words stood there (the words stay now).
- The sound of the microphone is brought to 16 kHz by a filter (`rate.rs`) instead of by taking the nearest samples, so what is above 8 kHz no longer folds back into the voice; a tone of 12 kHz comes through below a hundredth. How much this helps a live voice is not measured.
- A pack that turns out to be damaged is taken away, so that the next dictation downloads it again.
- After the review of the pull request: who leaves the window while the microphone is still opening is not listened to either (two seconds are left for the question of macOS, which takes the window too); a second press during the first download calls it off, so that no microphone opens later by itself; Esc ends a dictation also while a language is on its way; a cursor put right before the dictated words stays there.
- Left as they are after the review: Esc outside the field keeps its own meaning there (⌘D ends a dictation from anywhere); when a dictation fails, the next field shows the reason instead of beginning, because the microphone would most likely fail there too. A second press during the first download has no test of its own, Esc on the same way has.
- A test of `ade-mcp` (`each_screen_streams_only_while_it_is_watched`) fell once on Linux: a phone publishes its picture a moment before it says that it is live, and the test looked in between. It waits for the word now.
- **Not proven:** a live microphone, the question of macOS for it, F4 and ⌘D on a real keyboard. The code for macOS was only compiled. Undo takes the dictated words back step by step, not at once.

## Design

- **Voice:** the microphone is a switch. At rest quiet, "Dictate" with its key; while it is on it wears the accent and says "Finish dictation". The line under the field says what goes on: turning the microphone on, listening and in which language, a download with its percent and a way out, finishing, or the reason.
- `Spot` names a place and a `Page`: how the text there is read, where the cursor stands, how a range is changed. `Page::unless` sends the words into the kept draft while the field shows something else.
- Keys: ⌘D, Dictate, everywhere outside the text of the code editor; F4 the same.
