# 07 — E7: EFX/Matrix Inline no Programmer (Collection Transparente)

Type: task
Status: done

## Relatório — 01/dez/2026

- **Seção “+ Movimento / Efeito”** no drawer do programmer (só com seleção):
  Circle, Figure 8, Tilt Sine, Pan Sweep, Dimmer Sine, Sparkle e Color Pulse;
  controles inline de **Size**, **Speed**, **Phase** (0/90/180/360) e
  **Direction**.
- **Engine**: `programmer.set_effect`/`programmer.clear_effect` guardam o
  efeito no programmer e expõem em `programmer.state`. No STORE (célula ou
  fader), o host cria a Scene base + um EFX (algoritmo/Width/Height/Duration/
  StartOffset/Direction e fixtures) e agrupa os dois numa **Collection**
  (`edit::collection_create`), vinculando a Collection ao destino.
- **Arquivos**: `packages/engine/src/{programmer,mastertimer,edit}.rs`,
  `packages/protocol/src/{schema,dispatch}.rs` + `README.md`,
  `apps/cli/src/lib.rs`, `ui/src/console/drawer/ProgrammerDrawer.tsx`,
  `ui/src/{protocol,store}.ts` (+ testes).
- **Verificação**: `cargo test --workspace` verde; UI 143.
- **Próximo**: validar no app real selecionar movings, aplicar Ciano, ativar
  Tilt Sine e salvar num fader (um playback liga cor + movimento).
- **Limitação**: Dimmer/Color Pulse usam o EFX em modo PanTilt (o modo por
  fixture do EFX ainda não é editável pela UI).
