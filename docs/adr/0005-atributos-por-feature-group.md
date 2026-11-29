# Atributos por feature group (páginas do programmer à la grandMA3)

O `.qxf` do QLC+ identifica cada canal por `Group` (Intensity, Pan, Tilt, Colour, Gobo, Shutter, Beam, Prism, Speed, …), `Colour` primária e **preset** (`PositionPan`, `IntensityRed`, `BeamZoomSmallBig`, `GoboWheel`, `ShutterStrobeSlowFast`, `SpeedPanSlowFast`…). O `Group` é grosso demais para páginas de encoders: `Intensity` mistura dimmer e RGB, `Beam` mistura zoom e focus, `Gobo` mistura wheel e index.

Decisão: o **preset do `.qxf` é a identidade do atributo**, colapsando variantes de direção (`BeamZoomSmallBig`/`BigSmall` → `Zoom`; a variante vira `inverted` no canal) e aliases (`PositionXAxis`/`YAxis` → `Pan`/`Tilt`); `*Fine` é o LSB do mesmo atributo (16-bit). Cada atributo pertence a um **feature group** (Dimmer, Position, Color, Gobo, Beam, Focus, Control, Shapers, Video — `crates/engine/src/fixture_features.rs`) que vira uma **aba do programmer**. Canal sem preset cai no nome e, por último, no `Group`.

O atributo é **derivado** — não há campo novo no `.qxw`/`.qxf` (paridade preservada; R5). O protocolo carrega a unidade humana: **graus** para Pan/Tilt (curso `PanMax`/`TiltMax`) e **%** para o resto; o engine converte para DMX 8/16-bit e aplica a inversão da variante, de modo que o encoder mostre a semântica física (0 % = lento/estreito/near). Escrita uniforme pela seleção (`programmer.set_attribute`), como o drawer já fazia; valores individuais por fixture ficam para depois.

O pad Pan/Tilt em graus saiu do drawer do programmer (a página Position já mostra graus) e ficou em `ui/src/console/tools/PositionPad.tsx` como ferramenta não montada.

**Status**: accepted (29/nov/2026)
