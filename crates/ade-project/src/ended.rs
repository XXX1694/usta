const PORT_SIGNS: [&str; 5] = [
    "eaddrinuse",
    "address already in use",
    "is already in use",
    "is in use",
    "port is already allocated",
];
const PORT_FIELD: &str = "port:";
const PACKAGE_SIGNS: [&str; 6] = [
    "cannot find module",
    "cannot find package",
    "modulenotfounderror",
    "node_modules missing",
    "could not find gem",
    "run `npm install`",
];
const RUNNERS: [&str; 13] = [
    "npm", "npx", "pnpm", "yarn", "bun", "node", "deno", "cargo", "go", "python", "python3",
    "flutter", "docker",
];
const LONGEST_PORT: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    PortTaken(Option<u16>),
    NoPackages,
    NoTool(String),
    Unknown,
}

pub fn why_it_ended(printed: &str) -> Ended {
    for line in printed.lines().rev() {
        let said = line.to_lowercase();
        if speaks_of_a_port(&said) {
            return Ended::PortTaken(printed.lines().rev().find_map(named_port));
        }
        if PACKAGE_SIGNS.iter().any(|sign| said.contains(sign)) {
            return Ended::NoPackages;
        }
        if let Some(tool) = missing_command(line) {
            return match RUNNERS.contains(&tool) {
                true => Ended::NoTool(tool.to_owned()),
                false => Ended::NoPackages,
            };
        }
    }
    Ended::Unknown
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
            ("Segmentation fault", Ended::Unknown),
            ("", Ended::Unknown),
        ] {
            assert_eq!(why_it_ended(printed), cause, "{printed}");
        }
    }
}
