# Four crates of Usta

`crates/ade-bridge` is the bridge between Claude Code and Usta: Claude Code calls a small shell script (a hook), the script asks Usta over HTTP on this computer. Dependencies are already built, there is no network: `cargo test -p ade-bridge`.
