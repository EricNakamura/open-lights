#!/bin/bash
# Gate da F1: o mesmo roteiro interativo (timeline.py) nos dois engines, com
# capturas ArtDmx e comparação por checkpoint (ruído do oráculo como baseline).
# Roda de dentro desta pasta.
set -euo pipefail
cd "$(dirname "$0")"

# Sem processos órfãos: dois engines enviando no mesmo 6454 intercalariam as
# sequências e envenenariam os checkpoints.
pkill -f "build/main/qlcplus" 2>/dev/null || true
pkill -f "openlights serve" 2>/dev/null || true
sleep 1

ROOT=../../..
REPO=../../../..
POC=$ROOT/web-version/research/02-poc/capture.py
QLC="$HOME/www/qlcplus-LEGACY/build/main/qlcplus"

python3 derive.py

run_oracle() {
  local out=$1
  local steps=$2
  echo "== oráculo → $out"
  python3 "$POC" --seconds 45 --out "$out" > "capture-$out.log" 2>&1 &
  local cap=$!
  sleep 1
  # -w liga o webaccess (porta 9999) — é o caminho do roteiro no oráculo.
  QT_QPA_PLATFORM=offscreen "$QLC" -n -m -o "$PWD/oracle-f1.qxw" -p -w > qlc.log 2>&1 &
  local sync=$!
  sleep 2
  python3 drive.py oracle --wait-before 1.0 --out "$steps"
  sleep 1
  kill "$sync" 2>/dev/null || true
  wait "$cap" 2>/dev/null || true
}

# O oráculo roda duas vezes: a segunda é o baseline de ruído (dt medido 19–25 ms).
run_oracle cpp-f1.csv steps-oracle.json
run_oracle cpp-f1b.csv steps-oracle2.json

echo "== engine Rust (serve com saída Art-Net no 6454)"
# Script pinado: o oráculo carrega a cópia INSTALADA do sine.lua (usuário); o
# Rust usa a mesma cópia (a do repo seria outra versão — ver gate-f13).
mkdir -p scripts
cp "$HOME/Library/Application Support/QLC+/RGBScripts/sine.lua" scripts/sine.lua
(cd "$REPO" && cargo build -q -p openlights-cli -p openlights-conformance)
"$REPO/target/debug/openlights" serve --project "$PWD/oracle-f1.qxw" \
  --fixtures "$REPO/packages/engine/testdata" --scripts "$PWD/scripts" \
  --port 19780 --token gate-f1 --operate > serve.log 2>&1 &
SERVE=$!
sleep 1.5
python3 "$POC" --seconds 42 --out rust-f1.csv > capture-rust-f1.log 2>&1 &
CAP=$!
sleep 1
python3 drive.py rust --port 19780 --token gate-f1 --out steps-rust.json
sleep 1
kill "$SERVE" 2>/dev/null || true
wait "$CAP" 2>/dev/null || true

echo "== comparação"
python3 compare.py --oracle cpp-f1.csv --oracle2 cpp-f1b.csv --rust rust-f1.csv \
  --steps-oracle steps-oracle.json --steps-oracle2 steps-oracle2.json --steps-rust steps-rust.json
