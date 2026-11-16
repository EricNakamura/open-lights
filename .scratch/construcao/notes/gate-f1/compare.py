#!/usr/bin/env python3
"""Compara os checkpoints do roteiro interativo — com baseline de ruído do oráculo.

Três capturas do **mesmo roteiro**:
  cpp-f1.csv   oráculo (rodada 1)
  cpp-f1b.csv  oráculo (rodada 2)  ← ruído do próprio oráculo
  rust-f1.csv  engine Rust

Por passo, alinha as janelas por **deslocamento inteiro de frames** (latência de
2–4 frames do webaccess; a janela é a faixa assentada, sem comando dentro) e
aplica o contrato do comparador (`openlights-conformance diff`) a cada par. O
veredito exige que toda divergência do Rust tenha uma divergência equivalente do
oráculo **contra si mesmo** (mesmo canal, frame ±2) — metodologia do gate-f13.

Uso: python3 compare.py --oracle cpp-f1.csv --oracle2 cpp-f1b.csv --rust rust-f1.csv \
      --steps-oracle steps-oracle.json --steps-oracle2 steps-oracle2.json --steps-rust steps-rust.json
"""
import argparse
import csv
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
REPO = HERE.parent.parent.parent.parent
CONF = REPO / "target" / "debug" / "conformance"
DIV = re.compile(r"frame (\d+) canal (\d+): A=(\d+) B=(\d+)")


def load(path):
    frames = []
    with open(path) as handle:
        for row in csv.DictReader(handle):
            if row["universe"] != "0":
                continue
            frames.append((int(row["host_ns"]) / 1e9, bytes.fromhex(row["data_hex"])))
    return frames


def window(frames, start, end):
    return [(at, data) for (at, data) in frames if start <= at <= end]


def best_shift(a_window, b_window, search_frames):
    """Deslocamento inteiro de B que melhor sobrepõe a janela de A."""
    best = None
    span = len(b_window) - len(a_window)
    for shift in range(-search_frames, span + search_frames + 1):
        total = 0
        count = 0
        for index, (_, a) in enumerate(a_window):
            other = index + shift
            if 0 <= other < len(b_window):
                total += sum(abs(x - y) for x, y in zip(a, b_window[other][1]))
                count += 1
        if count < max(4, len(a_window) // 3):
            continue
        score = total / count
        if best is None or score < best[0]:
            best = (score, shift)
    return best[1] if best else 0


def pair(a_window, b_window, search_frames):
    """Janelas aparadas para ficarem com o mesmo offset (shift inteiro)."""
    shift = best_shift(a_window, b_window, search_frames)
    if shift >= 0:
        return a_window, b_window[shift:]
    return a_window[-shift:], b_window


def slice_csv(frames, path):
    with open(path, "w") as handle:
        handle.write("idx,host_ns,universe,seq,len,data_hex\n")
        for index, (at, data) in enumerate(frames):
            handle.write(
                "%d,%d,0,%d,%d,%s\n"
                % (index, int(at * 1e9), (index % 255) + 1, len(data), data.hex())
            )


def divergences(a_window, b_window, work, tag):
    a_path = work / f"a-{tag}.csv"
    b_path = work / f"b-{tag}.csv"
    slice_csv(a_window, a_path)
    slice_csv(b_window, b_path)
    result = subprocess.run(
        [str(CONF), "diff", str(a_path), str(b_path), "--universe", "0", "--no-align"],
        capture_output=True,
        text=True,
    )
    return {int(m[0]) * 1000 + int(m[1]) for m in DIV.findall(result.stdout)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle", required=True)
    parser.add_argument("--oracle2", required=True)
    parser.add_argument("--rust", required=True)
    parser.add_argument("--steps-oracle", required=True)
    parser.add_argument("--steps-oracle2", required=True)
    parser.add_argument("--steps-rust", required=True)
    parser.add_argument("--back", type=float, default=0.7)
    parser.add_argument("--edge", type=float, default=0.25)
    parser.add_argument("--search", type=float, default=0.4)
    parser.add_argument("--near", type=int, default=2)
    args = parser.parse_args()

    if not CONF.exists():
        print("falta", CONF, "— rode `cargo build -p openlights-conformance`")
        return 2

    oracle = load(args.oracle)
    oracle2 = load(args.oracle2)
    rust = load(args.rust)
    steps = json.load(open(args.steps_oracle))
    steps2 = json.load(open(args.steps_oracle2))
    steps_rust = json.load(open(args.steps_rust))
    if not (len(steps) == len(steps2) == len(steps_rust)):
        print("contagens diferentes:", len(steps), len(steps2), len(steps_rust))
        return 2

    search_frames = int(args.search * 50)
    work = HERE / "tmp-compare"
    work.mkdir(exist_ok=True)
    failures = 0
    print(f"{'passo':<45} {'ruído':>6} {'engine':>7}  veredito")
    for index, step in enumerate(steps):
        a_window = window(oracle, step["end"] - args.back, step["end"] - args.edge)
        if len(a_window) < 5:
            print(f"{step['name']:<45} {'—':>6} {'—':>7}  SEM JANELA")
            failures += 1
            continue
        noise_b = window(
            oracle2, steps2[index]["end"] - args.back - args.search, steps2[index]["end"] + args.search
        )
        rust_b = window(
            rust,
            steps_rust[index]["end"] - args.back - args.search,
            steps_rust[index]["end"] + args.search,
        )
        a_noise, b_noise = pair(a_window, noise_b, search_frames)
        a_rust, b_rust = pair(a_window, rust_b, search_frames)
        if len(b_noise) < 5 or len(b_rust) < 5:
            print(f"{step['name']:<45} {'—':>6} {'—':>7}  SEM PAR")
            failures += 1
            continue

        noise = divergences(a_noise, b_noise, work, "noise")
        engine = divergences(a_rust, b_rust, work, "engine")
        unexplained = [
            point
            for point in engine
            if not any(
                (point // 1000 + delta) * 1000 + (point % 1000) in noise
                for delta in range(-args.near, args.near + 1)
            )
        ]
        if unexplained:
            failures += 1
            sample = ", ".join(f"frame {p // 1000} canal {p % 1000}" for p in unexplained[:4])
            print(f"{step['name']:<45} {len(noise):>6} {len(engine):>7}  FALHOU · {sample}")
        else:
            print(f"{step['name']:<45} {len(noise):>6} {len(engine):>7}  PASSOU")

    print()
    if failures:
        print(f"veredito do gate da F1: FALHOU ({failures} passos)")
        return 1
    print(f"veredito do gate da F1: PASSOU ({len(steps)} passos; divergências ⊆ ruído do oráculo)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
