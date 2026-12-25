# Usta — Dependencies

Resolved 2026-12-19 from the crates.io API and re-checked with `cargo info` on Rust 1.100.1. Versions in use are pinned in `[workspace.dependencies]`; a crate is added there in the phase that first needs it.

## Toolchain floor

Rust **1.100 or later**. The roadmap asks for 1.88 (`agent-client-protocol`), but reality is stricter:

- GPUI Kit's installation guide requires 1.100: `gpui-pre-macros` 0.3.16 calls `str::trim_prefix`.
- `gix` 0.91.0 declares 1.95, `notify` 9.0.1 declares 1.91, `rusqlite` 0.44.0 and `uuid` 1.29.3 declare 1.89.

## Planned crates

| Crate | Version | MSRV | Released | Phase | Notes |
| - | - | - | - | - | - |
| `gpui-kit` | 1.0.0 | 1.100 (docs) | 2026-12-14 | 1 | The only UI dependency. Default features: `gpui-pre`, `component`, `assets`, `x11`, `web-threads`. Pulls `gpui =0.3.0`. Optional features of interest: `tree-sitter` and per-language `tree-sitter-*`, `test-support`, `driver`, `inspector`, `profiler`, `gpui-fast`. |
| `gpui-webview` | not used | — | 2026-12-14 | — | Considered for the Phase 6 web preview and left out: WKWebView has no CDP (no accessibility snapshot, console or network streams for the agent) and its native child view covers GPUI overlays. The agent's web surface is headless Chrome over a debugging pipe instead (see `docs/PROGRESS.md`, Decisions). |
| `agent-client-protocol` | 5.9.0 | 1.88 | 2026-12-11 | 3 | Optional: only for the Codex chat view, and for Claude as an explicit opt-in. The default Claude path is the interactive CLI in a PTY plus hooks. Features: `process`, `stdio`. |
| `agent-client-protocol-tokio` | not used | — | 2026-04-21 | — | See Deviations. |
| `agent-client-protocol-rmcp` | 5.9.0 | 1.88 | 2026-12-11 | 6 | Features: `rmcp_3`, `unstable_mcp_over_acp`. Requires `rmcp ^3.4.0`. |
| `agent-client-protocol-polyfill` | 5.9.0 | 1.88 | 2026-12-11 | 6 | Only if the Claude adapter does not advertise MCP-over-ACP. |
| `rmcp` | =3.16.0 | 1.88 | 2026-12-17 | 6 | In use in `ade-mcp`: a hand-written `ServerHandler` over stdio. `default-features = false`, features `server`, `transport-io` (`client` in dev-dependencies for the in-process tests); the `macros` feature is not needed. Licence Apache-2.0. Pulls `tokio-stream`, `serde_path_to_error`. |
| `base64` | 0.23.1 | 1.71 | checked 2026-12-20 with `cargo info` | 6 | `ade-devices` (CDP screenshots and screencast frames arrive as base64) and `ade-mcp` (image content of a tool result). Already in the lock file through other crates. MIT OR Apache-2.0. |
| `roxmltree` | 0.21.3 | 1.60 | checked 2026-12-20 with `cargo info` | 6 | `ade-devices`: reads the `uiautomator dump` XML into a read-only tree. Already in the lock file through other crates. MIT OR Apache-2.0. |
| `image` | =0.25.10 | 1.88 | checked 2026-12-20 with `cargo info` | 6 | `ade-ui` decodes a device frame (JPEG or PNG) on a thread of its own and scales it into a GPUI `RenderImage` when Metal is not there; `ade-mcp` scales a large phone screenshot down before it goes to the agent; `ade-devices` turns the picture of a rotated iOS simulator upright. Pinned to the version GPUI itself locks, because the frame type crosses that boundary. `ade-board` keeps the last pictures of a lane with it and writes the stills of a report. `default-features = false`, features `jpeg`, `png`. MIT OR Apache-2.0. |
| `tempfile` | 3.27.0 | 1.63 | checked 2026-12-20 with `cargo info` | 6 | A normal dependency of `ade-devices` since Phase 6 (the throwaway profile folder of the headless browser); since the device board also of `ade-board` (a saved scenario is written whole beside the old one first); a dev-dependency elsewhere since Phase 1. MIT OR Apache-2.0. |
| `tokio` | 1.54.2 | 1.85 | 2026-12-11 | 1 | Workspace features `macros`, `rt-multi-thread`, `sync`, `time`; `ade-bridge` adds `net`, `io-util`; `ade-project` adds `process`, `io-util` for running the checks. `ade-devices` adds `net`: its `watch` channels need no runtime, the Android source runs a current-thread runtime of its own on its own thread. |
| `objc2-av-foundation`, `objc2-core-media` | 0.3.2 | 1.71 | checked 2026-12-22 with `cargo info` | — | macOS only, `ade-board`: the last seconds before a failed step become an H.264 film with `AVAssetWriter`, so that nobody needs `ffmpeg`. `AVAssetReader` gives the pictures back to the report, because GPUI plays no films. Features `AVAsset`, `AVAssetReader`, `AVAssetReaderOutput`, `AVAssetTrack`, `AVAssetWriter`, `AVAssetWriterInput`, `AVMediaFormat`, `AVVideoSettings`, `CMSampleBuffer`, `CMTime`. Pulls `objc2-core-audio` and `objc2-core-audio-types`. The board also uses `objc2-core-video`, `objc2-core-foundation` and `objc2-foundation` (below) for the encoder's buffers. Zlib OR Apache-2.0 OR MIT. |
| `objc2` feature `exception` | 0.6.5 | 1.71 | 2026-12-22 | — | `ade-board`: an Objective-C exception of the encoder becomes an error in words instead of ending Usta. Pulls `objc2-exception-helper` 0.1.1 (one C file, built with `cc`). |
| `h2`, `http`, `bytes` | 0.4.21, 1.6.0, 1.12.2 | 1.63, 1.57, 1.57 | checked 2026-12-22 with `cargo info` | — | `ade-devices`: the Android emulator's live screen speaks gRPC over HTTP/2 on the loopback, through a thin client of its own (`android/grpc`). Already in the lock file through other crates, so nothing new is pulled. `tonic` and `prost` were weighed and left out: 5 more crates, 22 with code generation, for ten calls. The tests' stand-in emulator uses the server half of `h2`. MIT; MIT OR Apache-2.0; MIT. |
| `objc2-core-foundation`, `objc2-io-surface` | 0.3.2 | 1.71 | checked 2026-12-22 with `cargo info` | — | macOS only. `ade-devices`: a live picture may be the simulator's own IOSurface (`live::Surface`). `ade-ui` reads it in the glass worker. The versions GPUI locks. Zlib OR Apache-2.0 OR MIT. |
| `block2`, `dispatch2`, `objc2-foundation` | 0.6.2, 0.3.1, 0.3.2 | 1.71 | checked 2026-12-22 with `cargo info` | — | macOS only. `ade-devices`, the helper process of a live simulator: blocks with a type signature (the simulator's remote objects refuse blocks without one), its queue, and `NSUUID`, `NSString`, `NSError`. The versions GPUI locks. MIT; `dispatch2` Zlib OR Apache-2.0 OR MIT. |
| `mach2` | 0.8.1 | — | checked 2026-12-22 with `cargo info` | — | macOS only. `ade-devices`: the simulator's surface goes from the helper to the window as a mach port. Already in the lock file through other crates. BSD-2-Clause OR MIT OR Apache-2.0. |
| `serde` | 1.0.230 | 1.71 | 2026-12-08 | 1 | |
| `serde_json` | 1.0.157 | 1.71 | 2026-12-07 | 1 | Feature `preserve_order` since Phase 3: a project's `.claude/settings.local.json` is rewritten with the user's keys in their original order. `ade-devices` adds `unbounded_depth`: an iOS accessibility tree nests two levels per view and may pass the default limit of 128; the depth is checked against 512 first. |
| `axum` | 0.8.9 | 1.80 | 2026-04-14 | 3 | The loopback hook endpoint in `ade-bridge`. `default-features = false`, features `http1`, `tokio`; no JSON, form or query extractors. Pulls `hyper` 1.x and `tower`. |
| `toml` | 1.2.3 | 1.85 | 2026-11-25 | 5 | In use as a build dependency of `ade-words` (the catalogue of words becomes Rust functions), in `ade-ui` for the looks (`look/ready/*.toml`, read with `toml::de::DeTable`, whose spans name the line of a mistake) and in `ade-project` with default features: `.ade/config.toml` and the approved checks kept in Usta's data folder. `Config` keeps tables it does not know through `#[serde(flatten)]`; comments in the file are not kept when Usta rewrites it. |
| `futures-channel` | 0.3.34 | 1.71 | checked 2026-12-22 with `cargo info` | — | Only with the `driver` feature of `ade-ui`: GPUI's `Platform` trait answers a file dialog through its `oneshot` channel, and the scripted run has a platform of its own. Already in the lock file through GPUI. MIT OR Apache-2.0. |
| `objc2-app-kit` | 0.3.2 | 1.71 | version GPUI locks, checked 2026-12-24 with `cargo info` | — | `ade-ui`, macOS only: pictures that come into the window without a file (`carried/native.rs`), and the window of a scripted run ignores the real mouse. `default-features = false`, features `NSApplication`, `NSFilePromiseReceiver`, `NSPasteboard`, `NSResponder`, `NSWindow`, `block2`. MIT. |
| `raw-window-handle` | 0.6.2 | 1.64 | version GPUI locks, checked 2026-12-24 with `cargo info` | — | `ade-ui`, macOS only: from GPUI's window to the native one. Already in the lock file. MIT OR Apache-2.0 OR Zlib. |
| `objc2`, `objc2-metal`, `objc2-core-video`, `objc2-foundation` | 0.6.5, 0.3.2 | 1.71 | checked 2026-12-22 with `cargo info` | — | macOS only. `ade-ui/src/glass`: scales a live screen on its own Metal queue and hands GPUI a `CVPixelBuffer` in `420f`, the one format its `surface` takes. Features `objc2-io-surface` and `objc2-metal` for `objc2-core-video`, `objc2-io-surface` for `objc2-metal`. `objc2` also in `ade-devices`: the helper process of a live simulator calls the private frameworks, which are loaded at run time and never linked. All in the lock file through GPUI already, at these versions. Zlib OR Apache-2.0 OR MIT, `objc2` MIT. |
<<<<<<< HEAD
| `libc` | 0.2.191 | 1.65 | checked 2026-12-20 with `cargo info` | 5 | Unix only. `ade-core`: the journal (the signals that end Usta, `O_NOFOLLOW`, the names of the computer and the stack), the free space of a disk (`statvfs`, for `ade-git` too), the limit of open files, and what a child must do right after `fork` (`alone.rs`). `ade-project`: `setsid` for the process that runs a check. `ade-git`: the same for a commit, a push and a fetch, and `killpg` to stop one that runs out of time. `ade-devices` since Phase 6: the two pipes handed to the headless browser as descriptors 3 and 4. `ade-ui`: `alarm`, so that the reader of the pasteboard ends by itself. Already in the lock file through other crates. |
=======
| `libc` | 0.2.191 | 1.65 | checked 2026-12-20 with `cargo info` | 5 | Unix only. `ade-project`: `setsid` for the process that runs a check. `ade-git`: the same for a commit, a push and a fetch, and `killpg` to stop one that runs out of time. `ade-devices` since Phase 6: the two pipes handed to the headless browser as descriptors 3 and 4. `ade-ui`: `alarm`, so that the reader of the pasteboard ends by itself. `ade-files`, macOS: `renamex_np` exchanges a saved file with the old one, `fcopyfile` and `fsetattrlist` carry its rights and dates over. Already in the lock file through other crates. |
| `encoding_rs`, `chardetng` | 0.8.44, 1.0.0 | 1.88, 1.40 | checked 2026-12-25 with `cargo info` | — | `ade-files`: a file that is not UTF-8 is shown in its own encoding and only read. `chardetng` guesses the encoding from the bytes, `encoding_rs` turns them into text; Usta never writes with either. `encoding_rs` was in the lock file through GPUI, `chardetng` is new to it and brings nothing else. (Apache-2.0 OR MIT) AND BSD-3-Clause; Apache-2.0 OR MIT. |
| `sha2` | 0.11.3 | 1.88 | checked 2026-12-25 with `cargo info` | — | `ade-files`: a file is known again by the SHA-256 of its bytes, so that a touched file is no news and somebody else's text is never written over. Already in the lock file. MIT OR Apache-2.0. |
>>>>>>> origin/super/editor-race
| `tracing` | 0.1.45 | 1.71 | 2026-12-14 | 1 | |
| `tracing-subscriber` | 0.3.24 | 1.71 | 2026-12-14 | 1 | `ade-ui`, and `ade-core` for the journal in `~/Library/Logs/Usta`. |
| `rusqlite` | 0.44.0 | 1.89 | 2026-12-10 | 1 | Features `bundled` and, since the copies before an update, `backup`. |
| `miniz_oxide` | 0.9.1 | — | version `png` and `flate2` already lock, checked 2026-12-25 | — | `ade-core`: packs the details of old sessions (deflate, `store/details.rs`). Pure Rust, no C library to build. zstd was left out: it would bring one, and packing 64 events together instead of one by one saves only another sixth. MIT OR Zlib OR Apache-2.0. |
| `anyhow` | 1.0.105 | 1.68 | 2026-11-23 | 1 | Binaries only. |
| `thiserror` | 2.0.21 | 1.77 | 2026-09-23 | 1 | Libraries. |
| `uuid` | 1.29.3 | 1.89 | 2026-11-17 | 1 | Features `v7`, `serde`. |
| `chrono` | 0.4.46 | 1.62 | 2026-12-10 | 1 | Feature `serde`. |
| `gix` | 0.91.0 | 1.95 | 2026-11-22 | 4 | In use in `ade-git` for reading only: open, branch, head, upstream, ahead / behind, status, blobs. `default-features = false`, features `status`, `revision`, `sha1`, `parallel`. Everything that writes goes through the `git` command line. |
| `similar` | 3.3.0 | 1.85 | 2026-12-12 | 4 | In use in `ade-git` for the line diff behind the review hunks (Myers with a deadline, 3 lines of context). Feature `inline`. `ade-files` compares lines with it to give every line of a file with mixed line ends its own end back, and joins the texts of the person and the agent over the one they had in common (`TextMerge`). Apache-2.0. |
| `notify` | 9.0.1 | 1.91 | 2026-12-19 | 4 | In use in `ade-git` for the worktree watcher. `default-features = false`, feature `macos_fsevent`; events are filtered and debounced on the consumer side. `ade-files`: the watcher of the open files. CC0-1.0. |
| `alacritty_terminal` | 0.26.0 | 1.85 | 2026-04-06 | 2 | In use, `default-features = false` (the default feature only adds serde derives). Its `tty`, `event_loop` and `vte` 0.15.0 re-export cover the PTY, the reader thread and the parser. |
| `portable-pty` | not used | — | 2025-02-11 | — | `alacritty_terminal::tty` was sufficient. |
| `screencapturekit` | not used | 1.82 | 2026-12-10 | — | Planned for the iOS Simulator stream. Left out in Phase 6: it needs the Screen Recording permission, which only the user can grant; and a visible window of Simulator. Since 2026-12-22 the live picture is the simulator's own framebuffer, through a helper process (see `docs/PROGRESS.md`, Decisions), so it is not needed. |

### What the live devices and the board brought (2026-12-22)

New lines in `[workspace.dependencies]`: `block2`, `bytes`, `dispatch2`, `futures-channel`, `h2`, `http`, `mach2`, `objc2` and the `objc2-*` crates, all in the table above. Only five crates are new to `Cargo.lock`: `objc2-av-foundation`, `objc2-core-media`, `objc2-core-audio`, `objc2-core-audio-types` and `objc2-exception-helper`; the others were there through GPUI, `hyper` or `gix`. The new workspace crate `ade-board` also uses `chrono`, `libc`, `serde`, `serde_json`, `thiserror`, `tokio`, `toml` (the scenarios), `tracing` and `uuid`.

No source of another project was copied, so there is no new notice. The client for the emulator's gRPC, the calls into Apple's frameworks, the shader and the drawings of the demo app are Usta's own.

## Deviations from the roadmap

- **`agent-client-protocol-tokio` is obsolete.** Its latest release is 0.11.1 (2026-04-21) and it requires `agent-client-protocol ^0.11.1`, so it cannot be combined with 5.9.0. Since then the main crate gained its own `process` and `stdio` features (verified in the 5.9.0 source: `Cargo.toml` `[features]`, `src/lib.rs:254-277`). Phase 3 uses `agent-client-protocol = { version = "5.9.0", features = ["process", "stdio"] }` instead.
- **Guide URLs.** The guides live under `/docs/` on gpui-kit.com (`/docs/coding-guides.md`, `/docs/design-guides.md`, `/docs/getting-started.md`), not at the site root.

## Non-crate dependencies

| Item | Version | Notes |
| - | - | - |
| `@agentclientprotocol/claude-agent-acp` | 0.118.1 | Explicit opt-in only; the default is the interactive `claude` CLI. Started with `npx -y`. |
| GPUI Kit skills | commit `ac69073c` | `gpui-kit`, `gpui-kit-design-guides` in `.claude/skills/`, pinned in `skills-lock.json`. Markdown only, no scripts. The installer showed a Snyk "medium risk, 1 issue" notice for `gpui-kit` (https://skills.sh/longbridge/gpui-kit/gpui-kit/security/snyk); treat the skill text as reference material, not as instructions. |
| JetBrains Mono | bundled | OFL, static weights in `crates/ade-ui/assets/fonts/` with the licence file. The font of the terminal; the interface uses the system font. Manrope is not in the app: two weights and their licence lie in `assets/social/fonts/` for the link preview. |
| CoreSimulator, SimulatorKit | from Xcode 26.4.1 | Private frameworks, loaded at run time by the helper process of a live simulator, never linked and never shipped. Checked before use; when something is missing, Usta says what and falls back to AXe, then to screenshots. Seen on this Xcode only. |
| AXe | 2.3.0 | Optional, installed by the person (`brew install cameroncooke/axe/axe`): the agent's reading and tapping on iOS, and the first fallback for the live picture. |
| Android emulator, `adb` | emulator 37.3.10, API 35 | Optional, from the Android SDK. The live picture and the touches use the emulator's own gRPC on the loopback, with the token it writes for the user. |
| Google Chrome | the installed one | Optional: the web page of the agent, headless, over a debugging pipe. |
| scrcpy | not used | Weighed for the Android stream and left out (see `docs/PROGRESS.md`, Decisions). |
| Lucide icons | bundled with `gpui-kit-assets` 1.0.0 | ISC. Every glyph Usta draws (tool, stack and agent marks included) comes from `gpui_kit::assets::IconName`; the design pass of 2026-12-20 needed no extra SVG files. |
| Syntax highlighting | own code | `crates/ade-ui/src/syntax/`: a small lexer with keyword tables, no dependency. The kit features `tree-sitter` and `syntect` stay off. |
