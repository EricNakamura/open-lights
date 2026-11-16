# F1.1 — Semântica da operação da Virtual Console (spec de porte, não do editor)

> Ticket: [f11-vc-no-engine.md](../issues/f11-vc-no-engine.md) · Data: 2026-11-16 · Status: rascunho para porte
>
> **Fonte única**: fork `qlcplus-LEGACY` @ `93dbe6f7c` (somente leitura) — `ui/src/virtualconsole/`, `ui/src/app.cpp`, `engine/src/{function,scene,mastertimer,universe,genericfader,inputoutputmap,grandmaster,doc}.cpp`. Linhas citadas são da **árvore de trabalho** (igual ao HEAD nos arquivos citados; `vcslider.cpp` tem o TODO do commit `d1fd61273`, citado abaixo). Nada foi modificado.
> **Contexto já mapeado** (não repetido aqui): f04 §1–2 (fade, fader, prioridades), f04 §3 (universo/HTP/LTP/GM), f04 §5 (Scene), f04 §6 (ordem do tick); corpus §2.3 (forma XML dos widgets).
> **Legenda**: `[upstream]` = idêntico ao upstream `f442b9882`; `[fork]` = mudança do fork; `[wt]` = árvore de trabalho não commitada.
> **Escopo**: só operação. Editor (diálogos de propriedades, undo, nudge, grade, cópia/colar) fora.

---

## 0. Gist para o porte

1. **A VC é um conjunto de widgets que rodam na UI, mas cujo efeito é 100% engine**: `loadXML` reconstrói a árvore de widgets (Frame raiz → filhos); o runtime liga/desliga cada widget como `DMXSource` na troca de modo (Design/Operate) e cada widget se inscreve nos sinais do engine (função rodou/parou/flash, blackout, GM).
2. **Estado de XML ≠ estado de runtime**: XML guarda forma/ligação/aparência/vínculos; runtime guarda `m_levelValue`-style, `m_currentFactor` do SpeedDial, `m_fadersMap`, estado Inactive/Monitoring/Active do botão, o tempo da transição global (`Doc`, nunca no `.qxw`) e o valor do GM (volta a 255 no load).
3. **Quem escreve DMX por tick**: `VCSlider` em Level (fader próprio por universo) e Playback (não escreve canal — dirige a intensidade e o start/stop da função); `Scene` quando em flash (DMXSource registrado por `Scene::flash`). Submaster **não** é DMXSource; GlobalTransition **não escreve canal** (alimenta `Doc::globalTransitionTime`). XYPad fora do v1; SimpleDesk fora deste escopo.
4. **Botão**: Toggle = start/stop pelo `MasterTimer` (fila de start, `postRun` no fim); Flash = `Function::flash`/`unFlash` (fader `Flashing` + flags; `m_flashOverrides` decide **prioridade** do fader, `ForceLTP` decide furar HTP); Blackout e StopAll agem no `InputOutputMap`/`MasterTimer`, não em função.
5. **SpeedDial** = valor absoluto (ms) × factor (preset `Factor` do fork) → aplica `setFadeInSpeed/setFadeOutSpeed/setDuration` **na própria função** (persistente), não em override; a transição global substitui fadeIn/fadeOut na leitura (`overrideFade*Speed()`), mas não a duration.
6. **GM**: um único `GrandMaster` no engine (valor, `ValueMode`, `ChannelMode`); o `sliderMode` (Normal/Inverted) é só apresentação. Quem escreve: o slider do dock area (ou o webaccess `GM_VALUE`), na troca do valor; `VirtualConsole::postLoad` repõe 255 + modos do XML.
7. **Blackout** é flag do patch de saída (já mapeado em f04 §3.5); **panic** = `stopAllFunctions()` (síncrono, espera as funções morrerem); **fade-and-stop-all** = `setFaderFadeOut(timeout)` em todos os universos + `stopAllFunctions()` — mas o `postRun` de cada Scene/RGBMatrix **re-escreve o fade-out** com o dela (quirk a confirmar no oráculo, §6).
8. **F1.2 precisa expor**: press/release de botão, valor de slider (0–255 cru), valor+factor+tap de SpeedDial, páginas e enable/disable de Frame, GM (valor + modos), blackout, stop-all e fade-and-stop-all, além do `global_transition_ms` (hoje invisível) e do estado tri-valorado do botão (0/127/255).
9. **Chaves, inputs externos e aparência são da UI** — o engine só precisa das mesmas ações que o webaccess dirige (`pressFunction`, `releaseFunction`, `setSliderValue`, páginas, GM).

---

## 1. Estado por widget e ciclo de vida no runtime

### 1.1 O que o `VirtualConsole::loadXML` constrói

- `VirtualConsole::loadXML` (`ui/src/virtualconsole/virtualconsole.cpp:2859-2894`) lê dois filhos: `<Properties>` → `m_properties` (+ aplica `Size` no frame raiz) e `<Frame>` → `m_contents->loadXML(root)` (o "bottom frame", criado em `createContents`, `virtualconsole.cpp:2402-2412`).
- `VCFrame::loadXML` (`vcframe.cpp:1016-1319`) é o construtor da árvore: para cada filho cria o widget C++ e chama o `loadXML` dele — na ordem em que aparecem, aceitando `Frame`, `SoloFrame`, `Label`, `Button`, `Slider`, `XYPad`, `SpeedDial`, `CueList`, `Clock`, `AudioTriggers`, `Animation` (`vcframe.cpp:1157-1296`). Tag desconhecida → `qWarning` + `skipCurrentElement` (descartada no save).
- Cada filho criado é registrado na **página** do pai (`addWidgetToPageMap`, `vcframe.cpp:1165/1177/1189/1215/1234/1258`) e exibido; o slider ganha o connect de submaster com o pai (`vcframe.cpp:1217-1221`).
- `VirtualConsole::postLoad` (`virtualconsole.cpp:2931-2971`) fecha o ciclo: aplica ao engine `setGrandMasterValue(255)` + `ValueMode`/`ChannelMode` das propriedades (`:2938-2940`); percorre a árvore e insere os widgets no `m_widgetsMap` **re-atribuindo IDs inválidos/duplicados** (`:2942-2964` + `addWidgetInMap`, `virtualconsole.cpp:2455-2484` — o ID novo é aplicado em memória com `setID` e é ele que vai para o próximo save); `m_contents->postLoad()` propaga aos widgets (ex.: `VCSpeedDial::postLoad` remove funções inexistentes, `vcspeeddial.cpp:1158-1169`).
- **Construção de widget é "viva"**: o construtor do `VCSlider` já chama `setSliderMode(Playback)` e `slotModeChanged(m_doc->mode())` (`vcslider.cpp:199-206`); o do `VCButton` começa `Inactive` + `Toggle` (`vcbutton.cpp:81-89`). No load em Design nada se registra como DMXSource.

### 1.2 Estado de runtime vs XML

| Item | XML | Runtime |
|---|---|---|
| Botão: estado | — (sempre `Inactive` no load, `vcbutton.cpp:986-987`) | `m_state ∈ {Inactive, Monitoring, Active}` (`vcbutton.cpp:454-491`) |
| Slider: valor Level | `<Level Value=...>` + `LowLimit`/`HighLimit` | `m_levelValue` (clamp), `m_levelValueChanged` (flag de escrita do tick) (`vcslider.cpp:669-682`) |
| Slider: valor Playback | `<Playback><Function>` (id) | `m_playbackValue` + `m_playbackChangeCounter` (5) — intensidade/start/stop (`vcslider.cpp:1022-1030`) |
| Slider: monitor + override | `<SliderMode … Monitor="true">`, `<OverrideReset>` | `m_monitorEnabled`, `m_monitorValue`, `m_isOverriding` (`vcslider.cpp:695-718, 897-913`) |
| Slider: faders | — | `m_fadersMap` por universo; destruídos ao sair de Operate (`vcslider.cpp:366-371`) |
| **Transição global** | **nada** (só o modo `GlobalTransition` do slider) | `Doc::m_globalTransitionTime` em ms (`doc.cpp:239-247`, `doc.h:516`) |
| SpeedDial: valor (ms) | `<Time>` (`vcspeeddial.cpp:996-999`, `:1121-1122`) | `m_dial->value()`; ao carregar **não** aplica às funções (emitValue=false) |
| SpeedDial: factor | `Factor` por preset (fork, `vcspeeddialpreset.cpp:100, 138-139`) | `m_currentFactor`, `m_factoredValue` (`vcspeeddial.cpp:544-556`) — zero no load |
| SpeedDial: presets | `<Preset ID Name Value Factor>` | botões QPushButton + hash preset→botão (`vcspeeddial.cpp:405-463`) |
| Frame: páginas | `<Multipage PagesNum CurrentPage PagesLoop>` + `Page` em cada widget | `m_currentPage`/`m_pagesMap`; `slotSetPage` esconde/desabilita os das outras páginas (`vcframe.cpp:613-647`) |
| Frame: enable/disable | `<Disabled>`, `<EnableSource>` | `m_disableState`; propaga a filhos (`vcframe.cpp:121-141`) |
| GM | `<Properties><GrandMaster Visible ChannelMode ValueMode SliderMode>` | valor no `GrandMaster` do engine (load = 255), modos reaplicados no postLoad |
| IDs em conflito | `ID` no XML | re-atribuídos no `postLoad`/`addWidgetInMap` |

### 1.3 Modo (Design/Operate) e registro como DMXSource

- O modo do widget é o do `Doc`, **exceto em live edit**: `VCWidget::mode()` devolve `Doc::Design` se `m_liveEdit` (`vcwidget.cpp:1242-1248`) — em live edit botão não dispara, página não aceita input.
- `VCWidget::setDisableState` (`vcwidget.cpp:188-198`) propaga `setEnabled(!disable)` + `enableWidgetUI` só em Operate; `acceptsInput() = mode != Design && isEnabled() && !isDisabled()` (`vcwidget.cpp:583-589`). **Disable é de UI/input; não desregistra DMXSource nem limpa faders** — um slider desabilitado continua escrevendo o valor atual (importante para o harness).
- `VCSlider::slotModeChanged` (`vcslider.cpp:347-376`) `[fork]`: Operate → registra `DMXSource` se `Level|Playback|GlobalTransition` (e em Level força `m_levelValueChanged=true`); Design → desregistra e `requestDelete()` em todos os faders.
- `VCFrame::slotModeChanged` (`vcframe.cpp:649-661`): em Operate reaplica disable-state, `slotSetPage(currentPage())` e `updateSubmasterValue()`.
- `VCSpeedDial::slotModeChanged` (`vcspeeddial.cpp:318-331`): Operate+!=disabled → habilita e atualiza feedback; caso contrário para os timers e desabilita.
- `VCSoloFrame::slotModeChanged/setLiveEdit` (`vcsoloframe.cpp:129-144`): conecta/desconecta os filhos à exclusividade do solo.

### 1.4 Páginas (Frame e SoloFrame) e "exclusividade"

- Multipage é um recurso do **VCFrame** (SoloFrame herda): `slotSetPage(n)` (`vcframe.cpp:613-647`) percorre `m_pagesMap` e faz `setEnabled(true)+show()+updateFeedback()` para a página atual e `setEnabled(false)+hide()` para as outras; `m_doc->setModified()` + `emit pageChanged`. Navegação: `slotNextPage`/`slotPreviousPage` com `PagesLoop`, combo/atalhos por página (`vcframe.cpp:587-611`), atalhos `VCFramePageShortcut` com input source/key (`vcframe.cpp:532-565`).
- **Trocar de página não para funções**: só esconde/desabilita (o `setEnabled(false)` do Qt bloqueia clique/teclado; o DMX do widget continua — ver §1.3).
- A **exclusividade do SoloFrame** é outra coisa: filhos disparam `functionStarting` → `VCSoloFrame::slotWidgetFunctionStarting` (`vcsoloframe.cpp:162-179`) chama `notifyFunctionStarting(fid, mixing ? intensity : 1.0, excludeMonitored)` em todos os outros filhos. Efeitos: `VCButton::notifyFunctionStarting` para Toggle → `f->stop(functionParent())` (`vcbutton.cpp:411-438`); `VCSlider::notifyFunctionStarting` (Playback) → reposiciona/para a função de playback (`vcslider.cpp:1037-1067`). `Exclude` (excludeMonitored) restringe a parada aos que estão ativos/monitorando. Cuidado: no `pressFunction` do botão em solo, um Active iniciado como filho (`startedAsChild`) também é parado (`vcbutton.cpp:727-734`).

### 1.5 Key bindings e input sources

- `Key`: cada widget tem `QKeySequence` (botão `vcbutton.cpp:497-523`; frame enable/next/prev `vcframe.cpp:747-766`; slider reset/flash `vcslider.cpp:915-930`; speeddial tap/mult/div/reset/apply + presets `vcspeeddial.cpp:750-777`). O roteamento é da UI: `VirtualConsole::keyPressEvent` emite `keyPressed` e todos os widgets comparam (`virtualconsole.cpp:2606-2607`, `vcwidget.cpp:832-840`). **Para o engine Rust: a chave é só dado no XML; a UI decide qual ação mandar pelo protocolo.** Exceção de fidelidade: o press de tecla executa exatamente o mesmo caminho do clique/input (`pressFunction`, `flashPlayback`, `slotSetPage`, …).
- `Input` (universe/channel + feedback, `vcwidget.cpp:591-706, 931-999`): **fora do v1** — sem plugins de entrada, nada chega em `slotInputValueChanged`. O modelo do engine deve **preservar os elementos `<Input>` no XML** (R5 do corpus) e não modelar feedback. O único caso que o protocolo reproduz é a *ação* que o input dispararia (press/release/set value).
- `Feedback` (valores lower/upper/monitor) só faz sentido com plugin de entrada — fora do v1.

---

## 2. DMXSource por tick

Ordem do tick (f04 §6, confirmado): MasterTimer → funções (`write`) → **DMXSources** (`timerTickDMXSources`, `mastertimer.cpp:339-355`) → `tickReady` → thread de cada universo: `zeroIntensityChannels` → faders por prioridade → `dumpOutput`. As fontes rodam na **ordem de registro** (`mastertimer.cpp:322-337`).

| Widget/estado | É DMXSource? | O que faz por tick |
|---|---|---|
| VCSlider **Level** | sim, em Operate (`vcslider.cpp:352-357`) | `writeDMXLevel` (`vcslider.cpp:1179-1296`): se `m_levelValueChanged`, para cada `LevelChannel (fixture, canal)` acha/cria `GenericFader` por universo com prioridade `Auto` (ou `Override` se `m_monitorEnabled`, `:1233`) e intensidade = `intensity()` (`:1234`), faz `setStart(current)+setTarget(m_levelValue)+setReady(false)+setElapsed(0)`; `fadeTime` fica 0 ⇒ **salto imediato** no próximo write do fader. Canais LTP ganham `AutoRemove` (`:1262-1263`); se `m_isOverriding`, ganham `Override` (`:1258-1259`). Ao fim, `m_levelValueChanged = false` (`:1295`). |
| VCSlider **Playback** | sim, em Operate | `writeDMXPlayback` (`vcslider.cpp:1298-1339`): **não escreve canal**. Com `m_playbackChangeCounter > 0`: value 0 → `function->stop(functionParent())`; value > 0 → start se parada + `adjustFunctionIntensity(f, value/255 × intensity())`; decrementa o contador. O DMX vem da função. |
| VCSlider **Submaster** | **não** (desregistra, `vcslider.cpp:541-555`) | `setSliderValue` → `setLevelValue` + `emitSubmasterValue()` (`vcslider.cpp:1159-1165`) → conectado ao pai (`vcframe.cpp:1220-1221`, `virtualconsole.cpp:1073-1081`) → `VCFrame::slotSubmasterValueChanged` chama `adjustIntensity(value)` nos filhos diretos (`vcframe.cpp:667-678`); recursão via `VCFrame::adjustIntensity` (`:695-711`). Efeito no DMX é indireto: intensidade de faders Level e do atributo Intensity das funções Playback. |
| VCSlider **GlobalTransition** | registrado por engano/legado (`vcslider.cpp:352-357`), mas `writeDMX` só trata Level/Playback (`:1171-1177`) | `setSliderValue` → `msTime = value*5000/255` → `Doc::setGlobalTransitionTime` (`vcslider.cpp:1422-1429`). `[fork]` |
| **Scene em flash** | sim (registrada em `Scene::flash`, `scene.cpp:650-661`) | `writeDMX` (`scene.cpp:672-717`): na 1ª passada cria fader com prioridade `Universe::Flashing` se `m_flashOverrides`, senão `Auto`; canais com flag `Flashing` (+ `ForceLTP` se pedido) e target = valor da cena. |
| XYPad / CueList / Clock / AudioTriggers / Animation | fora do v1 | registram-se como DMXSource no fork; não portar agora. |
| SimpleDesk | fora deste escopo | — |

**Transição global (`[fork]`)** — a ponte com o resto do engine:
- Alimentada **só** pelo slider em modo `GlobalTransition`: `(value * 5000) / UCHAR_MAX` inteiro (255 → 5000 ms; 51 → 1000 ms; 1 → 19 ms) (`vcslider.cpp:1426`; corpus §3 #3).
- Zerada ao **trocar o modo** do slider (`setSliderMode`: `if (m_sliderMode == GlobalTransition && mode != GlobalTransition) setGlobalTransitionTime(0)`, `vcslider.cpp:492-493`) e no `Doc::clearContents` (`doc.cpp:195`).
- **Não é zerada ao apagar o slider** — TODO conhecido, presente na árvore de trabalho desde o commit `d1fd61273` (`vcslider.cpp:22`: `// TODO: Make the global transition return when deleted`). Confirmado: `~VCSlider` (`vcslider.cpp:214-228`) não toca em `Doc`.
- Consumida em `Function::overrideFadeInSpeed/overrideFadeOutSpeed` (`function.cpp:682-699`): se `!m_flashing && globalTransitionTime() > 0` devolve o tempo global **no lugar** do override; `Scene::write`/`handleFadersEnd` (`scene.cpp:839, 801`) usam `override…()` quando ≠ `defaultSpeed()`. Flash ignora o tempo global (`m_flashing == true`).
- O XML do slider **não** grava o tempo: `saveXML` escreve só o texto `GlobalTransition` no `<SliderMode>` (`vcslider.cpp:1899-1922`). O `loadXMLTransition` declarado no header (`vcslider.h:650`) **não existe no .cpp** — declaração morta do fork.

---

## 3. Button

### 3.1 Ações e caminhos de press/release

`VCButton::pressFunction` (`vcbutton.cpp:714-781`), sempre bloqueado em Design (`:716-718`):

- **Toggle**: sem função → nada. Se `state() == Active` e não for o caso "SoloFrame + startedAsChild" → `f->stop(functionParent())` + `resetIntensityOverrideAttribute()`. Senão: `adjustFunctionIntensity(f, intensity())` (override do atributo `Intensity`; multiplica por `startupIntensity` se `Intensity Adjust` ligado, `:404-409`), caso Chaser/Sequence manda `ChaserAction` de passo 0, e `f->start(m_doc->masterTimer(), functionParent())` → `setState(Active)` → `emit functionStarting(m_function)`.
- **Flash** (só se `state() == Inactive`, `:760-769`): `adjustFunctionIntensity(f, intensity())` + `f->flash(m_doc->masterTimer(), flashOverrides(), flashForceLTP())` + `setState(Active)`.
- **Blackout** (`:770-773`): `m_doc->inputOutputMap()->toggleBlackout()`.
- **StopAll** (`:774-780`): `stopAllFadeTime() == 0 ? masterTimer()->stopAllFunctions() : masterTimer()->fadeAndStopAll(stopAllFadeTime())`.

`releaseFunction` (`:788-804`): só Flash ativo → `f->unFlash(timer)` + `resetIntensityOverrideAttribute()` + `setState(Inactive)`.

`functionParent()` = `FunctionParent(ManualVCWidget, id())` (`:783-786`) — a origem usada no start/stop (`Function::start` acumula sources; `Function::stop` por `ManualVCWidget` **limpa todas as sources**, `function.cpp:1194-1199`).

### 3.2 Flash: o que exatamente acontece no engine

- `Function::flash(timer, shouldOverride, forceLTP)` marca `m_flashing = true` e emite `flashing(id, true)` (`function.cpp:1003-1015`); `Scene::flash` além disso guarda `m_flashOverrides/m_flashForceLTP` e **registra a Scene como DMXSource** (`scene.cpp:650-661`). Se a cena **já está rodando**, `m_fadersMap` já existe e `writeDMX` não cria fader de flash (o flash "não faz nada" em DMX — comportamento do fork a preservar).
- No fader de flash (`scene.cpp:692-708`): prioridade `Universe::Flashing` (2) **somente se `m_flashOverrides`** (o `Override` do XML); senão `Auto` (0). Canais ganham `Flashing` e, se `m_flashForceLTP`, `ForceLTP`.
- No `GenericFader::write`: canal `Flashing` é escrito direto em `universe->write(address+i, byte, forceLTP = flags & ForceLTP)` — sem blend (`genericfader.cpp:291-297`; f04 §2.2). Logo: em canal **LTP**, quem for processado por último vence (prioridade ⇒ flash Override vence); em canal **HTP**, o flash de valor maior vence e o de valor menor é descartado, exceto com `ForceLTP` (f04 §3.2/§8 V4).
- `unFlash` marca `m_flashing=false` + emite `flashing(id,false)` (`function.cpp:1017-1030`); o próximo `writeDMX` cai no else → `handleFadersEnd(timer)` (fade-out de 20 ms quando `fadeOut == 0` no fork, `scene.cpp:799-818`) + `unregisterDMXSource` (`scene.cpp:712-716`).

### 3.3 Estados de monitoramento (como o botão reflete a função)

`slotFunctionRunning` (`vcbutton.cpp:806-814`): Toggle com a função rodando e estado `Inactive` → `Monitoring` (iniciado por outro widget/chaser) + `emit functionStarting` (o solo frame reage).
`slotFunctionStopped` (`:816-824`): Toggle → `Inactive` + `blink(250)`.
`slotFunctionFlashing` (`:826-843`): para Toggle/Flash, acompanha `setState(state ? Active : Inactive)`; exceção: Toggle com a função ainda rodando não volta a Inactive.
`slotBlackoutChanged` (`:862-865`): botão Blackout segue o flag (`Active`/`Inactive`).
`updateState()` (`:473-491`) só é usado pelo editor; no runtime o estado anda por sinais.
O webaccess lê isso como 255/127/0 (`webaccess/src/webaccess.cpp:306-315`).

### 3.4 Start/stop pelos caminhos do `MasterTimer`

- `Function::start` (`function.cpp:1145-1178`): registra a source (se já contém → return; se já há outra source → return, a função continua), se pausada só retoma, senão grava overrides (`m_overrideFadeIn/Out = defaultSpeed()` por padrão, `function.h:788-793`) e `timer->startFunction(this)`.
- `MasterTimer::startFunction` só **enfileira** (`mastertimer.cpp:177-185`). A fila é drenada **no fim** de `timerTickFunctions` (`mastertimer.cpp:286-312`): append à lista → `preRun` (emite `running`) → `write` imediato → `functionStarted`. Ou seja: o start do botão aparece no mesmo tick em que é drenado, com um `write` já no mesmo tick.
- `Function::stop` (`function.cpp:1188-1210`): remove/limpa sources; sem sources → `m_stop = true` (+ `m_preserveAttributes`). No tick seguinte, `timerTickFunctions` vê `function->stopped()` → `postRun` (Scene: `handleFadersEnd` → fade-out; `Function::postRun`: `resetElapsed`, `resetAttributes` se não preservar, emite `stopped`) → remove da lista → `functionStopped` (`mastertimer.cpp:242-284`; `scene.cpp:871-876`; `function.cpp:1052-1072`).
- Se outra fonte ainda tiver a função, o stop do botão só remove a source dele (a função continua).
- `stopAllFunctions` (`mastertimer.cpp:187-202`) seta `m_stopAllFunctions` e **espera sincronamente** a lista esvaziar (loop com sleep de 10 ms) — é o panic.

---

## 4. SpeedDial

### 4.1 Modelo e valor

- O widget é um `SpeedDial` (grupo Qt, `ui/src/speeddial.h`) com um valor em **ms** (`m_dial->value()`), tap e checkbox de infinito legado. O que importa para o engine é o `VCSpeedDial` (`ui/src/virtualconsole/vcspeeddial.cpp`).
- `setSliderValue` não existe aqui; o valor vem do dial. Ações: girar o dial → `valueChanged` → `slotDialValueChanged` (`vcspeeddial.cpp:352-362`) → (a) se `ResetFactorOnDialChange`, `slotMultDivReset()` (factor volta a 1) senão (b) `slotMultDivChanged()` (reaplica com o factor atual).
- `tap()` (`:347-350`) → `SpeedDial::tap()`; para cada função controlada com `durationMultiplier != None` → `Function::tap()` (`:364-375`). `Function::tap` base é no-op (`function.cpp:816-818`); quem implementa: Chaser (passo) e RGBMatrix (roundCheck/resetElapsed) — a v1 só usa RGBMatrix/Scene.

### 4.2 Presets (fork: `Factor`)

- XML: `<Preset ID="n" Factor="f"><Name>...</Name><Value>ms</Value></Preset>`; `Factor == 0` (ou ausente) = preset de tempo fixo, `> 0` multiplica, `< 0` divide (`vcspeeddialpreset.h:39, 80-81`; `.cpp:100, 138-139`). Escrito só se `Factor != 0`.
- Clique (`vcspeeddial.cpp:465-489`): `Value == infiniteSpeed()` → toggle infinito; `Factor != 0` → `m_currentFactor = Factor; slotMultDivChanged()`; senão `m_dial->setValue(Value, true)` (aplica).
- Botões mult/div/reset (`:491-542`): `mult` dobra o factor (ou vira 1 se -2), `div` → -2 (ou divide/negativa); `reset` volta a 1. Limites ±2048.

### 4.3 Aplicação nas funções (o ponto central)

```cpp
// vcspeeddial.cpp:544-556
m_factoredValue = m_currentFactor > 0 ? m_dial->value() * m_currentFactor
                                      : m_dial->value() / abs(m_currentFactor);
// vcspeeddial.cpp:558-592 (por função controlada, se o multiplicador != None)
function->setFadeInSpeed ( ms * (multipliers[fadeInMultiplier]  / 1000.0f) );   // :572
function->setFadeOutSpeed( ms * (multipliers[fadeOutMultiplier] / 1000.0f) );   // :579
function->setDuration    ( ms * (multipliers[durationMultiplier]/ 1000.0f) );   // :586
// ms == infiniteSpeed() (0xFFFFFFFE) → aplica o valor cru
```

- `multipliers` = tabela do enum `VCSpeedDialFunction::SpeedMultiplier` ×1000 (`vcspeeddialfunction.cpp:115-136`: None 0, Zero 0, 1/16…16 → 62/125/250/500/1000/2000/4000/8000/16000). O `Function FadeIn FadeOut Duration` do SpeedDial guarda o **índice do enum** (`vcspeeddialfunction.cpp:36-69`).
- **É a velocidade própria da função** (`Function::setFadeInSpeed/setFadeOutSpeed/setDuration`, `function.cpp:623-663`), não o override: grava no XML da função no próximo save, e o SpeedDial passa a controlá-la. O override (`setOverrideFadeInSpeed`, `function.cpp:677-709`) é outro caminho (usado pelo Chaser/Collection ao iniciar as funções, `chaserrunner.cpp:820-821`).
- **Interação com a transição global e o `defaultSpeed`**: `Scene::write` usa `overrideFadeInSpeed() == defaultSpeed() ? fadeInSpeed() : overrideFadeInSpeed()` (`scene.cpp:839`; idem `handleFadersEnd` `:801`). Com transição global > 0, o valor global **vence** o que o SpeedDial escreveu (para fadeIn/fadeOut); a **duration não tem esse caminho** — o SpeedDial continua mandando. Para RGBMatrix, `duration()` é o tempo do passo (`rgbmatrix.cpp:844`).
- `postLoad` remove funções que não existem mais (`vcspeeddial.cpp:1158-1169`).
- Leitura do XML **não** aplica: `<Time>` chama `m_dial->setValue(ms)` sem `emitValue` (`:996-999`).

---

## 5. Grand Master

- Um `GrandMaster` único no `InputOutputMap` (`engine/src/grandmaster.{h,cpp}`), compartilhado pelos universos (conexão `valueChanged → Universe::slotGMValueChanged`, `universe.cpp:75-76, 193-211`). Defaults: `Reduce` + `Intensity` + 255 (`grandmaster.cpp:32-39`).
- **Quem escreve no GM do engine**:
  1. `GrandMasterSlider::slotValueChanged` (`ui/src/grandmasterslider.cpp:126-138`): se o valor do slider ≠ `grandMasterValue()` → `m_ioMap->setGrandMasterValue(value)`.
  2. Webaccess `GM_VALUE|v` → `setGrandMasterValue(v)` (`webaccess/src/webaccess.cpp:452-457`).
  3. Entrada externa do GM (propriedade `Input Universe/Channel`) → `setValue` do slider → mesmo caminho (`grandmasterslider.cpp:232-239`) — fora do v1.
  4. `VirtualConsole::postLoad` → `setGrandMasterValue(255)` + `setGrandMasterValueMode(...)` + `setGrandMasterChannelMode(...)` (`virtualconsole.cpp:2938-2940`, do XML `<GrandMaster>`).
- `InputOutputMap::setGrandMasterValue` (`inputoutputmap.cpp:365-377`): escreve no `GrandMaster` (que emite `valueChanged`; cada universo recomputa **todo** o postGM dos canais de intensidade, e dos demais se `AllChannels`) e emite `grandMasterValueChanged` para a UI. Não há dump imediato: a mudança sai no próximo `dumpOutput` (hasChanged).
- **Modos**: `ChannelMode` = `Intensity` (só canais com bit Intensity) ou `AllChannels`; `ValueMode` = `Reduce` (`floor(v×gm/255+0,5)`) ou `Limit` (`min(v,gm)`) — fórmula e efeitos em f04 §4/§3.3. **`SliderMode` (Normal/Inverted) nunca chega ao engine**: é apresentação do slider do dock (`vcproperties.cpp:167-174`, `vcdockarea.cpp:54-61`) — o valor enviado já é o final.
- O valor do GM **não** vai para o XML; modos e visibilidade vão (`vcproperties.cpp:330-357`).

---

## 6. Blackout, Panic e Fade-and-stop-all (`ui/src/app.cpp`)

| Ação | Caminho | O que faz exatamente |
|---|---|---|
| **Blackout** | `App::slotControlBlackout` (`app.cpp:1077-1080`) → `InputOutputMap::setBlackout(!blackout())` (`inputoutputmap.cpp:87-113`) | Liga/desliga o flag em **todos os OutputPatch** e força `dumpOutput(postGM, true)` (na hora, fora do tick). O engine continua calculando; o que muda é o buffer enviado (HTP → 0, LTP → último valor; f04 §3.5). Emite `blackoutChanged` → botões Blackout e a ação da toolbar acompanham. |
| **Panic (Stop ALL)** | `App::slotControlPanic` (`app.cpp:1087-1090`) → `MasterTimer::stopAllFunctions()` (`mastertimer.cpp:187-202`) | Seta `m_stopAllFunctions` e **espera** (usleep 10 ms) até `runningFunctions() == 0`. Cada função é parada como `FunctionParent::master()` + `postRun` no tick (`mastertimer.cpp:257-266`). Sem fade: o valor cai pelos fades próprios (Scene: 20 ms se fadeOut=0) ou pelo zero dos canais de intensidade. |
| **Fade-and-stop-all** | menu da ação Panic com 1/5/10/30 s (`app.cpp:697-718`) → `slotFadeAndStopAll` (`:1092-1098`) → `MasterTimer::fadeAndStopAll(timeout)` (`mastertimer.cpp:204-220`) | `Universe::setFaderFadeOut(timeout)` em todos os universos (`universe.cpp:303-311`) → `setFadeOut(true, timeout)` em cada fader com `parentFunctionID() != invalidId()` (faders de função; **não** pega faders de widget de VC) → em seguida `stopAllFunctions()`. |
| **Botão StopAll** | `VCButton::pressFunction` (`vcbutton.cpp:774-780`) | Idêntico, com `FadeOut` do próprio botão (`stopAllFadeTime()`), que pode ser 0 (stop seco). |
| **Trocar para Design** | `App::slotModeDesign` (`app.cpp:605-626`) | Pergunta e chama `stopAllFunctions()`; os widgets desregistram seus DMXSources nos respectivos `slotModeChanged`. |

⚠ **Quirk do fade-and-stop-all (a confirmar no oráculo)**: como `fadeAndStopAll` só configura o fade e depois para as funções, o `postRun` de cada Scene/RGBMatrix chama `handleFadersEnd` e **sobrescreve** o tempo de fade com o dela (`scene.cpp:814-818`; `setFadeOut` re-escreve `start/target/elapsed/fadeTime`, f04 §2.3). Na prática o "fade 30 s e para" de cenas com `FadeOut` próprio (ou 0 → 20 ms no fork) deve virar o fade da cena. Não pude executar o app para confirmar; o harness deve medir (vetor V6).

---

## 7. O que o protocolo (F1.2) precisa expor

Correções/complementos à §3 da spec 06 (na coluna "nota"):

| Domínio | Operação mínima | Equivalência C++ (fonte) | Nota vs 06 §3 |
|---|---|---|---|
| Button | `widget.press {id}` / `widget.release {id}` | `pressFunction()`/`releaseFunction()` (webaccess.cpp:481-489) | 06 ok; precisa do par para Flash; Toggle ignora release; Blackout/StopAll só press |
| Slider Level/Playback | `widget.set_value {id, value}` (0–255, **cru**, `scale=false, external=true`) | `setSliderValue(value, false, true)` (webaccess.cpp:492-494) | corrigir: valor não escalado; Level faz clamp em Low/High; Playback aceita 0–255 |
| SpeedDial | `widget.set_value {id, ms}` = girar o dial **aplicando** o factor; `widget.speeddial {id, action: tap\|mult\|div\|reset\|apply}`; `widget.preset {id, preset_id}` | `m_dial->setValue(ms, true)`; `slotDialTapped`, `slotMult/Div/MultDivReset`, `slotFactoredValueChanged`, `slotPresetClicked` (vcspeeddial.cpp:364-375, 491-556, 465-489) | **complemento**: o webaccess não tem SpeedDial; o schema precisa decidir nomes das ações (a fechar no F1.2) |
| Frame | `frame.set_page {id, page}`, `frame.next_page`, `frame.prev_page`, `frame.set_enabled {id, on}` | `slotSetPage`, `slotNextPage/PreviousPage`, `setDisableState` (webaccess.cpp:527-537) | 06 só tinha `set_page`; add next/prev/enable. `set_page` **não** para funções |
| GM | `grandmaster.set {value 0–255}`; modos em `engine.set {grandmaster_channel_mode: intensity\|all, grandmaster_value_mode: reduce\|limit}` | `setGrandMasterValue` (+ `setGrandMasterChannelMode/ValueMode`) | 06 ok; `sliderMode` fica na UI (apresentação) e vem no `query` |
| Engine | `engine.blackout {on}`, `engine.stop_all`, `engine.fade_and_stop_all {ms}`, `engine.set {mode: design\|operate}`, `engine.load_project/save_project` | `setBlackout`, `stopAllFunctions`, `fadeAndStopAll`, `Doc::setMode` | **complemento**: `fade_and_stop_all` (1/5/10/30 s e `FadeOut` de botão) |
| Consultas | `query.widgets` deve trazer: id, tipo, caption, `page`, função vinculada, modo do slider + Low/High; **SpeedDial** (valor ms, min/max, visibility, presets com id/name/value/factor); **Frame** (pagesNum, currentPage, loop, nomes dos shortcuts); botão (action, intensity adjust, flash overrides/forceLTP, stopAll fade). `query.state`: incluir **`global_transition_ms`** | `VirtualConsole::widgetsMap`, getters de cada widget | **complemento**: a transição global e o factor não têm getter no webaccess |
| Eventos | `widget.state {id, …}`: botão **0/127/255** (Inactive/Monitoring/Active); slider valor; speeddial ms+factor; frame page/enabled. `engine.state {mode, blackout, gm, gm_channel_mode, gm_value_mode, global_transition_ms}`; `function.state {id, running}` | webaccess getWidgetStatus (webaccess.cpp:306-315) + `stateChanged`/`blackoutChanged`/`grandMasterValueChanged` | **corrigir** o 06: `active` booleano não representa Monitoring |

Notas de implementação para o protocolo:
- Comandos precisam de **semântica de borda de tick** (06 §2): a aplicação de `widget.set_value`/`press` deve marcar o estado e deixar o `writeDMX` do tick consumir (equivalente a `m_levelValueChanged`/`m_playbackChangeCounter`).
- `function.set_status` (webaccess `setFunctionStatus`, `FunctionParent::master()`) e `widget.press` (source = widget) **não são iguais** no stop: master limpa todas as sources. Manter os dois caminhos.
- O logger `commands.jsonl` deve registrar também as **ações de widget** (press/release, set_value, páginas, speeddial, GM, blackout, panics) — é o que o harness replaya.

---

## 8. Vetores de teste

Convenção: harness a 50 Hz ⇒ `elapsedMs = 20` por tick de universo; números conferidos contra as fórmulas de f04 (fade/fader) e as linhas citadas. Os IDs/fixtures vêm do corpus real (`Legacy.qxw`: 9 fixtures MiniLED, 4 universos; universo 1 patcheado).

### V1 — Level slider com faixa Low/High e valor externo
Config: `Slider` Level, `LowLimit=32`, `HighLimit=224`, `LevelChannel(1, 0)` (dimmer do MiniLED no endereço 0, grupo Intensity ⇒ máscara HTP|Intensity); nada mais escrevendo o canal.
1. `widget.set_value {id, 128}` → `setSliderValue(128, scale=false, external=true)` → `setLevelValue`: `CLAMP(128,32,224)=128`, `m_levelValueChanged=true` (`vcslider.cpp:669-677, 1375-1405`).
2. No tick: fader `Auto` novo, canal `fadeTime=0` ⇒ `nextStep(20)`: `20 >= 0` ⇒ `current=128`; escala `floor(128×1.0+0.5)=128`; HTP `128 < 0`? não ⇒ `preGM=128`, `postGM=128` (`vcslider.cpp:1230-1293`; `genericfader.cpp:259-274`; `universe.cpp:942-969`).
3. `set_value 10` → canal **32**; `set_value 250` → canal **224** (clamp).
4. Com um Submaster em 0,5 no mesmo frame: `fader->adjustIntensity(0.5)` ⇒ 128 vira `floor(128×0.5+0.5)=64` (`vcslider.cpp:1234`; `fadechannel.cpp:330-338`; `vcframe.cpp:667-678`).
Fontes: `vcslider.cpp:669-677, 1179-1296, 1375-1405`; `f04` §2.2/§8.

### V2 — Playback slider controla intensidade e start/stop
Config: `Slider` Playback com Scene S (canal 0 = 200, `FadeIn=0`, `FadeOut=0`), sem outras fontes.
1. `set_value 51` → `setPlaybackValue(51)` (valor ≠ atual) + contador 5 (`vcslider.cpp:1022-1030`).
2. `writeDMXPlayback` no tick: função parada ⇒ `f->start(timer, functionParent())` (fila; `overrideFadeIn/Out = defaultSpeed`) e `adjustFunctionIntensity(f, 51/255 × 1.0 = 0.2)` (`vcslider.cpp:1298-1339`; `function.cpp:1145-1178`).
3. A cena roda no fim do tick; `write`: `fadeIn = 0` (sem transição global) ⇒ canal com flag `CrossFade`, `fadeTime=0`, `start=preGM(0)`, `target=200` ⇒ no fader: `trunc(200×0.2)=40` (`scene.cpp:723-797, 837-869`; `genericfader.cpp:267-274`). Saída: canal 0 = **40**.
4. `set_value 0` → `function->stop(functionParent())` (`:1314-1322`) → `postRun`/`handleFadersEnd`: `fadeout=20` (fork) ⇒ no tick seguinte (elapsed 20 ≥ fadeTime 20) canal **0** (`scene.cpp:799-825`; f04 §8 V7).
Fonte: `vcslider.cpp:1298-1339`; `scene.cpp:799-869`; `function.cpp:1145-1210`.

### V3 — Flash de cena: fader Flashing vence o LTP; HTP exige ForceLTP
Config: Scene A rodando (Toggle) escreve canal LTP S=200 (ex.: shutter do MiniLED). Botão B Action=Flash, `Override=1`, `ForceLTP=0`, com Scene B no mesmo canal S=100.
1. Press B → `f->flash(timer, true, false)` → `Scene::flash`: `m_flashing=true`, `m_flashOverrides=true`, registra DMXSource (`vcbutton.cpp:760-768`; `scene.cpp:650-661`).
2. `writeDMX` cria fader prioridade `Universe::Flashing` (2), canal S com flag `Flashing`, target 100 (`scene.cpp:692-708`).
3. No universo: fader da A (Auto 0) escreve 200; fader da B (Flashing 2, processado depois) escreve 100; canal LTP ⇒ sem checagem ⇒ `preGM=100`. Saída: **100** (`universe.cpp:217-243, 942-969`; `genericfader.cpp:291-297`).
4. Mesmo teste num canal **Intensity**: flash 100 sobre preGM 200 ⇒ `100 < 200` ⇒ descartado (fica 200). Com `ForceLTP=1` ⇒ **100** (e o blackout-value do canal HTP fica no valor antigo, f04 §3.2).
5. Release B → `unFlash` + `handleFadersEnd` (fade-out 20 ms) + unregister (`vcbutton.cpp:788-804`; `scene.cpp:663-670, 712-716`).
Fonte: `vcbutton.cpp:760-768`; `scene.cpp:650-717`; `f04` §2.2/§3.2/§8 V4.

### V4 — Toggle liga/desliga a função
Config: Botão Toggle → Scene S. Estado Inactive.
1. Press: `f->start(...)` (fila) + `setState(Active)` + `emit functionStarting` — tudo na mesma chamada (`vcbutton.cpp:721-758`).
2. No fim do tick, a fila drena: `preRun` (emite `running`; o botão já está Active, então `slotFunctionRunning` não muda o estado) + `write` + `functionStarted` (`mastertimer.cpp:286-312`; `vcbutton.cpp:806-814`).
3. Segundo press: Active e não startedAsChild ⇒ `f->stop(functionParent())` (`vcbutton.cpp:730-734`) ⇒ no tick seguinte `postRun` → `stopped` → `setState(Inactive)` + blink (`:816-824`; `mastertimer.cpp:242-284`).
4. Se a cena for iniciada por outro widget: `running` com estado Inactive ⇒ **Monitoring** (webaccess: 127).
Fonte: `vcbutton.cpp:714-824`; `mastertimer.cpp:177-312`.

### V5 — SpeedDial com `Factor` do corpus real (dobra/divide o tempo)
Config: `SpeedDial ID=9` ("Sine", `<Time>818</Time>`) controlando a função 4 (RGBMatrix) com `FadeIn="0" FadeOut="0" Duration="6"` (= `One`, 1000) — valores reais de `~/Documents/Legacy.qxw`.
1. Preset `2x` (`Factor=2`): `m_currentFactor=2` → `m_factoredValue = 818×2 = 1636` → `setDuration(1636 × 1000/1000.0)` = **1636** ms por passo da matriz (`vcspeeddial.cpp:479-487, 544-556, 583-589`).
2. Preset `1/2x` (`Factor=-2`): `818/2 = 409` → `setDuration(409)`.
3. Girar o dial para 1000 com `Factor=2` ativo → `setDuration(2000)` (aplica a cada `valueChanged`, `vcspeeddial.cpp:352-362`).
4. Reabrir o projeto: `<Time>818</Time>` restaura o dial **sem** reaplicar nas funções (emitValue=false, `vcspeeddial.cpp:996-999`) — as funções voltam com o que está no XML delas.
5. Tap: `widget.speeddial tap` em função com `Duration != None` → `Function::tap()`; no RGBMatrix reseta o elapsed (passo re-sincroniza; guarda de `duration()/4`, `rgbmatrix.cpp:669-676`).
6. Com transição global ativa (1000 ms), a Scene ignora o `fadeInSpeed` que o SpeedDial escreveu e usa 1000 para fade in/out; a `duration` continua a do SpeedDial.
Fonte: `vcspeeddial.cpp:465-592, 996-999`; `vcspeeddialfunction.cpp:115-136`; `function.cpp:623-709`; `scene.cpp:839`.

### V6 — Blackout + GM reducedor + páginas (três checagens rápidas)
a) **Blackout**: com cena rodando (HTP = 200, LTP = 200), `engine.blackout {on}` → `setBlackout(true)` → patch manda `m_blackoutValues` (HTP 0, LTP 200) **imediatamente**; o engine segue com preGM/postGM intactos e volta ao normal no `{on:false}` (`inputoutputmap.cpp:87-113`; `vcbutton.cpp:770-773`).
b) **GM reducedor**: canal I (HTP|Intensity) com preGM 200, `grandmaster.set {value: 128}` ⇒ `fraction = 128/255`; postGM = `floor(200×0.50196+0.5) = 100`; valor 0 no preGM não passa pelo GM; modo `Limit` ⇒ `min(200,128) = 128`; `AllChannels` aplica também a canal não-intensity (shutter 100 → 50) (`inputoutputmap.cpp:365-377`; `universe.cpp:193-211, 527-539`; f04 §4/§8 V5).
c) **Páginas**: Frame multipage `PagesNum=2`, botão B0 na `Page=0` (Toggle de uma cena rodando) e B1 na `Page=1`; `frame.set_page {id,1}` ⇒ B0 `setEnabled(false)+hide()`, B1 `show()`; a cena iniciada por B0 **continua rodando** (nada para funções) e B0 continua com seu estado/feedback quando voltar (`vcframe.cpp:613-647`).
Fonte: `inputoutputmap.cpp:87-113, 365-377`; `universe.cpp:527-539`; `vcframe.cpp:613-647`.

### V7 (bônus) — Transição global pelo slider (fórmula + reset)
1. `Slider` GlobalTransition, `set_value 51` ⇒ `msTime = 51×5000/255 = 1000` ms em `Doc` (`vcslider.cpp:1426`).
2. Scene com `FadeIn=0` inicia ⇒ `overrideFadeInSpeed() = 1000` ⇒ canal sobe em 1000 ms: tick 25 (elapsed 500) → `trunc(255×0.5) = 127`; tick 50 → 255 (f04 §8 V1). Stop ⇒ `overrideFadeOutSpeed() = 1000`.
3. Flash da mesma cena **ignora** a transição global (`m_flashing == true`, `function.cpp:682-699`).
4. Trocar o slider para outro modo ⇒ tempo volta a 0; **apagar o slider não zera** (TODO, `vcslider.cpp:22, 214-228`) ⇒ próxima cena ainda usa o tempo. Vetor obrigatório do harness para o TODO.
Fonte: `vcslider.cpp:347-376, 492-493, 1422-1429`; `function.cpp:682-699`; `doc.cpp:239-247`.

---

## 9. Fora do v1 / riscos

- **Fora do v1** (registrar no modelo/XML, não portar): XYPad, CueList, Clock, AudioTriggers, Animation (VC Matrix), SimpleDesk/CueStack; inputs externos (`<Input>`/feedback/`InputProfile`); `Key` como bindings (UI); Feedback MIDI/OSC; blend modes de função; medidor/widget monitor além do caso Level+Monitor.
- **Fidelidade obrigatória**: Submaster **não** escreve canal direto; disable/página **não** desligam o DMX do widget; Flash de cena já rodando não cria fader de flash; `fadeAndStopAll` re-escrito pelo `postRun` (§6); transição global não persiste e vaza ao apagar o slider; `setFadeInSpeed` do SpeedDial é persistente na função (o save do projeto muda o XML).
- **A confirmar no oráculo** (não executado aqui): o quirk do fade-and-stop-all (§6, V6 não cobre); o comportamento de `fadeAndStopAll` sobre faders de *widget* (não pega, `parentFunctionID == invalidId`); a ordem de escrita quando o flash e a cena rodando compartilham o mesmo fader map.

## Fontes

Fork `qlcplus-LEGACY` @ `93dbe6f7c` (somente leitura) + árvore de trabalho:

- `ui/src/virtualconsole/virtualconsole.cpp:2402-2412, 2455-2484, 2606-2607, 2820-2853, 2859-2971`
- `ui/src/virtualconsole/vcwidget.cpp:60-98, 188-198, 551-613, 832-869, 931-999, 1208-1248`; `vcwidget.h:188-208, 583-589, 1242-1248`
- `ui/src/virtualconsole/vcbutton.cpp:70-123, 363-448, 454-523, 546-578, 584-608, 714-877, 909-1048`
- `ui/src/virtualconsole/vcslider.cpp:22, 87-228, 347-376, 459-573, 669-682, 695-718, 897-930, 973-1067, 1097-1165, 1171-1339, 1375-1431, 1538-1666, 1672-1976`; `vcslider.h:148-154, 649-654`
- `ui/src/virtualconsole/vcspeeddial.cpp:318-331, 337-592, 609-694, 750-777, 847-1169`; `vcspeeddialfunction.cpp:36-136`; `vcspeeddialpreset.cpp:75-156`; `ui/src/speeddial.h:84-105`
- `ui/src/virtualconsole/vcframe.cpp:105-141, 479-511, 532-565, 587-711, 747-766, 812-837, 1016-1319`; `vcsoloframe.cpp:107-179`; `vclabel.cpp:86-119`
- `ui/src/virtualconsole/vcproperties.cpp:137-193, 197-365`; `ui/src/virtualconsole/vcdockarea.cpp:45-61`; `ui/src/grandmasterslider.cpp:34-138, 169-239`
- `ui/src/app.cpp:605-626, 697-718, 1077-1098`
- `engine/src/function.cpp:74-139, 623-709, 816-818, 1003-1072, 1145-1210, 1259-1331`; `function.h:489-538, 788-793`
- `engine/src/scene.cpp:650-717, 723-797, 799-825, 827-876`; `engine/src/rgbmatrix.cpp:660-676, 811-923`
- `engine/src/mastertimer.cpp:177-220, 227-316, 322-355`
- `engine/src/universe.cpp:75-76, 193-211, 217-243, 303-311, 320-362, 527-539, 942-969`; `genericfader.cpp:225-324, 373-400`
- `engine/src/inputoutputmap.cpp:77-124, 310-384`; `engine/src/grandmaster.cpp:32-39, 145-151`; `engine/src/doc.cpp:195, 239-247`; `doc.h:516`
- `webaccess/src/webaccess.cpp:106-115, 163-197, 292-347, 438-457, 471-559`
- Corpus: `~/Documents/Legacy.qxw` (Button Flash/Toggle, SpeedDial ID=9 com presets 1x/2x/4x/8x/1/2x/1/4x, Slider GlobalTransition ID=10, `<Properties><Grid X="80" Y="80" Visible="1" Snap="1"/><GrandMaster …/></Properties>`)
- Notas do esforço: `f04-semantica-nucleo.md` §2, §3, §4, §5, §6, §8; `research/03-corpus-qxw.md` §2.3, §3; `research/06-protocolo-ui-engine.md` §3
