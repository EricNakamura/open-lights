# Corpus `.qxw`/`.qxf` real

Type: research
Status: resolved

## Question

Levantar exatamente o que a compatibilidade com **os projetos reais do Eric** exige do engine Rust: estrutura do XML de `.qxw` (`Doc::loadXML`/`saveXML`), fixture defs (`.qxf`), e os elementos que aparecem nos arquivos reais — incluindo as extensões do fork (ex.: `SpeedMultiplier`, transição global, endereços sobrepostos).

Localizar e inventariar os arquivos existentes na máquina (ex.: `~/www/qlcplus-LEGACY/build/NewProject.autosave.qxw`, `~/Documents`, outras pastas plausíveis). Se o corpus for fino, listar exatamente quais arquivos pedir ao Eric. Requisito: round-trip (carregar → salvar → o fork abre sem perda).

Documento em `.scratch/web-version/research/03-corpus-qxw.md`; ao resolver, `## Answer` aponta.

## Answer

Documento: `.scratch/web-version/research/03-corpus-qxw.md`

- **Corpus encontrado e suficiente para o v1** (16 arquivos): projeto de produção `~/Documents/Legacy.qxw` (fork 4.14.5 GIT: 9 fixtures, 18 Scenes, 3 RGBMatrix em Lua, 4 FixtureGroups, 4 ChannelsGroups, VC com Frames/Buttons/SpeedDials/1 Slider); `~/Downloads/legacy.qxw` salvo pelo **QLC+ 5.2.2** (dialeto QLC5: `Adjust`, `SoloFrame`, `Multipage`, `FxItem`, EFX); autosave e `test-patch.qxw` (teste de sobreposição); `Sample.qxw`; 2 `.qxf` reais (MiniLED, em 4 cópias/variantes); 2 scripts RGB `.lua`; bundle `~/QLC+.app` com `FixturesMap.xml` (1730 defs).
- **Extensões do fork no formato** (5 no XML, verificadas por `git diff f442b9882..HEAD`): `Algorithm Type="RGBLua"`, `<SpeedMultiplier>` (só se ≠1.0), `SliderMode=GlobalTransition` (não persistido — estado de runtime), `<Preset ... Factor>` no SpeedDial (só se ≠0), `<Properties><Grid X Y Visible Snap/></Properties>` (X/Y = tamanho da célula; default 10–20 px). Mais 1 de modelo: endereços sobrepostos permitidos (primária = primeira adicionada).
- **Esquema completo levantado** por leitura de `doc.cpp`/`app.cpp`/`fixture.cpp`/`scene.cpp`/`rgbmatrix.cpp`/`universe.cpp`/`vc*.cpp`/`qlcfixturedef.cpp`, com tabelas por elemento e regras (o que é opcional, o que é reescrito em ordem fixa, o que é podado no load).
- **Round-trip definido como semântico** (R1 idempotência, R2 DMX, R3 mesmos avisos, R4 preservação, R5 conteúdo legível-mas-não-modelado volta opaco) + 9 perdas conhecidas e aceitas + 21 casos de canto com comportamento esperado.
- **Achados que mexem no desenho**: resolução de defs = usuário → `FixturesMap.xml` → `Manufacturer-Model.qxf` na pasta do projeto; scripts RGB resolvidos pelo **nome declarado** no `.lua` (usuário ganha do sistema); `Output @Line` do Art-Net é **índice de interface** (frágil entre máquinas — casar pela `Name`/IP); `UniverseChannels` é cache de runtime que aparece/desaparece entre saves.
- **Pedir ao Eric** (§5): `.qxw` de cada local, um projeto com Chaser/CueList, um com 2º universo patcheado, `.qxf` de outros equipamentos, e a decisão sobre manter o dialeto QLC5 abrindo. Nota: o fork já embute o *WebAccess* HTTP do upstream (`-w`) — precedente mais próximo do Open Lights.
