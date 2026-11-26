# UPDATE e STORE sobre célula ocupada

Type: implement
Status: in progress (STORE sobre célula ocupada feito; UPDATE pendente)
Blocked by: — (a 12 fechou; a semântica de célula ocupada é o que falta)

## Contexto

Na referência, STORE armado grava "numa célula do console"; a v1 só grava em célula vazia (cria cena nova) e o UPDATE do dock fica desabilitado (`issues/03`, `issues/07`).

## Escopo

Semântica completa de programação por célula:

- STORE em célula ocupada (substituir/recriar a cena vinculada; confirmação?).
- UPDATE: atualizar a cena de origem carregada no programmer (só os canais alterados; comportamento de "só alterados vs. todos" a decidir), e UPDATE de paleta se a origem for paleta.
- Rastrear "cena carregada no programmer" (hoje o programmer é anônimo).
- Vínculo célula↔função depende de `issues/12`.

## Em aberto

- Confirmação para sobrescrever (o design não mostra diálogo).
- STORE de **paleta** (gravar valores como paleta nova) — a referência só fala em célula; QLC5 permite; decidir.

Refs: `issues/05-e2b-programmer.md`, `issues/12-persistencia-pagina-console.md`.

## Relatório — 26/nov/2026

- **Mudou**: STORE sobre célula ocupada reescreve a cena vinculada (mesmo id/nome) em vez de criar outra; antes a cena anterior ficava órfã e reaparecia preenchendo outra célula.
- **Arquivos**: `crates/engine/src/edit.rs` (`console_cell_scene`, `scene_clear_values`), `crates/cli/src/lib.rs` (`ProgrammerStore`), `ui/src/console/grid/PlaybackGrid.tsx`.
- **Verificação**: `cargo test --workspace` → verde (engine 124, cli 9); `npm --prefix ui test` → 61; `npx tsc -b` (ui) → limpo; grafo conferido contra `cargo metadata` (nós/arestas idênticos).
- **Gotchas**: `Workspace::load` recebe **XML**, não caminho (usar `include_str!`). Suposição adotada: STORE sobre célula ocupada **substitui** a cena (sem diálogo — o design não mostra).
- **Próximo**: UPDATE do dock (exige rastrear a "cena carregada no programmer") e STORE de paleta.
