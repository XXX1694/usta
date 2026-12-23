npm install @tanstack/react-virtual@3.13.12 --save-exact
npm run typecheck

mkdir -p .bench
for rows in 500 2000 10000; do
  node scripts/bench-table.mjs --rows "$rows" --json >> .bench/invoices.ndjson
done
