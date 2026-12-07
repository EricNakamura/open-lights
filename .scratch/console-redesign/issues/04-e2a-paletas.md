# E2a · Paletas (porte do core `QLCPalette` + protocolo)

Type: implement
Status: done
Blocked by: —

## Escopo

Portar o núcleo de `QLCPalette` (ADR-0004): modelo, round-trip `.qxw` e resolução de valores por fixture (`values_from_fixtures`). Dá base para os pools CORES / POSIÇÕES & EFEITOS (aplicação em seleção vem na E2b).

## Notes

- **Modelo** (`packages/engine/src/palette.rs`, novo): `Palette { id, type, name, value, fanning? }` com:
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

## Entrega (22/nov/2026)

- **`packages/engine/src/palette.rs`**: `PaletteKind` (nomes do `Type` do fork), `Palette::from_element` (`ID` obrigatório), `rgb()` (`#rrggbb`/13 chars), `wauv()`, `level()` (Dimmer/Zoom), `pan_tilt()` e `values_from_fixtures` — **Dimmer** (master + dimmers de head) e **Color** (RGB, CMY convertido e W/A/UV via `head_channel_number(Group::Intensity, Colour)`), sem fanning. Pan/Tilt ficam vazios até a issue 21 (degrees→DMX).
- **Protocolo**: `query.palettes` → `palettes.list {id, type, name, value}` (valores crus); `palettes` no `DispatchContext`, refrescado no setup/load/edit como o patch e os grupos.
- **UI**: `Pools` consome `palettes.list` — CORES como swatches 36×36 (6 colunas, `#rrggbb` do Value) e POSIÇÕES & EFEITOS como linhas 254×30 (todos os tipos ≠ Color, incl. Dimmer na v1); seleção visual (âmbar) como os grupos, sem aplicar ainda (E2b). `query.palettes` no welcome.
- **Testes**: 3 engine (parse/valores R1/R3 + `values_from_fixtures` no MiniLED 6ch + round-trip do `<Palette>`), 1 protocolo (`palettes.list`) e 1 UI (`show.test` swatches/linha de posição). Rust 186 verdes; UI 24 verdes.
- **QA**: projeto de teste com 9 paletas (`/tmp/palettes.qxw`, cópia do Legacy + paletas) — pools renderizam 6 cores e 3 posições a 1920×1080.
