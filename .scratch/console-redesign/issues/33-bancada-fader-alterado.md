# Bancada não marca o fader alterado (nome/valor/handle vermelhos do quadro 02)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: a bancada fica vermelha (nome/valor/level/handle + `data-altered`) quando alguma fixture do grupo tem valor staged; o `ShowScreen` calcula os grupos alterados a partir de `programmer.values`.
- **Arquivos**: `ui/src/console/bank/Bank.tsx`, `ui/src/console/ShowScreen.tsx`, `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 80 verdes; `npx tsc -b` limpo.
- **Gotchas**: aproximação documentada — load de cena deixa o grupo vermelho (staged); CLEAR normaliza; o pós-UPDATE depende da decisão da issue 30.
- **Próximo**: —

## Contexto

O quadro 02 da referência mostra o fader FRONTAL com **nome/valor/handle vermelhos** quando há valores alterados (staged) — e a spec da issue 07 pediu isso. Não foi entregue: a `Bank` não lê o programmer (`ui/src/console/bank/Bank.tsx` recebe só `groups`, `client`, `height`).

## Escopo

- Marcar a bancada (vermelho, como o design) quando o escopo do grupo tem valor staged — `programmer.values` tem `(fixture, channel, value)`; o escopo do grupo vem de `groups.list.fixtures` (issue 15 transformou a bancada em master por grupo, então o mapeamento "slider da VC" da spec original não se aplica).
- Comportamento de referência (aproximação documentada): carregar cena no programmer deixa o grupo vermelho (os valores estão staged); CLEAR/UPDATE normalizam.
- Interage com a issue 30 (o que o drawer/valores mostram depois do UPDATE, quando os staged esvaziam).

## Aceite

- Grupo com valor staged → nome/valor/handle vermelhos; sem → visual normal.
- Teste de UI: `programmer.state` com valor de fixture do grupo muda a bancada; CLEAR volta.

Refs: quadro 02 (`research/01-referencia.md`), `issues/07-s2-show-edit-blind.md` (spec), `issues/15-bancadas-master-por-grupo.md`.
