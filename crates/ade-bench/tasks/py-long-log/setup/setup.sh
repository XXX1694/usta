set -e
mkdir -p logs
python3 "$(dirname "$0")/generate.py" logs/platform.log
