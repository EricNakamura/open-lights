# UPDATE e STORE sobre célula ocupada

Type: implement
Status: done (26/nov/2026)
Blocked by: — (a 12 fechou; a semântica de célula ocupada é o que falta)

## Relatório — 26/nov/2026 (UPDATE)

- **Mudou**: UPDATE do dock — carregar a cena no programmer (item "Carregar no programmer" no menu de contexto da célula) e gravar de volta **só os canais alterados** desde o load; o programmer passou a rastrear a cena de origem (`origin`). De quebra: STORE/UPDATE reemitem `programmer.state` (a UI ficava com os valores velhos depois do STORE).
- **Arquivos**: `packages/engine/src/{programmer,mastertimer}.rs`, `packages/protocol/src/{schema,dispatch}.rs`, `packages/protocol/README.md`, `apps/cli/src/lib.rs`, `ui/src/{protocol.ts,store.ts}`, `ui/src/console/{Shell,SideDock}.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/drawer/ProgrammerDrawer.tsx` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 126, protocol 24, cli 10 verdes; `npm --prefix ui test` → 63; `npx tsc -b` limpo. QA WS real (Legacy.qxw): load «MiniLED BLUE» (32 valores) → alterar 0,2 → UPDATE → só esse canal mudou (os 31 conferidos um a um) → save → reabrir → valor persistido.
- **Gotchas**: "só alterados" = merge — canal solto no programmer volta ao valor da cena (não remove o canal da cena); sem cena carregada ou sem alteração o UPDATE responde `error` (a UI não mostra erros ainda — botão fica desabilitado sem origem); cena de origem apagada → erro até um CLEAR; CLEAR abandona a origem.
- **Próximo**: paleta (STORE/UPDATE com origem paleta) foi **movida para a issue 21** — decidir com o Eric onde vive a edição de paleta antes de codar.

## Relatório — 26/nov/2026 (STORE sobre célula ocupada)

- **Mudou**: STORE armado sobre célula ocupada reescreve a cena vinculada (mesmo id/nome) em vez de criar outra (antes ficava órfã).
- **Arquivos**: `packages/engine/src/edit.rs` (`console_cell_scene`, `scene_clear_values`), `apps/cli/src/lib.rs` (`ProgrammerStore`), `ui/src/console/grid/PlaybackGrid.tsx` (+ testes).
- **Verificação**: `cargo test --workspace` verde (engine 124, cli 9); `npm --prefix ui test` → 61.
- **Gotchas**: decisão assumida (o design não mostra diálogo): sobrescrever **substitui**, sem confirmação.
- **Próximo** (à época): UPDATE — feito no relatório acima.

## Contexto

Na referência, STORE armado grava "numa célula do console"; a v1 só grava em célula vazia (cria cena nova) e o UPDATE do dock fica desabilitado (`issues/03`, `issues/07`).

## Escopo

Semântica completa de programação por célula:

- STORE em célula ocupada (substituir/recriar a cena vinculada; confirmação?).
- UPDATE: atualizar a cena de origem carregada no programmer (só os canais alterados; comportamento de "só alterados vs. todos" a decidir), e UPDATE de paleta se a origem for paleta (**movido para `issues/21`**).
- Rastrear "cena carregada no programmer" (hoje o programmer é anônimo).
- Vínculo célula↔função depende de `issues/12`.

## Decisões (26/nov/2026, com o Eric)

- Sem confirmação ao sobrescrever (o design não mostra diálogo) — vale para STORE e UPDATE.
- UPDATE grava **só os canais alterados** desde o load (o STORE sobre a própria célula já cobre "todos").
- Carregar a cena no programmer = item "Carregar no programmer" no menu de contexto da célula; a seleção vira as fixtures da cena.
- UPDATE/STORE com **origem paleta** → `issues/21` (decidir onde vive a edição de paleta antes de codar).

Refs: `issues/05-e2b-programmer.md`, `issues/12-persistencia-pagina-console.md`.

## Comments

- **26/nov/2026 — QA de interface**: o gotcha "a UI não mostra erros ainda" (UPDATE recusado silencioso) virou a `issues/32`; o drawer não reflete os valores carregados (parece que o load não aconteceu) — `issues/30`.
