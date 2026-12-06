# Criar/remover universos (o "+ NOVO UNIVERSO" da régua segue desabilitado)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: `patch.add_universe` / `patch.remove_universe` novos (schema/dispatch/host/engine `patch_add_universe`/`patch_remove_universe`) — cria `<Universe Name ID>` vazio no `<InputOutputMap>`, reemite `patch.list` e reinstancia o timer. A régua do SETUP tem **+ Novo universo** ativo e **×** para remover (2 toques inline). A store passa a derivar `state.universes` do `patch.list` (fonte única), o que também resolve parte da issue 45.
- **Arquivos**: `packages/engine/src/edit.rs` (+teste), `packages/protocol/src/schema.rs`/`dispatch.rs` (+ `patch_universes_info` público, +testes), `apps/cli/src/lib.rs` (+ `patch_list_event`, +teste de host), `packages/protocol/README.md`, `ui/src/protocol.ts`, `ui/src/store.ts`, `ui/src/setup/patch/UniverseRuler.tsx`, `ui/src/setup/SetupScreen.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: cargo (engine/protocol/cli) → 135/24/15 verdes; `npm --prefix ui test` → 85; `npx tsc -b` → limpo.
- **Gotchas**: decisão do Eric — remover com fixtures **recusa** (erro visível pela issue 32), nada é realocado; o último universo do show também não sai. `patch.list` com universos nomeados é a fonte de verdade da contagem; o `universes` do `event.state` segue só para o boot.
- **Próximo**: nil — fechada. Verificação visual no app real segue acumulada.

## Contexto

A régua mostra `+ NOVO UNIVERSO` desabilitado com `title="TODO: universos fixos no engine v1"` (`ui/src/setup/patch/UniverseRuler.tsx:97-104`) — o design (quadro 04) tem o botão ativo. A issue 08 registrou o TODO; a régua, o modal de saídas e o DESK já leem `state.universes`/`patch.list` (1–2 universos do `.qxw`).

## Escopo (decidir)

- **Engine/host**: como criar/remover um universo no documento (bloco `<Universe>`/`patch.set_output` já existe — falta o ciclo de vida: adicionar e remover) e o que acontece com fixtures/endereços ao remover (bloquear com fixtures ou mover?).
- **Protocolo**: comando (ex.: `patch.add_universe`/`patch.remove_universe`) + evento/`patch.list` atualizado.
- **UI**: habilitar o botão, aba nova na régua; remover universo com confirmação (issue 40).

## Aceite

- Criar universo 2 → aba `UNIVERSO 2` na régua, DESK e SAÍDAS listam; round-trip no `.qxw`.
- Remover com fixtures → recusa com erro visível (issue 32) ou realoca (decidir).

Refs: `issues/08-s3-setup-simples.md` (TODO), `issues/18-saidas-protocolo-status.md`.
