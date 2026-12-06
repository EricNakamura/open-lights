# 01 — Portar o catálogo RGB do QLC+ para Lua e embutir no app

Status: resolved
Type: task
Issue: https://github.com/EricNakamura/open-lights/issues/1

## Pedido

Mais scripts para as matrizes: quadradas, em linha e em colunas. Decisão do
Eric: portar o catálogo do QLC+ e distribuí-lo embutido no app.

## Resultado

- 13 scripts em `resources/rgbscripts/`: `Fill`, `Stripes`, `One By One`,
  `Even/Odd`, `Opposite`, `Random Row`, `Random Column`, `Random Fill Row`,
  `Random Fill Column`, `Waves`, `Gradient`, `Fill From Center`,
  `Squares From Center` (todos `apiVersion = 2`, fase contínua).
- `bundle.resources` copia para `Contents/Resources/rgbscripts/`; o
  `--scripts` aceita vários diretórios (embutidos + usuário) no app, no
  `./openlights` e no CLI.
- Testes: `crates/engine/tests/rgb_scripts.rs` (carga, mapas em 8×8/8×1/1×8/5×3,
  fim de ciclo cheio, cobertura de linhas/colunas) e teste de dois diretórios
  no CLI.
- Fora do escopo: efeitos com estado pesado ou API v3 de cores (o engine não
  chama `rgbMapSetColors`). Detalhes em `../map.md`.
