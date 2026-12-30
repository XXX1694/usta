use crate::signing::{Signing, why_not_signed};

const PORT_SIGNS: [&str; 5] = [
    "eaddrinuse",
    "address already in use",
    "is already in use",
    "is in use",
    "port is already allocated",
];
const PORT_FIELD: &str = "port:";
const MISSING_PACKAGE: [&str; 2] = ["cannot find module", "cannot find package"];
const PACKAGE_SIGNS: [&str; 4] = [
    "modulenotfounderror",
    "node_modules missing",
    "could not find gem",
    "run `npm install`",
];
const RUNNERS: [&str; 27] = [
    "npm", "npx", "pnpm", "yarn", "bun", "node", "deno", "cargo", "go", "python", "python3",
    "flutter", "docker", "php", "composer", "uv", "poetry", "ruby", "bundle", "java", "gradle",
    "mvn", "make", "dotnet", "mix", "swift", "just",
];
const FROM_PACKAGES: [&str; 26] = [
    "vite",
    "next",
    "nuxt",
    "nuxi",
    "astro",
    "react-scripts",
    "webpack",
    "ng",
    "vue-cli-service",
    "tsx",
    "ts-node",
    "nodemon",
    "concurrently",
    "turbo",
    "expo",
    "remix",
    "svelte-kit",
    "parcel",
    "rollup",
    "esbuild",
    "tsc",
    "gatsby",
    "storybook",
    "cross-env",
    "wrangler",
    "eleventy",
];
const OF_THE_SHELL: [&str; 6] = [
    ".zshrc:",
    ".zprofile:",
    ".zshenv:",
    ".bashrc:",
    ".bash_profile:",
    ".profile:",
];
const LONGEST_PORT: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    PortTaken(Option<u16>),
    NoPackages,
    NoTool(String),
    NotFound(String),
    NotSigned(Signing),
    Unknown,
}

pub fn why_it_ended(printed: &str) -> Ended {
    if let Some(why) = why_not_signed(printed) {
        return Ended::NotSigned(why);
    }
    let lines = printed.lines().rev().filter(|line| !is_of_the_shell(line));
    for line in lines {
        let said = line.to_lowercase();
        if speaks_of_a_port(&said) {
            return Ended::PortTaken(printed.lines().rev().find_map(named_port));
        }
        if PACKAGE_SIGNS.iter().any(|sign| said.contains(sign)) {
            return Ended::NoPackages;
        }
        if MISSING_PACKAGE.iter().any(|sign| said.contains(sign)) {
            return match names_a_file(line) {
                true => Ended::Unknown,
                false => Ended::NoPackages,
            };
        }
        if let Some(tool) = missing_command(line) {
            return if FROM_PACKAGES.contains(&tool) {
                Ended::NoPackages
            } else if RUNNERS.contains(&tool) {
                Ended::NoTool(tool.to_owned())
            } else {
                Ended::NotFound(tool.to_owned())
            };
        }
    }
    Ended::Unknown
}

fn is_of_the_shell(line: &str) -> bool {
    let place = line.split_whitespace().next().unwrap_or_default();
    OF_THE_SHELL.iter().any(|file| place.contains(file))
}

fn names_a_file(line: &str) -> bool {
    let quoted = line.split(['\'', '"']).nth(1).unwrap_or_default();
    quoted.starts_with(['.', '/'])
}

fn missing_command(line: &str) -> Option<&str> {
    let tool = match line.split_once("command not found") {
        Some((before, after)) if after.trim_start_matches(':').trim().is_empty() => before
            .trim_end_matches([':', ' '])
            .rsplit([':', ' '])
            .next(),
        Some((_, after)) => after
            .trim_start_matches([':', ' '])
            .split_whitespace()
            .next(),
        None => None,
    }?;
    let is_name = !tool.is_empty()
        && tool
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.'));
    is_name.then_some(tool)
}

fn speaks_of_a_port(said: &str) -> bool {
    PORT_SIGNS.iter().any(|sign| said.contains(sign))
}

fn named_port(line: &str) -> Option<u16> {
    let said = line.to_lowercase();
    let names_it = said.trim_start().starts_with(PORT_FIELD) || speaks_of_a_port(&said);
    port_in(line).filter(|_| names_it)
}

fn port_in(line: &str) -> Option<u16> {
    line.split(|letter: char| !letter.is_ascii_digit())
        .filter(|digits| (2..=LONGEST_PORT).contains(&digits.len()))
        .filter_map(|digits| digits.parse().ok())
        .next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_words_of_a_server_lead_to_their_cause() {
        for (printed, cause) in [
            (
                "> dev\n> vite\n\nError: Port 5173 is already in use\n    at Server",
                Ended::PortTaken(Some(5173)),
            ),
            (
                "Error: listen EADDRINUSE: address already in use :::3000",
                Ended::PortTaken(Some(3000)),
            ),
            (
                "Error: listen EADDRINUSE: address already in use 127.0.0.1:5173\n    at node:net:2282:7 {\n  code: 'EADDRINUSE',\n  errno: -48,\n  port: 5173\n}\n\nNode.js v25.6.1",
                Ended::PortTaken(Some(5173)),
            ),
            (
                "  code: 'EADDRINUSE',\n  errno: -48,\n  port: 5173\n}",
                Ended::PortTaken(Some(5173)),
            ),
            (
                "  code: 'EADDRINUSE',\n  errno: -48",
                Ended::PortTaken(None),
            ),
            (
                "> shop@ dev\n> vite\n\nsh: vite: command not found",
                Ended::NoPackages,
            ),
            (
                "Error: Cannot find module 'express'\nRequire stack:",
                Ended::NoPackages,
            ),
            (
                "zsh:1: command not found: npm",
                Ended::NoTool("npm".to_owned()),
            ),
            (
                "bash: flutter: command not found",
                Ended::NoTool("flutter".to_owned()),
            ),
            (
                "Error: Cannot find module './cart'\nRequire stack:\n- /work/shop/server.js",
                Ended::Unknown,
            ),
            (
                "Error: Cannot find module '/work/shop/server.js'\n    at node:internal",
                Ended::Unknown,
            ),
            (
                "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'express' imported from /work/shop/app.js",
                Ended::NoPackages,
            ),
            (
                "zsh:1: command not found: php",
                Ended::NoTool("php".to_owned()),
            ),
            ("sh: uv: command not found", Ended::NoTool("uv".to_owned())),
            (
                "sh: our-server: command not found",
                Ended::NotFound("our-server".to_owned()),
            ),
            (
                "/Users/dev/.zshrc:12: command not found: rbenv\n\n> dev\n> node server.js\n\nboom",
                Ended::Unknown,
            ),
            (
                "/Users/dev/.bash_profile: line 3: nvm: command not found",
                Ended::Unknown,
            ),
            ("Segmentation fault", Ended::Unknown),
            ("", Ended::Unknown),
        ] {
            assert_eq!(why_it_ended(printed), cause, "{printed}");
        }
    }
}
