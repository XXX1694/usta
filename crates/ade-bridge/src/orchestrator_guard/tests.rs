use serde_json::json;

use super::*;

#[test]
fn editing_tools_may_only_write_markdown() {
    for (tool, field, path) in [
        ("Edit", "file_path", "/work/app/src/lib.rs"),
        ("Write", "file_path", "/work/app/package.json"),
        ("Write", "file_path", "/work/app/Makefile"),
        ("Write", "file_path", "/tmporary/app/a.py"),
        ("Write", "file_path", "/work/app/.claude/hook.sh"),
        ("MultiEdit", "file_path", "/work/app/src/main.ts"),
        ("NotebookEdit", "notebook_path", "/work/app/plot.ipynb"),
    ] {
        let mut input = serde_json::Map::new();
        input.insert(field.to_owned(), json!(path));
        let answer = verdict(tool, &Value::Object(input)).expect(path);
        let decision = &answer["hookSpecificOutput"];
        assert_eq!(decision["hookEventName"], "PreToolUse");
        assert_eq!(decision["permissionDecision"], "deny");
        assert_eq!(decision["permissionDecisionReason"], REASON);
    }
    for (tool, input) in [
        ("Write", json!({ "file_path": "/work/app/docs/PLAN.md" })),
        ("Write", json!({ "file_path": "/tmp/a.py" })),
        (
            "Write",
            json!({ "file_path": "/private/tmp/claude-502/x/scratchpad/commit-msg.txt" }),
        ),
        (
            "Edit",
            json!({ "file_path": "/private/tmp/claude-502/x/scratchpad/brief.json" }),
        ),
        (
            "Write",
            json!({ "file_path": "/Users/dev/.claude/projects/-work-app/s/workflows/scripts/w.js" }),
        ),
        ("Edit", json!({ "file_path": "/work/app/docs/page.MDX" })),
        ("Edit", json!({})),
        ("Read", json!({ "file_path": "/work/app/src/lib.rs" })),
        ("Agent", json!({ "prompt": "edit src/lib.rs" })),
        ("Bash", json!({ "command": "cargo test" })),
        ("Bash", json!({})),
    ] {
        assert_eq!(verdict(tool, &input), None, "{tool} {input}");
    }
    assert!(verdict("Bash", &json!({ "command": "sed -i '' s/a/b/ src/a.rs" })).is_some());
}

#[test]
fn code_written_through_the_shell_is_caught() {
    for command in [
        "sed -i '' 's/a/b/' src/lib.rs",
        "sed -i 's/a/b/' src/lib.rs",
        "sed -i.bak -e 's/a/b/' src/lib.rs",
        "sed -Ei '' 's/a/b/' src/lib.rs",
        "sed --in-place 's/a/b/' src/lib.rs",
        "gsed -i s/a/b/ Makefile",
        "sed -i '' 's/a/b/' README.md src/lib.rs",
        "cd app && LC_ALL=C sed -i '' s/a/b/ lib/main.dart",
        "grep -rl foo src | xargs sed -i '' 's/foo/bar/'",
        "grep -rlZ foo src | xargs -0 -n 1 sed -i 's/foo/bar/g'",
        "find . -name '*.rs' -exec sed -i '' 's/foo/bar/' {} +",
        "for f in $(grep -rl foo src); do sed -i '' 's/foo/bar/' \"$f\"; done",
        "for f in src/*.rs; do sed -i '' 's/foo/bar/' $f; done",
        "perl -pi -e 's/a/b/' src/lib.rs",
        "perl -0pi -e 's/a/b/' src/lib.rs",
        "perl -i.bak -pe 's/a/b/' src/lib.rs",
        "/usr/bin/perl -i -pe 's/a/b/' $(git ls-files '*.rs')",
        "git apply fix.patch",
        "git -C app -c core.x=1 apply --index fix.patch",
        "patch -p1 < fix.patch",
        "if true; then patch src/lib.rs fix.diff; fi",
        "echo 'fn main() {}' > src/main.rs",
        "cat > src/main.rs <<'EOF'\nfn main() {}\nEOF",
        "cat <<EOF >> config/app.yaml\na: 1\nEOF",
        "mkdir -p src && printf x >src/a.ts",
        "echo '{}' | tee package.json",
        "echo '{}' | sudo tee -a /etc/app/config.toml > /dev/null",
        "echo '{\"a\": 1}' > a.json 2>/dev/null",
        "printf '{\"a\": %s}' \"$n\" > a.json",
        "cat > pr.json <<'EOF'\n{}\nEOF",
        "cat <<EOF | tee out.yaml\nx\nEOF",
        "cargo run --example gen > src/gen.rs",
        "cargo run --example gen | tee src/gen.rs",
        "echo x > src/target.rs",
        "WT=/work/wt; git -C $WT apply x.patch",
        "F=src/new.py; cat > \"$F\" <<'EOF'\nprint(1)\nEOF",
        "(cd web; echo x > index.html)",
        "X=\"$(echo a > gen.sql)\"",
        ": > src/empty.go",
        "cd /tmp && ls; cd /work/app && echo x > lib.rs",
    ] {
        assert!(writes_code(command), "{command}");
    }
}

#[test]
fn ordinary_commands_pass() {
    for command in [
        "cargo test",
        "cargo test 2>&1",
        "cargo test 2>&1 | tail -20",
        "cargo test > out.txt",
        "cargo test > /dev/null 2>&1",
        "cargo test &> build.log",
        "grep \"a > b.rs\" src/lib.rs",
        "grep 'sed -i' scripts/run.sh",
        "rg 'x => y.ts' src",
        "echo a -> b.rs",
        "echo a->b.rs",
        "echo x=>y.js",
        "sed -n '1,20p' src/lib.rs",
        "sed -n -e 's/-i/x/p' src/lib.rs",
        "sed 's/a/b/' src/lib.rs",
        "sed -e -i src/lib.rs",
        "perl -ne 'print if /x/' src/lib.rs",
        "perl -MList::Util=first -e 'print 1'",
        "perl -Ilib script.pl -i",
        "git apply --check fix.patch",
        "git apply --stat fix.patch",
        "git stash apply",
        "git log --grep apply",
        "git diff > /tmp/review.patch",
        "git diff > review.patch",
        "git show HEAD:src/lib.rs > /tmp/old.rs",
        "patch --dry-run -p1 < fix.patch",
        "npm version patch",
        "kubectl patch deployment app -p '{}'",
        "cat > /tmp/script.py <<'EOF'\nprint(1)\nEOF",
        "cat > /private/tmp/x/script.py <<'EOF'\nprint(1)\nEOF",
        "echo x > /var/folders/ab/T/a.json",
        "echo x > \"$TMPDIR/a.json\"",
        "echo x > ${TMPDIR}a.json",
        "sed -i '' s/a/b/ $TMPDIR/a.json",
        "sed -i '' s/a/b/ /tmp/a.json",
        "F=$(mktemp); sed -i '' s/a/b/ $F",
        "F=/tmp/a.json; curl -s localhost > $F && sed -i '' s/a/b/ $F",
        "for f in /tmp/a/*.rs; do sed -i '' s/a/b/ $f; done",
        "find /tmp/a -name '*.rs' -exec sed -i '' s/a/b/ {} \\;",
        "cd /tmp/work && cat > a.rs <<'EOF'\nfn main() {}\nEOF",
        "cd \"$(mktemp -d)\" && echo x > a.rs && git apply x.patch",
        "echo done | tee notes.md",
        "jq '.a = 1' a.json > b.json 2>/dev/null",
        "cargo metadata --format-version 1 > target/meta.json",
        "gh pr view 12 --json files > pr.json",
        "npm test -- --json > results.json",
        "echo running; npm test -- --json | tee results.json",
        "curl -s localhost:3000 | python3 -m json.tool > resp.json",
        "cargo run -- --emit > .ade/state.json",
        "pg_dump app > dump.sql",
        "cat a.yaml b.yaml > all.yaml",
        "curl -s localhost | cat > page.html",
        "out=$(gh api user); echo \"$out\" > user.json",
        "printf '%s\\n' \"$out\" > user.json",
        "protoc --out - api.proto > build/gen/api.rs",
        "cat > dist/app.js <<'EOF'\nx\nEOF",
        "echo x > ./target/tmp/a.rs",
        "git -C $WT apply x.patch",
        "git -C \"$WT\" apply --index x.patch",
        "echo '# Plan' > docs/PLAN.md",
        "sed -i '' 's/todo/done/' docs/PLAN.md",
        "perl -pi -e 's/todo/done/' docs/PLAN.mdx",
        "cat < src/lib.rs",
        "cat <<'EOF'\nsed -i x src/lib.rs\necho > a.rs\nEOF",
        "git commit -m \"$(cat <<'EOF'\nfix: write > lib.rs\n\nDon't use sed -i src/a.rs\nEOF\n)\"",
        "git commit -m 'refactor: a -> b.rs, c > d.rs'",
        "gh pr create --body \"uses `x` > y.ts\"",
        "[[ a.rs > b.rs ]] && echo newer",
        "test 3 -gt 2 && echo ok",
        "awk '$1 > 3 { print $2 }' data.json",
        "diff <(sort a.rs) <(sort b.rs)",
        "jq '.scripts | keys' package.json",
        "node -e 'const f = (a) => a.ts'",
        "echo 'unterminated > a.rs",
        "# sed -i '' s/a/b/ src/lib.rs",
        "",
    ] {
        assert!(!writes_code(command), "{command}");
    }
}
