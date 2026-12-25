set -eu
verb="$1" base="$2" own="$3" who="${4:-}" ours="${5:-}"
export PGUSER="${POSTGRES_USER:-postgres}" PGDATABASE=postgres PGCONNECT_TIMEOUT=10
if [ -n "${POSTGRES_PASSWORD:-}" ]; then export PGPASSWORD="$POSTGRES_PASSWORD"; fi
asks() { psql -X -q -A -t -v ON_ERROR_STOP=1 -v name="$1"; }
stands() { [ "$(echo "SELECT 1 FROM pg_database WHERE datname = :'name'" | asks "$1")" = 1 ]; }
leaves() {
  echo "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = :'name'" | asks "$1" > /dev/null
  dropdb --if-exists -- "$1"
}
if [ "$verb" = drop ]; then
  leaves "$own"
  echo gone
  exit 0
fi
if stands "$own"; then
  if [ -z "$ours" ]; then echo strange; exit 0; fi
  if [ "$verb" = keep ]; then echo kept; exit 0; fi
fi
if ! stands "$base"; then
  leaves "$own"
  createdb -T template0 ${who:+-O "$who"} -- "$own"
  echo empty
  exit 0
fi
file="$(mktemp)"
trap 'rm -f "$file"' EXIT
pg_dump -d "$base" -f "$file"
leaves "$own"
createdb -T template0 ${who:+-O "$who"} -- "$own"
if ! psql -X -q -v ON_ERROR_STOP=1 -d "$own" -f "$file" > /dev/null; then
  leaves "$own"
  exit 1
fi
echo made
