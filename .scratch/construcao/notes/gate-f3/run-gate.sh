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
FIXTURES="$REPO/crates/engine/testdata"

python3 build.py
(cd "$REPO" && cargo build -q -p openlights-cli -p openlights-conformance)

failures=0
for scenario in time beats pingpong; do
  echo "== cenário $scenario"
  python3 "$POC" --seconds 8 --out "cpp-$scenario.csv" > "capture-$scenario.log" 2>&1 &
  CAP=$!
  sleep 1
  QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/cenarios/cenario-$scenario.qxw" -p > "qlc-$scenario.log" 2>&1 &
  SYNC=$!
  sleep 6
  kill "$SYNC" 2>/dev/null || true
  wait "$CAP" 2>/dev/null || true

  "$REPO/target/debug/openlights" run --project "$PWD/cenarios/cenario-$scenario.qxw" \
    --fixtures "$FIXTURES" --scripts "$FIXTURES" --ticks 200 --mode Full \
    --capture "rust-$scenario.csv" > "run-$scenario.log" 2>&1

  # Alinhamento: âncora no 1º frame que muda + melhor deslocamento pelo número
  # de divergências do contrato (o `--align` sozinho erra 1 frame com fade).
  python3 align.py "cpp-$scenario.csv" "rust-$scenario.csv" "cpp-$scenario-aligned.csv" "rust-$scenario-aligned.csv" \
    --binary "$REPO/target/debug/conformance"
  if "$REPO/target/debug/conformance" diff "cpp-$scenario-aligned.csv" "rust-$scenario-aligned.csv" --universe 0 --no-align; then
    :
  else
    failures=$((failures + 1))
  fi
  echo
done

echo "== baseline (informativo): o oráculo contra ele mesmo — ele não se reproduz"
python3 "$POC" --seconds 8 --out cpp-time-b.csv > /dev/null 2>&1 &
CAP=$!
sleep 1
QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/cenarios/cenario-time.qxw" -p > /dev/null 2>&1 &
SYNC=$!
sleep 6
kill "$SYNC" 2>/dev/null || true
wait "$CAP" 2>/dev/null || true
"$REPO/target/debug/conformance" diff cpp-time.csv cpp-time-b.csv --universe 0 || true

echo
if [ "$failures" -eq 0 ]; then
  echo "veredito do gate da F3a: PASSOU"
else
  echo "veredito do gate da F3a: FALHOU ($failures cenários)"
  exit 1
fi
