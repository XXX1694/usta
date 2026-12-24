## Progress

- 2026-12-24. **A release is made by a tag, not by a push.** Until now every push of code to `beta` went to people as the newest version, and nothing ran the tests. Now `.github/workflows/dmg.yml` builds and publishes only for a tag `v<version>-beta.<number>`; the number is the build number of the app. A push to `beta` publishes nothing. `CLAUDE.md` says how to release and that `beta` is the base of all work.
