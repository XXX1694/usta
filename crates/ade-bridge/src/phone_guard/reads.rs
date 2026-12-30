use crate::shell_parts::parts;

const READS: [&str; 2] = ["devices", "get-state"];
const OF_THIS_MAC: [&str; 9] = [
    "connect",
    "disconnect",
    "help",
    "keygen",
    "kill-server",
    "mdns",
    "pair",
    "start-server",
    "version",
];
const READS_INSIDE: [&str; 2] = ["getprop", "pidof"];
const ENDS_FLAGS_OF_A_LOG: &str = "bvtTemrns";
const CHANGES_A_LOG: &str = "cfGP";
const CHANGES_A_LOG_AT_LENGTH: [&str; 4] = ["--clear", "--file", "--buffer-size", "--prune"];

pub(super) fn is_about_this_mac(act: &[String]) -> bool {
    let first = act.first().map_or("", String::as_str);
    OF_THIS_MAC.contains(&first)
}

pub(super) fn only_reads(act: &[String]) -> bool {
    let Some((first, args)) = act.split_first() else {
        return true;
    };
    match first.as_str() {
        "logcat" => !args.iter().any(|word| changes_the_log(word)),
        "shell" => only_reads_inside(args),
        other => READS.contains(&other),
    }
}

fn changes_the_log(word: &str) -> bool {
    if word.starts_with("--") {
        return CHANGES_A_LOG_AT_LENGTH
            .iter()
            .any(|flag| word.starts_with(flag));
    }
    let flags = word.strip_prefix('-').unwrap_or_default().chars();
    let mut flags = flags.take_while(|flag| !ENDS_FLAGS_OF_A_LOG.contains(*flag));
    flags.any(|flag| CHANGES_A_LOG.contains(flag))
}

fn only_reads_inside(args: &[String]) -> bool {
    let flags = args.iter().take_while(|word| word.starts_with('-')).count();
    let said = args[flags..].join(" ");
    let asked = parts(&said);
    let leads_elsewhere = said.contains(['>', '<', '`']) || said.contains("$(");
    let reads = |part: &Vec<String>| {
        let first = part.first();
        first.is_some_and(|first| READS_INSIDE.contains(&first.as_str()))
    };
    !leads_elsewhere && !asked.is_empty() && asked.iter().all(reads)
}
