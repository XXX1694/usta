#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "live/cost.rs"]
mod cost;
#[path = "live/page.rs"]
mod page;
#[path = "live/phones.rs"]
mod phones;
#[path = "live/quit.rs"]
mod quit;
#[path = "live/run.rs"]
mod run;
#[path = "live/settings.rs"]
mod settings;

use std::path::PathBuf;

const RUN: &str = "one_scenario_on_a_page_a_simulator_and_an_emulator";
const COST: &str = "what_one_more_device_costs";
const SETTINGS: &str = "phones_are_turned_and_speak_another_language";
const QUIT: &str = "quitting_in_the_middle_of_a_run_gives_the_phones_back";
const PAGES: usize = 8;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let [ade_devices::ios::SCREEN_FLAG, udid, port] = words.as_slice() {
        if let Err(error) = ade_devices::ios::serve_screen(udid, port) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }
    if !words.contains(&"--ignored") && !words.contains(&"--include-ignored") {
        for name in [RUN, COST, SETTINGS, QUIT] {
            println!(
                "test {name} ... ignored, uses real devices: USTA_SIMULATOR=<udid> \
                 USTA_AVD=<name> USTA_REPORTS=<folder> cargo test -p ade-mcp --test board_live \
                 -- --ignored {name}"
            );
        }
        return;
    }
    let given = |name: &str| std::env::var(name).ok();
    let (udid, avd) = (given("USTA_SIMULATOR"), given("USTA_AVD"));
    let wants = |name: &str| words.contains(&name);
    let everything = ![RUN, COST, SETTINGS, QUIT].into_iter().any(wants);
    let home = std::env::var_os("USTA_REPORTS").map_or_else(std::env::temp_dir, PathBuf::from);
    if everything || wants(RUN) {
        run::real_things(udid.as_deref(), avd.as_deref(), &home);
        println!("test {RUN} ... ok");
    }
    if everything || wants(COST) {
        cost::one_more(udid.as_deref(), avd.as_deref(), PAGES);
        println!("test {COST} ... ok");
    }
    if (everything || wants(SETTINGS))
        && let (Some(udid), Some(avd)) = (&udid, &avd)
    {
        settings::turned_and_translated(udid, avd, &home);
        println!("test {SETTINGS} ... ok");
    }
    if (everything || wants(QUIT))
        && let (Some(udid), Some(avd)) = (&udid, &avd)
    {
        quit::in_the_middle_of_a_run(udid, avd, &home);
        println!("test {QUIT} ... ok");
    }
}
