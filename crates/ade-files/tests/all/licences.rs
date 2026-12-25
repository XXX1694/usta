use std::process::Command;

use serde_json::Value;

const ALLOWED: [&str; 15] = [
    "0BSD",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "BSL-1.0",
    "CC0-1.0",
    "ISC",
    "MIT",
    "MIT-0",
    "MPL-2.0",
    "NCSA",
    "Unicode-3.0",
    "Unlicense",
    "Zlib",
];

fn parts<'a>(terms: &'a str, by: &str) -> Vec<&'a str> {
    let (mut parts, mut deep, mut start) = (Vec::new(), 0_usize, 0);
    for (at, letter) in terms.char_indices() {
        match letter {
            '(' => deep += 1,
            ')' => deep -= 1,
            _ if deep == 0 && at >= start && terms[at..].starts_with(by) => {
                parts.push(&terms[start..at]);
                start = at + by.len();
            }
            _ => {}
        }
    }
    parts.push(&terms[start..]);
    parts
}

fn may_be_used(terms: &str) -> bool {
    let terms = terms.trim();
    for (by, is_enough) in [(" OR ", true), ("/", true), (" AND ", false)] {
        let parts = parts(terms, by);
        if parts.len() > 1 {
            let mut parts = parts.into_iter();
            return match is_enough {
                true => parts.any(may_be_used),
                false => parts.all(may_be_used),
            };
        }
    }
    let inside = terms.strip_prefix('(').and_then(|it| it.strip_suffix(')'));
    inside.map_or_else(|| ALLOWED.contains(&terms), may_be_used)
}

fn said(program: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let said = Command::new(program).args(args).output().unwrap();
    match said.status.success() {
        true => Ok(said.stdout),
        false => Err(String::from_utf8_lossy(&said.stderr).into_owned()),
    }
}

fn metadata(host: &str) -> Value {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
    let asked = [
        "metadata",
        "--locked",
        "--format-version=1",
        "--features=ade-ui/code",
        "--filter-platform",
        host,
        "--manifest-path",
        root,
        "--offline",
    ];
    let downloads = &asked[..asked.len() - 1];
    let told = said(env!("CARGO"), &asked).or_else(|_| said(env!("CARGO"), downloads));
    serde_json::from_slice(&told.unwrap()).unwrap()
}

#[test]
fn terms_are_read_with_their_brackets_and_choices() {
    for (terms, is_fine) in [
        ("MIT OR Apache-2.0", true),
        ("MIT/Apache-2.0", true),
        ("(MIT OR Apache-2.0) AND Unicode-3.0", true),
        ("Apache-2.0 OR GPL-2.0-only", true),
        ("GPL-3.0-only", false),
        ("MIT AND GPL-3.0-or-later", false),
        ("AGPL-3.0", false),
        ("", false),
    ] {
        assert_eq!(may_be_used(terms), is_fine, "{terms}");
    }
}

#[test]
fn every_crate_of_the_build_has_terms_that_let_us_ship_it() {
    let told = String::from_utf8(said("rustc", &["-vV"]).unwrap()).unwrap();
    let host = told.lines().find_map(|line| line.strip_prefix("host: "));
    let metadata = metadata(host.unwrap());
    let packages = metadata["packages"].as_array().unwrap();
    assert!(packages.len() > 100);
    let refused = packages.iter().filter_map(|package| {
        let terms = package["license"].as_str().unwrap_or_default();
        (!may_be_used(terms)).then(|| format!("{}: {terms:?}", package["name"]))
    });
    let refused: Vec<String> = refused.collect();
    assert!(refused.is_empty(), "{refused:#?}");
}
