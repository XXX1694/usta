use super::act::Act;
use super::call::Call;
use super::step::Found;

const SQL: [&str; 4] = ["psql", "mysql", "mariadb", "sqlite3"];
const SCRIPTS: [&str; 2] = ["mongosh", "mongo"];
const REDIS: &str = "redis-cli";
const DELETES: [&str; 3] = ["drop", "delete", "truncate"];
const CHANGES: [&str; 4] = ["update", "insert", "upsert", "merge"];
const SHAPES: [&str; 6] = ["alter", "create", "reindex", "grant", "revoke", "vacuum"];
const READS: [&str; 7] = [
    "select", "show", "explain", "describe", "pragma", "tables", "schema",
];
const FROM_A_FILE: [&str; 6] = ["read", "i", "ir", "source", "import", "restore"];
const FILES: [&str; 2] = ["--file", "--init-command"];
const SCRIPT_DELETES: [&str; 4] = ["drop", "delete", "remove", "truncate"];
const SCRIPT_CHANGES: [&str; 7] = [
    "update", "insert", "replace", "rename", "write", "save", "modify",
];
const SCRIPT_READS: [&str; 5] = ["find", "count", "show", "stats", "distinct"];
const KEY_DELETES: [&str; 9] = [
    "del", "unlink", "flushall", "flushdb", "getdel", "hdel", "expire", "ltrim", "spop",
];
const KEY_READS: [&str; 14] = [
    "get", "mget", "hget", "hgetall", "keys", "scan", "ttl", "type", "info", "ping", "exists",
    "llen", "lrange", "dbsize",
];

pub(super) fn act(call: Call<'_>, reads_a_file: bool) -> Option<Found> {
    let program = call.program;
    Some(match program {
        "dropdb" => Found::Does(Act::DeleteData),
        "createdb" => Found::Does(Act::ChangeDatabase),
        REDIS => keys(call),
        _ if SQL.contains(&program) => sql(call, reads_a_file),
        _ if SCRIPTS.contains(&program) => script(call, reads_a_file),
        _ => return None,
    })
}

fn sql(call: Call<'_>, reads_a_file: bool) -> Found {
    let asked = call.all.join(" ").to_lowercase();
    let words = asked.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'));
    let words: Vec<&str> = words.collect();
    let says = |wanted: &[&str]| words.iter().any(|word| wanted.contains(word));
    let is_unread = reads_a_file
        || call.has(&FILES)
        || call.program != "sqlite3" && call.has_letter('f')
        || says(&FROM_A_FILE);
    let replaces = words.windows(2).any(|pair| pair == ["replace", "into"]);
    if says(&DELETES) {
        Found::Does(Act::DeleteData)
    } else if says(&CHANGES) || replaces {
        Found::Does(Act::ChangeData)
    } else if says(&SHAPES) {
        Found::Does(Act::ChangeDatabase)
    } else if is_unread || !(says(&READS) || asked.contains("\\d") || asked.contains("\\l")) {
        Found::Doubts(Act::AskDatabase)
    } else {
        Found::Does(Act::AskDatabase)
    }
}

fn script(call: Call<'_>, reads_a_file: bool) -> Found {
    let asked = call.all.join(" ").to_lowercase();
    let says = |wanted: &[&str]| wanted.iter().any(|word| asked.contains(word));
    let is_unread = reads_a_file || asked.contains("load(") || asked.contains(".js");
    if says(&SCRIPT_DELETES) {
        Found::Does(Act::DeleteData)
    } else if says(&SCRIPT_CHANGES) {
        Found::Does(Act::ChangeData)
    } else if says(&["create"]) {
        Found::Does(Act::ChangeDatabase)
    } else if is_unread || !says(&SCRIPT_READS) {
        Found::Doubts(Act::AskDatabase)
    } else {
        Found::Does(Act::AskDatabase)
    }
}

fn keys(call: Call<'_>) -> Found {
    let words = call.without_values_of(&["-h", "-p", "-a", "-n", "-u", "--user", "--pass"]);
    let first = words.first().map(|word| word.to_lowercase());
    match first.as_deref() {
        Some(word) if KEY_DELETES.contains(&word) => Found::Does(Act::DeleteData),
        Some(word) if KEY_READS.contains(&word) => Found::Does(Act::AskDatabase),
        Some("eval" | "evalsha" | "fcall") | None => Found::Doubts(Act::AskDatabase),
        Some(_) => Found::Does(Act::ChangeData),
    }
}
