# Ações destrutivas do SETUP sem confirmação (excluir fixture em lote, excluir por linha, reset universo)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: confirmação em 2 toques inline (padrão da célula/issue 22) em **excluir em lote** (BulkBar mostra "excluir N aparelhos? cenas que os usam perdem os valores"), **excluir por linha** (TechRow), **reset universo** (DeskView: "soltar todos os canais?") e **resolver automático** (ConflictAlert: "reendereça todas as fixtures do show") — o 1º toque arma, ✕ cancela sem emitir.
- **Arquivos**: `ui/src/setup/tech/BulkBar.tsx`, `ui/src/setup/tech/TechTable.tsx`, `ui/src/setup/desk/DeskView.tsx`, `ui/src/setup/patch/ConflictAlert.tsx`; testes `setup.test.tsx`/`setup-s4.test.tsx` atualizados (1º toque não emite).
- **Verificação**: `npm --prefix ui test` → 83 verdes; `npx tsc -b` → limpo.
- **Gotchas**: **importar `.qxf` com nome existente** (host sobrescreve em silêncio) ficou em aberto — exige decidir a confirmação no picker; fora do aceite, seguir como follow-up se o Eric quiser. Reuso do padrão inline, sem modal novo.
- **Próximo**: nil — fechada. Verificação visual no app real segue acumulada.

## Contexto

O console adotou confirmação em 2 toques para apagar célula (issue 22 — `confirm`/`prompt` não existem no WebView2). No SETUP as ações destrutivas são de 1 clique:

- **Excluir em lote** (`ui/src/setup/tech/BulkBar.tsx:30-37` → `TechView.deleteSelected`, `ui/src/setup/tech/TechView.tsx:48-54`): apaga todas as selecionadas sem confirmação. `fixture.delete` **limpa cenas e heads** (`packages/protocol/README.md`) — não há undo.
- **Excluir por linha** (`ui/src/setup/tech/TechTable.tsx:238-245`): 1 clique, sem confirmação.
- **Reset universo** do DESK (`ui/src/setup/desk/DeskView.tsx:99-106`): 1 clique, solta todos os canais do universo.
- **Resolver automaticamente** o conflito (`ui/src/setup/patch/ConflictAlert.tsx:37-42` → `SetupScreen.resolve`): reendereça **todas** as fixtures do show com 1 clique, sem confirmação (e sem desfazer).
- **Importar `.qxf` com nome existente**: o host sobrescreve a definição em silêncio (`apps/cli/src/lib.rs:1053-1069`) — decidir confirmação.

## Escopo

- Padrão de confirmação do repo (2 toques como a célula, ou modal pequeno — decidir) para o lote e para a linha; o reset universo idem.
- Mostrar o alcance ("2 aparelhos · cenas que usam eles perdem os valores" — o protocolo diz que `fixture.delete` limpa cenas).

## Aceite

- Excluir em lote/linha e reset universo pedem confirmação; cancelar não emite o comando.
- Testes de UI: primeiro clique não emite `fixture.delete`/`simpledesk.reset`.

Refs: `issues/22-destino-telas-antigas.md` (padrão 2 toques), `packages/protocol/README.md` (`fixture.delete`).
