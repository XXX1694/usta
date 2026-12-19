# Environment report

Audited 2026-12-19 on the dev Mac. Hostname and user paths are left out on purpose; `~` stands for the home directory.

## Machine

| Item | Value |
| - | - |
| `uname -srm` | Darwin 25.6.0 arm64 |
| macOS | 26.6.2 (25G83) |
| CPU / RAM | Apple M4 Pro, 14 cores, 48 GB |
| Free disk (data volume) | 25 GiB of 460 GiB |

## Toolchain

| Tool | Result | Notes |
| - | - | - |
| `rustc` | 1.100.1 | Installed with rustup on 2026-12-19 into `~/.cargo/bin`. Not on `PATH` in shells opened before that: run `. "$HOME/.cargo/env"`. |
| `cargo` | 1.100.1 | Same. |
| `rustup` | present | Same. |
| `git` | 2.52.0 | |
| `node` | v25.6.1 | |
| `npx` | 11.9.0 | |
| `claude --version` | 2.1.353 (Claude Code) | |
| `npx -y @agentclientprotocol/claude-agent-acp --help` | exit 0, prints nothing | Package version 0.118.1. The adapter has no help text; it is a stdio ACP agent. |
| `brew` | present (`/opt/homebrew/bin/brew`) | |
| `pkg-config` | present | |
| `cmake` | missing | Not required by GPUI Kit on macOS. |
| `timeout` / `gtimeout` | **missing** | `CLAUDE.md` runs the smoke check under `timeout 60`. macOS ships neither; coreutils provides both. |
| `ffmpeg` | present | |

## Apple

| Tool | Result | Notes |
| - | - | - |
| `xcodebuild -version` | Xcode 26.4.1 (17E202) | `xcode-select -p` points at `/Applications/Xcode.app/Contents/Developer`. |
| `xcrun simctl help` | works | Runtime: iOS 26.4 (23E254a). 4 available devices, one of them an iPhone 17 Pro, all shut down. |
| `axe` | **missing** | iOS accessibility tools of Phase 6 need it. |

## Android

| Tool | Result | Notes |
| - | - | - |
| `adb version` | 1.0.41 (37.0.3-16887417) | Installed at `~/Library/Android/sdk/platform-tools/adb`, not on `PATH`. |
| `emulator -list-avds` | `Pixel_9_Pro_API35` | Installed at `~/Library/Android/sdk/emulator/emulator`, not on `PATH`. |
| `scrcpy --version` | **missing** | Android live stream of Phase 6 needs it. |

A personal phone may be attached over USB. Every `adb` call made by Usta or by an agent must target an emulator serial explicitly (`adb -s emulator-5554 …`).

## Web

| Tool | Result | Notes |
| - | - | - |
| Playwright browsers | present in `~/Library/Caches/ms-playwright` | `chromium-1243`, `chromium-1260`, matching headless shells, `firefox-1543`. |
| Google Chrome | present | `/Applications/Google Chrome.app`. |

## Summary

- Blocking: nothing. The Rust toolchain was installed after the first audit.
- Optional and missing: `timeout`, `axe`, `scrcpy`. `adb` and `emulator` exist but are not on `PATH`.
- Exact unblock commands are in `docs/PROGRESS.md` under Needs the user.
