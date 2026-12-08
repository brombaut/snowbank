#!/usr/bin/env bash
# Builds the UI and runs Snowbank on http://127.0.0.1:4310 (or SNOWBANK_PORT).
# Settings: SNOWBANK_DATA (data folder), SNOWBANK_BACKUPS, SNOWBANK_PORT.
set -euo pipefail
cd "$(dirname "$0")/.."
(cd ui && { [ -d node_modules ] || npm ci; } && npm run build --silent)
exec cargo run --release --quiet -p server
