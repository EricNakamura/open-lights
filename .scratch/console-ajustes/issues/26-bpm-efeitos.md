# 26 — BPM do show aplicável a efeitos (EFX e RGBMatrix)

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: EFX e RGBMatrix ganharam **Tempo** (Tempo/Batidas) como o cue list. Em Batidas a `Speed Duration` vira número de batidas e a duração efetiva é `duration × 60000/BPM` (conversão contínua, sem salto por batida; BPM 0 = 120, como o busk). Persiste em `<Tempo>` no `.qxw`; `efx.set_property` e `rgbmatrix.set_property` aceitam `tempo` (`Time`/`Beats`) e `efx.state`/`rgbmatrix.state` expõem `tempo`. Os dois editores mostram o seletor e, em Batidas, a Duração em batidas.
- **Arquivos**: `packages/engine/src/{efx,rgbmatrix,mastertimer,edit}.rs`, `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs`, `ui/src/protocol.ts`, `ui/src/console/modals/{EfxEditor,MatrixEditor}.tsx`, `ui/src/console/show.test.tsx`, `ui/src/screens/editors.test.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `cargo test --workspace` (sem os testes de socket) → engine 185, protocol 30, cli 31, artnet 21, conformance 10, viewer 6; `npm --prefix ui test` → 143; `npx tsc -b` limpo. Os 4 `server::tests`, 3 de artnet e o `host_starts_on_ephemeral_port_and_stops` do cli falham só por bind de socket no sandbox (pré-existentes).
- **Gotchas**: o `<Tempo>` do EFX/RGBMatrix é extensão nossa (o fork descarta ao salvar, mesma ressalva do `<ConsolePage>`). Em Batidas, `FadeIn`/`FadeOut` continuam em ms; só a Duração é em milésimos de batida.
- **Próximo**: no app real, pôr BPM 120 num EFX/matriz em Batidas, subir/baixar o BPM e Tap Tempo conferindo a aceleração, depois salvar/reabrir.

## Escopo

Hoje o BPM do show (TopBar / Tap Tempo) só alimenta o busk e o `<Tempo>Beats</Tempo>` do Chaser; EFX e RGBMatrix têm `Speed Duration` fixo em ms e não seguem o BPM. Dar aos dois uma opção **Tempo** (Tempo/Batidas) como a do cue list: em Batidas a duração vira número de batidas e o efeito acelera/desacelera junto com o BPM.

## Suposição adotada

- A duração em Batidas é contínua (converte para ms usando `60000/BPM` e avança a fase normalmente), em vez de contar batidas discretas — EFX/matriz são animações contínuas e o salto por batida ficaria tremido.
- BPM 0 em Batidas cai no padrão de 500 ms por batida (120 BPM), como o busk já faz (`ui/src/lib/music.ts`).
- O `<Tempo>` do EFX/RGBMatrix é extensão nossa no `.qxw` (o fork descarta ao salvar, mesma ressalva do `<ConsolePage>`).