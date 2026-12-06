# 08 — Funções em grid: criar/apagar EFX, apagar cue

Type: task
Status: done

## Relatório — 30/nov/2026

- **Grid**: SETUP › Funções virou um **grid de cards** (2–3 colunas conforme a largura) com busca, badge de tipo (`CUE`/`EFX`/`SEQ`), indicador **Rodando** e ações **Editar**/**Apagar**. Cue lists e EFX têm seções próprias; card vazio mostra o estado vazio.
- **Criar EFX**: botão **+ EFX** → `efx.create {name}` cria um EFX vazio com Circle/Parallel/Loop, Width/Height 127, duração 10 s e sem fixtures; o editor abre pelo evento `efx.created` e já permite adicionar fixture/head. Cue list vazio continua por **+ Cue list**.
- **Apagar**: **Apagar** arma no card e **Confirmar** (2 toques, com ✕ para cancelar) manda `function.delete`, tanto para cue lists quanto para EFX. O host agora **para a função antes de esquecê-la** (`timer.stop_function`), limpa células do console/faders e reemite as listas.
- **Arquivos**: `packages/engine/src/edit.rs` (`efx_create`), `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs` (`efx.create`, delete para a função), `ui/src/{protocol,store}.ts`, `ui/src/setup/functions/FunctionsView.tsx` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 175, protocol 31, cli 24, artnet 32, conformance 10; `npm --prefix ui test` → 107; `npx tsc -b` limpo; `npm run build` ok. Smoke WS real no `Legacy`: criar EFX (0 fixtures) → criar cue → apagar EFX → apagar cue → salvar; arquivo final sem as funções de teste.
- **Próximo**: validar visual no app real (grid em larguras diferentes, criação de EFX com fixtures, apagar cue/EFX com célula vinculada) e conferir no fork.
- **Fora do v1**: apagar também as Scenes dos passos de um cue list gerado (o `function.delete` remove só a função; as cenas ficam); criar EFX já com fixtures/outro algoritmo; apagar em lote; runtime do tipo `Sequence`.

## Escopo

Completar o gerenciador de Funções com criação de EFX, exclusão de cue/EFX com confirmação e uma apresentação em grid.
