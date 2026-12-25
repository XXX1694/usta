# super/feather-sounds

## Changelog

- Four quiet sounds: a session needs you, it is ready, it stopped, something was won. Only when you look at another session or at another program, and one for everything that comes at once. Settings, System turns them off, the command palette too.

## Progress

- `crates/ade-ui/src/sounds/`: `tone.rs` computes the samples (sines with their decay, 44.1 kHz, 16 bit, mono, -25 dB on average, never over -12), no foreign file. The tests hold loudness, silence at both ends, the notes and the form of the file.
- What comes within 1.5 s is one sound, the most important: waits, stopped, won, ready.
- With Usta in front the sound is played by Usta (`NSSound`). Behind another program it goes to macOS as a notification that holds only a sound, so Focus and the settings of the person decide. The files for that are written into the bundle by Usta herself (`--write-sounds <folder>`, called by `bundle-macos.sh`).
- `Sound::Victory` is there and nobody rings it yet: the occasions belong to L-09.
- Known: whether macOS plays a notification without words, and how it behaves in Focus, was not tried on a real install. If it stays silent, only the sound behind another program is missing.
- Ears are needed: Settings, System, Listen.
