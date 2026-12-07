# 05 — E5: Highlight / Fixture Walk

Type: task
Status: done

## Relatório — 01/dez/2026

- **Walk** na TopBar (habilitado com seleção): guarda a seleção, acende o
  focado (dimmer 100%, branco, Pan/Tilt 50%) e apaga os demais via camada do
  programmer; ←/→ e ‹/› percorrem; Esc ou **Sair** limpa o programmer.
- **Popover** no topo do SHOW: `3/8 · Nome · Univ · Addr` e os botões
  **Invert Pan / Invert Tilt / Swap P/T**.
- **Engine**: `fixture.set_invert { id, pan, tilt, swap }` grava um override
  runtime em `RuntimeFixture.invert` (não vai para o `.qxw`) e
  `position_to_values` aplica swap/invert; `fixtures.list` expõe `invert`.
- **Arquivos**: `packages/engine/src/{doc,mastertimer}.rs`,
  `packages/protocol/src/{schema,dispatch}.rs` + `README.md`,
  `apps/cli/src/lib.rs`, `ui/src/console/{TopBar,ShowScreen}.tsx`,
  `ui/src/console/ConsoleContext.tsx`, `ui/src/protocol.ts` (+ testes).
- **Verificação**: `cargo test --workspace` verde; UI 143.
- **Próximo**: validar no app real com 8 movings (→ oito vezes) e inverter o
  aparelho problemático sem sair da tela.
