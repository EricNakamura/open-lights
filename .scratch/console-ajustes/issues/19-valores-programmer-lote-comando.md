# 19 — Valores do programmer em lote: um comando por cena

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: novo `scene.set_values { ids, values }` (1 mensagem, 1 `scene_state` por cena); `ProgrammerValue` ganhou `Deserialize`; o dispatch valida todas as cenas antes de montar o pedido; `BatchValuesModal` envia uma vez.
- **Arquivos**: `packages/protocol/src/{schema,dispatch}.rs`, `packages/protocol/README.md`, `apps/cli/src/lib.rs`, `ui/src/protocol.ts`, `ui/src/console/modals/BatchValuesModal.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `cargo test -p openlights-cli scene_set_values` → ok; `cargo test -p openlights-protocol scene_set_values` → ok; `readme_documents_every_command_and_event` → ok; `npm --prefix ui test` → 129; `npx tsc -b` → limpo.
- **Gotchas**: `cargo test --workspace` tem 4 falhas de rede do sandbox (UDP/TCP), não relacionadas.
- **Próximo**: validar no app real com muitas cenas/valores.

## Escopo

"Valores do programmer…" grava em L cenas × V valores. Hoje são L×V comandos e
L×V eventos `scene_state` (cada um com a lista inteira de valores da cena).
Trocar por um comando de lote: **1 mensagem**, **1 evento por cena**.

## Causa

`BatchValuesModal` (`ui/src/console/modals/BatchValuesModal.tsx:21-31`) envia
`scene.set_value` dentro de dois `for`. No host, cada `SceneSetValue`
(`apps/cli/src/lib.rs:1306-1318`) faz `reload_scene` e emite `scene_state`
completo. A fila de comandos é drenada antes do tick de 50 Hz
(`apps/cli/src/lib.rs:763-793`).

Caso concreto: 40 fixtures com 10 canais = 400 valores; 30 cenas = 12.000
comandos e 12.000 eventos (dezenas de MB). A saída Art-Net pode travar e a UI
re-renderiza a cada evento.

## Correção

- Novo comando `scene.set_values { ids: number[], values: ProgrammerValue[] }`.
- `schema.rs`: variante + `name()`; `ProgrammerValue` ganha `Deserialize` (hoje
  só tem `Serialize`) ou o comando usa um struct próprio de valor.
- `dispatch.rs`: validar que **todos** os ids são cenas antes de montar o pedido
  (uma cena inválida não deve gravar metade); mapear para
  `EditRequest::SceneSetValues { scenes, values }`.
- `cli/lib.rs`: para cada cena, aplicar todos os pares com
  `edit::scene_set_value` (sem reload por par), depois `timer.reload_scene`,
  `set_project_dirty(true)` e um `scene_state` por cena.
- `packages/protocol/README.md`: documentar o comando e o evento (o teste
  `schema::tests::readme_documents_every_command_and_event` cobra).
- `ui/src/protocol.ts`: adicionar o comando; `BatchValuesModal` envia uma vez
  com `ids: sceneIds` e `values`.
- Sem mudar a semântica: merge por canal, só cenas.

## Aceite

- [ ] Rust: teste com 2 cenas × 2 valores → os 4 pares gravados, exatamente 2
  eventos `scene_state`, `project_dirty` true; cena não-Scene rejeitada antes de
  qualquer escrita.
- [ ] UI: `batch.test.tsx` passa a esperar **um**
  `scene.set_values { ids: [1, 2], values: [...] }` em vez de dois
  `scene.set_value`.
- [ ] `cargo test --workspace` verde; `npm --prefix ui test` verde;
  `npx tsc -b` limpo.

## Arquivos

`packages/protocol/src/schema.rs`, `packages/protocol/src/dispatch.rs`,
`packages/protocol/README.md`, `apps/cli/src/lib.rs`, `ui/src/protocol.ts`,
`ui/src/console/modals/BatchValuesModal.tsx`,
`ui/src/console/grid/batch.test.tsx`.
