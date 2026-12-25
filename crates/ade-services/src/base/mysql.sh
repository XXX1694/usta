set -eu
verb="$1" base="$2" own="$3" who="${4:-}" ours="${5:-}"
sql=mysql dump=mysqldump
command -v mysql > /dev/null 2>&1 || sql=mariadb
command -v mysqldump > /dev/null 2>&1 || dump=mariadb-dump
export MYSQL_PWD="${MYSQL_ROOT_PASSWORD:-${MARIADB_ROOT_PASSWORD:-}}"
asks() { "$sql" -uroot -N -B -e "$1"; }
stands() { [ "$(asks "SELECT 1 FROM information_schema.schemata WHERE schema_name = '$1'")" = 1 ]; }
leaves() { asks "DROP DATABASE IF EXISTS \`$1\`"; }
begins() {
  leaves "$own"
  asks "CREATE DATABASE \`$own\` $1"
  if [ -n "$who" ] && [ "$who" != root ]; then asks "GRANT ALL PRIVILEGES ON \`$own\`.* TO '$who'@'%'"; fi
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
  begins ""
  echo empty
  exit 0
fi
letters="$(asks "SELECT CONCAT('CHARACTER SET ', default_character_set_name, ' COLLATE ', default_collation_name) FROM information_schema.schemata WHERE schema_name = '$base'")"
file="$(mktemp)"
trap 'rm -f "$file"' EXIT
"$dump" -uroot --single-transaction --routines --triggers --events "$base" > "$file"
begins "$letters"
if ! "$sql" -uroot "$own" < "$file"; then
  leaves "$own"
  exit 1
fi
echo made
