# 06 — E6: Auto-Bootstrap Paramétrico Pós-Patch

Type: task
Status: done

## Relatório — 01/dez/2026

- **`console.bootstrap`** (SETUP › Show ▾ › **Base do show**): cria de forma
  idempotente **All Fixtures**, um grupo por modelo, **Odd/Even**, paletas de
  cor suportadas pelo rig (Branco/Quente/Frio/Vermelho/Verde/Azul/Magenta/UV),
  posições base (Center/Front/Up/Crossed/Fan Out, só com Pan/Tilt) e
  Beam/Shutter (Open/Strobe Slow/Med/Fast, só com Strobe).
- **Bancada**: Group Masters dos grupos principais nos primeiros slots livres,
  Speed Master no slot 6 (50%) e Size Master no slot 7 (100%); nunca sobrescreve
  fader/grupo/paleta já existente.
- **Arquivos**: `packages/protocol/src/{schema,dispatch}.rs` + `README.md`,
  `apps/cli/src/lib.rs`, `ui/src/setup/{SetupHeader,SetupScreen}.tsx`,
  `ui/src/protocol.ts` (+ teste de idempotência no host).
- **Verificação**: `cargo test --workspace` verde (cli 32); UI 143.
- **Próximo**: validar no app real criar um show, patchar 4 Pars + 4 Movings e
  clicar em **Base do show**.
