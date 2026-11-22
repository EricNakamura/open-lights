# Propriedades e XML dos 14 widgets

Type: research
Status: resolved
Blocked by: —

## Question

Matriz completa, por tipo de widget, do que o fork expõe para configurar e do que vai para o `.qxw`:

- Button, Slider (Level/Playback/Submaster/GlobalTransition + estilo knob), SpeedDial, Frame, SoloFrame, Label, CueList, XYPad, Animation (`vcmatrix`), Clock, AudioTriggers, Button Matrix, Slider Matrix e Grand Master (dock);
- para cada um: abas/campos dos diálogos de propriedades (Widget/Função/Entrada/Aparência/Tecla), defaults, validação e dependências (ex.: Playback exige função; SoloFrame e páginas);
- XML: nós e atributos, incluindo extensões do fork;
- estados de runtime que a UI precisa desenhar (não a semântica DMX).

Saída: `.scratch/virtual-console/research/03-propriedades-widgets.md` (matriz + referências) e resumo no `## Answer`.

## Answer

Matriz completa em [research/03-propriedades-widgets.md](../research/03-propriedades-widgets.md) (campos, defaults, validação, XML e estados de runtime por widget, com `arquivo:linha`).

- **O inspetor M3 não existe no fork** ("Widget/Função/Aparência/Entrada/Geometria" estão desmarcados no TODO). Cada widget tem diálogo modal próprio; o comum aparece como grupos embutidos: `InputSelectionWidget` (External Input + Key combination) e a aparência vive no menu Edit (Background/Foreground/Font/Frame), gravada em `<Appearance>`.
- **Nenhum diálogo tem geometria** — posição/tamanho só por arraste/redimensionamento; no `.qxw` vão em `<WindowState Visible X Y Width Height>`.
- **Tamanhos default são QSettings globais, não XML** (Button 50×50, Slider 60×200, Knob 60×90, SpeedDial 200×180, Label 100×30, XY 230×230, CueList 300×220, Frame/Solo 200×200, AudioTriggers 300×200, Animation 160×120, Clock 150×50); captions default irregulares ("Button N", "Duration", "Cue list", "XY Pad"; vazio em Frame/Solo/Clock/AudioTriggers).
- **Button**: Caption, Function, Action (Toggle/Flash/Blackout/StopAll), Flash Override/ForceLTP, fade do StopAll, Intensity opcional, Input+Key; XML `<Button Icon>` + `<Function>` + `<Action>` + `<Key>` + `<Intensity>`.
- **Slider**: knob é `Slider WidgetStyle="Knob"` (não é tipo). Abas General/GlobalTransition🆕/Level/Playback/Submaster; Level = limits + árvore de canais + Click&Go + monitor/reset, Playback = função + flash. `<Level>` e `<Playback>` são sempre gravados; `<SliderMode>` pode valer `GlobalTransition` (fork).
- **SpeedDial**: Functions (fatores fade in/out/duration), Input (faixa absoluta, tap, apply, mult/div/reset), Appearance (máscara de visibilidade), Presets com tempo fixo ou **Factor🆕** (`<Preset ID Factor>`), cada preset com Input+Key próprios.
- **Frame/SoloFrame**: Accept children / Allow resize / Show header / Show enable button; Pages (1–100, loop, clone da 1ª página, nomes + shortcuts por página). Solo adiciona Mixing + ExcludeMonitored e usa nó `<SoloFrame>`.
- **Label** não tem diálogo além de renomear (só caption) nem input. **CueList**: Chaser (só Chaser/Sequence), layout de botões, Next/Prev behavior, 4 inputs de operação + side fader None/Crossfade/Steps.
- **XYPad**: General (inverter Y + 6 inputs), Fixtures (limits X/Y + Reverse por head), Presets (Position/EFX/Scene com checagem Pan-Tilt/Fixture Group + input/tecla) + `<Window>` de range.
- **Animation (`vcmatrix`)**: função RGB Matrix + InstantApply, máscara de visibilidade, custom controls (cores/knobs/reset/animation/text) com input/tecla; XML `<Matrix>/<Control>`.
- **Clock** (tipo + schedules + PlayPause/Reset), **AudioTriggers** (5–32 barras, tipo por barra, thresholds, divisor, input/tecla) e **GM** (só dock, config em `<Properties><GrandMaster>`, sem XML de widget) fecham a lista.
- **Button/Slider Matrix são ações de criação, não tipos**: geram um Frame (normal — ou Solo, no caso dos botões) com N botões/sliders filhos — indistinguíveis de widgets comuns no `.qxw`. Extensões do fork: `<Grid X Y Visible Snap>`🆕, `GlobalTransition`🆕 e `<Preset Factor>`🆕; decisões em aberto marcadas no arquivo (mapeamento do inspetor, caption vazio, escopo da Aparência, semântica de enabled/visible).