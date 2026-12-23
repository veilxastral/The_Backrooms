#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PORT="${PORT:-8080}"
echo "==> Starting BACKROOMS: LIMINAL Authoritative Multiplayer Server on 0.0.0.0:$PORT ..."
cd "$ROOT"
exec cargo run --release -p backrooms-server
