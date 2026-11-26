# UPDATE e STORE sobre célula ocupada

Type: implement
Status: needs-triage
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
