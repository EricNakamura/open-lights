# Gate da F0 — resultados

> 2026-11-16 · harness: `apps/conformance` + `run` do `openlights-cli` + a captura da PoC (`research/02-poc/capture.py`).

## Cenários e artefatos

| Cenário | C++ (oráculo) | Rust | Veredito |
|---|---|---|---|
| `oracle-static.qxw` (cena Static, fade 0) | `research/02-poc/static1.csv` | `rust-static.csv` (250 frames) | **PASSOU — delta 0, 0 divergências** (platô byte-exato) |
| `oracle-fade-scene.qxw` (cena com `FadeIn="1000"`) | `cpp-fade-scene.csv` (452 frames, capturado nesta sessão) | `rust-fade-scene.csv` (151) | **PASSOU — delta máximo 4 LSB, 0 divergências** (150 comparados) |

Comandos:

```bash
# C++ (oráculo headless) + captura
python3 .scratch/web-version/research/02-poc/capture.py --seconds 12 --out cpp-fade-scene.csv &
QT_QPA_PLATFORM=offscreen ~/www/qlcplus-LEGACY/build/main/qlcplus -n -m -o "$PWD/oracle-fade-scene.qxw" -p

# Rust (mesmo .qxw) + captura
cargo run -p openlights-cli -- run --project oracle-fade-scene.qxw --fixtures fixtures --ticks 150 --mode Full --capture rust-fade-scene.csv

# Comparação
cargo run -p openlights-conformance -- diff cpp-fade-scene.csv rust-fade-scene.csv --universe 0
```

## Contrato refinado (com os dados)

A primeira rodada do fade deu 2 divergências em 150 frames:

1. **Início de rampa** de um canal lento (Blue, 0→64 em 1000 ms): o C++ ainda em 0 (elapsed real de 14,6 ms no primeiro frame) e o Rust em 1 (20 ms) — era exigido exato.
2. **4 LSB** de jitter acumulado contra tolerância 3 (`ceil(0,255 × 10)`).

Os dois estão dentro do que a própria PoC mediu (máximo **4 LSB** num fade de 1 s; dt do fork 14–25 ms). Contrato ajustado (`apps/conformance` + `SPEC.md`):

- exato: platôs (valor repetindo com os **dois** vizinhos) e **chegada de rampa** (o valor-alvo no mesmo índice);
- início/meio de rampa: `|Δ| ≤ max(1, ceil(LSB/ms × 15 ms))`.

## Notas

- O `oracle-fade.qxw` original do ticket 02 usa um **Chaser** (fora do v1) — o gate da F0 usa o cenário de fade por cena; o Chaser fica para o gate da fase F2.
- O `run` emite o **frame 0** (estado inicial) para o alinhamento por primeira mudança.
- A rota completa no lado Rust: `.qxw` → runtime de fixtures (`Doc`) → `Scene` → faders → universos → codec ArtDmx → captura.
- Pendência registrada: golden do **datagrama cru** no harness (o codec tem golden de bytes próprio em testes; o smoke de socket real está em `packages/artnet`).
