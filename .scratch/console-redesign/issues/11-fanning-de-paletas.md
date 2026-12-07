# Fanning de paletas

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: `values_from_fixtures` aplica fanning (porte de `qlcpalette.cpp:310-757`): `valueFactor` (Flat/Linear/Sine/Square/Saw — Saw é no-op no fork, portado fiel), ordenação por posição (X/Y/Z asc/desc/centered com `partial_cmp` estável e desempate por coordenada) e valor por tipo (Dimmer `d + (fan − d)·factor`; Color interpola até o `FanValue` `#rrggbb`; Pan/Tilt/PanTilt offset `int(fanValue·factor)`, com sinal nos centered).
- **Posições**: `Doc` parseia `<Monitor><FxItem>` (item base: sem `Head`/`Linked`) → `fixture_position(id)`; sem `<FxItem>` a posição é a origem (mesmo comportamento do `MonitorProperties` vazio do fork).
- **Atributos**: `Palette` lê `Fan`/`Layout`/`Amount`/`FanValue` (`from_element`); defaults do fork (Flat/XAscending/100).
- **Decisão**: UI de defs de fanning fica **fora do v1** (o design não tem; paletas com fanning vêm do `.qxw` e agora aplicam certo). Sem mudança de protocolo.
- **Arquivos**: `packages/engine/src/palette.rs`, `packages/engine/src/doc.rs` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 131 (5 testes novos: parse dos atributos, Linear dimmer com ordem por posição, Color interpolada, Centered, Pan com offset), demais crates inalterados.
- **Gotchas**: divergência segura documentada no código — `sort_by` estável (o `std::sort` do fork não é); o caso "fixture tipo Dimmer → canal 0" do fork não foi portado (nosso `master_intensity_channel` cobre dimmers sem def).
- **Próximo**: issue 14 (assistente).

## Contexto

Paletas do fork têm fanning (`Fanning/FanLayout/FanAmount/FanValue`): em vez de um valor único, distribuem valores entre as fixtures (gradiente de cor, offset de pan/tilt) por ordem/posição. A E2a preserva os atributos no round-trip mas **não aplica**.

## Escopo

Aplicar fanning em `values_from_fixtures` (porte de `qlcpalette.cpp:310-724`): layouts X/Y/Z asc/desc/centered usando posições do `<Monitor>` (hoje opaco no engine — provavelmente o bloqueio real), `valueFactor(progress)`, `fanningValue` por tipo (int para Dimmer/Pan/Tilt, QColor para Color).

## Em aberto

- Posições de fixture: parsear o `<Monitor>`/`MonitorProperties` do `.qxw` ou expor posição por head do grupo? (o layout centered depende disso).
- Interface pro usuário (onde se define fanning no console) — provavelmente nem entra no redesign v1.

Refs: `qlcpalette.cpp`, `.scratch/console-redesign/issues/04-e2a-paletas.md`.
