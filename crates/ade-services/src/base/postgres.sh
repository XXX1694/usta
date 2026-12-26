set -eu
verb="$1" base="$2" own="$3" who="${4:-}"
export PGUSER="${POSTGRES_USER:-postgres}" PGDATABASE=postgres PGCONNECT_TIMEOUT=10
if [ -n "${POSTGRES_PASSWORD:-}" ]; then export PGPASSWORD="$POSTGRES_PASSWORD"; fi
asks() { psql -X -q -A -t -v ON_ERROR_STOP=1 -v name="$1"; }
stands() { [ "$(echo "SELECT 1 FROM pg_database WHERE datname = :'name'" | asks "$1")" = 1 ]; }
leaves() {
  echo "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = :'name'" | asks "$1" > /dev/null
  dropdb --if-exists -- "$1"
}
if [ "$verb" = look ]; then
  state=free size=0
  if stands "$own"; then state=stands; fi
  if stands "$base"; then size="$(echo "SELECT pg_database_size(:'name')" | asks "$base")"; fi
  echo "$state $size"
  exit 0
fi
if [ "$verb" = drop ]; then
  leaves "$own"
  echo gone
  exit 0
fi
file="$(mktemp)"
trap 'rm -f "$file"' EXIT
trap 'echo "it takes too long" >&2; exit 1' TERM
if stands "$base"; then pg_dump -d "$base" -f "$file"; fi
leaves "$own"
createdb -T template0 ${who:+-O "$who"} -- "$own"
if ! psql -X -q -v ON_ERROR_STOP=1 -d "$own" -f "$file" > /dev/null; then
  leaves "$own"
  exit 1
fi
echo made
