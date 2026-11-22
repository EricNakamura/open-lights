# Paletas restantes: Shutter/Gobo/Zoom aplicáveis + edição de paletas na UI

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

A E2a resolve Dimmer e Color (e Pan/Tilt se os ranges entrarem); Shutter/Gobo/Zoom/Position3D ficam só listáveis, e a UI v1 não cria/edita paletas (pools são read-only). A referência tem o pool `POSIÇÕES & EFEITOS` — "efeitos" pedem ao menos Shutter/Zoom.

## Escopo

- `values_from_fixtures` para Shutter (faixa `a,b` → canal de shutter dentro da faixa), Gobo (canal gobo; valor = ?), Zoom, Position3D.
- Criação/edição/exclusão de paleta pela UI (onde? menu do pool? modal?) + comandos `palette.create/set_value/rename/delete` (com IDs pelo engine, padrão dos outros edits).
- Fanning: depende do `issues/11`.

## Em aberto

- No design não há UI de edição de paleta — conversar com o Eric onde ela vive (provável: STORE com origem "paleta" — `issues/13`).

Refs: `issues/04-e2a-paletas.md`, `qlcpalette.cpp` (Shutter/Gobo/Zoom).
