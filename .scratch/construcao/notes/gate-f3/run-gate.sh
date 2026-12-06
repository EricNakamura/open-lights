#!/bin/bash
# Gate da F3a (chaser): cada cenário roda no oráculo (captura ArtDmx) e no
# engine Rust (`run --ticks 200`); o comparador é o contrato do harness.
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

python3 build.py
(cd "$REPO" && cargo build -q -p openlights-cli -p openlights-conformance)

failures=0
run_oracle() {
  local scenario=$1
  local out=$2
  local log=$3
  python3 "$POC" --seconds 10 --out "$out" > "$log" 2>&1 &
  local cap=$!
  sleep 1
  QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/cenarios/cenario-$scenario.qxw" -p > "$log.qlc" 2>&1 &
  local sync=$!
  sleep 8
  kill "$sync" 2>/dev/null || true
  wait "$cap" 2>/dev/null || true
}

for scenario in time beats pingpong; do
  echo "== cenário $scenario"
  # O oráculo roda duas vezes: a segunda é o baseline de ruído (o dt medido
  # desloca as rampas; o oráculo não reproduz a si mesmo).
  run_oracle "$scenario" "cpp-$scenario.csv" "capture-$scenario.log"
  run_oracle "$scenario" "cpp-$scenario-b.csv" "capture-$scenario-b.log"

  "$REPO/target/debug/openlights" run --project "$PWD/cenarios/cenario-$scenario.qxw" \
    --fixtures "$FIXTURES" --scripts "$FIXTURES" --ticks 200 --mode Full \
    --capture "rust-$scenario.csv" > "run-$scenario.log" 2>&1

  echo "  ruído do oráculo:"
  python3 align.py "cpp-$scenario.csv" "cpp-$scenario-b.csv" "cpp-$scenario-noise.csv" "cpp-$scenario-noise-b.csv" \
    --binary "$REPO/target/debug/conformance" | sed 's/^/    /'
  python3 align.py "cpp-$scenario.csv" "rust-$scenario.csv" "cpp-$scenario-aligned.csv" "rust-$scenario-aligned.csv" \
    --binary "$REPO/target/debug/conformance" | sed 's/^/    /'
  if python3 ../gate-f2/compare.py --oracle "cpp-$scenario.csv" --oracle2 "cpp-$scenario-b.csv" \
    --rust "rust-$scenario.csv" --label F3a --binary "$REPO/target/debug/conformance"; then
    :
  else
    failures=$((failures + 1))
  fi
  echo
done

echo
if [ "$failures" -eq 0 ]; then
  echo "veredito do gate da F3a: PASSOU"
else
  echo "veredito do gate da F3a: FALHOU ($failures cenários)"
  exit 1
fi
