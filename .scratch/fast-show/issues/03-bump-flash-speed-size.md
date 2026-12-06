# 03 — E3: Bump/Flash Pads + Speed & Size Masters

Type: task
Status: done

## Relatório — 01/dez/2026

- **Flash por fader**: botão Flash em cada tira do PLAYBACK (pointer capture;
  `pointerup`/`pointercancel`/`pointerleave` desligam) e **F1–F8** no teclado
  (`keydown` liga, `keyup` desliga). `console.fader_flash { slot, active }`
  guarda o valor anterior e restaura no release.
- **Speed Master**: novo modo de fader (`speed_master`) com curva
  `4^(2x-1)` (0 = freeze, 50% ≈ 1×, 100% = 4×); aplicado a EFX (avanço do
  padrão), RGBMatrix (`speed_multiplier`/`paused`).
- **Size Master**: novo modo (`size_master`); 0% centraliza Pan/Tilt em 127,5 e
  zera Dimmer/RGB, 100% = amplitude cheia.
- **Bancada**: badges `SPD`/`SZE`, marca central no Speed Master, e o
  `FaderConfigModal` ganhou os dois modos.
- **Arquivos**: `packages/engine/src/{workspace,edit,mastertimer,efx}.rs`,
  `packages/protocol/src/{schema,dispatch}.rs` + `README.md`,
  `apps/cli/src/lib.rs`, `ui/src/console/bank/{Bank,FaderConfigModal}.tsx`,
  `ui/src/console/useConsoleHotkeys.ts`, `ui/src/protocol.ts` (+ testes).
- **Verificação**: `cargo test --workspace` verde (engine 182); UI 143.
- **Próximo**: validar no app real o Circle com Size 0% (para no centro) e
  Speed 0% (freeze sem resetar a fase).
