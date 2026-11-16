# F0.7 — Runner headless

Type: implement
Status: done
Blocked by: 02, 03

## Escopo

`cli`: carrega `.qxw`, roda N ticks, grava captura CSV. Ref.: `docs/plano-de-construcao.md` F0.

## Notes

- `crates/cli` (binário `openlights`): **`check --project`** (carrega e resume o projeto — testado no `Legacy.qxw`: 9 fixtures, 21 funções, 4 universos) e **`soak [--ticks N] [--capture]`** (mede o relógio real: taxa, percentis de dt, CSV).
- **Soak real (macOS)**: 1000 ticks · 20,00 s · **49,99 Hz** (p50 20,0 ms; min 15,3 / p99 24,8) — captura em `notes/soak-macos.csv`.
- O subcomando `run` (dirigir o engine e capturar DMX por tick) chega com a F0.4/F0.6.
