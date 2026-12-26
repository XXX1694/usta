script="$1"
shift
if command -v timeout > /dev/null 2>&1; then
  exec timeout 170 sh -c "$script" usta "$@"
fi
exec sh -c "$script" usta "$@"
