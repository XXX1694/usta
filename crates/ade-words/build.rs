mod generate;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs, io};

const WORDS: &str = "words";
const KAZAKH: &str = "words/kk";
const WRITTEN: &str = "words.rs";

fn main() -> ExitCode {
    println!("cargo::rerun-if-changed={WORDS}");
    println!("cargo::rerun-if-changed=generate");
    let files = read(Path::new(WORDS)).and_then(|all| Ok((all, read(Path::new(KAZAKH))?)));
    let written = match files {
        Ok((files, kazakh)) => generate::generated(&files, &kazakh),
        Err(error) => Err(vec![format!("{WORDS}: {error}")]),
    };
    let saved = written.and_then(|text| save(&text).map_err(|error| vec![error.to_string()]));
    let Err(mistakes) = saved else {
        return ExitCode::SUCCESS;
    };
    for mistake in mistakes {
        println!("cargo::error={mistake}");
    }
    ExitCode::FAILURE
}

fn read(folder: &Path) -> io::Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|kind| kind == "toml") {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            files.push((name.into_owned(), fs::read_to_string(&path)?));
        }
    }
    files.sort();
    Ok(files)
}

fn save(text: &str) -> io::Result<()> {
    let folder = env::var_os("OUT_DIR").map(PathBuf::from);
    let folder = folder.ok_or_else(|| io::Error::other("cargo gave no OUT_DIR"))?;
    fs::write(folder.join(WRITTEN), text)
}
