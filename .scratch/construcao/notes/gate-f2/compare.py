#!/usr/bin/env python3
"""Veredito do gate da F2 com **baseline de ruído do oráculo**.

O oráculo interpola os faders com o dt *medido* (19–25 ms) e não reproduz a si
mesmo num fade: duas rodadas diferem ~4–5 LSB no meio da rampa. O engine usa
dt nominal (20 ms), então o contrato sozinho reprova por ruído.

Regra: toda divergência do engine (canal e frame, via `conformance diff`) tem
que ter uma divergência equivalente do oráculo **contra si mesmo** (mesmo canal,
frame ±`--near`). O deslocamento global é escolhido pelo número de divergências
do contrato (como no gate-f3).

Uso: python3 compare.py --oracle cpp-f2.csv --oracle2 cpp-f2b.csv --rust rust-f2.csv
"""
import argparse
import csv
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
# .scratch/construcao/notes/gate-f2 → repo (parents[3]); resolve() para valer
# também quando o script é chamado por caminho relativo de outro gate.
DEFAULT_BINARY = HERE.parents[3] / "target" / "debug" / "conformance"
DIV = re.compile(r"frame (\d+) canal (\d+): A=(\d+) B=(\d+)")


def load(path):
    frames = []
    with open(path) as handle:
        for row in csv.DictReader(handle):
            if row["universe"] != "0":
                continue
            frames.append((int(row["host_ns"]), bytes.fromhex(row["data_hex"])))
    return frames


def write(path, frames):
    with open(path, "w") as handle:
        handle.write("idx,host_ns,universe,seq,len,data_hex\n")
        for index, (host_ns, data) in enumerate(frames):
            handle.write(
                "%d,%d,0,%d,%d,%s\n"
                % (index, host_ns, (index % 255) + 1, len(data), data.hex())
            )


def divergences(a_path, b_path, binary):
    result = subprocess.run(
        [str(binary), "diff", str(a_path), str(b_path), "--universe", "0", "--no-align"],
        capture_output=True,
        text=True,
    )
    points = {(int(m[0]), int(m[1])) for m in DIV.findall(result.stdout)}
    count = None
    for line in result.stdout.splitlines():
        if "divergências" in line:
            count = int(line.split("divergências")[1].strip().split()[0])
    return count if count is not None else 10**9, points


def pick_shift(a, b, work, args_binary, search=4):
    """Deslocamento (±search) pelo menor número de divergências do contrato."""
    best = None
    for shift in [0] + [s for s in range(-search, search + 1) if s != 0]:
        if shift >= 0:
            overlap = min(len(a), len(b) - shift)
            a_slice, b_slice = a[:overlap], b[shift : shift + overlap]
        else:
            overlap = min(len(a) + shift, len(b))
            a_slice, b_slice = a[-shift : -shift + overlap], b[:overlap]
        if overlap < 50:
            continue
        write(work / "a.csv", a_slice)
        write(work / "b.csv", b_slice)
        count, points = divergences(work / "a.csv", work / "b.csv", args_binary)
        if best is None or count < best[0]:
            best = (count, shift, overlap, points)
        if count == 0 and shift == 0:
            break
    return best


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle", required=True)
    parser.add_argument("--oracle2", required=True)
    parser.add_argument("--rust", required=True)
    parser.add_argument("--near", type=int, default=2)
    parser.add_argument("--label", default="F2")
    parser.add_argument("--binary", default=str(DEFAULT_BINARY))
    args = parser.parse_args()

    work = HERE / "tmp-compare"
    work.mkdir(exist_ok=True)

    oracle = load(args.oracle)
    oracle2 = load(args.oracle2)
    rust = load(args.rust)

    noise = pick_shift(oracle, oracle2, work, args.binary)
    engine = pick_shift(oracle, rust, work, args.binary)
    if noise is None or engine is None:
        print("sem janela comparável")
        return 2

    noise_count, noise_shift, _, noise_points = noise
    engine_count, engine_shift, _, engine_points = engine
    unexplained = {
        (frame, channel)
        for (frame, channel) in engine_points
        if not any(
            (frame + delta, channel) in noise_points
            for delta in range(-args.near, args.near + 1)
        )
    }

    print(f"ruído do oráculo: shift {noise_shift} · {noise_count} divergências")
    print(f"engine:           shift {engine_shift} · {engine_count} divergências")
    if unexplained:
        sample = sorted(unexplained)[:8]
        print("NÃO explicadas pelo ruído:", sample)
        print(f"veredito do gate da {args.label}: FALHOU")
        return 1
    print("todas as divergências do engine têm equivalente no ruído do oráculo")
    print(f"veredito do gate da {args.label}: PASSOU")
    return 0


if __name__ == "__main__":
    sys.exit(main())
