#!/bin/bash
# Gate do patch (F2): fixture sobreposta adicionada pelo protocolo → cena
# montada → save → os dois engines carregam o arquivo e o DMX tem que bater.
set -euo pipefail
cd "$(dirname "$0")"

pkill -f "build/main/qlcplus" 2>/dev/null || true
pkill -f "openlights serve" 2>/dev/null || true
sleep 1

ROOT=../../..
REPO=../../../..
POC=$ROOT/web-version/research/02-poc/capture.py
QLC="$HOME/www/qlcplus-LEGACY/build/main/qlcplus"
FIXTURES="$REPO/packages/engine/testdata"

cp "$FIXTURES/Legacy.qxw" patch-edited.qxw

echo "== edição pelo protocolo (serve)"
(cd "$REPO" && cargo build -q -p openlights-cli)
"$REPO/target/debug/openlights" serve --project "$PWD/patch-edited.qxw" --fixtures "$FIXTURES" \
  --scripts "$FIXTURES" --port 19800 --token f2 > serve-patch.log 2>&1 &
SERVE=$!
sleep 2.5
node patch-driver.mjs 19800 f2 patch-result.json
kill "$SERVE" 2>/dev/null || true

echo "== cenário do harness"
python3 derive.py --project patch-edited.qxw --edit-result patch-result.json --out oracle-patch.qxw

echo "== oráculo"
python3 "$POC" --seconds 8 --out cpp-patch.csv > capture-patch.log 2>&1 &
CAP=$!
sleep 1
QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/oracle-patch.qxw" -p > qlc-patch.log 2>&1 &
SYNC=$!
sleep 6
kill "$SYNC" 2>/dev/null || true
wait "$CAP" 2>/dev/null || true

echo "== engine Rust"
"$REPO/target/debug/openlights" run --project "$PWD/oracle-patch.qxw" --fixtures "$FIXTURES" \
  --scripts "$FIXTURES" --ticks 200 --mode Full --capture rust-patch.csv > run-patch.log 2>&1

echo "== comparação"
"$REPO/target/debug/conformance" diff cpp-patch.csv rust-patch.csv --universe 0
