set -eu
commit="$1"
shift
git -C "$USTA" archive "$commit" Cargo.toml Cargo.lock .gitignore $(printf 'crates/%s ' "$@") | tar -xm
wanted=" $* "
for line in $(sed -n 's|^    "crates/\(.*\)",$|\1|p' Cargo.toml); do
  case "$wanted" in
  *" $line "*) ;;
  *) sed -i '' "\\|^    \"crates/$line\",\$|d; \\|^$line = { path|d; \\|^\\[profile.dev.package.$line\\]|,\\|^\$|d" Cargo.toml ;;
  esac
done
libraries="${USTA_BENCH_LIBRARIES:-$HOME/.cache/usta-bench-libraries}"
[ ! -d "$libraries/target" ] || cp -cpR "$libraries/target" target
mkdir -p .cargo
printf '[net]\noffline = true\n\n[build]\njobs = 6\nincremental = false\n\n[profile.dev]\ndebug = 0\nstrip = "symbols"\n' > .cargo/config.toml
cargo metadata --offline --format-version 1 >/dev/null 2>&1 || true
