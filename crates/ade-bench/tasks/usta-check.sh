set -u
crate="$1"
of="$2"
shift 2
cp "$CHECK"/tests/*.rs "crates/$crate/tests/"
flags=""
for name in "$@"; do flags="$flags --test $name"; done
said="$(mktemp)"
cargo test -p "$crate" --no-fail-fast $flags -- --test-threads=4 >"$said" 2>&1
right="$(grep -c '^test .* \.\.\. ok$' "$said")"
if ! grep -q '^test result' "$said"; then
  echo "the hidden tests did not build against this code:"
  grep -E '^error' -A 6 "$said" | head -20
fi
sed -n 's/^test \(.*\) \.\.\. FAILED$/wrong: \1/p' "$said"
rm -f "$said"
echo "SCORE $right/$of"
[ "$right" = "$of" ]
