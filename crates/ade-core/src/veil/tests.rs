use super::*;

const NEVER_HANDED_OVER: [&str; 2] = ["message text", "panic free text"];
const NOT_IN_A_REPORT: [&str; 7] = [
    "git exists",
    "git args",
    "git worktree",
    "git switch",
    "git files",
    "git config line",
    "project name",
];

struct Secret {
    kind: &'static str,
    text: &'static str,
    marks: &'static [&'static str],
}

const fn secret(kind: &'static str, text: &'static str, marks: &'static [&'static str]) -> Secret {
    Secret { kind, text, marks }
}

const EVERY: [Secret; 69] = [
    secret(
        "anthropic",
        "bad key sk-ant-api03-Zz12345678901234567890 x",
        &["Zz123"],
    ),
    secret(
        "anthropic wrapped",
        "bad key sk-ant-api03-Zz1234567890\n12345ZZTAIL6789 x",
        &["Zz123", "ZZTAIL"],
    ),
    secret("openai", "sk-proj-Ab12345678901234567890", &["Ab123"]),
    secret("github", "ghp_Ab12 github_pat_11AB_x", &["Ab12", "11AB"]),
    secret("gitlab glpat", "glpat-Ab12", &["Ab12"]),
    secret(
        "gitlab short kinds",
        "gldt-Ab12cd34ef glrt-Ab12cd34ef",
        &["Ab12cd34ef"],
    ),
    secret("aws id", "AKIAIOSFODNN7EXAMPLE", &["IOSFOD"]),
    secret(
        "aws secret",
        "aws_secret_access_key = wJalrXUtnFEMI7MDENGbPxRfiCYEXAMPLEKEYabc",
        &["wJalr"],
    ),
    secret(
        "aws secret with /",
        "aws_secret_access_key=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        &["wJalr"],
    ),
    secret(
        "google",
        "AIzaSyA-12345678901234567890123456789012",
        &["SyA-"],
    ),
    secret(
        "google oauth",
        "ya29.a0Ab12cd34ef56gh78ij GOCSPX-abcdefghijklmnopqrst",
        &["a0Ab", "abcdefghijkl"],
    ),
    secret(
        "slack",
        "xoxb-1-2-Ab xoxa-2-Abcd xapp-1-Abcd",
        &["-2-Ab", "xapp-1-Abcd"],
    ),
    secret(
        "slack hook",
        "https://hooks.slack.com/services/T0/B0/Ab12",
        &["Ab12"],
    ),
    secret(
        "stripe",
        "sk_live_Ab12345678901234567890 rk_live_Ab1234567",
        &["Ab123456789"],
    ),
    secret("stripe short", "sk_live_abcd12345", &["abcd12345"]),
    secret("npm", "npm_Ab12", &["Ab12"]),
    secret("pypi", "pypi-AgEIcHlwaS5vcmcCJDEyMzQ1Njc4", &["AgEI"]),
    secret(
        "jwt",
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.c2lnbmF0dXJl",
        &["eyJz"],
    ),
    secret(
        "base64 with =",
        "key material Qm9iYnlUYWJsZXNFYXRzTGltZTQyMzQ1Njc4OTBh==",
        &["Qm9i"],
    ),
    secret(
        "letters-only key",
        "key AbCdEfGhIjKlMnOpQrStUvWxYz",
        &["AbCdEf"],
    ),
    secret(
        "pem lines",
        "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSj\nShortTail==\n-----END PRIVATE KEY-----",
        &["MIIE", "ShortTail"],
    ),
    secret(
        "pem in one line",
        "pem -----BEGIN RSA PRIVATE KEY----- MIIEowIBAAKCAQEA1234567890== ShortTail== -----END",
        &["MIIE", "ShortTail"],
    ),
    secret(
        "url password",
        "postgres://anna:hunter2@db.corp.io:5432/shop",
        &["hunter2", "anna", "corp"],
    ),
    secret(
        "url password with , and ;",
        "postgres://anna:hun,TER2,x@db.corp.io/shop",
        &["TER2"],
    ),
    secret(
        "url password with <",
        "redis://:pa<SSW)ord@cache.corp.io:6379",
        &["SSW"],
    ),
    secret(
        "url password on localhost",
        "postgres://anna:hunter2@localhost/shop",
        &["hunter2", "anna"],
    ),
    secret(
        "connection string ;",
        "Server=db;User Id=sa;Pwd=hunter2;Password=hunter3",
        &["hunter2", "hunter3"],
    ),
    secret(
        "dsn",
        "host=db.corp.io user=anna password=hunter2 dbname=shop",
        &["hunter2", "corp", "anna"],
    ),
    secret("bearer", "Authorization: Bearer hunter2", &["hunter2"]),
    secret("bearer glued", "Authorization:Bearer hunter2", &["hunter2"]),
    secret(
        "basic",
        "Authorization: Basic YW5uYTpodW50ZXIy",
        &["YW5uYT"],
    ),
    secret(
        "basic long =",
        "Authorization: Basic YW5uYTpodW50ZXIyaHVudGVyMg==",
        &["YW5uYT"],
    ),
    secret(
        "cookie",
        "Cookie: session=hunter2abc; theme=dark",
        &["hunter2abc"],
    ),
    secret(
        "set-cookie",
        "Set-Cookie: sid=hunter2abc; HttpOnly",
        &["hunter2abc"],
    ),
    secret(
        "password quoted",
        "password: \"hunter2\" was refused",
        &["hunter2"],
    ),
    secret("password json", "{\"password\":\"hunter2\"}", &["hunter2"]),
    secret("password spaced =", "password = hunter2", &["hunter2"]),
    secret("password in words", "wrong password hunter2", &["hunter2"]),
    secret(
        "password in quotes, words",
        "wrong password 'hunter2'",
        &["hunter2"],
    ),
    secret("pass phrase", "password: my dog Hunter", &["dog Hunter"]),
    secret("env upper", "DB_PASS=hunter2", &["hunter2"]),
    secret("env upper phrase", "DB_PASS=my dog Hunter", &["Hunter"]),
    secret("env quoted", "DB_PASS=\"my dog Hunter\"", &["Hunter"]),
    secret("env lower", "db_pass=hunter2", &["hunter2"]),
    secret(
        "env dotenv error",
        "Error parsing line: 'DB_PASS hunter2', error at line index: 8",
        &["hunter2"],
    ),
    secret("mail", "for anna@corp.io", &["anna"]),
    secret("mail escaped", "for anna%40corp.io", &["anna"]),
    secret(
        "path brackets",
        "opening /Users/anna/Проект (тайный)/лавка: denied",
        &["anna", "тайный", "лавка"],
    ),
    secret(
        "path comma",
        "opening /Users/anna/Shop, Secret/x: denied",
        &["Secret"],
    ),
    secret(
        "path after colon",
        "error:/Users/anna/My Secret Shop/x",
        &["anna", "Secret"],
    ),
    secret(
        "file url",
        "file:///Users/anna/My Secret Shop/x",
        &["anna", "Secret"],
    ),
    secret(
        "path in <>",
        "at </Users/anna/My Secret Shop>",
        &["anna", "Secret"],
    ),
    secret(
        "path two",
        "copy /Users/anna/My Shop to /Volumes/Secret Disk/a b",
        &["Shop", "Secret"],
    ),
    secret(
        "path cyrillic",
        "нет папки /Users/anna/Тайный проект/а б",
        &["anna", "Тайный", "проект"],
    ),
    secret(
        "project name",
        "project Payroll was not stored",
        &["Payroll"],
    ),
    secret(
        "git exists",
        "there is already a branch named payroll-anna",
        &["payroll"],
    ),
    secret(
        "git args",
        "git branch --no-track payroll-anna 3f2a failed: fatal: a branch named 'payroll-anna' already exists",
        &["payroll"],
    ),
    secret(
        "git worktree",
        "git worktree add --quiet /Users/anna/w payroll-anna failed: fatal: 'payroll-anna' is already used by worktree at '/Users/anna/w'",
        &["payroll", "/Users/anna"],
    ),
    secret(
        "git switch",
        "git switch --quiet payroll-anna failed: error: Your local changes to the following files would be overwritten by checkout:\n\tsecret_client.rs",
        &["payroll", "secret_client"],
    ),
    secret(
        "git files",
        "these files have changes nobody committed: secret_client.rs, salaries.csv",
        &["secret_client", "salaries"],
    ),
    secret("git config line", "On branch payroll-anna", &["payroll"]),
    secret(
        "toml error",
        "TOML parse error at line 1, column 9\n  |\n1 | token = hunter2",
        &["hunter2"],
    ),
    secret(
        "serde",
        "invalid type: string \"hunter2 word\", expected u32 at line 1 column 9",
        &["hunter2"],
    ),
    secret(
        "serde short",
        "invalid value: string \"hunter2\", expected u32",
        &["hunter2"],
    ),
    secret("sqlite", "UNIQUE constraint failed: projects.root", &[]),
    secret(
        "message text",
        "send: please fire Anna on Monday",
        &["Anna"],
    ),
    secret(
        "panic left/right",
        "assertion `left == right` failed\n  left: \"hunter2\"\n right: 1",
        &["hunter2"],
    ),
    secret(
        "panic Err",
        "called `Result::unwrap()` on an `Err` value: Os { code: 2, message: \"/Users/anna/x\" }",
        &["anna"],
    ),
    secret(
        "panic free text",
        "no session for Fire Anna on Monday",
        &["Anna"],
    ),
];

#[test]
fn no_secret_of_the_security_review_reaches_the_journal() {
    for Secret { kind, text, marks } in &EVERY {
        let told = noted(text);
        let leaks = marks.iter().filter(|mark| told.contains(**mark));
        let is_known = NEVER_HANDED_OVER.contains(kind);
        assert_eq!(leaks.count() > 0, is_known, "{kind}: {told}");
    }
}

#[test]
fn no_secret_of_the_security_review_reaches_a_panic() {
    for Secret { kind, text, marks } in &EVERY {
        let told = panicked(text).unwrap_or_default();
        assert!(
            marks.iter().all(|mark| !told.contains(mark)),
            "{kind}: {told}"
        );
    }
}

#[test]
fn no_secret_of_the_security_review_reaches_a_report() {
    let every = EVERY
        .iter()
        .filter(|it| !NEVER_HANDED_OVER.contains(&it.kind) && !NOT_IN_A_REPORT.contains(&it.kind));
    for Secret { kind, text, marks } in every {
        let told = scrubbed_lines(text).join("\n");
        assert!(
            marks.iter().all(|mark| !told.contains(mark)),
            "{kind}: {told}"
        );
    }
}

#[test]
fn ordinary_words_stay_in_a_report() {
    for said in [
        "API Error: 529 Overloaded · /compact or /clear, 3/4 done",
        "it's the shell's fault",
        "OAuth token has expired. Please run /login",
        "request req_011CVabcdefghijkl1234567",
        "model claude-opus-5-6-20260101 not found",
        "see @types and code.claude.com",
        "ERR_TLS_CERT_ALTNAME_INVALID",
        "disk I/O error (code 10)",
        "Invalid API key · Fix external API key",
        "Basic auth is off",
    ] {
        assert_eq!(scrubbed(said), said);
    }
}

#[test]
fn a_report_says_what_was_hidden() {
    for (said, clean) in [
        ("signed in as anna@macbook", "signed in as <email>"),
        (
            "ERROR: Permission to co/shop.git denied to anna-b.",
            "ERROR: Permission to <path> denied to <name>",
        ),
        ("Authorization: Bearer abc123", "Authorization: <key>"),
        ("token xoxb-1234567890-abcdefghij.", "token <key>"),
        ("SHOP_NAME=anna in the way", "SHOP_NAME=<key>"),
        ("the db_password: hunter2", "the db_password: <key>"),
        ("in ~/work/shop now", "in <path>"),
        (
            "cannot open '/Users/anna/Anna's Shop/.env' for x",
            "cannot open '<path>' for x",
        ),
        ("(src/main.rs:3)", "(<path>:3)"),
        (
            "https://github.com/owner/repo.git",
            "https://github.com/<path>",
        ),
        (
            "https://token@github.com/owner/repo",
            "https://github.com/<path>",
        ),
        ("https://git.corp.internal:8443/a", "https://<host>/<path>"),
        ("ssh://git@github.com/owner/repo", "ssh://github.com/<path>"),
        ("https://notgithub.com/a", "https://<host>/<path>"),
        ("http://localhost:5173", "http://localhost:5173"),
        (
            "see https://support.claude.com/en/articles/1?x=2",
            "see https://support.claude.com/en/articles/1",
        ),
    ] {
        assert_eq!(scrubbed(said), clean);
    }
}

#[test]
fn a_folder_with_a_dot_and_a_space_does_not_open_a_path_again() {
    for (said, clean) in [
        (
            "cannot read /Users/anna/My.App Payroll: denied",
            "cannot read <path>",
        ),
        (
            "cannot read /Users/anna/node.js Secret Shop/usta.db",
            "cannot read <path>",
        ),
    ] {
        assert_eq!(noted(said), clean);
        assert_eq!(scrubbed(said), clean);
    }
}

#[test]
fn a_line_without_an_end_is_cut_before_it_is_cleaned() {
    let endless = "x=y&".repeat(500_000);
    let began = std::time::Instant::now();
    assert_eq!(noted(&endless).chars().count(), 241);
    let told = scrubbed(&endless);
    assert!(told.len() < 5_000 && told.ends_with('…'));
    assert!(began.elapsed() < std::time::Duration::from_secs(5));
    assert!(
        scrubbed(&"я".repeat(9_000))
            .chars()
            .all(|it| "я…".contains(it))
    );
}

#[test]
fn a_line_of_the_journal_keeps_what_happened() {
    for (said, clean) in [
        (
            "No such file or directory (os error 2)",
            "No such file or directory (os error 2)",
        ),
        ("sqlite: disk I/O error", "sqlite: disk I/O error"),
        (
            "UNIQUE constraint failed: projects.root",
            "UNIQUE constraint failed: projects.root",
        ),
        (
            "Os { code: 2, kind: NotFound, message: \"No such file\" }",
            "Os { code: 2, kind: NotFound, message: \"…\" }",
        ),
        (
            "opening /Users/anna/My Secret Shop/usta.db: denied",
            "opening <path>",
        ),
        (
            "git worktree add --quiet x payroll failed: fatal",
            "git worktree …",
        ),
        (
            "there is already a branch named payroll",
            "there is already a branch …",
        ),
        ("expected `,` or `}` at line 3", "expected `…` at line 3"),
        ("it's the agents' turn", "it's the agents' turn"),
        ("first\nlet total = 42;\nlet b = 1;", "first (2 more lines)"),
        ("red \u{1b}[31mwords\u{7}", "red  [31mwords "),
        (
            "the server said {\"text\":\"my words\"}",
            "the server said ",
        ),
    ] {
        assert_eq!(noted(said), clean);
    }
    assert_eq!(noted(&"я ".repeat(400)).chars().count(), 241);
}

#[test]
fn a_panic_keeps_only_the_words_of_rust() {
    for (said, clean) in [
        (
            "index out of bounds: the len is 1 but the index is 7",
            Some("index out of bounds: the len is 1 but the index is 7"),
        ),
        (
            "called `Option::unwrap()` on a `None` value",
            Some("called `Option::unwrap()` on a `None` value"),
        ),
        (
            "called `Result::unwrap()` on an `Err` value: Os { code: 2 }",
            Some("called `Result::unwrap()` on an `Err` value: …"),
        ),
        (
            "byte index 3 is not a char boundary; it is inside 'я' (bytes 2..4) of `моё`",
            Some("byte index 3 is not a char boundary; …"),
        ),
        (
            "attempt to subtract with overflow",
            Some("attempt to subtract with overflow"),
        ),
        ("no session for Fire Anna on Monday", None),
        ("the total of Anna", None),
        ("", None),
    ] {
        assert_eq!(panicked(said).as_deref(), clean, "{said}");
    }
}

#[test]
fn ordinary_paths_and_words_stay_in_the_search() {
    for text in [
        "crates/ade-ui/tests/all/two_sessions_2024.rs",
        "https://example.com/blog/how-to-fix-the-2024-problem",
        "Sources/HarborApp/SignInView/BiometricUnlock/Body",
        "docs/2026-12-25-release-notes.md",
        "пароля нет, ключевой вопрос решён",
        "кодовое слово дня",
    ] {
        assert_eq!(without_keys(text), text);
    }
}

#[test]
fn words_for_others_keep_everything_but_keys_and_homes() {
    let own = Some("/data/anna");
    for (text, told) in [
        (
            "Open /Users/anna/work/app and press run",
            "Open ~/work/app and press run",
        ),
        ("cd /home/anna, then wait", "cd ~, then wait"),
        ("(/data/anna/app)", "(~/app)"),
        ("/data/annabel/app", "/data/annabel/app"),
        ("file:///Users/anna/a.md", "file://~/a.md"),
        ("https://harbor.app/home/new", "https://harbor.app/home/new"),
        ("see src/home/mod.rs", "see src/home/mod.rs"),
        ("/Users/ and /usr/bin/", "/Users/ and /usr/bin/"),
    ] {
        assert_eq!(handed::without_homes(text, own), told);
    }
    let told =
        for_others("It says sk-ant-api03-abcdefghijklmnopqrstuvwxyz012345 in\n/Users/anna/x");
    assert_eq!(told, "It says ••• in\n~/x");
}

#[test]
fn the_own_home_is_taken_out_wherever_it_stands() {
    let own = Some("/Users/anna");
    for (text, told) in [
        ("cc -I/Users/anna/inc", "cc -I~/inc"),
        (r"said \n/Users/anna/a", r"said \n~/a"),
        ("vscode://file/Users/anna/a.rs:3", "vscode://file~/a.rs:3"),
        (
            "/System/Volumes/Data/Users/anna/x",
            "/System/Volumes/Data~/x",
        ),
        (
            "~/.claude/projects/-Users-anna-work/a.jsonl",
            "~/.claude/projects/~-work/a.jsonl",
        ),
        ("It is in /Users/anna.", "It is in ~."),
        ("PATH=/bin:/Users/anna/bin", "PATH=/bin:~/bin"),
        ("x/Users/annabel/a", "x/Users/annabel/a"),
        ("x/Users/anna-b/a", "x/Users/anna-b/a"),
        ("-Users-annabel-work", "-Users-annabel-work"),
        ("https://harbor.app/home/new", "https://harbor.app/home/new"),
        (
            "GET /api/v1/users and /api/v1/users/7",
            "GET /api/v1/users and /api/v1/users/7",
        ),
        ("a - b -- c", "a - b -- c"),
    ] {
        assert_eq!(handed::without_homes(text, own), told);
    }
    let own = Some("/root");
    for text in ["src/root/mod.rs", "run it as non-root"] {
        assert_eq!(handed::without_homes(text, own), text);
    }
    assert_eq!(handed::without_homes("cd /root/app", own), "cd ~/app");
    let plain = "GET /api/v1/users answers 200";
    assert_eq!(for_others(plain), plain);
}
