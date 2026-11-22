# 03 — Propriedades e XML dos 14 widgets (fork `qlcplus-LEGACY`)

> Ticket: [03-propriedades-widgets.md](../issues/03-propriedades-widgets.md) · Data: 2026-11-17 · Status: fatos levantados
>
> **Método**: leitura estática do working tree do fork `/Users/ericbafa/www/qlcplus-LEGACY` (fontes `ui/src/virtualconsole/`, `ui/src/audiobar.*`, `ui/src/speeddial.*`, `ui/src/grandmasterslider.*`, `engine/src/grandmaster.cpp`) + `docs/VC-REDESIGN-TODO.md` + `git log/show` para separar o que é extensão do fork. Nada foi executado; nenhum arquivo fora deste e do `## Answer` do ticket foi tocado. Sem decisões de produto — onde havia escolha de produto, marcado **decisão em aberto**.
>
> **Referências** são `caminho:linha` relativas à raiz do fork.
>
> **Legenda**: 🔵 base comum a todos os widgets · 🆕 extensão do fork · ⚪ dialógico legado (QLC+ 4 upstream, herdado) · ❓ decisão em aberto.

---

## 0. Gist (o que responder ao ticket)

1. O redesenho M3 ("inspetor: Widget, Função, Aparência, Entrada, Geometria") **não existe** no C++ — está desmarcado em `docs/VC-REDESIGN-TODO.md:61-67`. Hoje cada widget tem um `QDialog` modal próprio; **não há abas "Widget/Função/Entrada/Aparência/Tecla"**: as seções comuns aparecem como grupos embutidos (`InputSelectionWidget`) e a aparência é editada **fora** do diálogo, pelo menu de contexto (Background/Foreground/Font/Frame).
2. **Não existe geometria numérica em diálogo nenhum** — posição/tamanho só por arraste/redimensionamento no canvas (ou alinhar/distribuir). Nenhum `<Geometry>` novo; geometria vai em `<WindowState X Y Width Height Visible>`.
3. **Tamanhos default não vão para o `.qxw`**: são `QSettings` globais da aplicação (VC Settings → "Widgets default properties"), aplicados na criação; os construtores têm fallback hard-coded. Defaults: Button 50×50, Slider 60×200, Knob 60×90 (criação via menu, `virtualconsole.cpp:1263`), SpeedDial 200×180, Label 100×30, XY Pad 230×230, Cue List 300×220, Frame/SoloFrame 200×200, AudioTriggers 300×200, Animation 160×120, Clock 150×50.
4. **Entrada e tecla moram no XML do widget** (não há tabela global de bindings). Cada fonte tem um `id` fixo por tipo; `<Input Universe Channel ...>` e `<Key>` (ou tags compostas: `<Next>`, `<Tap>`, `<Control>`, etc.).
5. **Aparência** (cor de fundo/texto, imagem de fundo, fonte, borda) é única por widget, editada via menu Edit → Background/Foreground/Font/Frame, e gravada em `<Appearance>` com sentinelas `Default`/`None`.
6. **Button Matrix e Slider Matrix não são tipos de widget**: são ações de criação que geram um **Frame** (normal — ou Solo, no caso dos botões) com N botões/sliders filhos (`virtualconsole.cpp:1116-1186` e `:1199-1253`). No `.qxw` aparece `<Frame>/<Button>`/`<Slider>` comuns.
7. **Grand Master não é widget de canvas**: vive no dock direito (slider `GrandMasterSlider`), configurado em VC Settings → aba Grand Master, e persistido em `<VirtualConsole><Properties><GrandMaster>`. O dock não tem XML próprio.
8. **Extensões do fork no `.qxw`** (compatíveis com upstream por serem opcionais): nó `<Grid X Y Visible Snap>` (`vcproperties.*`); `SliderMode` pode valer `GlobalTransition` (`vcslider.cpp:471-479`); `<Preset Factor="...">` no SpeedDial (`vcspeeddialpreset.h:39`); atributos `<Function InstantApply>` e `<Control>` no Animation já são upstream.
9. **Default de captions é irregular**: Button→"Button N", Slider→"Slider N", Animation→"Animation N", SpeedDial→"Duration", CueList→"Cue list", Label→"Label", XY Pad→"XY Pad", Clock/Frame/SoloFrame/AudioTriggers→**vazio**.
10. **Validação é fraca/implícita**: nenhum diálogo bloqueia OK por falta de função; o "required" aparece só em runtime (o widget não faz nada). A única validação dura encontrada: low/high limits do Slider e faixas min/max (XY Pad fixture, AudioTriggers threshold), concretude de página (Frame) e Scene de XY Pad com Pan/Tilt.

---

## 1. Base comum — `VCWidget` (🔵)

### 1.1 XML comum

| Elemento/atributo | Load | Save | Observações |
|---|---|---|---|
| `<XxxWidget Caption="…" ID="…" Page="…">` | `vcwidget.cpp:851-871` | `:1034-1050` | `ID` só é gravado se ≠ inválido; `Page` só se ≠ 0. `Caption` é o nome exibido; `windowTitle` do Qt. |
| `<WindowState Visible="true|false" X Y Width Height>` | `:1174-1202` | `:1151-1172` | Geometria + visibilidade. |
| `<Appearance>` | `:873-929` | `:1052-1096` | Filhos: `<FrameStyle>None|Sunken|Raised</FrameStyle>`, `<ForegroundColor>`, `<BackgroundColor>` (RGB int ou `Default`), `<BackgroundImage>` (path normalizado ou `None`), `<Font>` (QFont string ou `Default`). |
| `<Input Universe="u" Channel="c" [LowerValue UpperValue MonitorValue LowerParams UpperParams MonitorParams]>` | `:931-960` (parser), `:962-999` (`loadXMLSources`) | `:1098-1149` | Defaults de feedback: lower=0, upper=UCHAR_MAX, monitor=UCHAR_MAX; params `-1` não são gravados (`:1019-1032`). |
| `<Key>Ctrl+X</Key>` (ou tag de fonte) | por widget, via `loadXMLSources` | idem | `stripKeySequence` remove Ctrl do início (`:805-830`) — Ctrl é modificador de "tap" do VC. |

### 1.2 Comportamento comum relevante para a UI

- Tipo: enum `WidgetType` com 12 valores (`vcwidget.h:124-138`); strings em `vcwidget.cpp:139-160` ("Button", "Slider", "XYPad", "Frame", "Solo frame", "Speed dial", "Cue list", "Label", "Audio Triggers", "Animation", "Clock").
- Fonte de entrada: `setInputSource` consulta o perfil do universo: canais `Relative`/`Encoder` geram modo relativo/sensibilidade; `Button` puxa lower/upper do perfil se o usuário não definiu (`vcwidget.cpp:615-706`).
- Disabled (Frame → filhos): `setDisableState` desabilita clique/input e repinta (`:188-208`); em Operate `setEnabled(false)` + `enableWidgetUI(false)`.
- Estados de edição que o canvas desenha: moldura (`FrameStyle`), seleção pontilhada azul + alça de resize 16×16 (`:1500-1550`).
- Snap/guias: só move/resize interativos (Alt ignora snap); resize é limitado por `contentMinimumSize()` (`:1280-1361`); move é clampado ao parent (`:1315-1352`).
- Undo do fork usa `widgetToXML`/`createCopy` como snapshot (`virtualconsole.cpp:1811-1820`) — implica que **todo campo salvo em XML participa do undo de propriedades**.

### 1.3 Menu de contexto (onde vive a Aparência)

`initMenuBar` em `virtualconsole.cpp:770-859`: Add, Edit, **Background** (Color/Image/Default, `:644-658`,`:808-814`), **Foreground** (Color/Default, `:660-671`,`:816-821`), **Font** (Font/Default, `:673-684`,`:823-828`), **Frame** (Sunken/Raised/None, `:686-701`,`:830-836`), Stacking, Align, Size, Snap all, Focus; menu extra "Icon" (Choose/None) do Button (`vcbutton.cpp:883-891`).

### 1.4 `InputSelectionWidget` — o grupo "Entrada + Tecla" reutilizado em quase todos os diálogos

`ui/src/inputselectionwidget.ui`: grupo **"Key combination"** (campo read-only + attach/detach, `:52-127`) e grupo **"External Input"** (universe + channel read-only, Auto Detect toggle, Choose…, Custom Feedback, `:128-247`). API: `inputselectionwidget.h:39-52`; odd-values/emit, monitoramento e página: `:41-46`.
Por diálogo: Button (`vcbuttonproperties.cpp:52-59`), Slider (`vcsliderproperties.cpp:148-153`), SpeedDial (5 widgets), Frame (4), CueList (5), XYPad (7), Animation (3), Clock (2), AudioTriggers (1).

---

## 2. Raiz da VC e configurações globais

### 2.1 `<VirtualConsole>`

`virtualconsole.cpp:2859-2914` (load/save). Filhos: `<Frame>` (conteúdo) e `<Properties>`; o `<Properties>` é escrito por último (`:2907-2908`).

### 2.2 `<Properties>` (`vcproperties.*`)

| Nó/atributo | Default | Load/Save |
|---|---|---|
| `<Size Width Height>` | 1920×1080 | `vcproperties.cpp:208-226`, `:313-317` |
| `<Grid X Y Visible Snap>` 🆕 | 10×10, visible=1, snap=1 | `:227-255`, `:319-325`; define `VC_GRID_DEFAULT_SIZE 10` em `vcproperties.h:61-62` |
| `<GrandMaster Visible ChannelMode ValueMode SliderMode>` | visible=1, Intensity, Reduce, Normal | `:256-294`, `:330-345`; valores: `ChannelMode=Intensity|All`, `ValueMode=Reduce|Limit`, `SliderMode=Normal|Inverted` (`engine/src/grandmaster.cpp:25-30`); `Visible` é gravado como 0/1 (`vcproperties.cpp:333`) |
| `<Input Universe Channel>` (filho do GM) | universo/canal inválidos | `:277-293`, `:347-357`; usa as tags de `vcproperties.h:51-53` (não as de `vcwidget.h`) |

Tab "Widgets" dos VC Settings (`vcproperties.ui:197-697`): tamanhos default + estilo do Button (LED/Border) + valor default do SpeedDial ("0"). Todos vão para `QSettings` (`virtualconsole.cpp:1389-1400`) — **não** para o `.qxw`; tamanhos default de editor: Button 50×50 (`vcpropertieseditor.cpp:87-88`), Slider 60×200 (`:104-105`), SpeedDial 200×175 (`:117-118`, embora o construtor default seja 200×180), XY 230×230 (`:140-141`), CueList 300×220 (`:153-154`), Frame/Solo 200×200 (`:166-167`,`:179-180`), Audio 200×200 (`:192-193`, construtor 300×200), Matrix 160×120 (`:205-206`).

---

## 3. Button

**Diálogo** `vcbuttonproperties.*` — sem abas; grupos: *General*, *On button press…*, *Adjust Function Intensity*, frame de input/tecla.
**Tamanho default** 50×50 (`vcbutton.cpp:64`); caption "Button N" (`:129-135`).

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Button label (Caption) | `vcbuttonproperties.cpp:67`, aceito em `:218` | "" → "Button N" | renomear para o nome da função se a caption contiver o id (`:138-140`) |
| Function (attach/detach) | `:68`,`:118-141` | nenhuma (`Function::invalidId`) | **não é validado**; sem função o botão só não faz nada |
| Ação: Toggle / Flash / Blackout / StopAll | `:71-81`, `:225-239` | Toggle | Blackout/StopAll desabilitam General + Intensity; StopAll habilita "Fade time" + speed dial; Flash habilita "Override priority" + "Force LTP" (`:143-162`) |
| Fade time (StopAll) | `:79-80`,`:208-214` | 0 ms | texto com formato `Function::speedToString` |
| Override priority / Force LTP (Flash) | `:83-84` | false/false | gravados no `<Action>` só em Flash (`vcbutton.cpp:1022-1026`) |
| Adjust Function Intensity (slider 0-100 + spin) | `:86-91`, `:222-223` | desmarcado; 100% | escrito sempre em `<Intensity Adjust="true|false">` (`vcbutton.cpp:1034-1039`) |
| Input + Key | `:52-59`, `:220-221` | nenhum | feedback custom + monitoring (usa `setMonitoringSupport(true)`) |

**XML** (`vcbutton.cpp`, tags em `vcbutton.h:44-64`):
`<Button Caption ID Page Icon="…">` → `<WindowState>`, `<Appearance>`, `<Function ID="fid"/>`, `<Input>`, `<Action>Toggle|Flash|Blackout|StopAll</Action>` com `FadeOut="ms"` (StopAll) ou `Override`/`ForceLTP` (Flash), `<Key>`, `<Intensity Adjust="true|false">0-100</Intensity>`.
Ícone (`Icon` attr) só por menu de contexto (`vcbutton.cpp:883-891`,`:1002`).

**Estados de runtime a desenhar** (`vcbutton.cpp:1054-1181`): `Inactive` (raised), `Monitoring` (laranja — função correndo iniciada por outro widget, `:806-813`), `Active` (verde; **vermelho** se `flashForceLTP`/`flashOverrides`); LED (bolinha) ou Border (retângulo) conforme VC Settings; emblema `/flash.png` quando Flash; caption centrada com word-wrap; blink inverter-paleta 250 ms ao parar (`:845-860`); coração do botão é `CE_PushButton` do estilo do sistema.

---

## 4. Slider (Level / Playback / Submaster / GlobalTransition / Knob)

**Diálogo** `vcsliderproperties.*` — abas: **General**, **GlobalTransition**, **Level**, **Playback**, **Submaster**. Cada aba de modo mostra o botão "Switch to X Mode" quando não é o modo ativo e seus campos quando é o ativo (`vcsliderproperties.cpp:237-395`).
**Default** 60×200 (`vcslider.cpp:66`), caption "Slider N" (`:230-236`), modo inicial **Playback** (`:199-202`), frame Sunken (`:118`).

| Aba/campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Widget name | `vcsliderproperties.cpp:111`,`:954` | "Slider N" | — |
| Widget appearance: Slider / Knob | `.ui:76-118`, aceito `:888-892` | Slider | `WKnob` troca o widget interno por `KnobWidget` (`vcslider.cpp:1451-1477`) |
| Slider movement Normal/Inverted | `.ui:144-169`, `:122-126` | Normal | gravado sempre em `InvertedAppearance` (`vcslider.cpp:1880-1884`); leitura: qualquer valor ≠ "false" ⇒ inverted (`:1698-1701`) |
| Value display style Actual/Percentage | `.ui:170-201`, `:128-138`,`:956-960` | Actual | `Exact`/`Percentage` no atributo `ValueDisplayStyle` do `<SliderMode>` |
| Catch up with external input | `.ui:119-125`, `:894-898` | desmarcado | XML só grava `CatchValues="true"` quando ligado; leitura liga se o atributo existir, independente do valor (`vcslider.cpp:1703-1705`) |
| Input + Key (slider) | `:148-153`,`:969` | nenhum | key input escondido (só input) |
| **Level**: Value range low/high | `.ui:240-309` | 0..255 | validação dura low<high com auto-ajuste (`:586-596`); botão "From capability" preenche a faixa a partir da capability selecionada (`:598-613`); mudança de faixa força refresh do range (`:941-945`) |
| Level: lista de fixtures/canais (tree com check) | `.ui:312-347` | nada selecionado | canais com seleção por grupo / all / none / invert (`:629-714`) |
| Level: Click & Go (None/Intensity/RGB/CMY/Gobo-Effect-Macro) | `.ui:405-457`, `:908-918` | None | tipo "cor" é **calculado** a partir dos canais escolhidos (`:792-884`); preserva o que já existia (`:248-278`) |
| Level: Monitor selected channels + "Override reset" input/tecla | `.ui:459-467`, `:174-186`,`:947-952` | off | reseta override; botão de reset aparece no widget (`vcslider.cpp:630-660`); XML `<Reset>` só quando Level+monitor (`:1924-1931`) |
| **Playback**: Function | `.ui:486-542`, `:733-756` | nenhuma | filtro permitido: Scene, Chaser, Sequence, EFX, Audio, RGBMatrix, Collection, Video; Script/Show desabilitados (`:737-740`); **sem função o slider não controla nada** |
| Playback: Flash Button + input/tecla | `.ui:545-553`, `:196-206`,`:758-761` | off; input habilitado só com check | botão flash criado dinamicamente no widget (`vcslider.cpp:1074-1095`); XML `<Playback><Flash>` só quando Playback+flash (`:1958-1965`) |
| **Submaster** | `.ui:579-618` | — | sem campos; ao entrar, força valores 255 e desregistra DMX (`vcslider.cpp:930-934`,`:541-555`) |
| **GlobalTransition** 🆕 | `.ui:217-233`, `:303-311` | — | sem campos; ao entrar zera valor e define `m_doc->setGlobalTransitionTime(0)` ao sair (`vcslider.cpp:492-493`,`:935-939`); mapeia 0–255 → 0–5000 ms (`:1426-1428`) |

**XML** (`vcslider.cpp`, tags em `vcslider.h:45-74`):
`<Slider Caption ID Page WidgetStyle="Slider|Knob" InvertedAppearance="true|false" [CatchValues="true"]>` →
`<WindowState>`, `<Appearance>`, `<Input>` (slider), `<SliderMode ValueDisplayStyle="Exact|Percentage" ClickAndGoType="…" [Monitor="true|false"]>Level|Playback|Submaster|GlobalTransition</SliderMode>`, `<Reset>` (Key+Input, só Level+monitor), `<Level LowLimit HighLimit Value="…">` + `<Channel Fixture="fid">ch</Channel>*`, `<Playback><Function>fid</Function><Flash>Key+Input</Flash></Playback>`.
`<Level>` e `<Playback>` são **sempre gravados**, mesmo quando o modo não usa (`:1933-1970`).

**Estados de runtime** (`vcslider.cpp`): top label com valor (`.3d` exato ou `%` calculado do range, `:1345-1364`); slider vertical (ou knob) com estilo CNG; Submaster usa stylesheet verde próprio (`:68-81`,`:541-555`); bottom label = caption (`:298-304`); botão Click&Go 48×48 quando tipo ≠ None (`:157-170`); botão de reset vermelho quando override ativo (`:1620-1625`,`:1398-1404`); botão Flash em Playback; valor do Playback espelha a intensidade da função (`:1124-1148`), e zera quando a função para (`:1111-1122`).

---

## 5. SpeedDial

**Diálogo** `vcspeeddialproperties.*` — abas: **Functions**, **Input**, **Appearance**, **Multiplier**, **Presets**.
**Default** 200×180 (`vcspeeddial.cpp:47`), caption "Duration" (`:87`), valor default do dial vindo de QSettings/0 (`:96-98`), frame Sunken.

| Aba/campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Speed Dial Name | `.ui:41-53`, aceito `:216` | "Duration" | — |
| Functions (tree com Fade In/Fade Out/Duration factor) | `.ui:59-212`, `:270-372` | vazio | multiseleção na add; delegate ComboBox com "(Not Sent)/0(×0?)/1/16…16" (`vcspeeddialfunction.cpp:92-135`); copiar/colar fatores; função pode ser qualquer tipo (sem filtro) |
| Input: Absolute Value range + ms precision + input | `.ui:219-255`, `:70-90`,`:222-228` | 0–10000 ms (0–10 s) | precisão alterna s↔ms com máx 600 s/600000 ms (`:378-398`) |
| Input: Tap (input+tecla) | `.ui:256-263`, `:92-98` | nenhum | tecla default vazia |
| Input: Apply (input+tecla) | `.ui:264-271`, `:100-106` | nenhum | — |
| Appearance: Show +/- , dial, tap, hours, minutes, seconds, milliseconds, mult/div buttons, apply | `.ui:287-369`, `:138-148`,`:245-256` | mask default 0x00FF (todos os campos do relógio, `speeddial.cpp:48`,`:627-630`) menos Infinite (`vcspeeddial.cpp:166-167`) | Some apenas visibilidade; o valor continua RF |
| Multiplier: reset factor on dial change + mult/div/reset inputs e teclas | `.ui:370-405`, `:108-136`,`:236-243` | desmarcado | `ResetFactorOnDialChange` só é gravado quando true (`vcspeeddial.cpp:1082-1083`) |
| Presets: Add/Remove; Preset Name; Preset Value (dial) e combo Fixed time/±fatores; input+tecla | `.ui:406-492`, `:150-203`,`:459-586` | nenhum preset | **novo** 🆕 `Factor` (0 = tempo fixo; >0 multiplica; <0 divide, `vcspeeddialpreset.h:80-81`); preset infinito legado vira preset 16 (`vcspeeddial.cpp:839-845`); nome auto = `factorToString`/`speedToString` (`:534-543`) |

**XML** (`vcspeeddial.cpp`, tags em `vcspeeddial.h:42-63`):
`<SpeedDial Caption ID Page [SpeedTypes] Visibility="mask">` → `<Function SpeedFadeIn SpeedFadeOut SpeedDuration>fid</Function>*`, `<WindowState>`, `<Appearance>`, `<AbsoluteValue Minimum Maximum><Input/></AbsoluteValue>`, `<Tap>`, `<Mult>`, `<Div>`, `<MultDivReset>`, `<Apply>` (cada um com `<Input>`), `<ResetFactorOnDialChange>`, `<Time>`, `<TapKey>/<MultKey>/<DivKey>/<MultDivResetKey>/<ApplyKey>`, `<Preset ID [Factor]><Name><Value><Input><Key></Preset>*`.
Legado aceito: `<Infinite>`/`<InfiniteKey>`, `SpeedTypes` attr.
IDs de input: absolute=0, tap=1, mult=2, div=3, multdivreset=4, apply=5 (`vcspeeddial.cpp:41-46`); presets usam id próprio (`ID` ≥ 16).

**Estados de runtime** (`vcspeeddial.cpp`): dial com texto de tempo; label de fator + resultado `(1.0s)` (`:544-560`); botões de preset em FlowLayout, `setDown` quando valor igual (ou fator igual, 🆕 `:382-399`), cor de fundo por stylesheet (`:49-52`,`:412`); botão Apply; tap pisca o stylesheet do botão (`speeddial.cpp:604-625`).

---

## 6. Frame

**Diálogo** `vcframeproperties.*` — abas: **General** (grupo Appearance + input Enable) e **Pages**.
**Default** 200×200 (`vcframe.cpp:58`), header visível, aceita filhos, **caption vazio** (nunca setada; cabeçalho aparece em branco).

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Frame name | `.ui:37-48`, aceito `vcframeproperties.cpp:258` | "" | combinado com nome da página no header (`vcframe.cpp:159-179`) |
| Accept child widgets / Allow resizing / Show header | `.ui:66-104` | true/true/true | header desabilitado quando paging ligado (`vcframeproperties.cpp:52-53`); aplicar header de volta move filhos +40px (`:262-280`) |
| Show enable button | `.ui:105-117` | true | botão ✓/✗ no header, comanda `setDisableState` dos filhos (`vcframe.cpp:121-141`) |
| External Input - Enable (input+tecla) | `.ui:121-123`, `:71-78` | nenhum | `<Enable>` |
| Pages: Enable (checkable group) + Number of pages 1-100 + circular scrolling + clone first page widgets | `.ui:143-224`, `:50-56`,`:186-232` | 1 página, sem loop, sem clone | clone só habilitado com 1 página (`:55-56`); clone é aplicado em `VCFrame::applyProperties` (`vcframe.cpp:922-970`) duplicando os widgets da página 0 e remapeando inputs; largura/n.º de páginas validados no spin |
| Pages: Page Name + input/tecla por página | `.ui:196-219`, `:196-251` | "Page: N" (`vcframepageshortcut.cpp:45-51`) | um shortcut por página; número tem que casar na carga (`vcframe.cpp:1304-1309`) |
| External Input - Previous/Next Page | `.ui:80-104` | nenhum | `<Previous>`/`<Next>` |

**XML** (`vcframe.cpp`, tags em `vcframe.h:40-54` e `vcsoloframe.h:36-38`):
`<Frame Caption ID Page>` (ou `<SoloFrame>`) → `<WindowState>`, `<Appearance>`, `<AllowChildren>`, `<AllowResize>`, `<ShowHeader>`, `<ShowEnableButton>`, `<Mixing>`/`<ExcludeMonitored>` (só Solo), `<Collapsed>`, `<Disabled>`, `<Enable><Key><Input></Enable>`, `<Multipage PagesNum CurrentPage>`, `<Next>`, `<Previous>`, `<Shortcut Page Name><Key><Input></Shortcut>*`, `<PagesLoop>`; depois os filhos na ordem de save (`:1432-1445`).
IDs de input: next=0, prev=1, enable=2, shortcuts base=20 (`vcframe.cpp:60-63`).

**Estados de runtime**: header com botão colapsar ( `:/expand.png` ), label (caption + " - " + nome da página), botão enable (✓ com fundo #D7DE75 quando ligado), botão prev/page-combo (max 100px, fundo preto/texto vermelho)/next, quando multipage (`vcframe.cpp:303-451`); colapso esconde o conteúdo e mostra resize handle (`:232-246`); estado disabled propaga aos filhos e pinta esmaecido.

---

## 7. SoloFrame

Herda **tudo** do Frame (`vcsoloframeproperties.h:33`, diálogo com os mesmos tabs) e adiciona na aba General o grupo "Solo Frame properties" (`vcsoloframeproperties.cpp:37-53`):

| Campo | Fonte | Default |
|---|---|---|
| Mix sliders in playback mode | `:43-45` | false → `<Mixing>true/false` no XML (`vcframe.cpp:1357-1364`) |
| Exclude Monitored Functions | `:47-48`,`vcframe.cpp:1105-1111` | false → `<ExcludeMonitored>` só gravado quando true (`:1366-1367`) |

No XML o nó é **`<SoloFrame>`** (`vcsoloframe.cpp:218-221`); comportamento de exclusividade só em runtime (opera em `VCSoloFrame::notifyFunctionStarting`, `:168-180`). Estados visuais: header com estilo vermelho próprio (`vcsoloframe.cpp:51-58`).

---

## 8. Label

**Sem diálogo de propriedades** — `editProperties()` abre um `QInputDialog` "Rename Label" só de caption (`vclabel.cpp:72-80`).
**Default** 100×30 (`:43`), caption "Label" (`:42`).
**XML**: `<Label Caption ID Page>` → `<WindowState>`, `<Appearance>` (`:86-140`). Nenhum input/tecla (herda `updateFeedback()` vazio, `vclabel.h:65-66`).

---

## 9. Cue List

**Diálogo** `vccuelistproperties.*` — abas: **Cue List**, **Playback**, **Next Cue**, **Previous Cue**, **Side Fader**.
**Default** 300×220 (`vccuelist.cpp:252-257`), caption "Cue list" (`:250`), frame Sunken.

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Cue list name | `.ui:36-58`, `:144` | "Cue list" | — |
| Chaser (attach/detach) | `.ui:68-123`, `:195-211` | nenhum | filtro: **ChaserType + SequenceType** apenas (`:199`) |
| Playback buttons layout: Play/Pause+Stop ou Play/Stop+Pause | `.ui:174-199`, `:127-134`,`:149-153` | Play/Pause+Stop | troca tooltips dos inputs (`:213-225`) |
| Next/Previous behavior (4 opções) | `.ui:124-159`, `:57`,`:155-156` | DefaultRunFirst | ordem: DefaultRunFirst, RunNext, Select, Nothing (`vccuelist.h:236-242`) |
| Playback: Play/Pause input+tecla | `.ui:202-227`, `:68-75` | nenhum | título do grupo muda com o layout |
| Playback: Stop input+tecla | `.ui:210-211`,`:77-84` | nenhum | idem |
| Next Cue / Previous Cue inputs+teclas | `.ui:228-273`, `:86-108` | nenhum | — |
| Side Fader: None/Crossfade/Steps + input | `.ui:274-362`, `:114-125`,`:171-176` | None | input sem key; modos: 0/Crossfade/Steps (`vccuelist.cpp:1129-1147`) |

**XML** (`vccuelist.cpp`, tags em `vccuelist.h:50-64`):
`<CueList Caption ID Page>` → `<WindowState>`, `<Appearance>`, `<Chaser>fid</Chaser>`, `<PlaybackLayout>1</PlaybackLayout>` (só se ≠ 0), `<NextPrevBehavior>n</NextPrevBehavior>`, `<Next>`/`<Previous>`/`<Playback>`/`<Stop>` (Key+Input), `<SlidersMode>Crossfade|Steps</SlidersMode>` (só se ≠ None), `<CrossLeft>` (input do side fader; `<CrossRight>` legado ignorado), `<Function>` legado (vira um Chaser novo, `:1733-1759`).
IDs: next=0, previous=1, playback=2, sidefader=3, stop=4 (`vccuelist.cpp:65-69`).

**Estados de runtime**: tree com colunas #/Name/FadeIn/FadeOut/Duration/Notes (Notes editável) (`:52-57`,`:150-175`); progress bar 200 ms (stylo disabled/fade verde/hold azul, `:71-85`,`:177-182`); botões crossfade (visível só com side fader), play/pause/stop/prev/next 32px; barra de play com cor `#5B81FF` rodando e `player_play/pause/stop` (`:616-700`,`:916-930`); labels de step `#n` azul/laranja e sliders de porcentagem (modo Crossfade; em Steps esconde labels de %) (`:106-141`,`:1114-1127`); duplo-clique numa cue executa (`:214-215`).

---

## 10. XY Pad

**Diálogo** `vcxypadproperties.*` — abas: **General**, **Fixtures**, **Presets**.
**Default** 230×230 (`vcxypad.cpp:164-169`), caption "XY Pad" (`:161`), frame Sunken.

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| XY Pad Name | `.ui:102-115`, `:78`,`:1004` | "XY Pad" | — |
| Y-Axis slider movement Normal/Inverted | `.ui:116-141`, `:80-81`,`:1011-1014` | Normal | attr `InvertedAppearance="0|1"` (`vcxypad.cpp:1245-1252`) |
| General: Pan / Tilt / Pan Fine / Tilt Fine inputs | `.ui:56-87`, `:83-133` | nenhum | Pan/Tilt aceitam odd values; fine usa os coarse para compor (`:86-133`) |
| General: Width / Height inputs | `.ui:135-149` | nenhum | controlam a janela de range (range window) |
| Fixtures: tree Fixture/X-Axis/Y-Axis + Add/Remove/Edit | `.ui:144-301`, `:244-330` | vazio | Add usa `FixtureSelection` modo Heads (`:245-330`); editor por fixture: Min/Max/Reverse de X e Y com unidades `%`/`°`/DMX (`vcxypadfixtureeditor.cpp:36-79`,`:117-134`; `.ui:36-147`) |
| Presets: tree + Add position/EFX/Scene/Fixture Group + Remove/Move + nome | `.ui:303-469`, `:728-884` | vazio | EFX só `EFXType` (`:739-765`); Scene só `SceneType` **e exige** canal Pan/Tilt na cena (`:767-817`); Fixture Group escolhe heads não usados (`:819-866`) |
| Presets: input+tecla por preset | `.ui:462-464`, `:169-178`,`:495-513` | nenhum | ids próprios ≥ 16 |
| DEBUG: Display Mode Degrees/Percentage/DMX (aba Fixtures) | `.ui:253-286`, `:158-163` | Degrees | muda a forma como as faixas são mostradas/ editadas (não o XML) |

**XML** (`vcxypad.cpp`, tags em `vcxypad.h:55-72`, `vcxypadfixture.h:42-52`, `vcxypadpreset.h:35-45`):
`<XYPad Caption ID Page InvertedAppearance="0|1">` → `<WindowState>`, `<Appearance>`, `<Fixture ID Head><Axis ID="X|Y" LowLimit HighLimit Reverse></Fixture>*`, `<Window hMin hMax vMin vMax>` (só se ≠ 0/0/256/256), `<Pan Position="x"><Input></Pan>`, `<Tilt Position="y"><Input></Tilt>`, `<PanFine>`, `<TiltFine>`, `<Width>`, `<Height>` (inputs 4-7), `<Preset ID><Type>Position|EFX|Scene|FixtureGroup</Type><Name>`, `<FuncID>` (EFX/Scene), `<X>`/`<Y>` (Position), `<Fixture ID Head>` (grupo), `<Input>`, `<Key>`.
IDs: pan=0, tilt=1, width=2, height=3, panfine=4, tiltfine=5 (`vcxypad.cpp:56-61`).

**Estados de runtime** (`vcxypadarea.cpp:276-340`): moldura; crosshair pontilhado no centro; faixa de range verde translúcida quando janela ≠ total (`:313-321`); título = caption + `###.### : ###.###` (coarse.fine) + ângulo em graus ou `%` (`:160-190`); ponto ativo + posições de fixtures desenhados como pixmaps (`:325-340`); sliders verticais/horizontais + range sliders (ctkRangeSlider) nas bordas (`vcxypad.cpp:90-144`); botões de preset coloridos em FlowLayout (`vcxypadpreset.cpp:46-58`); em Design, `VCXYPadArea` sai de Operate e não interage (`vcxypad.cpp:195-218`).

---

## 11. Animation (`VCMatrix`)

**Diálogo** `vcmatrixproperties.*` — abas: **General**, **Custom Controls**.
**Default** 160×120 (`vcmatrix.cpp:52`), caption "Animation N" (`:223-229`).

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Widget name | `.ui:72-132`, `:48`,`:549` | "Animation N" | — |
| RGB Matrix Function (attach/detach) | `.ui:62-125`, `:135-163` | nenhuma | filtro: **somente RGBMatrixType** (`:139-142`) |
| Apply color and preset changes immediately | `.ui:133-139`, `:51-52`,`:551-554` | off | `<Function InstantApply>` |
| Show Label / Slider / Color 1-5 / Preset Combo | `.ui:141-195`, `:67-76`,`:559-569` | **todas ligadas** (`vcmatrix.cpp:563-573`) | máscara `Visibility` |
| Slider External Input | `.ui:198-276`, `:58-65`,`:556-557` | nenhum | sistema próprio (SelectInputChannel/auto-detect; `:169-212`), não o InputSelectionWidget |
| Custom Controls: Colors combo + Add color / Add color knobs / Add color reset | `.ui:321-390`, `:387-418` | vazio | cores 1-5; knobs adicionam R,G,B; reset desabilitado para Color 1 (`:539-545`) |
| Custom Controls: Add preset (Animation) | `.ui:311`,`:420-433` | — | abre `VCMatrixPresetSelection` (algoritmos + propriedades customizadas do script, `vcmatrixpresetselection.cpp:80-167`) |
| Custom Controls: Add text | `.ui:300-308`,`:435-449` | "Q Light Controller+" | texto livre |
| Custom Controls: Remove + tree (Type/Value) | `.ui:395-437`, `:451-495` | — | remoção de knob remove os outros dois da tríade (`:459-491`) |
| Input+tecla por control custom | `.ui:392-393`, `:497-515` | nenhum | botões expõem key + feedback; knobs só input (`:526-536`) |

**XML** (`vcmatrix.cpp`, tags em `vcmatrix.h:43-56`, `vcmatrixcontrol.h:37-43`):
`<Matrix Caption ID Page>` → `<WindowState>`, `<Appearance>`, `<Function ID="fid" [InstantApply="true"]/>`, `<Input>`, `<Visibility>mask</Visibility>` (só se ≠ default), `<Control ID><Type>Color1…Color5Knob/ColorNReset/Animation/Image/Text</Type><Color>#hex</Color>` (cores) ou `<Resource>` (animation/text/imagem), `<Property Name="p">value</Property>*`, `<Input>`, `<Key>`.
Type strings em `vcmatrixcontrol.cpp` `typeToString`; IDs de control começam em 1 (0 é o slider principal — comentário em `vcmatrixcontrol.h:115-117`).

**Estados de runtime** (`vcmatrix.cpp`): slider de intensidade; label com a caption; combo de algoritmos do RGBMatrix (`:182-187`); 5 botões de cor com ícone 42×42 da cor atual (transparente se cor inválida, `:712-739`); custom buttons/knobs (styles de cor), fila de `FlowLayout`; quando a função para, o slider volta a 0 (`:666-672`); knobs e botões custom sincronizam valor/estado (`:750-...`,`:1342-1375`).

---

## 12. Clock

**Diálogo** `vcclockproperties.*` — abas: **General**, **Input**.
**Default** 150×50 (`vcclock.cpp:63`), caption vazia (`:62`), fonte bold 28px.

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Clock type: Clock / Stopwatch / Countdown | `.ui:45-117`, `:60-84`,`:129-137` | Clock | Clock não tem input ("No input control available", `:76-79`); Countdown grava H/M/S (máx 23/59/59) |
| Schedule (tree Function/Time + Add/Remove) | `.ui:119-199`, `:86-87`,`:189-215` | vazio | Add usa `FunctionSelection` sem filtro; Time edit HH:mm:ss; **só usada em modo Clock** (Countdown dispara tudo que está na lista, `:196-213`) |
| Play/Pause input + tecla | `.ui:216-235`, `:40-47` | nenhum | escondido em Clock; histerese p/ slider (`:336-354`) |
| Reset input + tecla | `.ui:216-235`, `:49-56` | nenhum | idem (`:355-373`) |

**XML** (`vcclock.cpp`, defines locais em `:32-42`):
`<Clock Type="Clock|Stopwatch|Countdown" [Hours Minutes Seconds]>`, `<Schedule Function="fid" Time="HH:mm:ss">*`, `<PlayPause><Key><Input></PlayPause>`, `<Reset><Key><Input></Reset>` (PlayPause/Reset só para type ≠ Clock, `:528-543`).

**Estados de runtime** (`vcclock.cpp:555-579`): Clock mostra `HH:mm:ss` local (string do Qt); Stopwatch/Countdown mostram `m_currentTime` em `HH:mm:ss`; texto centrado com word-wrap; cor de foreground configurável.

---

## 13. Audio Triggers

**Diálogo** `AudioTriggersConfiguration` (`vcaudiotriggersproperties.*`) — abas: **Triggers**, **Input**.
**Default** 300×200 (`vcaudiotriggers.cpp:43`), caption vazia.

| Campo | Fonte | Default | Validação/dependência |
|---|---|---|---|
| Widget name | `.ui:48-54`,`:124`, aceito `:88` | "" | — |
| Number of spectrum bars | `.ui:94-112`, `:58-63` | 16 (min 5, max 32) | `setSpectrumBarsNumber` recria as barras e re-registra no capture (`vcaudiotriggers.cpp:560-603`) |
| Tree por barra: Name ("Volume Bar"/"#n (Hz-Hz)") / Type (None, DMX, Function, VC Widget) / Assign / Info / Disable threshold / Enable threshold / Divisor | `.ui:55-93`, `:217-257` | tipo None | FM/QM: thresholds 5-95% só para barras de função ou VC widget não-slider (`:178-200`); Divisor 1-64 só para VC widget SpeedDial/CueList (`:202-214`) |
| Assign: DMX → `ChannelsSelection`; Function → `FunctionSelection`; VC Widget → `VCWidgetSelection` com filtro Slider/Button/SpeedDial/CueList | `:274-349` | — | info mostra "No function"/"No widget"/"Not assigned"/"n channels" |
| Input + Key | `.ui:130-152`, `:66-72`,`:89-90` | nenhum | usa InputSelectionWidget padrão |

**XML** (`vcaudiotriggers.cpp`, tags em `:37-41`, `ui/src/audiobar.h:36-43`):
`<AudioTriggers BarsNumber="N" Caption ID Page>` → `<WindowState>`, `<Appearance>`, `<Key>`, `<Input>`, `<VolumeBar Name Type MinThreshold MaxThreshold Divisor Index>` e `<SpectrumBar ...>` por barra atribuída; barra DMX tem filho `<DMXChannels>fxi,ch,fxi,ch…</DMXChannels>`; barra função usa attr `Function="fid"`; barra VC widget usa `WidgetID="wid"` (`audiobar.cpp:309-349`).
Só grava barras com tipo ≠ None; se nenhuma barra estiver atribuída, o save termina sem corpo (`vcaudiotriggers.cpp:703-736`).

**Estados de runtime**: botão enable ✓ (32×32, fundo #D7DE75 quando checked), label com gradiente verde escuro, `AudioTriggerWidget` com as barras espectrais + slider de volume vertical 32px (`vcaudiotriggers.cpp:70-136`); em Design fica desabilitado; captura só com Operate + botão ligado.

---

## 14. Button Matrix e Slider Matrix (ações de criação, não tipos)

**Add Button Matrix** (`addvcbuttonmatrix.ui/.cpp`): tree Function/Type + Add/Remove; "Horizontal/Vertical button count" (default 5×5 pela QSettings, `:55-67`); "Button size" px (default = 50 do VCButton, `:69-74`); Allocation "selected/total" (`:194-199`); Frame Normal/Solo (default Normal, `:76-80`).
Criação em `virtualconsole.cpp:1116-1186`: cria `VCFrame` ou `VCSoloFrame` filho, **header escondido** (`:1146`), sem resize (`:1151`), `allowChildren=false` (`:1182`), dimensões `(h*sz + 2*pad) × (v*sz + 2*pad)` com snap opcional à grade; para cada célula cria um `VCButton` de tamanho `sz`, atribui a função correspondente (se houver) e caption = nome da função; botões sobrando ficam sem função. **No `.qxw` não há nó próprio** — vira `<Frame>/<SoloFrame>` com N `<Button>`.

**Add Slider Matrix** (`addvcslidermatrix.ui/.cpp`): Amount (min 1), Height (min 100), Width (min 10, default 60), defaults por QSettings (`SETTINGS_SLIDER_SIZE`/`slidermatrix/defaultSize`, `:43-59`).
Criação em `virtualconsole.cpp:1199-1253`: `VCFrame` filho, header escondido, sem resize/children, largura `count*width + 2*padX`, cria N `VCSlider` (modo default Playback) lado a lado, sem função atribuída. **Sem nó próprio no `.qxw`**.

---

## 15. Grand Master (dock direito)

Não é widget de canvas; não tem XML próprio. Config em VC Settings → aba Grand Master (`vcproperties.ui:698-890`): Visible, Channels (Intensity/All), Values (Reduce/Limit), Slider movement (Normal/Inverted), External Input (universe/channel read-only + Auto Detect + Choose).
Widgets (`vcdockarea.cpp:28-61`, `grandmasterslider.cpp`): `GrandMasterSlider` 40px de largura com label de valor no topo (**3 dígitos** em Limit; **%** em Reduce, `:169-184`), slider 0-255 com handle vermelho, label "GM" embaixo; `invertedAppearance` conforme SliderMode; tooltip explica modo/canais (`:140-167`); feedback para o input externo (`:202-226`).
Persistência: `<GrandMaster>` + `<Input>` dentro de `<Properties>` (§2.2). O resto do dock não é salvo.

---

## 16. Índices consolidados

### 16.1 Chaves XML por widget

| Widget | Nó raiz | Extras vs. base | Fonte |
|---|---|---|---|
| Button | `Button` | `Icon`, `Function`, `Action`(+`FadeOut`/`Override`/`ForceLTP`), `Key`, `Intensity` | `vcbutton.h:44-64` |
| Slider | `Slider` | attrs `WidgetStyle`/`InvertedAppearance`/`CatchValues`; `SliderMode`, `Reset`, `Level`+`Channel`, `Playback`+`Flash` | `vcslider.h:45-74` |
| SpeedDial | `SpeedDial` | `Function`s, `AbsoluteValue`, `Tap`/`Mult`/`Div`/`MultDivReset`/`Apply`, `*Key`, `ResetFactorOnDialChange`, `Visibility`, `Time`, `Preset` | `vcspeeddial.h:42-63`, `vcspeeddialpreset.h:35-39` |
| Frame | `Frame` | `AllowChildren`, `AllowResize`, `ShowHeader`, `ShowEnableButton`, `Collapsed`, `Disabled`, `Enable`, `Multipage`, `Next`, `Previous`, `Shortcut`, `PagesLoop` | `vcframe.h:40-54` |
| SoloFrame | `SoloFrame` | + `Mixing`, `ExcludeMonitored` | `vcsoloframe.h:36-38` |
| Label | `Label` | — | `vclabel.h:36` |
| CueList | `CueList` | `Chaser`, `PlaybackLayout`, `NextPrevBehavior`, `Next`/`Previous`/`Playback`/`Stop`, `SlidersMode`, `CrossLeft` | `vccuelist.h:50-64` |
| XYPad | `XYPad` | attr `InvertedAppearance`; `Fixture`+`Axis`, `Window`, `Pan`/`Tilt`(attr `Position`), `PanFine`/`TiltFine`/`Width`/`Height`, `Preset` | `vcxypad.h:55-72` |
| Animation | `Matrix` | `Function`(attr `InstantApply`), `Visibility`, `Control` | `vcmatrix.h:43-56` |
| Clock | `Clock` | attrs `Type`/`Hours`/`Minutes`/`Seconds`; `Schedule`, `PlayPause`, `Reset` | `vcclock.cpp:32-42` |
| AudioTriggers | `AudioTriggers` | attr `BarsNumber`; `Key`, `Input`, `VolumeBar`, `SpectrumBar` | `vcaudiotriggers.cpp:37-41` |
| GM (dock) | `Properties/GrandMaster` | attrs `Visible`/`ChannelMode`/`ValueMode`/`SliderMode`; filho `Input` | `vcproperties.h:45-53` |

### 16.2 IDs de fontes de input (por widget)

| Widget | IDs |
|---|---|
| Button / Animation / AudioTriggers | 0 (default) |
| Slider | 0 slider, 1 reset override, 2 flash |
| SpeedDial | 0 absolute, 1 tap, 2 mult, 3 div, 4 multdivreset, 5 apply |
| Frame/SoloFrame | 0 next, 1 previous, 2 enable, 20+ shortcuits de página |
| CueList | 0 next, 1 previous, 2 playback, 3 side fader, 4 stop |
| XYPad | 0 pan, 1 tilt, 2 width, 3 height, 4 pan fine, 5 tilt fine |
| Clock | 0 play/pause, 1 reset |
| Presets (SpeedDial/XYPad) | `ID` próprio ≥ 16 |
| Controls do Animation | `ID` próprio ≥ 1 |

### 16.3 Defaults de criação (não persistidos no `.qxw`)

| Widget | Tamanho default | Caption default | Fonte |
|---|---|---|---|
| Button | 50×50 | "Button N" | `vcbutton.cpp:64`,`:129-135` |
| Slider | 60×200 | "Slider N" | `vcslider.cpp:66`,`:230-236` |
| Knob (menu) | 60×90 | "Knob N" | `virtualconsole.cpp:1261-1265` |
| SpeedDial | 200×180 | "Duration" | `vcspeeddial.cpp:47`,`:87` |
| Label | 100×30 | "Label" | `vclabel.cpp:42-43` |
| XYPad | 230×230 | "XY Pad" | `vcxypad.cpp:161-169` |
| CueList | 300×220 | "Cue list" | `vccuelist.cpp:250-257` |
| Frame | 200×200 | (vazio) | `vcframe.cpp:58`,`:92-96` |
| SoloFrame | 200×200 | (vazio) | `vcsoloframe.cpp:60-65` |
| AudioTriggers | 300×200 | (vazio) | `vcaudiotriggers.cpp:43` |
| Animation | 160×120 | "Animation N" | `vcmatrix.cpp:52`,`:223-229` |
| Clock | 150×50 | (vazio) | `vcclock.cpp:62-63` |

---

## 17. Dependências e validações (resumo)

- **Função obrigatória de fato** (mas não validada no diálogo): Button (Toggle/Flash), Slider Playback, CueList (Chaser), Animation (RGB Matrix), SpeedDial (lista de funções), AudioTriggers (barras de função). Sem vínculo o widget existe e não faz nada.
- **Modo Slider ↔ painel**: trocar de modo só reconfigura ranges e registra/desregistra DMXSource; ao entrar em Level o controlador de canais nunca é esvaziado, então voltar a Level recupera a seleção anterior.
- **GlobalTransition** 🆕: zerar/trocar o modo zera o tempo global (`vcslider.cpp:492-493`); apagar o slider deixa o tempo global onde estava (TODO do fork em `docs/VC-REDESIGN-TODO.md` não cobre).
- **SoloFrame**: exclusividade exige `notifyFunctionStarting`; `Mixing` afeta a intensidade repassada; `ExcludeMonitored` exclui funções monitoradas do stop.
- **Frame/páginas**: `PagesNum` 1–100; clone só com 1 página no diálogo; shortcuits precisam casar com o número de páginas no load (`vcframe.cpp:1304-1309`); inputs remapeados por página no clone (`remapInputSources`, `vcwidget.cpp:713-730`).
- **XY Pad**: Scene preset exige Pan/Tilt (`vcxypadproperties.cpp:786-808`); fixture axis ranges validam min<max (`vcxypadfixtureeditor.cpp:93-115`).
- **Slider**: limits validam low<high (`vcsliderproperties.cpp:586-596`).
- **SpeedDial**: faixa absoluta máx 600 s (ou 600000 ms com precisão fina), preset com fator ±(1..16) ou tempo fixo.
- **AudioTriggers**: nº de barras 5–32; thresholds 5–95%; divisor 1–64.

---

## 18. Extensões do fork vs upstream (o que o Open Lights precisa emitir a mais)

| Item | Onde | Nó/atributo | Nota |
|---|---|---|---|
| Grid configurável 🆕 | `vcproperties.h:55-59`, `vcproperties.cpp:227-255` | `<Grid X Y Visible Snap>` | commit `04c7df1cd`; upstream não tem grade na VC |
| GlobalTransition 🆕 | `vcslider.h:74`,`vcslider.cpp:471-479` | `<SliderMode>GlobalTransition</SliderMode>` | commit `46e420f6e`; `KXMLQLCVCSliderGlobalTransition` define existe mas não é usado |
| SpeedDial speed factor 🆕 | `vcspeeddialpreset.h:39`, `vcspeeddialpreset.cpp:132-153` | `<Preset ID="…" Factor="n">` | commit `93dbe6f7c`; `Factor` ausente = 0 (tempo fixo) |
| Visibilidade do GM | `vcproperties.cpp:333` | `<GrandMaster Visible="0|1">` | já é upstream 4.12+, mas o fork tornou o dock configurável |
| Paleta de defaults / snap / guidas / undo | `docs/VC-REDESIGN-TODO.md:21-48` | — | M1/M1.5 não geram XML novo (exceto `<Grid>`) |

---

## 19. Decisões em aberto / riscos para o ticket 10 (inspetor)

❓ **Mapeamento para o inspetor M3**: o alvo propõe abas "Widget, Função, Aparência, Entrada, Geometria" (`docs/VC-REDESIGN-TODO.md:63-66`), mas hoje não há aba de Aparência nos diálogos (só o SpeedDial tem uma com checkboxes de visibilidade) e não há Geometria numérica. O Open Lights precisa decidir se mantém paridade de *campos* (incluindo cor/fonte/imagem/borda como no menu de contexto) ou se o inspetor cobre só o que cada diálogo expõe. → alimenta o ticket 10.
❓ **Todos os campos vão ao `.qxw`?** Sim: toda configuração por widget listada acima é persistida no nó do widget. Tamanho da tela VC, grade e GM também são persistidos, mas no `<Properties>` (global), não em cada widget. Tamanhos default de criação não fazem parte do arquivo (QSettings).
❓ **Caption default vazio** (Frame, SoloFrame, Clock, AudioTriggers): a UI do Open Lights deve inventar nome na criação? O fork não nomeia.
❓ **`Enabled`/`Disabled` de Frame** e `Visible` de widget: existem no XML (`Disabled`, `WindowState Visible`), mas a UI desenha disabled apenas como herança de Frame; botões de enable/disable são só de Frame.
❓ **Knob** não é tipo próprio: é `Slider WidgetStyle="Knob"`. No `.qxw` do corpus é indistinguível de um slider de 60×90.
❓ **pt_BR**: `ui/src/qlcplus_pt_BR.ts` tem as strings (labels "Geral", "Aparência", "Entrada externa", "Combinação de teclas" etc.), mas a tradução é parcial/desatualizada em vários diálogos — não serve como fonte canônica de rótulos.

---

## 20. Referência rápida de arquivos

- Base e aparência: `ui/src/virtualconsole/vcwidget.cpp` / `.h` / `virtualconsole.cpp` / `inputselectionwidget.*` / `vcproperties.*` / `vcpropertieseditor.*`
- Diálogos por widget: `vcbuttonproperties.*`, `vcsliderproperties.*`, `vcspeeddialproperties.*`, `vcframeproperties.*`, `vcsoloframeproperties.*`, `vccuelistproperties.*`, `vcxypadproperties.*` + `vcxypadfixtureeditor.*`, `vcmatrixproperties.*` + `vcmatrixpresetselection.*`, `vcclockproperties.*`, `vcaudiotriggersproperties.*`, `addvcbuttonmatrix.*`, `addvcslidermatrix.*`
- XML por widget: `vcbutton.cpp`, `vcslider.cpp`, `vcspeeddial.cpp` + `vcspeeddialpreset.cpp` + `vcspeeddialfunction.cpp`, `vcframe.cpp` + `vcframepageshortcut.cpp`, `vcsoloframe.cpp`, `vclabel.cpp`, `vccuelist.cpp`, `vcxypad.cpp` + `vcxypadfixture.cpp` + `vcxypadpreset.cpp`, `vcmatrix.cpp` + `vcmatrixcontrol.cpp`, `vcclock.cpp`, `vcaudiotriggers.cpp` + `ui/src/audiobar.cpp`, `grandmasterslider.cpp` + `vcdockarea.cpp`
- Config global: `vcproperties.cpp`, `engine/src/grandmaster.cpp`
