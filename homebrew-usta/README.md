# Usta for Homebrew

`brew install --cask XXX1694/usta/usta` puts [Usta](https://github.com/XXX1694/usta) into Applications, for macOS 13 or newer on Apple Silicon. Usta updates itself from then on, so `brew upgrade` leaves it alone.

`brew uninstall --cask usta` takes the app away and keeps your data; with `--zap` the data, the log and the preferences go to the Trash. The working copies of agents in `~/.ade/worktrees` and Usta's lines in the `.claude/settings.local.json` of your projects stay: the lines do nothing without Usta, and `Settings` > `Projects` > `Remove…` takes them out before you uninstall.
