#!/usr/bin/env python3
"""Gate da F1.3c (matriz + coleção): veredito com baseline de ruído do oráculo.

O contrato do comparador (platôs/chegadas exatos; rampas com tolerância) não
cobre o caso da senoide: o topo da onda repete 3 frames e o dt **medido** do
fork (19–25 ms por tick de universo) desloca 1–4 LSB ali — o próprio oráculo
não reproduz a si mesmo nesses frames (comprovado com duas capturas).

Critério (janela comum de 250 frames, alinhada pela primeira mudança):
  1. delta máximo do engine ≤ delta máximo do ruído do oráculo;
  2. nº de divergências do engine ≤ nº do ruído;
  3. toda divergência do engine tem uma divergência de ruído no mesmo canal
     em frame ±2 (é o mesmo ponto jitteroso).

Uso: python3 run-gate.py  (assume cpp-sine.csv, cpp-sine2.csv, rust-sine.csv)
"""
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
WINDOW = 250
FRAME_RE = re.compile(r"frame (\d+) canal (\d+): A=(\d+) B=(\d+) \(tolerado ≤(\d+)\)")


def load(path: Path):
    rows = []
    for line in path.read_text().splitlines()[1:]:
        if not line.strip():
            continue
        fields = line.split(",")
        if fields[2] != "0":
            continue
        rows.append(bytes.fromhex(fields[5]))
    return rows


def slice_from_change(rows, window=WINDOW):
    first = rows[0]
    start = next(i for i, row in enumerate(rows) if row != first)
    return rows[start:start + window]


def run_diff(a: Path, b: Path):
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "openlights-conformance", "--", "diff",
         str(a), str(b), "--universe", "0"],
        cwd=HERE.parent.parent.parent, capture_output=True, text=True,
    ).stdout
    summary = re.search(r"comparados (\d+) · delta máximo (\d+) · divergências (\d+)", out)
    divergences = [
        (int(m[1]), int(m[2]), int(m[3]), int(m[4]), int(m[5]))
        for m in FRAME_RE.finditer(out)
    ]
    return {
        "compared": int(summary[1]),
        "max_delta": int(summary[2]),
        "count": int(summary[3]),
        "divergences": divergences,
        "raw": out,
    }


def main():
    tmp = HERE / "tmp-slices"
    tmp.mkdir(exist_ok=True)
    for name in ("cpp-sine.csv", "cpp-sine2.csv", "rust-sine.csv"):
        rows = slice_from_change(load(HERE / name))
        header = "idx,host_ns,universe,seq,len,data_hex\n"
        out = [header]
        for i, row in enumerate(rows):
            out.append(f"{i},{i * 20_000_000},0,{i % 255 + 1},{len(row)},{row.hex()}\n")
        (tmp / name).write_text("".join(out))

    noise = run_diff(tmp / "cpp-sine.csv", tmp / "cpp-sine2.csv")
    engine = run_diff(tmp / "cpp-sine.csv", tmp / "rust-sine.csv")

    print("=== oráculo vs oráculo (ruído):")
    print(noise["raw"], end="")
    print("=== engine (Rust) vs oráculo:")
    print(engine["raw"], end="")

    problems = []
    if engine["max_delta"] > noise["max_delta"]:
        problems.append(f"delta máximo {engine['max_delta']} > ruído {noise['max_delta']}")
    if engine["count"] > noise["count"]:
        problems.append(f"divergências {engine['count']} > ruído {noise['count']}")
    noise_points = {(f, c) for f, c, _, _, _ in noise["divergences"]}
    for frame, channel, a, b, allowed in engine["divergences"]:
        if not any((frame + d, channel) in noise_points for d in (-2, -1, 0, 1, 2)):
            problems.append(
                f"frame {frame} canal {channel} (A={a} B={b}) sem ruído equivalente"
            )

    print("=== veredito do gate:", end=" ")
    if problems:
        print("FALHOU")
        for problem in problems:
            print("  -", problem)
        return 1
    print("PASSOU (divergências ⊆ ruído do próprio oráculo)")
    print(f"  engine: {engine['count']} divergências · delta máx {engine['max_delta']}")
    print(f"  ruído:  {noise['count']} divergências · delta máx {noise['max_delta']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
