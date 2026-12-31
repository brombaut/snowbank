#!/usr/bin/env bash
# Loads the synthetic demo (examples/demo) into a running Snowbank server
# whose data folder is empty. Start one on its own folder first, e.g.:
#   SNOWBANK_DATA=~/snowbank-demo SNOWBANK_PORT=4311 scripts/run.sh
#   scripts/demo.sh http://127.0.0.1:4311
set -euo pipefail
url=${1:-http://127.0.0.1:4311}
demo="$(dirname "$0")/../examples/demo"

if ! accounts=$(curl -sf "$url/api/accounts"); then
  echo "No Snowbank server answering at $url." >&2
  exit 1
fi
if [ "$accounts" != "[]" ]; then
  echo "The server at $url already has accounts. The demo needs an empty data folder." >&2
  exit 1
fi

add() { curl -sf -X POST "$url/api/accounts" -H 'content-type: application/json' -d "$1" >/dev/null; }
add '{"name": "Chequing · joint", "kind": "cash", "share_pct": 50}'
add '{"name": "High-interest savings", "kind": "cash"}'
add '{"name": "TFSA", "kind": "tfsa"}'
add '{"name": "RRSP", "kind": "rrsp"}'
add '{"name": "FHSA", "kind": "fhsa"}'
add '{"name": "Brokerage", "kind": "non_registered"}'
add '{"name": "Condo", "kind": "property", "share_pct": 50}'
add '{"name": "Mortgage", "kind": "loan", "share_pct": 50}'
add '{"name": "Visa", "kind": "credit_card"}'

curl -sf -X POST "$url/api/imports?layout=wide&name=demo-history.csv" \
  -H 'content-type: text/csv' --data-binary @"$demo/history.csv" >/dev/null
for file in expenses pay; do
  curl -sf -X POST "$url/api/imports?layout=$file&name=demo-$file.csv" \
    -H 'content-type: text/csv' --data-binary @"$demo/$file.csv" >/dev/null
done
json() { curl -sf -X "$1" "$url$2" -H 'content-type: application/json' -d "$3" >/dev/null; }
json PUT /api/profile '{"province": "QC", "birth_year": 1990, "first_fhsa_year": 2025, "earned_income": [{"year": 2026, "cents": 8500000}]}'
json POST /api/room-starts '{"pool": "tfsa", "year": 2026, "room": 2000000}'
json POST /api/room-starts '{"pool": "rrsp", "year": 2026, "room": 1850000, "unused": 0}'
mortgage=$(curl -sf "$url/api/accounts" | grep -o '"id":[0-9]*,"name":"Mortgage"' | grep -o '[0-9]*')
json PUT "/api/accounts/$mortgage/loan" '{"rate_pct": "4.19", "payment": 320000, "frequency": "monthly", "compounding": "semi_annual"}'
json PUT /api/pace/assumptions '{"mix": "growth", "years": 14}'

echo "Demo loaded: $url"
