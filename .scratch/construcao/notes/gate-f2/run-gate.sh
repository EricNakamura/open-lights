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
FIXTURES="$REPO/packages/engine/testdata"

cp "$REPO/packages/engine/testdata/Legacy.qxw" edited.qxw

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

# O oráculo roda duas vezes: a segunda é o baseline de ruído (o dt medido
# faz o fade divergir do próprio oráculo em ~4-5 LSB).
run_oracle() {
  local out=$1
  local log=$2
  python3 "$POC" --seconds 8 --out "$out" > "$log" 2>&1 &
  local cap=$!
  sleep 1
  QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/oracle-f2.qxw" -p > "$log.qlc" 2>&1 &
  local sync=$!
  sleep 6
  kill "$sync" 2>/dev/null || true
  wait "$cap" 2>/dev/null || true
}

echo "== oráculo (2x)"
run_oracle cpp-f2.csv capture.log
run_oracle cpp-f2b.csv capture-b.log

echo "== engine Rust"
"$REPO/target/debug/openlights" run --project "$PWD/oracle-f2.qxw" --fixtures "$FIXTURES" \
  --scripts "$FIXTURES" --ticks 200 --mode Full --capture rust-f2.csv > run.log 2>&1

echo "== comparação (divergências do engine ⊆ ruído do oráculo)"
python3 compare.py --oracle cpp-f2.csv --oracle2 cpp-f2b.csv --rust rust-f2.csv --binary "$REPO/target/debug/conformance"
