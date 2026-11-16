#!/bin/bash
# Gate da F2: edita o projeto pelo protocolo (serve), deriva o cenário do
# arquivo editado e compara o DMX dos dois engines (harness).
set -euo pipefail
cd "$(dirname "$0")"

pkill -f "build/main/qlcplus" 2>/dev/null || true
pkill -f "openlights serve" 2>/dev/null || true
sleep 1

ROOT=../../..
QLC="$HOME/www/qlcplus-LEGACY/build/main/qlcplus"
POC=$ROOT/web-version/research/02-poc/capture.py
REPO=../../../..
FIXTURES="$REPO/crates/engine/testdata"

cp "$REPO/crates/engine/testdata/Legacy.qxw" edited.qxw

echo "== edição pelo protocolo (serve)"
(cd "$REPO" && cargo build -q -p openlights-cli)
"$REPO/target/debug/openlights" serve --project "$PWD/edited.qxw" --fixtures "$FIXTURES" \
  --scripts "$FIXTURES" --port 19799 --token f2 --operate > serve.log 2>&1 &
SERVE=$!
sleep 2.5
node edit-driver.mjs 19799 f2 edit-result.json
kill "$SERVE" 2>/dev/null || true

echo "== cenário do harness"
python3 derive.py --project edited.qxw --edit-result edit-result.json --out oracle-f2.qxw

echo "== oráculo"
python3 "$POC" --seconds 8 --out cpp-f2.csv > capture.log 2>&1 &
CAP=$!
sleep 1
QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/oracle-f2.qxw" -p > qlc.log 2>&1 &
SYNC=$!
sleep 6
kill "$SYNC" 2>/dev/null || true
wait "$CAP" 2>/dev/null || true

echo "== engine Rust"
"$REPO/target/debug/openlights" run --project "$PWD/oracle-f2.qxw" --fixtures "$FIXTURES" \
  --scripts "$FIXTURES" --ticks 200 --mode Full --capture rust-f2.csv > run.log 2>&1

echo "== comparação"
"$REPO/target/debug/conformance" diff cpp-f2.csv rust-f2.csv --universe 0
