# Fanning de paletas

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

Paletas do fork têm fanning (`Fanning/FanLayout/FanAmount/FanValue`): em vez de um valor único, distribuem valores entre as fixtures (gradiente de cor, offset de pan/tilt) por ordem/posição. A E2a preserva os atributos no round-trip mas **não aplica**.

## Escopo

Aplicar fanning em `values_from_fixtures` (porte de `qlcpalette.cpp:310-724`): layouts X/Y/Z asc/desc/centered usando posições do `<Monitor>` (hoje opaco no engine — provavelmente o bloqueio real), `valueFactor(progress)`, `fanningValue` por tipo (int para Dimmer/Pan/Tilt, QColor para Color).

## Em aberto

- Posições de fixture: parsear o `<Monitor>`/`MonitorProperties` do `.qxw` ou expor posição por head do grupo? (o layout centered depende disso).
- Interface pro usuário (onde se define fanning no console) — provavelmente nem entra no redesign v1.

Refs: `qlcpalette.cpp`, `.scratch/console-redesign/issues/04-e2a-paletas.md`.
