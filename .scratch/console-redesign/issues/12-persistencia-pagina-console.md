# Persistência da página de console (slots, páginas, vínculo no .qxw)

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

A grade da referência tem `PLAYBACK · PÁGINA 1`, células numeradas estáveis (01, 02, 04, 06… com vazios no meio) e meta `12/48 CENAS`. Na v1 a numeração é sequencial e não há paging (issue 03).

## Escopo

Modelo persistente do console: páginas, slots numerados, ordem e vínculo `célula ↔ função` gravados no `.qxw` como bloco opcional (compatível: arquivo antigo carrega sem o bloco → grade sequencial). Definir:

- Formato do bloco (candidato: elemento próprio no `VirtualConsole` ou no `Engine`; espelhar o que a fork vier a fazer para escrita em paridade quando existir).
- Capacidade por página (design mostra 48), navegação de páginas, slots vazios nomeados.
- Migração/ida-e-volta: R1/R3 + R5 (nada perdido).

## Em aberto

- Página do console = frame da VC? (decisão de arquitetura; conversa com o esforço `.scratch/virtual-console`).
- "12/48 CENAS": confirmar significado com o Eric na hora de especificar.

Refs: `issues/03-s1-show-live.md`, `issues/13-update-store-celula-ocupada.md`.
