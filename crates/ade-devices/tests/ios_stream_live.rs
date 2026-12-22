#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(target_os = "macos")]
#[path = "support/eye.rs"]
mod eye;
#[cfg(target_os = "macos")]
#[path = "support/gestures.rs"]
mod gestures;
#[cfg(target_os = "macos")]
#[path = "support/simulated.rs"]
mod simulated;

const NAME: &str = "test a_real_simulator_is_shown_touched_turned_killed_and_shut_down";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [ade_devices::ios::SCREEN_FLAG, udid, port] => {
            if let Err(error) = ade_devices::ios::serve_screen(udid, port) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        #[cfg(target_os = "macos")]
        ["--hold", udid] => simulated::hold(udid),
        #[cfg(target_os = "macos")]
        words if words.contains(&"--ignored") || words.contains(&"--include-ignored") => {
            simulated::run();
            println!("{NAME} ... ok");
        }
        _ => println!(
            "{NAME} ... ignored, boots a real iPhone simulator for two minutes: \
             USTA_SIMULATOR=<udid> cargo test -p ade-devices --test ios_stream_live -- --ignored"
        ),
    }
}
