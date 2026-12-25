## Progress

- 2026-12-25. **GitHub checks and builds, a Mac with the key only signs.** `check.sh` takes a part (`lint`, `crates`, `window`), and GitHub runs the three at once for every branch `super/**`; a quick look on Linux (form, words, drawings) stands before them. `again.yml` asks again for a job that GitHub gave no Mac within 15 minutes, up to five times. A tag builds the image on GitHub and is not checked a second time when its commit has a green check already.
- `bundle-macos.sh` builds the app and hands it to `release/wrap.sh`, which signs it and makes the disk image. `release/finish.sh` takes the image GitHub made for the tag, wraps the app anew with the signature, has Apple check it and publishes it; it refuses without a green check of that commit.
- The secrets for signing live in the environment `release`, open to tags `v*` only: a job of a branch cannot read them.
