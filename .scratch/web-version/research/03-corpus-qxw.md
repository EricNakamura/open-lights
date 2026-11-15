# Corpus `.qxw`/`.qxf` real — o que a compatibilidade exige do engine Rust

Ticket: `.scratch/web-version/issues/03-corpus-qxw.md`
Fonte de verdade: fork `/Users/ericbafa/www/qlcplus-LEGACY` (rev `93dbe6f7c`, 28 commits sobre o upstream `f442b9882`), lido em modo somente-leitura. Corpus localizado nesta máquina em 15/nov/2026.
Método: inventário dos arquivos reais + leitura dos leitores/escritores de XML do fork (`doc.cpp`, `fixture.cpp`, `scene.cpp`, `rgbmatrix.cpp`, `qlcfixturedef.cpp`, `qlcchannel.cpp`, `inputoutputmap.cpp`, `universe.cpp`, `virtualconsole.cpp` e widgets) + `git diff f442b9882..HEAD` para separar extensão do fork de comportamento upstream.

---

## Gist

1. **O corpus existe e é suficiente para o v1**: há um projeto de produção (`.qxw`), um projeto anterior em dialeto QLC5, um autosave, um arquivo de teste de sobreposição, o sample upstream, duas fixture defs reais (`.qxf`) e dois scripts RGB em Lua. Não é preciso pedir arquivos para começar — só para cobrir features que o v1 deixou de fora (chaser/cue list, 2º universo, etc.).
2. **O que o v1 precisa mesmo**: `Workspace` + `Engine` (`InputOutputMap`, `Fixture`, `FixtureGroup`, `ChannelsGroup`, `Function` dos tipos Scene/RGBMatrix) + `VirtualConsole` (Frame/Button/Slider/SpeedDial + Properties) + `SimpleDesk` vazio + `.qxf` + scripts `.lua`.
3. **Extensões do fork, verificadas por diff contra o upstream** — 5 no XML: `Algorithm Type="RGBLua"`, `SpeedMultiplier`, `SliderMode=GlobalTransition`, atributo `Factor` em `Preset` do SpeedDial e o bloco `<Grid X Y Visible Snap>` em `<Properties>` do VC; e 1 no modelo: endereços sobrepostos permitidos (sem mudança de XML).
4. **Round-trip "sem perda" tem de ser semântico, não byte a byte** — e o próprio fork é lossy em casos definidos (tags desconhecidas, `<Bus>` legado, valores de fixtures inexistentes, scripts JS, modos do QLC5). O alvo é igualar o fork, não superá-lo, e listar as perdas.
5. **Um risco imediato de divergência silenciosa**: o fork mapeia `SliderMode=Adjust` (dialeto QLC5, presente no corpus) para `Submaster`; e `GlobalTransition` **não é persistido** (é estado de runtime alimentado por um widget).
6. **Fora de escopo mas relevante**: o fork já embute o *WebAccess* HTTP do upstream (`-w`, `webaccess/src/webaccess.cpp`, 2002 linhas, HTML/JS em `Resources/Web/`) — UI web que fala com o engine C++; é o precedente mais próximo do Open Lights e serve de referência de comportamento, não de código.

---

## 1. Corpus inventariado

### 1.1 Projetos (`.qxw`)

| Arquivo | Origem / Creator | Tam. | Papel | Por que importa |
|---|---|---|---|---|
| `/Users/ericbafa/Documents/Legacy.qxw` | fork, `Version 4.14.5 GIT` (salvo 15/nov/2026 20:45) | 27 KB, 742 linhas | **Projeto de produção** | Corpus primário: 9 fixtures, 4 universos, 21 funções, 4 FixtureGroups, 4 ChannelsGroups, VC com 3 Frames/18 Buttons/3 SpeedDials/1 Slider, RGBMatrix em Lua, `SpeedMultiplier`, `Factor` em presets, `GlobalTransition` |
| `/Users/ericbafa/Downloads/legacy.qxw` | **QLC+ 5.2.2** (`CurrentWindow="FIXANDFUNC"`, salvo 20/jun/2026) | 26 KB, 764 linhas | Projeto anterior, dialeto QLC5 | Prova de migração: `SoloFrame`, `Multipage`/`Shortcut`, atributo `Page`, `<Input ID Universe Channel>`, `<PluginParameters UniverseChannels>`, EFX, `FxItem`/`StageItem`/`POV`, sem `SimpleDesk` nem `<Properties>` |
| `/Users/ericbafa/www/qlcplus-LEGACY/build/NewProject.autosave.qxw` | fork (autosave) | 2,9 KB | Esqueleto | Mostra o mínimo que o fork escreve: 1 Frame vazio, 1 Button, 1 Slider Playback, `<Properties><Grid X="20" Y="20" .../></Properties>` |
| `/Users/ericbafa/www/qlcplus-LEGACY/build/test-patch.qxw` | fork (arquivo manual de teste) | 922 B | Teste de **sobreposição de endereços** | `PAR 2 (overlap)` em `Address 2` com 5 canais sobre o PAR 1 (`0-4`). Sem namespace, sem `InputOutputMap` |
| `/Users/ericbafa/www/qlcplus-LEGACY/resources/samples/Sample.qxw` | upstream (sample oficial) | 116 KB | Diversidade de esquema | Chaser/`Step`, EFX (5), 96 Scenes, 43 fixtures, VC com 6 Frames/112 Buttons/18 Sliders/4 Labels. Dialeto antigo: `<Algorithm>` **sem** `Type`, `<GrandMaster>` sem `SliderMode` |
| Duplicata do bundle: `/Users/ericbafa/QLC+.app/Contents/Resources/Sample.qxw` | app instalado (4.14.5 GIT, arm64) | — | idem | — |

### 1.2 Fixture definitions (`.qxf`)

| Arquivo | Conteúdo | Notas |
|---|---|---|
| `~/Library/Application Support/QLC+/Fixtures/Generic-MiniLED.qxf` | `Generic / MiniLED`, tipo `LED Bar (Beams)`, 6 canais (Preset: `IntensityMasterDimmer`, `ShutterStrobeSlowFast`, `IntensityRed/Green/Blue/White`), modo `6ch` com `<Head>` de 6 canais | **É a def de produção** de `Legacy.qxw` (9 fixtures) |
| `/Users/ericbafa/Documents/miniLed-china.qxf` | `China / MiniLed RGBW`, `LED Bar (Pixels)`, Creator **5.2.2**, canais com `Preset` | É a def usada por `Downloads/legacy.qxw`; idêntica à de `Documents/rekordbox/` |
| `/Users/ericbafa/Applications/qlc+/fixtures/china-miniled.qxf` | Variante da mesma def, sem `Preset` (usa `Group`/`Capability` explícitos) e com um canal extra **não usado em nenhum modo** (`whiteDimmer`) | Bom caso de canto para o `.qxf`: canal declarado e não referenciado por nenhum modo tem de sobreviver ao round-trip |
| `~/QLC+.app/Contents/Resources/Fixtures/FixturesMap.xml` + 144 fabricantes | 1730 defs do sistema | Fonte das defs de sistema (ex.: `Stairville LED PAR56` de `test-patch.qxw`) |

### 1.3 Scripts RGB (Lua) e outros

| Arquivo | Notas |
|---|---|
| `~/Library/Application Support/QLC+/RGBScripts/sine.lua` | `name = "Onda Sine Continua"`, `apiVersion = 2`, propriedades `orientation` (list) e `resolution` (range 2–64) — é o script referenciado 3× em `Legacy.qxw` |
| `~/Library/Application Support/QLC+/RGBScripts/test_script.lua` | `name = "Varredura Lua"`, propriedades `orientation`, `tail` |
| `Resources/RGBScripts/{sine,test_script}.lua` (no bundle e no repo) | Mesmos scripts na pasta de sistema |
| `~/Library/Application Support/QLC+/InputProfiles/`, `MidiTemplates/`, `ColorFilters/`, `ModifiersTemplates/` | **Vazias** — sem `.qxi`/perfis de usuário, sem modificadores de usuário |
| `~/QLC+.app/Contents/Resources/Web/*` | UI web do WebAccess (upstream) |

Busca limitada: `~/www`, `~/Documents`, `~/Desktop`, `~/Downloads`, `~/Library/Application Support`, bundle instalado, `~/Library/Mobile Documents/com~apple~CloudDocs` (iCloud), `~/Applications`. Não há outros `.qxw`/`.qxf` do usuário. Não foi varrido o disco inteiro.

---

## 2. O contrato real do formato (o que o fork lê e escreve)

### 2.1 Nível Workspace (`ui/src/app.cpp`)

Estrutura escrita por `App::saveXML` (`ui/src/app.cpp:1439-1482`):

```
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE Workspace>
<Workspace xmlns="http://www.qlcplus.org/Workspace" CurrentWindow="<className>">
  <Creator>  <Name/> <Version/> <Author/>  </Creator>
  <Engine> … </Engine>                      ← Doc::saveXML
  <VirtualConsole> … </VirtualConsole>      ← VirtualConsole::saveXML
  <SimpleDesk> <Engine/> </SimpleDesk>      ← SimpleDesk::saveXML
</Workspace>
```

- Escrita: UTF-8, `setAutoFormatting(true)`, indent = 1 espaço, arquivo `.temp` + rename, `sync()` (`app.cpp:1441-1486`).
- `CurrentWindow` = `metaObject()->className()` do tab ativo (`"VirtualConsole"`, `"FixtureManager"`, `"FunctionManager"`, `"ShowManager"`, `"InputOutputManager"`, `"SimpleDesk"`). Nome desconhecido → ignorado em silêncio (`App::setActiveWindow`, `ui/src/app.cpp`).
- Leitura (`App::loadXML`, `ui/src/app.cpp:1362-1437`) aceita `Engine`, `VirtualConsole`, `SimpleDesk` **e, por compatibilidade legada, `Fixture`/`Function` direto sob `Workspace`** (delega para `Fixture::loader`/`Function::loader`). `Creator` é ignorado. Qualquer outra tag → `qWarning` + `skipCurrentElement()` (**descartada na próxima gravação**).
- O leitor valida o DTD: `QLCFile::getXMLReader` + `dtdName() == "Workspace"` (`app.cpp:1308-1340`). Sem `<!DOCTYPE Workspace>` o arquivo é rejeitado.
- Autosave: `<arquivo>.autosave.qxw` a cada 30 s de documento sujo (`doc.cpp:58`, `AUTOSAVE_TIMEOUT`).

### 2.2 `Engine` (`engine/src/doc.cpp:1300-1437`)

`Doc::loadXML` / `Doc::saveXML` tratam, nesta ordem de escrita: `InputOutputMap`, `Fixture*`, `FixtureGroup*`, `ChannelsGroup*`, `Palette*`, `Function*`, `Monitor`. Atributo opcional na tag `Engine`: `Autostart="<functionId>"` (startup function).

Tipos de função suportados: `Scene`, `Chaser`, `Sequence`, `Collection`, `Script`, `EFX`, `Show`, `RGBMatrix`, `Audio`, `Video`.

| Elemento | Filhos / atributos essenciais | Fonte |
|---|---|---|
| `InputOutputMap` | `BeatGenerator` (`BeatType`, `BPM`), `NetworkServer` (`Type`, `AutoStart`, `Name`, `Password`), `Universe*` | `inputoutputmap.cpp:1455-1469` |
| `Universe` | attrs `Name`, `ID`, opcional `Passthrough="True"`; filhos `Input`, `Output` (0..n), `Feedback` (attrs: `Plugin`, `Name`, `UID`, `Line`, opcional `Profile`; filho opcional `PluginParameters` com um atributo por parâmetro) | `universe.cpp:1158-1354` |
| `Fixture` | `Manufacturer`, `Model`, `Mode`, (RGB Panel: `Width`/`Height`), `ID`, `Name`, `Universe`, opcional `CrossUniverse`, `Address`, `Channels`, opcionais `ExcludeFade`, `ForcedHTP`, `ForcedLTP` (listas `i,j,k`), `Modifier Channel="n" Name="template"` | `fixture.cpp:1363-1468` |
| `FixtureGroup` | attr `ID`; filhos `Name`, `Size X Y`, `Head X Y Fixture="id"` (texto = índice do head) | `fixturegroup.cpp:366-390` |
| `ChannelsGroup` | attrs `ID`, `Name`, `Value`, opcionais `InputUniverse`/`InputChannel`; texto = pares `fixture,canal,...` | `channelsgroup.cpp:227-260` |
| `Palette` | attrs `ID`, `Type`, `Name`, `Value`(s) e fanning (`Fanning`, `FanLayout`, `FanAmount`, `FanValue`) | `qlcpalette.cpp:1093-1135` |
| `Function` | attrs `ID`, `Type`, `Name`, opcionais `Hidden="True"`, `Path` (pasta), `BlendMode`; filhos comuns `Speed FadeIn/FadeOut/Duration`, `TempoType`, `Direction`, `RunOrder` | `function.cpp` (`saveXMLCommon`) |
| `Monitor` | attrs `DisplayMode`, `ShowLabels`; filhos `Font`, `ChannelStyle`, `ValueStyle`, `CommonBackground`, `FxItem*` (attrs `ID`, `XPos`, `YPos`, `ZPos`, `XRot`/`YRot`/`ZRot`, `GelColor`, `FixedZoom`…), `LightItem*`, `MeshItem*`, `StageItem`, `Grid Width Height Depth Units` (+ `POV`) | `monitorproperties.cpp:875-1077` |

Conteúdo por tipo de função (o que o corpus exercita e o que existe):

- **Scene** (`scene.cpp:424-620`): `ChannelGroupsVal` (`id,valor,…`), `FixtureVal ID="n"` (`canal,valor,…`; self-closing quando vazio), `FixtureGroup ID="n"`, `Palette ID="n"`; legado aceito: `ChannelGroups` (só ids), `Value` (estilo antigo), `Bus`.
  **`Scene::postLoad` poda valores de fixtures/canais inexistentes** (`scene.cpp:625-640`) — perda intencional no load.
- **RGBMatrix** (`rgbmatrix.cpp:512-663`): `Algorithm Type="…"` (texto = nome do padrão), `Color Index="n"` (uint32 RGBA), `ControlMode` (`RGB`/`Amber`/`White`/`UV`/`Dimmer`/`Shutter`), `FixtureGroup`, `Property Name Value`, `DimmerControl` (legado), `SpeedMultiplier` (fork). Legado: `MonoColor`, `EndColor`.
- **Chaser** (`chaser.cpp`): `Step Number="n"` com `FadeIn`/`Hold`/`FadeOut`, `Note`, `Values`; `SpeedModes` (`FadeIn`, `FadeOut`, `Duration` = multiplicador); `Bus` legado; sequências legadas → **erro com link de migração**.
- **Sequence**: `BoundScene="id"` + `SpeedModes` + passos com `Values`.
- **EFX** (`efx.cpp`, `efxfixture.cpp`): por cabeça, `<Fixture><ID>/<Head>/<Mode>/<Direction>/<StartOffset>` (+ `Intensity` legado); globais `Algorithm`, `Width`, `Height`, `Rotation`, `StartOffset`, `IsRelative`, `PropagationMode`, `Axis Name="X|Y"` com `Offset`/`Frequency`/`Phase`.
- **Collection**: `Step Number="n"` → id de função.
- **Script**: `Command` (texto percent-encoded).
- **Show**: `Track` + `ShowFunction` (tempos em `Time`/`Duration`).
- **SimpleDesk → `Engine`**: `CueStack ID` + `Cue Name` + `Value Channel` + `Speed` (`simpledeskengine.cpp:216-273`, `cuestack.cpp`, `cue.cpp`). Só grava CueStack com cues.

> Buses: `<Bus>` é **apenas leitura** (legado). `Bus::saveXML` não é chamado por ninguém; a velocidade do bus vira fade fixo em `Scene::postLoad`. Um projeto antigo com buses perde-os ao salvar.

### 2.3 `VirtualConsole` (`ui/src/virtualconsole/`)

`VirtualConsole::saveXML` escreve o elemento `VirtualConsole` com dois filhos: o **VCFrame raiz** (`contents()`, sem `ID` — o "bottom frame") e `Properties` (`virtualconsole.cpp:2896-2914`). Ordem dos filhos do frame: `Appearance`, `WindowState`, props do frame, e então os widgets na ordem da árvore.

Elementos de widget: `Frame`, `SoloFrame`, `Button`, `Slider`, `SpeedDial`, `XYPad`, `CueList`, `Clock`, `AudioTriggers`, `Animation` (VC Matrix), `Label`.

Comuns a todos (`vcwidget.cpp`): attrs `Caption`, `ID`, opcional `Page`; filhos `Appearance` (`FrameStyle`, `ForegroundColor`, `BackgroundColor`, `BackgroundImage`, `Font`), `WindowState Visible X Y Width Height`, e `Input Universe Channel` (+ atributos de feedback) — no dialeto QLC5 aparece também `ID` no `Input`, ignorado.

Por widget (essenciais):

- **Frame/SoloFrame**: `AllowChildren`, `AllowResize`, `ShowHeader`, `ShowEnableButton`, `Collapsed`, `Disabled`, `EnableSource` (+`Key`), `Multipage PagesNum CurrentPage PagesLoop`, `Shortcut Page Name`; SoloFrame ainda `Mixing`, `Exclude` (`vcframe.cpp`).
- **Button**: `Function ID`, `Action Override="n" ForceLTP="n"` (texto `Flash`/`Toggle`/…), `Key`, `Intensity Adjust`.
- **Slider**: attrs `WidgetStyle`, `InvertedAppearance`; `SliderMode` (attrs `ValueDisplayStyle`, `ClickAndGoType`, `Monitor`; texto = `Level`/`Playback`/`Submaster`/`GlobalTransition`) + filhos por modo: `Level LowLimit HighLimit Value` (+ `Channel Fixture`), `Playback` (`Function`, `Flash`), `OverrideReset`; no QLC5 também aparece `Adjust`.
- **SpeedDial**: `Visibility` (máscara), `AbsoluteValue Minimum Maximum`, `Time`, `Key`, `Function FadeIn FadeOut Duration` (multiplicadores), `Preset ID Factor` (+ `Name`, `Value`).
- **XYPad**: `InvertedAppearance`, `RangeWindow HorizMin/HorizMax/VertMin/VertMax`, `Pan`/`Tilt`/`PanFine`/`TiltFine` (`Position`), `Width`, `Height`.
- **CueList**: `Chaser` (id), `PlaybackLayout`, `NextPrevBehavior`, `Next`/`Previous`/`Playback`/`Stop` (`Key`), `SlidersMode`, `CrossfadeLeft`/`CrossfadeRight`.
- **Clock**: attrs `Type`, `Hours`, `Minutes`, `Seconds`; `Play`/`Reset` (`Key`), `Schedule Func Time`.
- **AudioTriggers**: `BarsNumber`, `Key`.
- **Animation**: `Function ID InstantApply`, `VisibilityMask`.
- **`Properties`** (`vcproperties.cpp`): `Size Width Height`, `Grid X Y Visible Snap` (fork), `GrandMaster Visible ChannelMode ValueMode SliderMode` (+ `Input Universe Channel`).

### 2.4 `SimpleDesk` (`ui/src/simpledesk.cpp`, `simpledeskengine.cpp`)

`<SimpleDesk><Engine/></SimpleDesk>` — vazio no corpus. Só `CueStack` dentro de `Engine`.

### 2.5 `.qxf` (`engine/src/qlcfixturedef.cpp`, `qlcchannel.cpp`, `qlccapability.cpp`, `qlcfixturemode.cpp`, `qlcphysical.cpp`)

```
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="http://www.qlcplus.org/FixtureDefinition">
  <Creator> <Name/> <Version/> <Author/> </Creator>
  <Manufacturer/> <Model/> <Type/>           ← string fixa, ver enum abaixo
  <Channel Name="…" Preset="…"/>             ← 0..n; Preset preenche grupo/cor/byte/default
  <Mode Name="…">                            ← ≥1 obrigatório (sem modo o load falha)
    <Channel Number="i">NomeDoCanal</Channel>
    <Head> <Channel>i</Channel>… </Head>     ← cabeças (multi-head)
    <Physical>…</Physical>                   ← override opcional
  </Mode>
  <Physical> <Bulb/> <Dimensions/> <Lens/> <Focus/> <Technical/> </Physical>
</FixtureDefinition>
```

- `Type` ∈ {`Color Changer`, `Dimmer`, `Effect`, `Fan`, `Flower`, `Hazer`, `Laser`, `Moving Head`, `Scanner`, `Smoke`, `Strobe`, `LED Bar (Beams)`, `LED Bar (Pixels)`}, default `Other` (`qlcfixturedef.cpp:147-185`).
- Canais: atributos `Name`, opcional `Preset`, opcional `Default`; filhos `Group` (attrs `Byte`, texto = grupo) e `Colour`. O **catálogo de presets** (`QLCChannel::Preset`, ~74 entradas, `qlcchannel.h:108`; mapeamento em `QLCChannel::setPreset`, `qlcchannel.cpp`) define grupo, cor, control byte, nome e default — **é tabela de comportamento DMX, tem de ser portada verbatim**.
- Capabilities: `Capability Name Min Max` com presets (`Preset`), `Resource`/`Resource1`/`Resource2` (gobos, cores, arquivos de modificador), `Alias Mode SourceChannel TargetChannel` (`qlccapability.cpp:304-380`).
- Leitura: `loadXML` exige `<!DOCTYPE FixtureDefinition>` (`qlcfixturedef.cpp:441-490`) e **falha se não houver nenhum `<Mode>`** (`:584`). Antes de carregar, faz `clear()` — evita duplicar canais.
- Escrita: mesmo esquema de `.temp` + rename (`:383-439`).

### 2.6 Resolução de dependências externas (crítico para round-trip fiel)

| Dependência | Ordem de resolução (verificado) |
|---|---|
| Fixture defs | 1) `~/Library/Application Support/QLC+/Fixtures/*.qxf` (usuário); 2) `QLC+.app/Contents/Resources/Fixtures/FixturesMap.xml` (mapa, 1730 defs, preguiçoso); 3) **fallback no diretório do projeto**: `<dir do .qxw>/<Manufacturer com espaços→dashes>-<Model idem>.qxf` (`fixture.cpp:1255-1279`). Def não achada → erro no log do Doc + a fixture vira dimmer genérico com a contagem de canais do arquivo; **modo** não achado → mesma degradação (`fixture.cpp:1281-1294`). Ordem em `ui/src/app.cpp:491-493` (usuário primeiro). `qlcconfig.h`: `USERFIXTUREDIR = Library/Application Support/QLC+/Fixtures`, `FIXTUREDIR = Resources/Fixtures` |
| Scripts RGB | `m_scriptsMap[nomeDoScript] = caminho absoluto do arquivo`; carrega pasta de sistema e depois a de usuário → **script de usuário com o mesmo nome ganha** (`rgbscriptscache.cpp:38-95`). Lookup é **pelo nome declarado no script** (`name = "…"`), não pelo nome do arquivo. `apiVersion > 0` e nome não vazio são exigidos, senão o algoritmo é descartado (`rgbalgorithm.cpp:131-138`) |
| Modificadores | templates de sistema e de usuário (`app.cpp:500-501`); referenciados por `Name` em `Fixture > Modifier` |
| Perfis de entrada | `Resources/InputProfiles` + pasta do projeto (`inputoutputmap.cpp`) — sem uso no corpus |
| Plugins de I/O | `QLC+.app/Contents/PlugIns` (Art-Net entre eles) |
| Superfície do bundle | `~/QLC+.app` (4.14.5 GIT, arm64) — o app instalado que o Eric usa |

---

## 3. Extensões do fork no formato (verificadas por diff `f442b9882..HEAD`)

Base upstream: `f442b9882` (primeiro commit do fork em 05/jul/2026; 28 commits do Eric depois). As mudanças **não commitadas** hoje estão só em `ui/` (redesenho da VC) + `docs/VC-REDESIGN-TODO.md`, e a regra declarada pelo próprio redesenho é *"Formato QXW: manter compatibilidade; novos campos são opcionais"*.

| # | Extensão | Elemento / atributo | Regra de load/save | Fonte |
|---|---|---|---|---|
| 1 | Padrões RGB em Lua | `<Algorithm Type="RGBLua">Nome do script</Algorithm>` | Escrito quando `apiVersion>0 && name!=""`; o **type antigo `Script` (JS) deixou de ser aceito** — o `switch` de `RGBAlgorithm::loader` só tem `RGBLua`, `Image`, `Text`, `Audio`, `Plain` | `rgbalgorithm.cpp:102-151`, `rgblua.cpp:356-375` |
| 2 | Multiplicador de velocidade da matriz | `<SpeedMultiplier>2</SpeedMultiplier>` dentro de `Function` RGBMatrix | **Só é escrito se `!= 1.0`**; ausente = 1.0. Posicionado após `DimmerControl`, antes de `Color` | `rgbmatrix.cpp:582-585`, `:627-628`, `rgbmatrix.h:318` |
| 3 | Slider de transição global | `<SliderMode …>GlobalTransition</SliderMode>` | Novo valor do enum `VCSlider::SliderMode` (`Level, Playback, Submaster, GlobalTransition`). Valor 0–255 → `msTime = value * 5000 / 255` no `Doc::globalTransitionTime`. **O tempo não vai para o XML** (estado de runtime). Ao trocar o modo do slider, o tempo é zerado. TODO conhecido: apagar o slider deixa o tempo valendo | `vcslider.h:74,153`, `vcslider.cpp:466-478, 1394-1427`, `doc.cpp:239-247` |
| 4 | Presets relativos no SpeedDial | `<Preset ID="18" Factor="2">` | Só escrito se `Factor != 0`; `>0` multiplica, `<0` divide (`-2` = 1/2x). Fator 0/ausente = preset de tempo fixo (comportamento upstream) | `vcspeeddialpreset.h:39,81`, `.cpp:100,138-139`, `vcspeeddial.cpp:476-486` |
| 5 | Grade configurável da VC | `<Properties><Grid X="80" Y="80" Visible="1" Snap="1"/></Properties>` | `X`/`Y` = **tamanho da célula em px** (semântica diferente de qualquer campo upstream: não existia `<Grid>` no VC do 4.14). Default do código: `VC_GRID_DEFAULT_SIZE` = 20 no commit, **10 na árvore de trabalho** | `vcproperties.h:55-62`, `vcproperties.cpp` (load/save), `vcframe.cpp` (desenho) |
| 6 | **Endereços sobrepostos** (modelo, não XML) | — | `Doc::addFixture` deixou de recusar sobreposição; `m_addresses` virou `QHash<endereço, QList<fixtureId>>`; *primária* = a primeira adicionada, e é ela que define capability/default/modificador do canal compartilhado. Ao remover a primária, a próxima assume (`applyChannelProperties`) | `doc.cpp:419-472, 474-514, 606-681`, `doc.h:386-392`; testes `engine/test/doc/doc_test.cpp` (`overlappingAddresses`) e arquivo `build/test-patch.qxw` |

**Comportamento de engine que muda o DMX (não o formato)** — o harness de conformidade vai precisar disto, mas não afeta parsing: transição global sobrepondo fade in/out de funções não-flash (`function.cpp:682-698`); crossfade de Scene partindo do valor atual do universo + `fadeTime(1)` em vez de `0` (`scene.cpp:152-154, 762-770, 800-820`); `GenericFader::setFadeOut` com tempo 0 (`genericfader.cpp:374+`); RGBMatrix com **fase contínua a 50 Hz** (`m_continuousPhase`, `setStepFloat`, `m_timeTotal`, duração = velocidade) (`rgbmatrix.cpp`); flash que não sobrescreve por padrão (`RGBMatrix::flash/unFlash`).

**Não são extensões do fork** (evitar atribuição errada): `Action Override`/`ForceLTP`, `ChannelsGroup`/`Palette` no `Engine`, `<Monitor>`, `FixtureVal`/`ChannelGroupsVal`, `Hidden`/`Path` em Function, `<Multipage>`/`Shortcut`, `FxItem`. Tudo isso já existe no upstream `f442b9882`.

---

## 4. Escopo de round-trip proposto

### 4.1 Definição

**R1 — Idempotência semântica**: `load(A) → save(B) → load(B)` produz o mesmo modelo que `load(A)`; `save(load(B))` é **byte-idêntico a B** (estabilidade na segunda escrita). Igualdade byte a byte entre A e B **não** é alvo (o fork reordena, materializa defaults e omite opcionais).

**R2 — Equivalência DMX**: para os `.qxw` do corpus, o engine Rust e o fork C++ produzem o mesmo DMX tick a tick (é o gate do ADR-0002; o corpus alimenta o harness).

**R3 — Mesmo conjunto de avisos**: nenhum `qWarning` novo. O fork descarta o que não conhece; o engine Rust deve descartar o mesmo e só isso.

**R4 — Preservação do que o fork preserva**: atributos/tags que o fork mantém têm de voltar idênticos (incluindo ids com buracos, fixtures fora de ordem de endereço, `FixtureGroup` com `Size` inconsistente com os heads, e `PluginParameters` desconhecidos do lado do plugin).

**R5 — Conteúdo legível-mas-não-modelado não pode ser destruído.** O fork lê e reescreve `Monitor`, `Palette`, `Chaser`/`Sequence`/`EFX`/`Collection`/`Script`/`Show`, `Video`, `Audio` — vários presentes no corpus (`Legacy.qxw` tem `<Monitor>`; `Downloads/legacy.qxw` tem EFX + `FxItem`; `Sample.qxw` tem Chaser e EFX; `Palette` existe no esquema mas em nenhum arquivo real). Enquanto o engine Rust não modelar um desses, o v1 tem de **preservá-lo como XML opaco** (carregar o subdocumento cru e reemiti-lo no save) **ou** recusar salvar o arquivo dizendo qual elemento não entende. Como está, cada fatia nova apenas "promove" um elemento de opaco a modelado — o que também dá um caminho incremental barato para o parser.

> Decisão de desenho para o mapa: **não** transformar o Open Lights num preservador genérico de XML *desconhecido* — tags que o fork também descarta continuam sendo descartadas com aviso (é o que mantém o oráculo útil e o comportamento igual). O que R5 protege é o subconjunto que o fork **entende**, não o que ele ignora.

### 4.2 Perdas conhecidas e aceitas (documentar, não corrigir)

1. Tags desconhecidas do leitor (`skipCurrentElement` + warning) — perdidas na próxima gravação.
2. `<Bus>` legado do Engine/Scene/Chaser/EFX: convertido em fades fixos, nunca reescrito.
3. `<Algorithm Type="Script">` (scripts JS do upstream): não carrega; a matriz fica **sem algoritmo** e a tag desaparece ao salvar.
4. Valores de Scene para fixtures/canais inexistentes: podados no `postLoad`.
5. Referências de `ChannelsGroup` a fixtures/canais inexistentes: descartadas no load.
6. Sequências legadas em Chaser: viram erro de log e não são carregadas.
7. `SliderMode` do dialeto QLC5 (`Adjust`) → o fork lê como `Submaster`. **Mapeamento silencioso e possivelmente errado** — decisão do mapa: replicar (paridade) ou converter explicitamente (fidelidade).
8. Estilo/semântica do QLC5 que o 4.x não entende (ex.: parâmetros de plugin específicos do qmlui) — perdidos.
9. `GlobalTransition` é estado de runtime: abrir um projeto e não tocar no slider dá transição 0 (o fork faz o mesmo).

### 4.3 Casos de canto (cada um com comportamento esperado)

| Caso | Corpus / fonte | Comportamento esperado |
|---|---|---|
| Endereços sobrepostos, primária define o canal; ao apagar a primária a secundária assume | `test-patch.qxw`, `doc_test.cpp` | Aceitar; `isAddressFree`/`fixturesAtAddress`; repropagar capability/default/modificador |
| Fixture ID com buracos (0-6, 8, 9 — sem o 7) | `Legacy.qxw` | Preservar os IDs; **não** renumerar |
| Função referenciando fixture 4294967295 / `Function ID="4294967295"` em widget | `Legacy.qxw` (`Button 25`) | `UINT_MAX` = id inválido; widget sem função |
| `FixtureVal` vazio self-closing | `Downloads/legacy.qxw` | Válido (fixture tocada, sem valores) |
| `Scene` referenciando fixture removida | inferido de `scene.cpp:625-640` | Podar no load, como o fork |
| Def de fixture ausente ou modo ausente | fallback `fixture.cpp:1255-1294` | Erro no log + dimmer genérico com a contagem de canais; `Mode` volta como `Generic` |
| Endereço fora de 511 (sem `CrossUniverse`) | `fixture.cpp:1306-1313` | Erro no log + endereço 0 |
| `Channels <= 0` | `fixture.cpp:1297-1304` | Erro + 1 canal |
| Script RGB ausente/nome errado | `rgbalgorithm.cpp:131-138` | Algoritmo descartado (matriz sem efeito); tag some ao salvar |
| Script Lua editado com o mesmo nome do de sistema | `rgbscriptscache.cpp:49-88` | O de usuário ganha (carga por último sobrescreve a chave) |
| `SpeedMultiplier` ausente/`= 1` | `rgbmatrix.cpp:627` | Tratar como 1.0; não reescrever |
| `Factor="0"` num preset de SpeedDial | `vcspeeddialpreset.cpp:138` | Comportamento de tempo fixo; não escrever o atributo |
| `Visibility` como máscara (`127`, `65663`) | `Legacy.qxw` (`SpeedDial 23`) | Preservar o valor cru |
| `FixtureGroup` com `Size` 27×1 e 8 heads | `Legacy.qxw` (grupo 1) | Preservar sem "consertar" |
| `Universe` declarado sem patch (2, 3, 4) | `Legacy.qxw` | Universo existe, sem output; **`Name` preservado** |
| `Output Plugin="ArtNet" Name="192.168.0.101" Line="2"` | `Legacy.qxw` | `Name` = IP da interface (nome da linha do plugin), `Line` = **índice na lista de interfaces do Art-Net**, não universo Art-Net (esse é `PluginParameters outputUni`, ausente aqui) |
| `PluginParameters UniverseChannels="119"` | `Downloads/legacy.qxw` | É um **cache de runtime** (total de canais do universo, escrito no próximo dump após mudar; `universe.cpp:728-733`). Pode aparecer/desaparecer entre saves — o harness tem de tolerar |
| Arquivo sem `xmlns` (test-patch), sem `<?xml?>` | `test-patch.qxw` | Aceitar: a leitura valida o DTD, não o namespace |
| Dialeto QLC5 (`FxItem`, `StageItem`, `POV`, `Page`, `Multipage`, `Shortcut`, `Input ID`, `SoloFrame`) | `Downloads/legacy.qxw` | Aceitar como o fork aceita (esses tags são os mesmos do 4.x pós-4.12; `Input ID` é ignorado) |
| `SliderMode Monitor="true"`, `ValueDisplayStyle="Percentage"` | `Downloads/legacy.qxw` | Preservar atributos por modo |
| `.autosave.qxw` | `build/NewProject.autosave.qxw` | Mesmo formato; o Open Lights precisa decidir se emula autosave (`<arquivo>.autosave.qxw`) ou não — hoje o fork reabre autosaves manualmente |
| Caracteres/locale | `Legacy.qxw` (UTF-8, acentos em nomes) | UTF-8 sem BOM; nomes com acento/emoji preservados |
| Canal de `.qxf` não usado por nenhum modo | `~/Applications/qlc+/fixtures/china-miniled.qxf` (`whiteDimmer`) | Preservar o canal (o fork guarda `m_channels` separado dos modos) |
| `.qxf` sem nenhum `<Mode>` | `qlcfixturedef.cpp:584` | Load falha (o fork rejeita a def) |

---

## 5. O que pedir ao Eric (lacunas do corpus)

O corpus cobre o v1 (Scene, RGBMatrix Lua, patch, VC básica, sobreposição, migração QLC5). Faltam arquivos para features que o roadmap pode incluir depois. Pedir, nesta ordem de valor:

1. **O `.qxw` de cada local** (`Legacy.qxw` parece ser um só). Se cada praça tem o seu, são os outros rigs e provavelmente o 2º universo/outra interface Art-Net. Pergunta objetiva: *"esse `~/Documents/Legacy.qxw` é o projeto que você abre em todo show? Tem um .qxw por local?"*
2. **Um projeto que use Chaser/CueList** (nenhum dos 4 tem): é a feature de operação ao vivo mais provável a seguir a Scene/RGBMatrix, e o corpus não tem nenhum `Chaser` real (só o `Sample.qxw`, dialeto antigo).
3. **Um projeto com o 2º universo patcheado** (todos os reais usam só o universo 1) — valida o teto de 2 universos do ADR-0001.
4. **As `.qxf` de qualquer outro equipamento** que ele já tenha criado fora do MiniLED (moving head? smoke?). As duas do corpus são o mesmo MiniLED RGBW com nomes diferentes (`Generic MiniLED` e `China MiniLed RGBW`) — se houver moving heads, muda o escopo (pan/tilt, 16 bits).
5. **Confirmar o destino do dialeto QLC5**: `Downloads/legacy.qxw` precisa continuar abrindo? Se sim, o Open Lights herda a compatibilidade com `Adjust`/`SoloFrame`/`Multipage`; se não, pode rejeitar com mensagem clara.
6. **Um `.qxi` (perfil de entrada)** só se MIDI/OSC entrar no escopo — hoje `InputProfiles/` está vazio.
7. **Um show com `Autostart`/`Script`/`Show`** se essas features importarem (nenhum arquivo real usa).

Perguntas de comportamento (validação empírica que o harness deve fazer, e que eu não pude executar sem rodar o app):

- Ao reabrir `Legacy.qxw`, as três matrizes RGB voltam com o padrão Lua `Onda Sine Continua` (sem precisar re-selecionar)? O código passa o **caminho absoluto** guardado no cache de scripts para o LuaJIT, então deve funcionar — mas é o caso que mais depende do ambiente.
- Com o `Downloads/legacy.qxw`, o slider `Adjust` aparece como **Submaster** na UI do fork? (é o que o parser faz)

---

## 6. Consequências para o engine Rust (resumo executivo)

- **Superfície mínima do v1** (para abrir os 4 `.qxw` reais): `Workspace`/`Creator`/`Engine`/`VirtualConsole`/`SimpleDesk`; `InputOutputMap` (BeatGenerator, NetworkServer, Universe + Output, PluginParameters); `Fixture`, `FixtureGroup`, `ChannelsGroup`; `Function` de `Scene` e `RGBMatrix`; VC: `Frame`, `Button`, `Slider`, `SpeedDial`, `Properties` (com `Grid`), `Appearance`, `WindowState`, `Input`. **Todo o resto que o fork entende fica opaco e volta intacto (R5)** — na prática, `Monitor` (o `Legacy.qxw` tem layout 3D posicionado por `FxItem`), `Palette`, e as demais funções (`Chaser`, `Sequence`, `EFX`, `Collection`, `Script`, `Show`, `Video`, `Audio`) — e são promovidas a modeladas em fatias seguintes.
- **Round-trip**: implementar `load → save` com a mesma tabela de aceitação do fork + a lista de perdas; teste de estabilidade de segunda escrita (R1) e teste de avisos (R3) são baratos e pegam regressões de esquema.
- **Tabelas a portar verbatim** (não reinterpretar): strings de tipo de função e de fixture def; catálogo de presets de canal (~74) e de capability; modos de blend; nomes de modos de slider (incluindo o fallback `else → Submaster`); enum de `ControlMode` do RGBMatrix; lista de tipos de algoritmo (`RGBLua`, `Image`, `Text`, `Audio`, `Plain`).
- **Dependências externas**: replicar a ordem usuário → sistema (`FixturesMap.xml`) → pasta do projeto, e o mapeamento script-RGB por **nome declarado** com usuário ganhando do sistema. O Rust pode trocar o mapa `FixturesMap.xml` por um índice próprio — mas a resolução por nome/par fabricante+modelo tem de dar o mesmo resultado.
- **Art-Net**: `Line` é índice de interface (frágil entre máquinas). Recomendação: casar pela **`Name` = IP da interface** e só cair no índice quando a Name não resolver; emitir aviso quando a resolução divergir do arquivo (o fork não avisa).

---

## Fontes

Fork (somente leitura), rev `93dbe6f7c` sobre upstream `f442b9882`:

- `ui/src/app.cpp:1439-1486` (save Workspace), `:1362-1437` (load), `:480-517` (ordem de carregamento de defs/scripts)
- `engine/src/doc.cpp:1300-1437` (load/save Engine), `:405-681` (ids, sobreposição, `applyChannelProperties`), `:239-247` (transição global)
- `engine/src/fixture.cpp:1132-1361` (loader, fallback de `.qxf`, limites), `:1363-1468` (save), `fixture.h:47-63` (tags)
- `engine/src/scene.cpp:424-620` (save/load), `:625-640` (poda no postLoad), `:152-154, 762-770, 800-820` (crossfade/fades — fork)
- `engine/src/rgbmatrix.cpp:512-663` (load/save, `SpeedMultiplier`), `engine/src/rgbalgorithm.cpp:102-151` (tipos), `engine/src/rgblua.cpp:81-97, 356-375`, `engine/src/rgbscriptscache.cpp:38-95`
- `engine/src/qlcfixturedef.cpp:147-185, 383-439, 492-588`, `qlcchannel.cpp` (presets, `:1083-1106`), `qlccapability.cpp:304-380`, `qlcfixturemode.cpp:452+`, `qlcphysical.cpp`
- `engine/src/inputoutputmap.cpp:1455-1469`, `engine/src/universe.cpp:1158-1354` (patch XML), `:728-733` (`UniverseChannels`), `engine/src/monitorproperties.cpp:875-1077`, `engine/src/bus.cpp:212-240` (legado)
- `ui/src/virtualconsole/virtualconsole.cpp:2896-2914`, `vcwidget.cpp`, `vcframe.cpp`, `vcbutton.cpp`, `vcslider.cpp/h`, `vcspeeddialpreset.cpp/h`, `vcspeeddial.cpp`, `vcproperties.cpp/h`, `vcxypad.cpp`, `vccuelist.cpp`, `vcclock.cpp`, `vcaudiotriggers.cpp`, `vcmatrix.cpp`
- `engine/src/qlcfixturedefcache.cpp:291-400` (mapa), `:404-416` (diretórios), `engine/src/qlcfile.cpp` (`userDirectory`/`systemDirectory`), `engine/src/qlcconfig.h` (constantes de pasta)
- `plugins/artnet/src/{artnetplugin.cpp,artnetcontroller.cpp}` (linhas = interfaces, `outputIP`/`outputUni`, autoconfig — QSettings, não o `.qxw`)
- `main/main.cpp:155-179` (CLI, sem modo headless de conversão), `webaccess/src/webaccess.cpp` (WebAccess upstream)
- Diffs/commits: `git diff f442b9882..HEAD -- engine/ ui/ plugins/artnet/`, `git log --author=Eric`, `docs/VC-REDESIGN-TODO.md` (regra "formato QXW: manter compatibilidade")

Corpus local (16 arquivos, listados na §1).
