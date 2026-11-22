# Blind por-programmer (edição invisível)

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

A E3 da v1 congela **toda** a saída ("SAÍDA CONGELADA"), que é o que o design desenha — mas blind de console costuma significar "programar sem afetar a saída ao vivo" (o programmer não vai pro DMX, o show continua). Registrado como aceito na v1 (`map.md` §Decisões, 5).

## Escopo

Separar os dois conceitos:

- **BLIND (congelar)**: comportamento atual (E3) — vira um "freeze" explícito.
- **Blind de edição**: só a camada do programmer (E2b) sai do cálculo de universos enquanto ligado; cenas/sliders seguem no fio. É o modo para gravar células durante o show.

UI: o quê o BLIND do dock faz em cada modo (LIVE vs EDIT)? (no EDIT parece ser edição invisível; no LIVE, congelar). Confirmar com o Eric.

Refs: `issues/06-e3-blind.md`, `issues/05-e2b-programmer.md`.
