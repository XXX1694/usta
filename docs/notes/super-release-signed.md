## Changelog

- Usta opens without a warning of macOS: every release is signed with a Developer ID and checked by Apple, also when the Mac is offline.
- What an agent or a command in the terminal asks macOS for, the microphone, the camera or your folders, is asked in words that say why.

## Progress

- 2026-12-25. **Releases are signed and notarized** (`scripts/release/{identity,sign,notes,keychain}.sh`). `publish.sh` takes the Developer ID and the profile `usta-notary` from the keychain of the Mac it runs on; the app gets the hardened runtime, the time of Apple and its ticket, then the image does. `image.sh` opens the finished image and refuses it when any of these is missing. The page of a release says what macOS will really say (`notes.sh` looks at the image).
- GitHub signs only when the secrets are there; without them it checks and builds, but publishes nothing, so nobody gets an unsigned image over a signed one.
- The entitlements are what a terminal needs for the programs inside it: Apple events, the microphone, the camera. No library validation is turned off and nothing may write code at run time.
- `Info.plist` had no word on why a program asks for the microphone, the camera or a folder: macOS refuses the microphone and the camera without a word then.
