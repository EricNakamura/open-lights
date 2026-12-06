# F1.3b — Semântica do motor RGBMatrix (o que falta depois do runtime Lua)

> Ticket: [f13-rgbmatrix-lua.md](../issues/f13-rgbmatrix-lua.md) · Data: 2026-11-16 · Status: rascunho para porte
>
> **Fonte única**: fork `qlcplus-LEGACY` @ `93dbe6f7c` (28 commits sobre `f442b9882`), lido em somente-leitura. Nada foi modificado.
> **Já especificado (não repetir)**: runtime Lua (`rgblua.*`), contrato do script, leitura crua do mapa, **fórmula da fase contínua**, propriedades na VM — `.scratch/web-version/research/05-luajit.md` §1–2. Aqui é **o motor**: `rgbmatrix.cpp` (sem o `rgblua.*`), os heads (`Fixture`/`QLCFixtureHead`/`FixtureGroup`) e o caminho da escrita até o DMX.
> **Cruzamentos**: `f04-semantica-nucleo.md` §2.2 (`GenericFader::write`), §3.2 (`Universe::write`/`writeBlended`), §5.3/V7 (padrão de `postRun`), §6 (ordem do tick), §8 V4/V7.
> **Legenda**: `[upstream]` / `[fork]`. O diff do fork em `rgbmatrix.{h,cpp}` são 171 linhas (`git diff f442b9882..HEAD --stat`): fase contínua + `SpeedMultiplier` + fade-in + `fadeout = tick()` + flash + `previewMap(phase)` + `fadeTime = MasterTimer::tick()`. `universe.cpp`, `fixturegroup.cpp`, `qlcfixturehead.cpp`, `qlcpoint.cpp`, `fixture.cpp` são **upstream intactos**.
> **Oráculo do corpus**: `Generic-MiniLED.qxf` e `sine.lua` ("Onda Sine Continua") já estão em `~/Library/Application Support/QLC+/Fixtures` e `.../RGBScripts`; o número de fases/cinzas abaixo foi produzido com o **LuaJIT do sistema** (`2.1.1794214635`) rodando o `sine.lua` real com a fase acumulada na ordem exata do C++, e conferido contra réplica em `clang -O0` (double).

---

## 0. Gist para o porte

1. **Um tick = uma chamada de `write()`** (`mastertimer.cpp:286-312`): a fase avança com o **tick nominal de 20 ms** (`MasterTimer::tick()`), não com o `elapsedMs` medido pelo universo. O render (`rgbMap` + `updateMapChannels`) roda **antes** do `incrementElapsed`/`roundCheck` do mesmo tick — a troca de passo só aparece no tick seguinte.
2. **A fase é a especificação inteira do movimento** (05-luajit §2) e é o **único** driver do DMX nos scripts do corpus: o `stepIndex` inteiro é descartado pelo `RGBLua` e o **resync de fase no `roundCheck` está comentado** (`rgbmatrix.cpp:913-917`). Logo, para `sine.lua` o DMX é função só do **número de ticks** desde o start.
3. **A cor do passo é do motor, não do script**: `RGBMatrixStep::updateStepColor` interpola `start + delta*stepIndex/(stepsCount-1)` com **divisão inteira truncada** e clamp do `QColor`. No corpus ela é **branca constante** (o `m_rgbColors[1]` é inválido ⇒ deltas 0 — §2).
4. **`m_stepsCount` vem do algoritmo, não do grupo**: `rgbMapStepCount(grp->size())` — no corpus `resolution = 12` (o grupo é 8×1, o mapa tem 8 colunas e **12 passos**).
5. **`ControlMode Dimmer` escreve UM canal por head**: o dimmer do head (`head.channelNumber(Intensity, MSB)`), com o cinza de `rgbToGrey(col)`. No `Generic-MiniLED` isso é o **canal 0** e só ele; `masterIntensityChannel()` é **inválido** nessa fixture (§4.3). Canais RGB/strobe/white **não são tocados** pela matriz.
6. **A escrita passa pelo fader** (um `GenericFader` por universo, prioridade `Auto`, `handleSecondary = false`) com `fc.setFadeTime(MasterTimer::tick()) = 20` **reescrito a cada tick** ⇒ em tick de universo de 20 ms o canal salta para o alvo no mesmo frame; com `elapsedMs < 20` ele fica 1 tick atrás. O valor final sai com o `BlendMode` **da função** (`fader->setBlendMode(blendMode())`).
7. ⚠ **O `BlendMode="Subtractive"` da Function ID 4 muda tudo**: `writeBlended` Subtractive faz `value = (value >= preGM) ? 0 : preGM - value` **sem checagem HTP** (`universe.cpp:1067-1073`). Como `zeroIntensityChannels()` zera os canais de intensidade no começo de **todo** tick (§3.4 do f04), a matriz **sozinha** escreve **0 em todos os dimmers** — a onda só aparece se **outra função** (uma cena) estiver escrevendo por baixo. `Mask/Additive/Subtractive` estão fora do v1 do f04 §7 e o `write_blended` do Rust hoje ignora o modo: **sem portar isso, o harness diverge no primeiro frame** (§7).
8. **Fade-in do fork**: a intensidade do fader é reajustada por tick (`m_timeTotal/fadeIn`) enquanto `m_timeTotal <= fadeIn + 20` — no corpus `550 ms` ⇒ 27 ticks de rampa, e como o `value` do fader é `floor(current × intensidade + 0,5)`, o que se vê é a **onda crescendo**, não um fade de 550 ms.

---

## 1. `write()` por tick (`rgbmatrix.cpp:738-868`)

### 1.1 Sequência completa

```
write(timer, universes):                                        // :738
  [sob m_algorithmMutex]                                        // :742-802
  se m_group == NULL: stop(master); return                      // :744-749
  se duration() == 0: return                                    // :752-753  (nada: sem fase, sem render)
  se m_algorithm != NULL && m_requestEngineCreation:
      checkEngineCreation()      // m_runAlgorithm = m_algorithm :755-756 / :683-687
  se m_runAlgorithm == NULL || apiVersion() == 0: return        // :759-760
  se !isPaused():                                               // :762
      tickMs = double(MasterTimer::tick())          // 20 nominal, NÃO o elapsedMs medido  :765
      se tempoType == Beats: m_stepBeatDuration = beatsToTime(duration(), timer->beatTimeDuration())  // :767-768
      curDuration = (Beats) ? m_stepBeatDuration : duration()   // :771
      deltaPhase = (curDuration > 0) ? (tickMs / curDuration) * m_speedMultiplier : 0.0   // :775-778
      m_continuousPhase += deltaPhase                           // :781
      while (m_continuousPhase >= 1.0) m_continuousPhase -= 1.0 // :785-786
      while (m_continuousPhase <  0.0) m_continuousPhase += 1.0 // :787-788
      m_runAlgorithm->setStepFloat(m_continuousPhase)           // :791-792
      m_runAlgorithm->rgbMap(grp->size(), stepColor().rgb(),
                             currentStepIndex(), m_stepHandler->m_map)   // :797-798
      updateMapChannels(m_stepHandler->m_map, m_group, universes)        // :799
  [fim do mutex]
  se !isPaused():                                               // :804
      incrementElapsed()                        // m_elapsed += 20, satura em UINT_MAX  :807 / function.cpp:1119-1126
      fadeIn = overrideFadeInSpeed() == defaultSpeed() ? fadeInSpeed() : overrideFadeInSpeed()   // :811
      se Beats: fadeIn = beatsToTime(fadeIn, beatTimeDuration)  // :814-815
      se fadeIn > 0 && m_timeTotal <= fadeIn + tick:            // :817
          m_timeTotal += tick; fadeIntensity = (m_timeTotal < fadeIn) ? m_timeTotal/fadeIn : 1.0 // :819-823
          baseIntensity = getAttributeValue(Intensity)          // :825  (1.0 por default)
          para cada fader em m_fadersMap: fader->adjustIntensity(baseIntensity * fadeIntensity)   // :826-830
      se tempoType == Time && elapsed() >= duration(): roundCheck()          // :844-847
      senão se tempoType == Beats:                                            // :848-865
          se timer->isBeat(): incrementElapsedBeats(); se elapsedBeats() % duration() == 0: roundCheck(); resetElapsed()
          senão se elapsed() >= m_stepBeatDuration && timer->timeToNextBeat() > m_stepBeatDuration/16: roundCheck()
```

Observações que o porte precisa preservar:

- **`roundCheck` roda depois do render** ⇒ o passo novo (cor/índice) só é renderizado no **tick seguinte**. O `stepIndex` usado no render do tick N é o do fim do tick N-1.
- **`roundCheck` NÃO mexe na fase** (o `m_continuousPhase = stepIndex/stepsCount` está comentado, `:913-917` `[fork]`) — o upstream ressincronizava a fase a cada passo. Consequência: fase e passo derivam independentes; em `sine.lua` (que usa `step` = fase) o DMX **ignora** o passo.
- **Pausa** (`isPaused()`): os dois blocos são pulados — fase, `rgbMap`, `updateMapChannels`, `incrementElapsed` e `roundCheck` congelam. O fader continua no universo escrevendo o **último alvo** (o DMX fica parado, não zera).
- **`duration() == 0`**: `write` retorna cedo (nada é renderizado nem avançado; o fader segue com os últimos alvos). É diferente de pausar: a fase também não anda.
- **A fase usa o tick nominal de 20 ms** (`mastertimer.cpp:44-45`: `s_frequency = 50`, `s_tick = uint(1000/50)`), independente do jitter do universo ⇒ **o DMX do RGBMatrix é determinístico por índice de tick** (bom para o harness; contraste com os fades, que usam o `elapsedMs` medido).
- **Beats**: `m_stepBeatDuration` é recalculado a cada tick no bloco do render (`:767-768`) e a fase usa esse valor; o `roundCheck` de Beats tem a lógica de "adiar para o próximo beat" descrita no comentário `:833-843`.
- **O fade-in é aplicado depois do `updateMapChannels`** no mesmo `write()` ⇒ o universo, que escreve depois (thread própria), já vê a intensidade do frame.
- Tudo no bloco do render está sob `m_algorithmMutex` (recursivo) — o `updateChannel` do fader tem lock próprio (`genericfader.h:128-134`).

### 1.2 `roundCheck` (`rgbmatrix.cpp:904-924`)

```
roundCheck():
  [m_algorithmMutex]
  se m_algorithm == NULL: return                                // :907-908
  se m_stepHandler->checkNextStep(runOrder(), m_rgbColors[0], m_rgbColors[1], m_stepsCount) == false:
      stop(FunctionParent::master())                            // :910-911  (só SingleShot retorna false)
  // resync de fase COMENTADO [fork]                            // :913-917
  m_roundTime.restart()                                         // :918  (relógio de parede; só o tap usa)
  roundElapsed(Beats ? m_stepBeatDuration : duration())          // :920-923 → m_elapsed %= duration
```

- **Ordem do passo** vem de `RGBMatrixStep::checkNextStep` (§2.4): `Loop`/`Random` avançam e **dão a volta**; `PingPong` inverte na ponta; `SingleShot` **retorna false** na ponta e a matriz **para** (`stop` ⇒ `postRun` no mesmo tick, f04 §6.1).
- `roundElapsed` é `m_elapsed %= duration()` (`function.cpp:1133-1139`) — o resto é preservado, então o passo não acumula deriva (média exata de `duration` ms por passo; ver V2).
- `tap()` (`:669-681`) chama `roundCheck()` + `resetElapsed()` se `m_roundTime.elapsed() >= duration()/4` — atalho manual de passo, fora do DMX.

### 1.3 O que `write()` **não** faz

- Não verifica se o mapa mudou: `rgbMap` + `updateMapChannels` rodam **todo tick** (o upstream tinha um guard `elapsed() < tick`).
- Não zera canais: quem zera é o universo (§3.4 do f04).
- Não pede fader novo por tick: `getFader` reaproveita o fader do universo (`m_fadersMap[universe->id()]`).

---

## 2. `RGBMatrixStep` (`rgbmatrix.cpp:1326-1499`, `rgbmatrix.h:45-92`)

Estado (`:1326-1335`): `m_direction = Function::Forward`, `m_currentStepIndex = 0`, `m_stepColor = QColor()` (**inválido**), `m_crDelta = m_cgDelta = m_cbDelta = 0`; `m_map` é **público** e **reutilizado** entre ticks (o `RGBLua::rgbMap` faz `resize` por cima — 05-luajit §1.2).

### 2.1 Cores inicial/final e o parsing do `<Color>`

- `RGBMatrix` nasce com `m_rgbColors.fill(QColor(), 5)` (5 cores **inválidas**) e `setColor(0, Qt::red)` (`:88-89`).
- `<Color Index="i">valor</Color>` (`:562-566`): `setColor(i, QColor::fromRgb(QRgb(valor.toUInt())))`. O `valor` é um **uint32 ARGB**; `QColor::fromRgb` interpreta os 32 bits (alpha no topo).
  - Corpus: `4294967295` = `0xFFFFFFFF` ⇒ alpha `0xFF` ⇒ **branco opaco (255,255,255)**, `isValid() == true`.
  - Só o índice 0 aparece nos 3 RGBMatrix do corpus ⇒ **`m_rgbColors[1]` continua inválido**.
- `<MonoColor>`/`<EndColor>` (legado, `:553-561`) mapeiam para os índices 0 e 1.
- `setColor` (`:365-388`) propaga para o algoritmo (`setColors`), recalcula o delta (`updateColorDelta`, `:403-407`) e chama `setMapColors` (no-op p/ `apiVersion < 3`, §5.3).

### 2.2 `calculateColorDelta` (`:1347-1361`)

```
m_crDelta = m_cgDelta = m_cbDelta = 0
se endColor.isValid() && algorithm != NULL && algorithm->acceptColors() > 1:
    m_c?Delta = endColor.?() - startColor.?()      // int (pode ser negativo)
```

⇒ No corpus: `endColor` inválido ⇒ **deltas 0** ⇒ a cor do passo é **sempre a inicial (branco)**. (`acceptColors()` de script = 2, 05-luajit §1.4.)

### 2.3 `updateStepColor` (`:1373-1390`) — a interpolação

```cpp
se stepsCount <= 0: return                        // mantém a cor anterior
se stepsCount == 1: m_stepColor = startColor
senão:
    m_stepColor.setRed  (startColor.red()   + (m_crDelta * stepIndex / (stepsCount - 1)));
    m_stepColor.setGreen(startColor.green() + (m_cgDelta * stepIndex / (stepsCount - 1)));
    m_stepColor.setBlue (startColor.blue()  + (m_cbDelta * stepIndex / (stepsCount - 1)));
```

- **Divisão inteira** (`int / int`) ⇒ truncamento **para zero** (não floor: com delta negativo, `-5/2 == -2`).
- `start + delta*idx/(n-1)` com `idx = n-1` dá exatamente `end` **só** quando a divisão é exata; caso contrário fica 1 unidade antes (ex.: delta 100, n 12 ⇒ passo 10: `100*10/11 = 90` ⇒ 90% do caminho).
- `QColor::setRed/Green/Blue` fazem **clamp 0..255** (o `QColor` do Qt 6 é guardado internamente como 16-bit e o `red()` devolve 0-255) — mas o resultado de `m_stepColor.rgb()` é o que vai para o `rgbMap`.
- `m_stepColor` também é o que o editor mostra; o `rgb` do script sai daqui (`:797`).

### 2.4 `initializeDirection` e `checkNextStep`

`initializeDirection(direction, start, end, stepsCount, algorithm)` (`:1392-1412`):

```
m_direction = direction
Forward : index = 0              ; stepColor = startColor
senão   : index = stepsCount - 1 ; stepColor = (end.isValid() ? end : start)
calculateColorDelta(start, end, algorithm)
```

`checkNextStep(order, start, end, stepsNumber)` (`:1414-1499`) — retorna `false` **só** para `SingleShot` na ponta:

| `RunOrder` | `Forward` | `Backward` |
|---|---|---|
| `Loop` e **`Random`** (mesmo ramo `else`) | `idx >= n-1` ⇒ `idx = 0`, `stepColor = startColor`; senão `idx++` + `updateStepColor` | `idx <= 0` ⇒ `idx = n-1`, `stepColor = end` (se válido; senão mantém); senão `idx--` + `updateStepColor` |
| `PingPong` | em `idx+1 == n`: `direction = Backward`, `idx = n-2`, `stepColor = end` (se válido) e `updateStepColor(idx)` — a atribuição de cor é **sobrescrita** logo em seguida | em `idx-1 < 0`: `direction = Forward`, `idx = 1`, `stepColor = startColor`, `updateStepColor(1)` (idem) |
| `SingleShot` | `idx >= n-1` ⇒ **`return false`** (para); senão `idx++` + `updateStepColor` | `idx <= 0` ⇒ **`return false`**; senão `idx--` + `updateStepColor` |

Quirks a manter: **`Random` não é aleatório** (cai no ramo do `Loop`); em `PingPong` a atribuição `stepColor = endColor` (e `= startColor` na volta) é **sobrescrita** pelo `updateStepColor` logo em seguida — a cor interpolada sempre vence; `PingPong` com `stepsNumber == 1` faz o índice crescer sem limite (a condição `(idx+1) == n` só casa uma vez); `stepsNumber <= 0` ⇒ no `Loop` a condição de volta casa sempre (`idx` fica em 0 e a cor em `startColor`) e no `SingleShot` `0 >= -1` ⇒ **para no primeiro `roundCheck`**.

---

## 3. `m_stepsCount` (`rgbmatrix.h:309`, `:312-329`)

```
int RGBMatrix::algorithmStepsCount():
    [m_algorithmMutex]
    se m_algorithm == NULL: return 0
    grp = doc()->fixtureGroup(fixtureGroup())
    se grp != NULL: return m_algorithm->rgbMapStepCount(grp->size())   // QSize(w,h) do grupo
    return 0
```

- **De onde sai**: do **algoritmo** (`rgbMapStepCount`), alimentado pelo tamanho do grupo — **não** do tamanho do mapa. Para o `RGBLua`, é o retorno do script (`sine.lua`: `return resolution`) e `-1` se o script não tem `rgbMapStepCount` ou erra (05-luajit §1.5).
- **Quando é recalculado**: só em `setFixtureGroup` (`:228`), `setAlgorithm` (`:286`) e `setProperty` (`:461`). Editar o grupo (ou mover heads) **não** recalcula.
- **Ordem no load importa** (`loadXML`, `:512-594`, tags na ordem do arquivo): `Algorithm` (sem grupo ainda ⇒ `m_stepsCount = 0`) → `FixtureGroup` (⇒ `rgbMapStepCount(8×1)` com as propriedades **default** do script: `resolution = 16`) → `Property orientation` (16) → `Property resolution=12` (⇒ **12**, com reescalonamento do `stepIndex`, §5.2). Estado final do corpus: `m_stepsCount = 12`, `stepIndex = 0`, `m_continuousPhase = 0.0`.
- Usado em: `preRun` (init da fase e do `initializeDirection`), `roundCheck` (`checkNextStep`), `setProperty` (rescalonamento) e na UI (`stepsCount()`); guardas `stepsCount <= 0` na interpolação de cor e `m_stepsCount > 0` na fase.

---

## 4. `updateMapChannels` (`rgbmatrix.cpp:1003-1137`) — o ponto crítico

### 4.1 Cabeçalho

```
uint fadeTime = duration();                          // :1005  [fork] — o valor é IGNORADO adiante
QMapIterator<QLCPoint, GroupHead> it(grp->headsMap())   // :1008  ordem do QMap: y e depois x (qlcpoint.cpp:34-42)
para cada (pt, grpHead):
    fxi = doc()->fixture(grpHead.fxi); se NULL: continue        // :1014-1016
    head = fxi->head(grpHead.head)                              // :1018  índice fora de faixa ⇒ head VAZIO (fixture.cpp:754-760)
    se pt.y() >= map.count() || pt.x() >= map[pt.y()].count(): continue   // :1020-1021  head fora do mapa: NADA é escrito
    col = map[pt.y()][pt.x()]                                   // :1023  uint 0xRRGGBB
    channelList / valueList = ... (por ControlMode, §4.2)
    absAddress = fxi->universeAddress()                         // :1115  endereço absoluto (universo<<9 | endereço)
    para i em channelList:
        se channelList[i] == invalid: continue                  // :1119-1120
        universeIndex = floor((absAddress + channelList[i]) / 512)      // :1122
        fader = getFader(universes[universeIndex])              // :1124 (cria na 1ª vez)
        fader->updateChannel(doc(), universe, grpHead.fxi, channelList[i],
                             λ(fc){ updateFaderValues(fc, valueList[i], fadeTime) })   // :1131-1134
```

- **Um fader por universo** (`m_fadersMap[universe->id()]`), criado por `getFader` (`:926-944`): `universe->requestFader()` ⇒ prioridade **`Auto`** (mesmo em flash!), `adjustIntensity(getAttributeValue(Intensity))`, `setBlendMode(blendMode())` da **função**, `setName`, `setParentFunctionID`. **Não** chama `setHandleSecondary` (⇒ `false`; sem 16 bits).
- `updateChannel` (`genericfader.h:128-134` → `channelFaderLocked`, `genericfader.cpp:162-223`): canal novo = `FadeChannel(doc, fixture, canal)` com `autoDetect` (f04 §1.2) ⇒ dimmer do MiniLED = `HTP|Intensity|CanFade`; `current = universe->preGMValue(endereço)`.
- ⚠ Se o `head` indexado não existir na fixture, o `QLCFixtureHead` vazio devolve `invalid()` em tudo ⇒ `channelList` vazia ou só inválidos ⇒ **nada escrito** (sem crash).
- ⚠ Heads **fora do mapa** (grupo maior que o mapa do script) são pulados ⇒ o fader continua com o **alvo do tick anterior** e continua escrevendo aquele valor (o DMX não muda) — 05-luajit §1.2.
- ⚠ `universes.at(universeIndex)` **sem bounds check** (`:1123`, ao contrário de `Scene::processValue`, que valida) — fixture patcheada além da lista de universos derruba o engine. No corpus (1 universo patcheado, `universeIndex = 0`) não ocorre; no Rust, decidir entre panic e "pular head" (divergência declarada).

### 4.2 Tabela por `ControlMode` (`rgbmatrix.h:341-349`; XML `:50-56`, `:567-570`)

| Modo | Canais (por head) | Valor |
|---|---|---|
| `RGB` (default) | `head.rgbChannels()` = `[channelNumber(Red,MSB), (Green), (Blue)]` | `qRed(col)`, `qGreen(col)`, `qBlue(col)` (24 bits do mapa) |
| `RGB` sem RGB | fallback `head.cmyChannels()` | `QColor(col).cyan()/magenta()/yellow()` (255−canal) |
| `Shutter` | `head.shutterChannels()`, **truncado para 1** (`resize(1)`) | `rgbToGrey(col)` (o cinza vira "shutter", não taxa de strobe) |
| `Dimmer` **ou** `m_dimmerControl` (legado) | ver §4.3 | `rgbToGrey(col)` / 0 ou 255 |
| `White` / `Amber` / `UV` | `head.channelNumber(White/Amber/UV, MSB)` — **um** canal | `rgbToGrey(col)` |
| qualquer um | canal `invalid()` | pulado (`continue`) — nenhum fader é criado |

### 4.3 O ramo `Dimmer` (`:1062-1102`) — regra exata

```
masterDim = fxi->masterIntensityChannel()                      // fixture.cpp:299-305
headDim   = head.channelNumber(QLCChannel::Intensity, QLCChannel::MSB)
se masterDim != invalid:           canal += masterDim ; valor += grey
se headDim != invalid && headDim != masterDim:
    canal += headDim
    valor += (masterDim != invalid) ? (grey == 0 ? 0 : 255) : grey
```

- **`masterIntensityChannel()`** é auto-detectado em `QLCFixtureMode::cacheHeads` (`qlcfixturemode.cpp:317-329`): primeiro canal `Intensity` + `NoColour` + `MSB` **que não esteja em nenhum head** (`headForChannel(i) == -1`, `:296-305`).
- ⇒ **No `Generic-MiniLED` (corpus) o master é `invalid`**: o canal 0 (`IntensityMasterDimmer`) **está** no head 0. Logo `channelList = [0]` e `valueList = [grey]` — só o **canal 0** recebe valor, com o cinza (ramo `else` de `:1100`).
- Se houvesse master dimmer (fora do head): o master levaria o cinza e o dimmer do head iria a 0/255 (on-off) — o comentário `:1093-1096` explica que é para o master carregar o fade.

### 4.4 Como o valor chega ao DMX (cadeia completa)

1. `updateFaderValues(fc, value, fadeTime)` (`:979-1001` `[fork]`):
   ```
   fc.setStart(fc.current()); fc.setTarget(value); fc.setElapsed(0); fc.setReady(false)
   fc.setFadeTime(MasterTimer::tick())        // = 20 ms SEMPRE (o parâmetro fadeTime é ignorado; upstream usava fadeIn/fadeOut)
   se flashing(): fc.addFlag(Flashing); se m_flashForceLTP: addFlag(ForceLTP); se m_flashOverrides: addFlag(Override)
   ```
2. O universo processa os faders (`universe.cpp:320-362`, f04 §3.6) **depois** de `zeroIntensityChannels()` (f04 §3.4): com `elapsedMs = 20`, `nextStep` cai em `elapsed >= fadeTime` ⇒ `current = target` (sem rampa); com `elapsedMs < 20` o valor fica 1 tick atrás (`start ± trunc(d × elapsed/20)`).
3. `GenericFader::write` (`genericfader.cpp:225-324`): canal `Intensity` ⇒ `value = fc.current(intensity × parentIntensity)` = `floor(current × comp + 0.5)` (`fadechannel.cpp:335-338`); flags `Flashing`/`Override`/`Relative` mudam o ramo (f04 §2.2).
4. Escrita: `universe->writeBlended(address, value, 1, blendMode())` (`universe.cpp:1025-1084`):
   - `NormalBlend`: checagem HTP (`value < preGM` ⇒ desiste) e `writeMultiple`.
   - `SubtractiveBlend`: `value = (value >= preGM) ? 0 : preGM - value` — **sem HTP**, e `writeMultiple` **não repete** a checagem (`universe.cpp:971-987`).
   - `MaskBlend`/`AdditiveBlend`: idem sem HTP (fórmulas no f04 §3.2).
5. `updatePostGMValue` aplica GM/modifier/passthrough; o pacote sai em `postGM[0..usedChannels)` (f04 §3.3/§3.5).

### 4.5 Heads fora do `count()` do mapa, 16 bits, `handleSecondary`

- **Fora do mapa**: `continue` (`:1020-1021`) — o fader não é tocado; o valor do tick anterior continua sendo escrito (o `updateFaderValues` não roda, mas o fader segue ativo).
- **16 bits / `handleSecondary`**: nunca — `setHandleSecondary` não é chamado (default `false`) e os acessores do head devolvem só o **MSB** (`channelNumber(..., MSB)`, `qlcfixturehead.cpp:84-100`). Canais `*Fine` do mesmo head **não** são escritos pela matriz.
- **`ControlModeShutter`**: `head.shutterChannels()` só contém canais `Shutter` + MSB (`qlcfixturehead.cpp:211-214`); o `resize(1)` descarta o resto.

---

## 5. Propriedades e `setAlgorithm`/`setProperty` (`rgbmatrix.cpp:254-506`)

### 5.1 `setAlgorithm(algo)` (`:254-292`)

- Deleta o algoritmo atual, assume o novo, `m_requestEngineCreation = true` (o `m_runAlgorithm` só é trocado em `checkEngineCreation()`, chamado no `preRun`/`write`).
- Se o novo é script: reaplica **todos** os `m_properties` na VM e copia `rgbMapGetColors()` para `m_rgbColors` (`:265-284`). O `if (setProperty(...) == false) m_properties.take(...)` é **código morto** (o `RGBLua::setProperty` sempre retorna true — 05-luajit §1.3).
- Fora do mutex: `m_stepsCount = algorithmStepsCount()` (`:286`) e, se não estiver aplicando estilo, `Function::adjustAttribute(algorithmIndex(), PatternAttr)` (`:288-289`) — chamada **qualificada** no base, só para o atributo `Pattern` acompanhar o algoritmo atual (não reentra em `applyPatternAttribute`; esse caminho é do virtual `RGBMatrix::adjustAttribute`, `:1175-1178`, usado pela UI/VC).

### 5.2 `setProperty(propName, value)` (`:444-487`) — inclui o **reescalonamento do stepIndex**

```
[m_algorithmMutex]
oldStepsCount = m_stepsCount
m_properties[propName] = value
se script: script->setProperty(name, value)                       // injeta a global na VM
           cores = script->rgbMapGetColors(); para i: setColor(i, QColor::fromRgb(cores[i]))   // :457-459
m_stepsCount = algorithmStepsCount()                              // :461  (rgbMapStepCount de novo)
se m_stepHandler != NULL && m_stepsCount > 0 && oldStepsCount != m_stepsCount:               // :467
    se oldStepsCount > 0: m_continuousPhase = currentStepIndex / oldStepsCount                // :471-475  ⚠ QUANTIZA a fase
    newStepIndex = int(round(m_continuousPhase * m_stepsCount))                               // :479  (round C: half away from zero)
    clamp para [0, m_stepsCount-1]; m_stepHandler->setCurrentStepIndex(newStepIndex)          // :481-485
```

- ⚠ **Efeito colateral**: se a propriedade muda o número de passos, `m_continuousPhase` é **sobrescrita** por `currentStepIndex/oldStepsCount` — ou seja, a fase "salta" para o início do passo atual (com `sine.lua`, o DMX muda de valor imediatamente). O comentário do fork diz que é para preservar a fase contínua; o que o código faz é o contrário (substitui a fase viva pela quantizada).
- No **load** isso é inócuo: `stepIndex = 0` e a fase vira `0.0` (16 → 12 passos, `round(0×12) = 0`).
- Cada `setProperty` também chama `setColor` (que emite `changed` e chama `setMapColors`) e `algorithmStepsCount()` (⇒ `rgbMapStepCount` na VM **em tempo de load**).

### 5.3 O que toca o motor

- `setMapColors` (`:409-438`): só age se `apiVersion() >= 3` (scripts do corpus são 2 ⇒ **no-op**); monta `acceptColors()` inteiros (0 quando a cor é inválida) e chama `rgbMapSetColors`.
- `updateColorDelta` (`:403-407`): só com `m_rgbColors.count() > 1` ⇒ `calculateColorDelta(colors[0], colors[1], m_algorithm)`.
- `setSpeedMultiplier` (`:248-252` `[fork]`): só guarda o valor + `changed` — **não** reescala fase nem passo.
- `property()` (`:489-506`): cache `m_properties` primeiro, senão a VM.
- `loadXML`/`saveXML` (`:512-663`): ordem das tags = ordem de processamento; `SpeedMultiplier` e `Property` são `[fork]` (o `SpeedMultiplier` só é salvo se ≠ 1.0).
- Atributos (`:1159-1181`): `Intensity` (default **1.0**) ⇒ `adjustIntensity` em todos os faders; `Color1..5` ⇒ `applyColorAttribute`; `Pattern` ⇒ troca de algoritmo. `setBlendMode` (`:1245-1258`) propaga o modo para os faders existentes.

---

## 6. Ciclo de vida

### 6.1 `preRun` (`:689-736`)

```
[m_algorithmMutex]
m_group = doc()->fixtureGroup(m_fixtureGroupID)
se m_group == NULL: stop(master); return                 // :694-700  (a matriz morre antes de rodar)
se m_algorithm != NULL:
    checkEngineCreation()                                // :704
    m_stepHandler->initializeDirection(direction(), m_rgbColors[0], m_rgbColors[1], m_stepsCount, m_runAlgorithm)  // :707
    se m_stepsCount > 0: m_continuousPhase = currentStepIndex / m_stepsCount     // :710-711  ⇒ 0 (Forward) ou (n-1)/n (Backward)
    se script: reaplica TODOS os m_properties na VM       // :713-722
    se Image: rewindAnimation()                          // :723-728
m_timeTotal = 0                                          // :732  [fork]
m_roundTime.restart()                                    // :733
Function::preRun(timer)                                  // :735  ⇒ m_running = true, emit running
```

- `preRun` roda no **primeiro tick** do run (fila do MasterTimer, f04 §6.1) e é o **único** lugar que reseta a fase. O `stepIndex` **não** é resetado aqui — só via `initializeDirection` (Forward ⇒ 0; Backward ⇒ n-1).
- `m_elapsed` é resetado no `Function::start` (`function.cpp:1169`: `m_elapsed = startTime = 0`).
- `m_fadersMap` **não** é tocado: se um fader sobreviveu (fade-out em curso), `getFader` o reaproveita.

### 6.2 `postRun` / fade-out (`:870-902` `[fork]`) — o mesmo padrão do f04 §5.3/V7

```
fadeout = overrideFadeOutSpeed() == defaultSpeed() ? fadeOutSpeed() : overrideFadeOutSpeed()   // :872
se fadeout == 0: fadeout = MasterTimer::tick()          // :877-880  [fork] (era dismissAllFaders())
se tempoType == Beats: fadeout = beatsToTime(fadeout, timer->beatTimeDuration())               // :882-883
para cada fader em m_fadersMap: fader->setFadeOut(true, fadeout)                               // :885-889
m_fadersMap.clear()                                                                            // :892
[m_algorithmMutex] checkEngineCreation(); se m_runAlgorithm: m_runAlgorithm->postRun()         // :894-899 (no-op p/ Lua)
Function::postRun(timer, universes)   // resetElapsed, resetAttributes, paused=false, running=false, emit stopped
```

- `setFadeOut` (`genericfader.cpp:373-400` `[fork]`): `start = current`, `target = 0`, `elapsed = 0`, `ready = false`, `fadeTime = canFade ? fadeout : 0`; canais **não**-`Flashing` e **não**-`Intensity` ganham `SetTarget` (o fader devolve o canal ao `preGM` do universo em vez de zerar); `Flashing`/`Override` são removidos.
- Corpus: `FadeOut="860"` ⇒ a rampa de saída dura 860 ms (visível só se houver outro escritor por baixo — §7).
- `Function::postRun` é chamado pelo MasterTimer quando `stopped() == true` (`function.cpp:1188-1210` + f04 §6.1) — o fader **não** é destruído ali; o universo o remove quando ele se esvazia (f04 §2.1).

### 6.3 `flash`/`unFlash` (`:946-977` `[fork]`)

```
flash(timer, shouldOverride, forceLTP):
    se flashing(): return                          // :949-950
    m_flashOverrides = shouldOverride; m_flashForceLTP = forceLTP    // :953-954
    Function::flash(...)                           // :959  ⇒ m_flashing = true, emit flashing
    start(timer, FunctionParent::master())         // :962  ⚠ é isto que faz a matriz rodar em flash
unFlash(timer):
    se !flashing(): return
    Function::unFlash(timer)                       // m_flashing = false
    stop(FunctionParent::master())                 // :976  ⇒ postRun (fade-out de fadeOutSpeed) no mesmo tick
```

- No base, `Function::flash` **só** liga a flag (`function.cpp:1003-1015`); para a `Scene` o flash passa pelo `writeDMX`/VC. Aqui o fork chama `start()` direto.
- Enquanto `flashing()`, `updateFaderValues` marca cada canal com `Flashing` (+ `ForceLTP` se `forceLTP`, + `Override` se `shouldOverride`) ⇒ no fader o ramo `Flashing` escreve com `universe->write(..., forceLTP = flags & ForceLTP)` (f04 §2.2 `[E]`), **pulando a checagem HTP**. A prioridade do fader continua `Auto` (não vira `Flashing` — diferente da `Scene::writeDMX`).
- As flags só são limpas no `setFadeOut` do `postRun` (`Flashing`/`Override`) — `ForceLTP` permanece no `FadeChannel` durante o fade-out.

### 6.4 `stop` e outros

- `RGBMatrix` **não** sobrescreve `stop()`: `Function::stop` marca `m_stop`; o MasterTimer chama `postRun` no mesmo tick.
- `stop(master)` também é chamado em `preRun`/`write` quando `m_group == NULL` e no `roundCheck` quando `checkNextStep` devolve false (`SingleShot`).
- `tap()` (`:669-681`): `roundCheck()` + `resetElapsed()` se `m_roundTime.elapsed() >= duration()/4` (relógio de parede — o único ponto não determinístico por tick).
- `previewMap`/`currentMap` (`:331-359` `[fork]`): só o editor (a UI alimenta a fase atual para o preview).

---

## 7. O que o harness precisa para o caso real

### 7.1 Configuração que o corpus impõe (Function ID 4 "Sine")

| Item | Valor | Onde |
|---|---|---|
| Grupo | `FixtureGroup ID="0"` — 8 heads (fixtures `0..6` e `9`), `Size X="8" Y="1"` | `Legacy.qxw:110-121` |
| Endereços | F0@0, F1@16, F2@32, F3@48, F4@64, F5@80, F6@96, F9@112 (universo 0) | `Legacy.qxw:20-109` |
| Fixture | `Generic-MiniLED` 6ch: `0 Dimmer(Intensity,NoColour)`, `1 Strobe(Shutter)`, `2 Red`, `3 Green`, `4 Blue`, `5 White` (todos Intensity); head = `[0,2,3,4,5,1]` | `testdata/Generic-MiniLED.qxf` |
| Máscaras do universo | canais 0,2,3,4,5 = `HTP\|Intensity` (**zerados a cada tick**); canal 1 = `LTP` | f04 §3.1/§3.4 |
| Função | `Duration=818`, `FadeIn=550`, `FadeOut=860`, `Direction=Forward`, `RunOrder=Loop`, `SpeedMultiplier=0.9`, `Color Index="0"=0xFFFFFFFF`, `ControlMode=Dimmer`, `BlendMode="Subtractive"`, `resolution=12` (⇒ `m_stepsCount=12`) | `Legacy.qxw:160-171` |

### 7.2 Passo a passo de 3 ticks (cenário B: cena + matriz)

**Pré-requisito**: a matriz **sozinha** não produz onda (§0.7) — ela subtrai do `preGM`. Cenário com outro escritor: `Autostart` aponta para uma **Collection** `[Scene ID 5 "MiniLED ON", RGBMatrix ID 4]` (o `Collection::preRun` inicia os filhos **na ordem** da lista, `collection.cpp:287-322`) ⇒ o fader da cena é criado **primeiro** na lista do universo e o da matriz **depois** (f04 §2.1) — é isso que faz a subtração enxergar o 255 da cena. A cena escreve `0,255` em cada fixture (dimmer 255, strobe 0, `Legacy.qxw:172-183`).

`write()` da matriz por tick (nada de jitter: a fase é por índice de tick):
1. `deltaPhase = (20/818)*0.9 = 0.022004889975550123`; `phase += delta` (wrap em `>= 1.0`).
2. `setStepFloat(phase)`; `rgbMap(8×1, 0xFFFFFF, stepIndex, map)` — a cor é **branca** (§2.2) e o `stepIndex` é descartado pelo `RGBLua`.
3. `updateMapChannels`: 8 heads × **canal 0** (`headDim = 0`, `masterDim` inválido) com alvo `rgbToGrey(map[0][x])`.
4. Fora do mutex: `m_timeTotal += 20`; `comp = min(1, m_timeTotal/550)`; `fader->adjustIntensity(comp)`.
5. Universo (thread própria): zera intensidades → fader da **cena** (255) → fader da **matriz** (`floor(alvo×comp+0,5)` e `writeBlended(..., Subtractive)`).

| tick | fase (double) | cinzas por head (x=0..7) | `comp` | valor da matriz | **DMX canal 0** (F0,F1,F2,F3,F4,F5,F6,F9) |
|---|---|---|---|---|---|
| 1 | `0.022004889975550123` | `219,255,217,126,36,0,38,129` | `20/550 = 0.036363636363636362` | `8,9,8,5,1,0,1,5` | `247,246,247,250,254,255,254,250` |
| 2 | `0.044009779951100246` | `220,255,216,125,35,0,39,130` | `40/550 = 0.072727272727272724` | `16,19,16,9,3,0,3,9` | `239,236,239,246,252,255,252,246` |
| 34 | `0.74816625916870449` | `255,255,180,75,0,0,75,180` | `1` (fade-in termina no tick 28) | `255,255,180,75,0,0,75,180` | `0,0,75,180,255,255,180,75` |

Canais **1..5** das fixtures: a matriz não escreve; a cena escreve só o 1 (`0`, LTP) e os 2..5 são zerados por `zeroIntensityChannels` ⇒ **0** em todos. `dataChanged` = comparação byte a byte com o frame anterior (f04 §3.5).

**Sem a cena** (matriz sozinha): o fader subtrai de `preGM = 0` ⇒ **0** em todos os dimmers, todo tick. O DMX inteiro do universo fica 0 e o plugin Art-Net (modo `Standard`) **não emite** nada além do refresh de 2 s (`artnetcontroller.cpp:354-357` + `SEND_INTERVAL_MS 2000`, `:28`) — o harness que alinha "pela primeira mudança" não acha frame. Use esse cenário só como check de "não pinta nada".

### 7.3 Como disparar no oráculo e no Rust

- **Oráculo**: `<Engine Autostart="ID">` (`doc.cpp:1313-1318` lê o atributo; `setMode(Operate)` inicia a função, `doc.cpp:358-372`) + `-p/--operate` (`main/main.cpp:263-265, 360-361`). É o mesmo mecanismo do gate-f0. O `.qxf` e o `sine.lua` **já estão instalados** em `~/Library/Application Support/QLC+/Fixtures` e `.../RGBScripts`.
  O corpus **não tem Collection** — o harness precisa criar uma para o cenário B (formato em `collection.cpp:171-229`; `<Step Number="i">` na ordem):

  ```xml
  <Function ID="30" Type="Collection" Name="Sine over ON">
   <Step Number="0">5</Step>   <!-- Scene "MiniLED ON" primeiro: o fader dela é o 1º na lista do universo -->
   <Step Number="1">4</Step>   <!-- RGBMatrix "Sine" -->
  </Function>
  ```
  e `<Engine Autostart="30">`.
- **Rust**: `openlights-cli run --project X.qxw --fixtures <dir> --scripts <dir> --ticks N --mode Full --capture out.csv` — o autostart aceita cena, RGBMatrix e Collection (F1.3c).
- **Script = estado externo**: o `.qxw` referencia o script pelo **nome declarado**; a cópia instalada no usuário (`~/Library/Application Support/QLC+/RGBScripts/`) pode ser uma versão **diferente** da do repo (= `resources/rgbscripts/`). Para o gate, **pine a cópia usada** nos dois lados (o gate-f13 usou a instalada, que era a versão antiga: sem `resolution`, `x-1`, `sin(gp - lp)`, sem resscale). Os vetores do §8 valem para a cópia **do repo** (a nova).
- **Faltas no engine Rust hoje** (verificadas; **resolvidas na F1.3c**): `Doc` não tem `FixtureGroup`/heads (o `fixture_def.rs` já parseia `heads` e tem o teste do MiniLED, `fixture_def.rs:33,98-101,223`); `Universe::write_blended` ignora o modo (`packages/engine/src/universe.rs:206-213`, `_blend` não usado) e `GenericFader` só implementa `NormalBlend` (`genericfader.rs:259-264`) ⇒ **Subtractive é obrigatório** para este corpus. (F1.3c: blends completos + `FixtureGroup`/heads no `Doc`.)
- Cenários extras recomendados (todos no corpus, sem co-escritor, portanto **visíveis**): **ID 8** (`ControlMode White`, `NormalBlend`, `mult 2`, `Duration 1078`, `resolution 16`) escreve o cinza no **canal 5** de cada head; **ID 15** (`SingleShot`, `Duration 465`, `FadeIn 1`, `FadeOut 0`) testa o `stop` no fim dos 16 passos + o fade-out de 20 ms do fork; e um `.qxw` sintético com `<Color Index="1">` para exercitar a interpolação de cor (§2.3) — nenhum dos 3 RGBMatrix do corpus tem 2 cores.

---

## 8. Vetores de teste

Convenção: tick do MasterTimer = 20 ms; a matriz usa **20 nominal** na fase, o universo mede ~20 ms de `elapsedMs`; `m_stepsCount = 12`.

### V1 — fase por tick (fonte: `rgbmatrix.cpp:765-792`; `mastertimer.cpp:44-45`)

`deltaPhase = (20.0/818.0)*0.9`. Ordem exata das operações: divisão primeiro, multiplicação depois.

| tick | `m_continuousPhase` (double) | evento |
|---|---|---|
| 0 (pré-run) | `0.0` | `preRun`: `currentStepIndex(0)/stepsCount(12)` |
| 1 | `0.022004889975550123` | |
| 2 | `0.044009779951100246` | |
| 3 | `0.066014669926650366` | |
| 45 | `0.99022004889975634` | |
| 46 | `0.012224938875306401` | **wrap** (`while >= 1.0`) |
| 91, 137, 182, 228, 273, 319, 364, 409, 455, 500, 546, 591, 637, 682, 728, 773 | | próximos wraps (intervalos de 45/46) |

Sem `SpeedMultiplier` (1.0) seria `0.024449877750611249` por tick. `m_speedMultiplier = 0` ⇒ fase congelada em 0 (nenhum avanço).

### V2 — avanço do `stepIndex` (`roundCheck`) (fontes: `rgbmatrix.cpp:844-847, 904-924`; `function.cpp:1119-1139`)

`elapsed` começa 0; por tick: render → `elapsed += 20` → se `elapsed >= 818`: `roundCheck` (`idx++`, `elapsed %= 818`).

| avanço nº | tick | `stepIndex` depois | `elapsed` depois |
|---|---|---|---|
| 1 | 41 | 1 | 2 |
| 2 | 82 | 2 | 4 |
| 3 | 123 | 3 | 6 |
| … | … | … | … |
| 9 | 369 | 9 | 18 |
| 10 | **409** | 10 | **0** |
| 11 | 450 | 11 | 2 |

Padrão: 9 intervalos de 41 ticks e 1 de 40 ⇒ **10 passos a cada 409 ticks = 8180 ms = exatamente `10 × duration`** (sem deriva). O passo novo só é renderizado no tick seguinte (o `roundCheck` roda depois do render). Com `RunOrder=Loop` nunca para; com `SingleShot` (ID 15) para no primeiro `roundCheck` em que `idx >= n-1`.

### V3 — cor do passo (fontes: `rgbmatrix.cpp:403-407, 1347-1361, 1373-1390`; `:562-566`)

`<Color Index="0">4294967295</Color>` ⇒ `QColor::fromRgb(0xFFFFFFFF)` ⇒ branco (255,255,255) válido. `m_rgbColors[1]` é `QColor()` inválido ⇒ `calculateColorDelta` deixa `m_crDelta = m_cgDelta = m_cbDelta = 0` ⇒ `updateStepColor` escreve `255 + 0*idx/11 = 255` em qualquer passo. `stepColor().rgb() = 0xFFFFFF` ⇒ `rgbMap(..., 16777215, ...)` e `r_base = g_base = b_base = 255`.

Contraexemplo (vetor sintético, se o harness criar `<Color Index="1">4294901760</Color>` = 0xFFFF0000 = vermelho): `deltas = (0, -255, -255)`; com `n = 12`: passo 0 ⇒ (255,255,255); passo 5 ⇒ `setGreen(255 + (-255*5/11)) = 255 + (-115) = 140` (**truncamento para zero**: `-1275/11 = -115`); passo 11 ⇒ (255,0,0). (O número 4294901760 é vermelho, não ciano: o delta de R é 0.)

### V4 — escrita `Dimmer` para 2 heads, tick 1 (fontes: `rgbmatrix.cpp:1062-1101, 979-1001, 1117-1135`; `genericfader.cpp:225-324`)

Heads x=0 e x=1 (fixtures 0 e 1, endereços 0 e 16); mapa do tick 1: `col(x=0) = 0xDBDBDB` (219), `col(x=1) = 0xFFFFFF` (255).

| passo | head 0 | head 1 | fonte |
|---|---|---|---|
| `col` do mapa | 219 (cinza, r=g=b) | 255 | `:1023` |
| `rgbToGrey` | 219 (caso especial `r==g==b`) | 255 | `:1139-1153` |
| `fc.setTarget` | 219 | 255 | `:983-984` |
| `comp` = `m_timeTotal/fadeIn` | `20/550 = 0.036363636363636362` | idem | `:819-829` |
| valor do fader `floor(v×comp+0,5)` | `floor(8.4636...) = 8` | `floor(9.7727...) = 9` | `fadechannel.cpp:335-338` |
| DMX **isolado** (Subtractive vs 0) | **0** | **0** | `universe.cpp:1067-1073` |
| DMX **com cena 255** | `255-8 = 247` | `255-9 = 246` | idem |

### V5 — o que o `Subtractive` muda (fonte: `universe.cpp:1067-1073` + `:971-987`)

`value = (value >= currentValue) ? 0 : currentValue - value`, com `currentValue = preGM[address]` (1 canal) — e `writeMultiple` escreve **sem** checagem HTP.

| preGM (após o zero do tick) | valor do fader | escrito | vs `NormalBlend` |
|---|---|---|---|
| 0 | 219 | **0** | 219 (HTP: 219 > 0 passa) |
| 255 (cena) | 8 | **247** | 8 (HTP: 8 < 255 ⇒ **desiste**) |
| 100 | 150 | **0** | 150 |
| 200 | 50 | **150** | 50 |
| 255 | 255 | **0** | 255 |

### V6 — `postRun` com `FadeOut="860"` (fontes: `rgbmatrix.cpp:870-902`; `genericfader.cpp:373-400`; `universe.cpp:1025-1084`)

Canal do dimmer com `current = 247` no momento do stop (cenário B, tick k): `setFadeOut(true, 860)` ⇒ `start = 247`, `target = 0`, `elapsed = 0`, `ready = false`, `fadeTime = 860`.

| tick do universo | conta | `current` | DMX (Subtractive vs cena 255) |
|---|---|---|---|
| 1 | `247 − trunc(247×20/860) = 247 − 5` | 242 | `13` |
| 2 | `247 − trunc(247×40/860) = 247 − 11` | 236 | `19` |
| 43 | `elapsed >= 860` ⇒ `current = target = 0`, `ready` | 0 | `255` (canal removido do fader em `[F]`) |

(No cenário isolado o mesmo fade-out escreve 0 o tempo todo — o `Subtractive` contra `preGM = 0` engole tudo.)

---

## 9. Checklist de fidelidade para o porte Rust

1. `write()`: guardas (`m_group == NULL` ⇒ `stop`; `duration() == 0` ⇒ return; `apiVersion == 0` ⇒ return), fase com **tick nominal 20 ms** × `speedMultiplier`, wrap por `while`, `setStepFloat` **antes** do `rgbMap`, `updateMapChannels` **todo tick**.
2. Ordem intra-tick: render **antes** do `incrementElapsed`/`roundCheck`; `roundCheck` depois do render; `roundElapsed` = `%` de `duration`.
3. Fase **não** ressincroniza no `roundCheck`; só `preRun` (e o `setProperty` que muda o número de passos) mexe nela.
4. `roundCheck`: `checkNextStep` com `Random == Loop`, `PingPong` invertendo nas pontas, `SingleShot` parando; `stop` ⇒ `postRun` no mesmo tick.
5. Cor: `start + delta*idx/(n-1)` com divisão **inteira truncada**, clamp 0..255 do `QColor`, `stepsCount <= 0` mantém a cor anterior; `<Color Index>` = uint32 ARGB (`QColor::fromRgb`), deltas 0 quando a cor 2 é inválida.
6. `m_stepsCount` = `rgbMapStepCount(grp->size())`, recalculado em `setFixtureGroup`/`setAlgorithm`/`setProperty`; a ordem das tags do XML define o valor intermediário.
7. `updateMapChannels`: iterar o grupo na ordem do `QMap<QLCPoint>`; pular heads fora do mapa; por modo, o mapeamento da §4.2/§4.3 (Dimmer com a regra master/head **exata**, incluindo `masterIntensityChannel() == invalid` quando o dimmer está no head); canal inválido ⇒ pular.
8. Fader: um por universo, prioridade `Auto`, `handleSecondary = false`, blend mode da função, `setFadeTime(MasterTimer::tick())` a cada tick (o `fadeTime` do parâmetro é ignorado).
9. Escrita: `writeBlended` com os **4** modos (Normal com HTP; Mask/Additive/Subtractive **sem** HTP) — sem isso o corpus não bate.
10. Fade-in do fork (`m_timeTotal`, `adjustIntensity(baseIntensity × m_timeTotal/fadeIn)`) e fade-out do `postRun` (`fadeout == 0 ⇒ 20 ms`; `Beats` ⇒ `beatsToTime`; `SetTarget` nos canais não-intensity).
11. Flash: `flash()` **inicia** a função (`start`), `unFlash()` **para** (⇒ fade-out); flags `Flashing`/`ForceLTP`/`Override` por canal enquanto `flashing()`; prioridade do fader continua `Auto`.
12. `m_stepsCount`/`stepIndex` são estado do motor (não do script): `setProperty` que muda o número de passos **quantiza** a fase (`currentStepIndex/oldStepsCount`) — quirk a manter.

---

## Fontes

Fork `qlcplus-LEGACY` @ `93dbe6f7c` (somente leitura):

- `engine/src/rgbmatrix.cpp:64-101` (ctor), `126-164`, `216-229` (`setFixtureGroup`), `243-252` (`SpeedMultiplier`), `254-292` (`setAlgorithm`), `312-329` (`stepsCount`/`algorithmStepsCount`), `331-359` (`previewMap`/`currentMap`), `365-438` (cores), `444-506` (`setProperty`/`property`), `512-594` (loadXML), `596-663` (saveXML), `669-687` (`tap`/`checkEngineCreation`), `689-736` (`preRun`), `738-868` (`write`), `870-902` (`postRun`), `904-924` (`roundCheck`), `926-944` (`getFader`), `946-977` (`flash`/`unFlash`), `979-1001` (`updateFaderValues`), `1003-1137` (`updateMapChannels`), `1139-1153` (`rgbToGrey`), `1159-1181` (atributos), `1245-1258` (`setBlendMode`), `1264-1317` (ControlMode), `1326-1499` (`RGBMatrixStep`); `rgbmatrix.h:45-92,109-121,154-156,180-224,240-255,298-320,341-349`.
- `engine/src/fixture.cpp:133-137,153-174` (endereço/universo), `291-321` (`channelNumber`/`masterIntensityChannel`/`rgbChannels`/`cmyChannels`), `749-760` (`heads`/`head`); `engine/src/qlcfixturemode.cpp:244-247,296-343` (`headForChannel`/`cacheHeads`), `377-443` (`loadXML` + `cacheHeads`); `engine/src/qlcfixturehead.cpp:84-141,165-233` (`channelNumber`/`rgbChannels`/`cmyChannels`/`cacheChannels`); `engine/src/fixturegroup.cpp:108-180,229-254,272-275,303-359`; `engine/src/qlcpoint.cpp:34-42`.
- `engine/src/universe.cpp:217-243` (`requestFader`), `320-362` (`processFaders`), `443-454` (`zeroIntensityChannels`), `942-987` (`write`/`writeMultiple`), `1025-1084` (`writeBlended`); `engine/src/genericfader.cpp:144-148,162-223` (`channelFaderLocked`), `225-324` (`write`), `331-335` (`adjustIntensity`), `373-400` (`setFadeOut`); `engine/src/fadechannel.cpp:330-338` (`current(intensity)`).
- `engine/src/function.cpp:682-698` (`overrideFadeIn/OutSpeed` `[fork]`), `852-855` (`defaultSpeed`), `1003-1030` (`flash`/`unFlash`), `1036-1072` (`preRun`/`postRun`), `1112-1139` (`resetElapsed`/`incrementElapsed`/`roundElapsed`), `1145-1178` (`start`), `1188-1210` (`stop`); `engine/src/function.h:308,357,790-792,885`; `engine/src/mastertimer.cpp:44-45`; `engine/src/collection.cpp:287-322`; `engine/src/doc.cpp:345-375,1173-1181,1300-1320`.
- `plugins/artnet/src/artnetcontroller.cpp:28,335-372` (`SEND_INTERVAL_MS` 2000, `dataChanged`); `main/main.cpp:200-290,340-372` (`-p/--operate`).
- Diffs: `git diff f442b9882..93dbe6f7c -- engine/src/rgbmatrix.{h,cpp} engine/src/function.cpp` (fase contínua, `SpeedMultiplier`, fade-in, `fadeout = tick()`, flash, `fadeTime = tick()`, resync comentado); `--stat` vazio para `universe.cpp`/`fixturegroup.cpp`/`qlcfixturehead.cpp`/`qlcpoint.cpp`/`fixture.cpp`.

Corpus e harness:

- `packages/engine/testdata/Legacy.qxw:20-171` (fixtures, grupo 0, Function ID 4), `:172-183` (Scene 5), `:208-218` (Function 8), `:291-302` (Function 15), `testdata/Generic-MiniLED.qxf`, `testdata/sine.lua` (= `qlcplus-LEGACY/resources/rgbscripts/sine.lua`, `name = "Onda Sine Continua"`).
- `.scratch/web-version/research/05-luajit.md` §1–2 (contrato Lua, fase); `.scratch/construcao/notes/f04-semantica-nucleo.md` §2.2/§3.2/§5.3/§6/§7/§8; `.scratch/construcao/notes/gate-f0/README.md` (receita oráculo + CLI).
- `apps/cli/src/main.rs:189-208` (autostart só de cena); `packages/engine/src/universe.rs:206-213` (`_blend` ignorado); `packages/engine/src/genericfader.rs:259-264` (só `NormalBlend`); `packages/engine/src/fixture_def.rs:33,98-101,223` (heads parseados, teste do MiniLED).
- Números verificados nesta sessão com o LuaJIT do sistema (`2.1.1794214635`) rodando `sine.lua` com a fase acumulada na ordem do C++ (`(20.0/818.0)*0.9`, wrap por `while`) e com réplica `clang -O0`/double da fase (mesmos valores); scripts temporários em `/private/var/folders/.../opencode/f13b-*.lua|.c`. Nada foi escrito nos repositórios.

---

## Perguntas para o Eric

1. **`BlendMode="Subtractive"` na Function ID 4 é intencional?** Com ele a matriz **não acende nada sozinha** (subtrai de `preGM = 0`, que é zerado todo tick): o efeito só existe por cima de uma cena que já acenda os dimmers (é assim que a onda "escura" aparece). Se for intencional, o harness usa o cenário B (Collection `[Scene 5, RGBMatrix 4]`) e o porte **precisa** dos blend modes Mask/Additive/Subtractive no `write_blended` (hoje fora do v1 do f04 §7 e ignorados no Rust). Se **não** for intencional (o que você queria era a onda acesa), o certo é trocar o `.qxw` para `NormalBlend` e/ou `ControlMode RGB` — o motor não muda, mas o cenário do harness muda por completo. Qual dos dois?
2. **`ControlMode Dimmer` no corpus só escreve o canal 0** (o `masterIntensityChannel()` é inválido nessa fixture porque o dimmer está dentro do head, `qlcfixturemode.cpp:321-329`). Confirma que é o comportamento esperado para a sua MiniLED (canal 0 = dimmer geral, RGB intocados pela matriz), ou você esperava que a matriz mexesse nos RGBW também?
