# super/bc-asks

One test of the host failed on GitHub's Mac in both whole runs of the crates on one day and nowhere else. The cause was the test, twice over. The host is as it should be: nothing of the program was changed.

## Progress

- `ade-host` `heavy::a_program_that_asks_and_never_reads_the_answers_costs_a_megabyte` ended its flood with `stty sane; echo THE-END` and waited for the word on a screen of ten rows. A terminal that turns sane takes the answers nobody read for typing and echoes a kilobyte of them, seventeen rows of sixty, right after the word: the host shows the word, then writes the megabyte of answers it held, and the echo comes back 33 ms after the word on the Mac here (five rounds, 32.3 to 33.5 ms). A window that is later than that never has the word on its screen, the host has nothing more to say, and `Window::hears` gives up after sixty seconds. That is the `Elapsed` of both runs.
- Shown without a loaded Mac: a window that looks only after a second window saw the echo fails every time at that statement of `Window::hears`. A window that takes 6.7 ms for each frame of 64 KB, the test's own wait with two searches through the frame added, got the word and the echo in one frame in 6 rounds of 6.
- The test now leaves the program as its name says, raw and not reading. The word is the last thing the program prints and nothing is echoed after it, so it stays on the screen whenever the window looks. The wait is the one the title test got: piece by piece, by a number the program writes beside.
- The same test could not see what it is named after. Against a host that keeps every answer it was green: 51 MB more after the flood of 12 MB, 64 are allowed. The flood is now 48 MB, 32 pieces of 100 000 whole lines. The host as it is weighs 31 MB more, after 12 MB it was 30: its weight does not grow with the flood. A host that keeps every answer weighs 106 MB more and the test is red.
- The host has no fault here. Its reader reads before it writes and never waits for the program to take an answer; an answer beyond the megabyte is not kept. After 48 MB of questions the word is shown at once while a megabyte of answers waits. The host does no work meanwhile: 0:01.26 of processor time before and after four seconds. A key typed then is refused and the window is told (`NotTyped`), as with a megabyte of typing nobody reads. Output is late once, by the 33 ms in which the terminal swallows that megabyte when the program turns it sane.
- Today's `InTurn` in `ade-terminal` is not on this path: the host holds its terminals with `hold` and `Emulator`, which are as in 0.14.0, and both commits that failed on GitHub are older than `InTurn`.
- Two neighbours waited for a line that the lines after it push off the screen: `survives::a_program_goes_on_while_no_window_looks_and_nothing_of_it_is_lost` for line 5 of 200 and `link::a_broken_connection_is_made_again_and_the_screen_is_whole` for line 9 of 100. Ten rows and a line every 10 ms: the line is there for a tenth of a second. Both now wait for the first line, which is all they need: a program that has begun.
- The probe that showed an empty screen cut the flood into pieces of 1 000 000 bytes, which is no whole number of lines of 15. Each piece ended inside `ESC[6n`, and the `T` of `THE-END` ended that command: the screen showed `HE-END`. Pieces are counted in lines now (`head -n`).

## Design

- The word a test waits for is the last thing on its screen. What is printed after it decides whether a slow window ever sees it.
- A test of weight is tried against the fault it is named after before it is believed. An allowance larger than the fault holds nothing.
