use std::process::ExitCode;

use ade_core::journal;
use ade_core::veil::noted;
use ade_ui::Launch;

fn main() -> ExitCode {
    let outcome = Launch::from_args(std::env::args().skip(1)).and_then(ade_ui::run);
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("usta: {error:#}");
            journal::end(&format!(
                "Usta did not start: {}",
                noted(&format!("{error:#}"))
            ));
            ExitCode::FAILURE
        }
    }
}
