# F3a — Chaser (motor)

> Portada de `chaser.{h,cpp}` + `chaserrunner.{h,cpp}` (o oráculo). Fatia do
> plano F3: "Chaser/Cue List/Collection + Simple Desk completo". O Collection já
> existe desde a F1.3c (gate da sine); o Cue List vem na fatia seguinte.

## 0. Modelo e XML

`<Function Type="Chaser">` (ordem de gravação do `Chaser::saveXML`):

```xml
<Function ID="21" Type="Chaser" Name="C1">
 <Tempo>Time</Tempo>                                  <!-- ou Beats -->
 <Speed FadeIn="0" FadeOut="0" Duration="1000"/>      <!-- comuns -->
 <Direction>Forward</Direction>                       <!-- Backward -->
 <RunOrder>Loop</RunOrder>                            <!-- PingPong | SingleShot | Random -->
 <SpeedModes FadeIn="PerStep" FadeOut="Common" Duration="Common"/>
 <Step Number="0" FadeIn="0" Hold="500" FadeOut="0">5</Step>
 <Step Number="1" FadeIn="0" Hold="500" FadeOut="0">6</Step>
</Function>
```

- **Modos de velocidade** (`Chaser::SpeedMode`): `Default` (não toca: usa a
  velocidade da função membro), `Common` (a do chaser), `PerStep` (a do
  `<Step>`). Defaults do load: FadeIn/FadeOut `Default`, Duration **`Common`**
  (`chaser.cpp:69-71`).
- **Tempo**: `<Tempo>Beats</Tempo>` → as velocidades estão em **milésimos de
  batida** (`1000` = 1 batida; `Function::timeToBeats` converte na UI). O
  runner compara `elapsedBeats` (que anda **1000 por batida**) com a duração
  (`chaserrunner.cpp:791-797`).
- Os membros são funções (normalmente cenas ou sequências). O mesmo membro pode
  aparecer N vezes. `slotFunctionRemoved` limpa as escadas quando a função
  some.

## 1. Runner (o núcleo — `chaserrunner.cpp`)

Estado: `m_runnerSteps` (0, 1 ou 2 passos rodando), `m_lastRunStepIdx`,
`m_direction` (mutável em PingPong), `m_order` (ordem embaralhada do Random),
`m_roundTime` (para o tap), `m_pendingAction`.

**Velocidades por passo** (`stepFadeIn/stepFadeOut/stepDuration`):

```
overrideFadeInSpeed() != defaultSpeed()  → usa o override (o chaser dentro de
                                           outro chaser; e o globalTransition
                                           ativo, que sobrescreve o override)
senão Common   → velocidade do chaser
senão PerStep  → velocidade do <Step>
senão Default  → defaultSpeed() (a função membro mantém a sua)
```
`defaultSpeed()` = `UINT_MAX`; `infiniteSpeed()` = 0 é tratado à parte: duração
0 = infinita (`step->m_duration != Function::infiniteSpeed()` antes de comparar).

**write() a cada tick** (nesta ordem):

1. Ações pendentes:
   - `Next`/`Previous` → `clearRunningList()` (stop nos membros; o fade-out do
     membro fica com o override de fade-out do passo);
   - `SetStepIndex i` → `clearRunningList()`; `m_lastRunStepIdx = i` (mapeado
     pelo `m_order` se Random) e `startNewStep(i, master, step, fadeControl)`;
   - `PauseRequest` → `setPause`.
2. Para cada passo rodando:
   - `tempo == Beats && timer.isBeat()` → `elapsedBeats += 1000`;
   - `duration != 0 && (Time: elapsed >= duration | Beats: elapsedBeats >= duration)`
     → `prevStepRoundElapsed = elapsed % duration` (se duration != 0); stop no
     membro; remove;
   - senão `elapsed += 20` (tick) e reaplica overrides de fade se mudaram.
3. Se a lista esvaziou: `idx = getNextStepIndex()`; se `-1` → **para** (o
   `Chaser::write` chama `stop(master)`); senão `startNewStep(idx, master,
   step, blend, prevStepRoundElapsed)` com `blend = pending.fadeMode` se havia
   ação pendente, senão `FromFunction`.

**startNewStep(i, master, step, fadeControl, elapsed=0)**:

- `fadeIn/fadeOut` por `fadeControl`: `FromFunction`/`Blended` → velocidades do
  passo; `Crossfade`/`BlendedCrossfade` → **0** (crossfade é fade imediato);
- `duration = stepDuration(i)`; `elapsed = tick + elapsed` (`elapsed` herdado);
- se `m_lastFunctionID` (última cena parada) existe e o novo membro é cena:
  `scene->setBlendFunctionID(m_lastFunctionID)` — a cena nova **blenda** a
  partir dos valores da anterior;
- `func->start(timer, chaserParent, 0, fadeIn, fadeOut, defaultSpeed,
  chaser->tempoType())` — o membro recebe os fades como **override** e o tempo
  do chaser.

**getNextStepIndex()** (usado no avanço automático): espelha
`computeNextStep()` mas considera a ação pendente (Previous anda ao contrário)
e o **estado** `m_direction` no PingPong: ao chegar num extremo, `m_direction`
**inverte** (fica invertido). Regras de fim:

| RunOrder | comportamento |
|---|---|
| SingleShot | retorna `-1` no fim (Forward e Backward) |
| Loop | Forward: `>= count` → 0; Backward: `< 0` → count-1 |
| PingPong | Forward no fim → `count-2` e inverte; Backward no começo → `1` e inverte; `CLAMP(0, count-1)` |
| Random | mantém `m_order` (embaralhado no load/`fillOrder`); no wrap re-embaralha; **nunca repete o `m_lastRunStepIdx`** (avança até não ser igual) |

**Tap**: `roundTime >= stepDuration(lastRunStepIdx) / 4` → agenda `Next`.

**postRun**: `clearRunningList()` (stops com fade-out) e o runner morre.

**Chaser::write** (invólucro): se pausado e sem `PauseRequest` → não faz nada;
pede o pause pendente; roda o runner; `runner.write == false` → `stop(master)`;
`incrementElapsed()` (contador da função). `postRun` → desfaz pause, runner
`postRun`, delete.

## 2. Batidas (BeatGenerator)

`<BeatGenerator BeatType="Internal" BPM="150"/>` (Disabled default; o corpus
tem Disabled). O `MasterTimer` gera a batida no **início do tick** por relógio
de parede (`m_beatTimer`), com carrego do delta (`m_lastBeatOffset =
elapsed - duration; m_beatTimer.restart()`), e `isBeat()` vale para o tick
inteiro (`m_beatRequested = false` no fim). `beatTimeDuration = 60000 / BPM`.
No engine virtual (dt fixo) a batida vira: `beat_timer += elapsed_ms; if
beat_timer >= duration { beat = true; beat_timer = 0 }` com carrego do delta.

Fora do v1: `External` (MIDI clock) e `Audio`; `Internal` com `BPM=0` = sem
batida (o fork: `60000/0` = guarda no `setBpmNumber`).

## 3. Achados do port (o que o gate ensinou)

1. **`Hold` ≠ duração**: `ChaserStep::loadXML` grava `duration = fadeIn + hold`
   (e o runner usa a `duration`); sem `Hold`, `hold = duration - fadeIn`.
   Valores com o bit alto (negativos no C++: `defaultSpeed`/`infiniteSpeed`)
   passam direto. O cenário com `FadeIn` + `Hold` denunciou: o oráculo rodava
   500 = 100 (fadeIn) + 400 (hold).
2. **Tempo/Beats não converte os fades do membro**: `Scene::processValue`
   converte `beatsToTime` só quando a **própria cena** é Beats
   (`Function::tempoType()` ignora o override). Um chaser em Beats passa os
   milésimos de batida como **ms crus** para as cenas membro (quirk replicado).
3. **Grade de batidas**: o oráculo gera a batida por relógio de parede
   (`m_beatTimer` + carrego), o nosso por dt fixo; as trocas de passo caem na
   mesma batida nos dois (a marca de "valor 255" só aparece depois do fade).
4. **Comparador/alinhamento**: o `--align` ancora no 1º frame que muda e o fade
   faz esse frame variar ±1 entre capturas; o gate alinha por "melhor
   deslocamento pelo número de divergências do contrato" (`gate-f3/align.py`).
   O oráculo **não reproduz a si mesmo** nestes cenários (54 divergências
   oracle×oracle), o engine reproduz (0 em duas rodadas).

## 4. Cenário do gate e vetores

`gate-f3/build.py` deriva do corpus (funções novas com IDs 21..24, autostart no
chaser): cenas A (dimmers 10..80 + vermelho), B (200/255) e C (255 nos 4
primeiros), e três chasers:

- `cenario-time.qxw`: `<Tempo>Time</Tempo>`, Loop, PerStep — passos com
  fades/holds 100/400/100, 0/500/200, 200/300/0 (fades e Loop);
- `cenario-beats.qxw`: `<Tempo>Beats</Tempo>` + `<BeatGenerator Internal
  BPM="150"/>` (400 ms = 20 ticks), holds 2000/1000/1500 milésimos de batida
  (sem fades: fades longos com o quirk 2 somam ruído de sub-tick);
- `cenario-pingpong.qxw`: PingPong + Backward (inversão de direção).

```bash
./run-gate.sh   # 3 cenários × (oráculo + rust) + baseline oracle×oracle
```

**PASSOU** (duas rodadas): 0 divergências nos três cenários (deltas nas rampas
do oráculo ≤ 51 LSB, tolerados pelo contrato).

## 4. Fora do v1 (registrado)

- Intentisty override por passo (`adjustStepIntensity`) — entra com o Cue List
  (fader lateral) na fatia seguinte; a estrutura (m_masterIntensity /
  m_stepIntensity) já fica no runner.
- `startupAction` (RandomStep/FirstStep) — é para Shows (F7).
- Sequences (os passos com valores próprios) — fora do v1; `<Sequence>` no
  arquivo vai para o log de avisos como no fork.
