# Blind por-programmer (edição invisível)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: os dois blinds ficaram separados — `engine.blind` continua o **freeze** da saída e o novo `programmer.blind { on }` tira **só a camada do programmer** do cálculo (valores staged ficam; cenas/sliders seguem no fio — o modo para gravar células durante o show). O dock resolve pelo modo (decisão assumida: **LIVE = congelar; EDIT = blind de edição**, era a pergunta em aberto) e o LED segue o estado do modo ativo.
- **Arquivos**: `packages/engine/src/mastertimer.rs` (`programmer_blind` + gate no `programmer_tick`), `packages/protocol/src/{schema,dispatch}.rs` (+ campo `blind` no `programmer.state`), `packages/protocol/README.md`, `ui/src/console/{SideDock,Shell}.tsx`, `ui/src/{protocol.ts,store.ts}` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 132 (teste novo: camada sai e volta com a cena no fio), protocol 24; `npm --prefix ui test` → 68 (novo: LIVE×EDIT do dock); `tsc -b` limpo.
- **Gotchas**: ligar/desligar o blind de edição re-mapeia a camada (tick sujo) sem perder os valores; freeze e blind de edição são independentes.
- **Próximo**: issues 18 (saídas), 23 (INV/SWAP/CURVA) e 21 (paletas).

## Contexto

A E3 da v1 congela **toda** a saída ("SAÍDA CONGELADA"), que é o que o design desenha — mas blind de console costuma significar "programar sem afetar a saída ao vivo" (o programmer não vai pro DMX, o show continua). Registrado como aceito na v1 (`map.md` §Decisões, 5).

## Escopo

Separar os dois conceitos:

- **BLIND (congelar)**: comportamento atual (E3) — vira um "freeze" explícito.
- **Blind de edição**: só a camada do programmer (E2b) sai do cálculo de universos enquanto ligado; cenas/sliders seguem no fio. É o modo para gravar células durante o show.

UI: o quê o BLIND do dock faz em cada modo (LIVE vs EDIT)? (no EDIT parece ser edição invisível; no LIVE, congelar). Confirmar com o Eric.

Refs: `issues/06-e3-blind.md`, `issues/05-e2b-programmer.md`.
