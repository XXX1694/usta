set -eu
verb="$1" base="$2" own="$3" who="${4:-}"
sql=mysql dump=mysqldump
command -v mysql > /dev/null 2>&1 || sql=mariadb
command -v mysqldump > /dev/null 2>&1 || dump=mariadb-dump
export MYSQL_PWD="${MYSQL_ROOT_PASSWORD:-${MARIADB_ROOT_PASSWORD:-}}"
asks() { "$sql" -uroot -N -B -e "$1"; }
stands() { [ "$(asks "SELECT 1 FROM information_schema.schemata WHERE schema_name = '$1'")" = 1 ]; }
leaves() { asks "DROP DATABASE IF EXISTS \`$1\`"; }
if [ "$verb" = look ]; then
  state=free
  if stands "$own"; then state=stands; fi
  fresh="SET SESSION information_schema_stats_expiry = 0;"
  counts="SELECT CAST(COALESCE(SUM(data_length + index_length), 0) AS UNSIGNED) FROM information_schema.tables WHERE table_schema = '$base'"
  size="$(asks "$fresh $counts" 2> /dev/null || asks "$counts")"
  echo "$state $size"
  exit 0
fi
if [ "$verb" = drop ]; then
  leaves "$own"
  echo gone
  exit 0
fi
letters=""
file="$(mktemp)"
trap 'rm -f "$file"' EXIT
trap 'echo "it takes too long" >&2; exit 1' TERM
if stands "$base"; then
  letters="$(asks "SELECT CONCAT('CHARACTER SET ', default_character_set_name, ' COLLATE ', default_collation_name) FROM information_schema.schemata WHERE schema_name = '$base'")"
  "$dump" -uroot --single-transaction --routines --triggers --events "$base" > "$file"
fi
leaves "$own"
asks "CREATE DATABASE \`$own\` $letters"
if [ -n "$who" ] && [ "$who" != root ]; then asks "GRANT ALL PRIVILEGES ON \`$own\`.* TO '$who'@'%'"; fi
if ! "$sql" -uroot "$own" < "$file"; then
  leaves "$own"
  exit 1
fi
echo made
