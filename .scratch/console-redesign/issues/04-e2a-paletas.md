# E2a · Paletas (porte do core `QLCPalette` + protocolo)

Type: implement
Status: ready-for-agent
Blocked by: —

## Escopo

Portar o núcleo de `QLCPalette` (ADR-0004): modelo, round-trip `.qxw` e resolução de valores por fixture (`values_from_fixtures`). Dá base para os pools CORES / POSIÇÕES & EFEITOS (aplicação em seleção vem na E2b).

## Notes

- **Modelo** (`crates/engine/src/palette.rs`, novo): `Palette { id, type, name, value, fanning? }` com:
  - `type` = `Undefined|Dimmer|Color|Pan|Tilt|PanTilt|Shutter|Gobo|Zoom|Position3D` (no C++ é bitfield `1<<n` — preservar a representação de escrita para round-trip fiel).
  - `value` cru com o formato do fork (`qlcpalette.cpp` load/save): `Color` = `#rrggbb` ou `#rrggbbwwaauv` (13 chars, rgb+WAV); `Pan/Tilt/Dimmer/Zoom` = número; `PanTilt`/`Shutter` = `a,b`; `Position3D` = `x,y,z`.
  - Fanning (`Fanning/FanLayout/FanAmount/FanValue`): parse + escrita preservados, **não aplicados** (issue 11).
  - Elemento de origem guardado para o round-trip R1/R3 (padrão do `workspace.rs`).
- **Workspace**: `palettes: Vec<Element>` (opaco) passa a ter superfície tipada — manter o elemento cru para escrita (R5) e tipar por cima (como `Fixture`).
- **`values_from_fixtures(&self, doc, fixtures) -> Vec<SceneValue>`** (porte de `qlcpalette.cpp:310` sem fanning):
  - `Dimmer`: masterIntensityChannel (quando fora de head) + `head_channel_number(head, Intensity, None)` por head.
  - `Color`: por head, `rgbChannels` (R/G/B) ou `cmyChannels` (C/M/Y); W/A/UV via `head_channel_number(head, Colour, Some(White/Amber/UV))` quando `wauv` presente (`#rrggbbwwaauv`). Usar `Group`/`Colour` do `channel_preset.rs`.
  - `Pan`/`Tilt`/`PanTilt`: requer `positionToValues(degrees) -> DMX` — checar se `fixture_def.rs` parseia ranges (Physical From/To em graus) do `.qxf`; **se não existir, entra nesta fatia** (com testes sobre os `.qxf` do corpus); senão Pan/Tilt ficam fora da aplicação (issue 21).
  - `Shutter/Gobo/Zoom/Position3D`: sem resolução na v1 (só listar).
- **Protocolo** (`schema.rs` + `dispatch.rs`): `query.palettes` → `palettes.list { palettes: [{ id, type, name, value, fanning? }] }` (valores crus + helpers derivados no cliente: swatch para Color; par para PanTilt). Edição/criação de paleta fica para a issue 21 — esta fatia é read-only sobre o documento.
- Sem UI nova aqui; os pools da 03/07 passam a consumir quando pronto.

## Critérios

- Parse + round-trip de `<Palette>` (todos os tipos, fanning preservado) — testes R1/R3.
- `values_from_fixtures` em fixture RGB e RGBW dos `.qxf` do corpus: Dimmer e Color corretos; Pan/Tilt com teste de degrees→DMX (ou explicitamente fora, atualizando a issue 21).
- `query.palettes` serializa o formato acima; `.qxw` sem paletas devolve lista vazia.
