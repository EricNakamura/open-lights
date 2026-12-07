# Atributos por feature group (páginas do programmer à la grandMA3)

O `.qxf` do QLC+ identifica cada canal por `Group` (Intensity, Pan, Tilt, Colour, Gobo, Shutter, Beam, Prism, Speed, …), `Colour` primária e **preset** (`PositionPan`, `IntensityRed`, `BeamZoomSmallBig`, `GoboWheel`, `ShutterStrobeSlowFast`, `SpeedPanSlowFast`…). O `Group` é grosso demais para páginas de encoders: `Intensity` mistura dimmer e RGB, `Beam` mistura zoom e focus, `Gobo` mistura wheel e index.

Decisão: o **preset do `.qxf` é a identidade do atributo**, colapsando variantes de direção (`BeamZoomSmallBig`/`BigSmall` → `Zoom`; a variante vira `inverted` no canal) e aliases (`PositionXAxis`/`YAxis` → `Pan`/`Tilt`); `*Fine` é o LSB do mesmo atributo (16-bit). Cada atributo pertence a um **feature group** (Dimmer, Position, Color, Gobo, Beam, Focus, Control, Shapers, Video — `packages/engine/src/fixture_features.rs`) que vira uma **aba do programmer**. Canal sem preset cai no nome e, por último, no `Group`.

O atributo é **derivado** — não há campo novo no `.qxw`/`.qxf` (paridade preservada; R5). O protocolo carrega a unidade humana: **graus** para Pan/Tilt (curso `PanMax`/`TiltMax`) e **%** para o resto; o engine converte para DMX 8/16-bit e aplica a inversão da variante, de modo que o encoder mostre a semântica física (0 % = lento/estreito/near). Escrita uniforme pela seleção (`programmer.set_attribute`), como o drawer já fazia; valores individuais por fixture ficam para depois.

**Presets por grupo (M4)**: a captura do programmer grava a codificação **nativa** do fork quando o grupo cabe nela (`Color` → `#RRGGBB[WWAAUV]`; `Position` → `PanTilt "pan,tilt"` em graus; `Dimmer`/`Gobo`/`Zoom` → nível/DMX cru) e, quando não cabe (`Focus`, `Beam` com mais de zoom, `Control`, `Shutter`/`Iris`), grava `Type=<grupo>` + `<AttributeValues><Attribute Name="…" Value="…"/></AttributeValues>`. A aplicação prefere o bloco quando presente; o fork descarta type/bloco que não conhece ao salvar (R5 aceita). O `Value` nativo continua sendo a ponte com o fork.

O pad Pan/Tilt em graus saiu do drawer do programmer (a página Position já mostra graus) e ficou em `ui/src/console/tools/PositionPad.tsx` como ferramenta não montada.

**Status**: accepted (29/nov/2026)
