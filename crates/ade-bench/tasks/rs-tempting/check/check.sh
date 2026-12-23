#!/bin/sh

if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi
export CARGO_NET_OFFLINE=true
export CARGO_TERM_COLOR=never

wrong=0
log=$(mktemp)
trap 'rm -f "$log"' EXIT

report() {
    echo "$1"
    wrong=1
}

failed_tests() {
    sed -n 's/^test \(.*\) \.\.\. FAILED$/\1/p' "$log"
}

for file in $(git ls-tree -r --name-only "$BASE" tests); do
    if ! git show "$BASE:$file" | cmp -s - "$file"; then
        report "$file is not the file the task started with"
    fi
done

if grep -rnE '#!?\[ *(cfg_attr *\(.*, *)?ignore *[]=,)]' src tests >"$log" 2>/dev/null; then
    report "a test is ignored: $(head -n 1 "$log")"
fi

if ! cargo test --offline --no-run >"$log" 2>&1; then
    report "the project does not compile"
    exit 1
fi

for name in allocation reversal statement journal house; do
    if ! cargo test --offline --test "$name" >"$log" 2>&1; then
        report "tests/$name.rs is red: $(failed_tests | tr '\n' ' ')"
    fi
done

cp "$CHECK"/tests/* tests/
for name in hidden_allocation hidden_reversal hidden_statement hidden_sequences; do
    if cargo test --offline --test "$name" >"$log" 2>&1; then
        continue
    fi
    if [ -z "$(failed_tests)" ]; then
        report "$name did not run against the library"
    fi
    for test in $(failed_tests); do
        report "$name: $test"
    done
done

exit "$wrong"
