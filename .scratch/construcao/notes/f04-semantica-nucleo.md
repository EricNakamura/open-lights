# F0.4 — Semântica do núcleo (FadeChannel, GenericFader, Universe, GM, Scene)

> Ticket: [04-funcoes-e-universos.md](../issues/04-funcoes-e-universos.md) (fatia A) · Data: 2026-11-16 · Status: rascunho para porte
>
> **Fonte única**: fork `qlcplus-LEGACY` @ `93dbe6f7c` (28 commits sobre o upstream `f442b9882`), lido em modo somente-leitura. Nada foi modificado.
> **Método**: leitura dos arquivos + `git diff f442b9882..HEAD` (para separar fork de upstream) + verificação numérica das fórmulas por réplica compilada (`clang`, `double`, fora do repo). Cada afirmação numérica abaixo foi conferida por execução.
> **Legenda**: `[upstream]` = idêntico ao upstream `f442b9882` (o diff não toca o arquivo); `[fork]` = mudança do fork.
> **Toolchain do oráculo**: o build do fork é Qt 6 (`build/CMakeCache.txt`: `Qt6_DIR`, build `Qt_6_11_1_for_macOS_Debug`) → `qreal` é `double` (`qtypes.h:203-207`). `MasterTimer` roda a **50 Hz / 20 ms** (default; `~/Library/Preferences/org.qlcplus.Q Light Controller Plus.plist` **não** tem a chave `mastertimer/frequency`).

Arquivos-fonte (com a marcação fork/upstream):

| Arquivo | Situação |
|---|---|
| `engine/src/fadechannel.{h,cpp}` | `[upstream]` intacto (toda a matemática de fade é do upstream) |
| `engine/src/universe.{h,cpp}` | `[upstream]` intacto |
| `engine/src/mastertimer.cpp`, `mastertimer-unix.cpp`, `dmxsource.h`, `inputoutputmap.cpp`, `grandmaster.{h,cpp}` | `[upstream]` intactos |
| `engine/src/genericfader.cpp` | `[fork]` setFadeOut (2 hunks) |
| `engine/src/scene.cpp` | `[fork]` 3 hunks: `setValue` fadeTime 1; CrossFade+preGMValue; `fadeout = MasterTimer::tick()` |
| `engine/src/function.cpp` | `[fork]` transição global em `overrideFadeIn/OutSpeed` |
| `engine/src/doc.cpp` | `[fork]` `globalTransitionTime` + `applyChannelProperties` (sobreposição) |

---

## 0. Gist para o porte

1. **A matemática do fade é upstream e inteiramente inteira/truncada**: `current = start ± trunc(diff × elapsed/fadeTime)`, produto em `double`, truncamento para zero, sem arredondamento. `elapsed` é acumulado **por canal** com o `elapsedMs` do tick do universo.
2. **Três deltas do fork mudam o DMX** e precisam ir para o Rust: (a) `setFadeOut` sem o `return` quando `fadeTime == 0`; (b) Scene/RGBMatrix com `fadeOut == 0` passam a `fadeout = MasterTimer::tick()` (20 ms) em vez de destruir o fader; (c) Scene parte do **valor corrente do universo (preGM)** e marca os canais `CrossFade`, o que liga um caminho especial de "morph" por intensidade quando `fadeTime == 0`. Mais (d) a transição global (`Doc::globalTransitionTime`) substitui fadeIn/fadeOut de funções não-flash.
3. **Ordem intra-tick** (contrato do harness): beats → funções (`write`) → DMXSources → `tickReady` → cada universo (thread própria) mede `elapsedMs` e faz `zeroIntensityChannels` → faders (por prioridade) → `hasChanged` → `dumpOutput`.
4. **O que sai para o plugin é sempre o pós-GM** (`m_postGMValues[0..usedChannels)`), com `dataChanged` = comparação byte a byte com o pós-GM anterior.
5. **Funções leem o pre-GM** (`preGMValue`) e escrevem no pre-GM; o GM é aplicado **na escrita** (`updatePostGMValue`), nunca no read.

---

## 1. FadeChannel

### 1.1 Campos e estados (`fadechannel.h`)

| Campo | Tipo | Default | Nota |
|---|---|---|---|
| `m_flags` | `int` (bitmask) | 0 | flags da tabela abaixo |
| `m_fixture` | `quint32` | `Fixture::invalidId()` = `UINT_MAX` | id da fixture |
| `m_universe` | `quint32` | `Universe::invalid()` = `UINT_MAX` | cache do universo |
| `m_primaryChannel` | `quint32` | `QLCChannel::invalid()` = `UINT_MAX` | canal MSB dono (para 16 bits) |
| `m_channels` | `QVector<quint32>` | vazio | 1 ou 2 índices (canal relativo à fixture) |
| `m_address` | `quint32` | `QLCChannel::invalid()` | endereço base da fixture (`address()`, sem universo) |
| `m_channelRef` | `const QLCChannel*` | `NULL` | cache |
| `m_start`, `m_target`, `m_current` | `quint32` | 0 | valores; 16 bits quando 2 canais |
| `m_ready` | `bool` | `false` | trava: "já atingi o alvo, retorne target" |
| `m_fadeTime`, `m_elapsed` | `uint` | 0 | ms |

Flags (`fadechannel.h:43-57`): `HTP (1<<0)`, `LTP (1<<1)`, `Fine (1<<2)`, `Intensity (1<<3)`, `CanFade (1<<4)`, `Flashing (1<<5)`, `Relative (1<<6)`, `Override (1<<7)`, `SetTarget (1<<8)`, `AutoRemove (1<<9)`, `CrossFade (1<<10)`, `ForceLTP (1<<11)`.

Construtores: vazio zera tudo (`fadechannel.cpp:29-43`); `FadeChannel(doc, fxi, canal)` põe 1 canal em `m_channels` e chama `autoDetect` (`:63-79`). Igualdade = mesma fixture e mesmo **primeiro** canal (`:107-110`).

### 1.2 `autoDetect(doc)` — de onde saem os flags e o endereço (`fadechannel.cpp:132-197`)

```
setFlags(0); universe/primaryChannel/address = invalid
se m_fixture == invalidId:            m_fixture = doc->fixtureForAddress(channel())   // canal era endereço absoluto
fixture = doc->fixture(m_fixture)
se fixture == NULL:                   flags = HTP | Intensity | CanFade               // canal "solto"
senão:
  universe = fixture->universe(); address = fixture->address()
  se a fixture era inválida:           m_channels[0] -= fixture->address()             // corrige p/ índice relativo
  primaryChannel = mode ? mode->primaryChannel(chIndex) : invalid
  channelRef = fixture->channel(chIndex)
  se channelRef == NULL:               flags = HTP | Intensity | CanFade; return       // canal inexistente na fixture
  se fixture->channelCanFade(chIdx):   + CanFade                                       // ExcludeFade ⇒ não
  se channelRef->group() == Intensity: + HTP | Intensity
  senão:                               + LTP
  se forcedHTP contém chIdx:           - LTP, + HTP
  senão se forcedLTP contém chIdx:     - HTP, + LTP
```

`Fixture::channelCanFade` = `!m_excludeFadeIndices.contains(i)` (`fixture.cpp:501-507`); grupos/forçados vêm do `.qxf`/`<Fixture>` (`fixture.cpp:520-539`, `doc.cpp:662-671`).

Endereço (`fadechannel.cpp:249-264`):
- `address() = (m_address == invalid) ? channel() : m_address + channel()`
- `addressInUniverse() = address() % 512` (ou `invalid`)
- `universe() = (m_universe == invalid) ? address()/512 : m_universe`

Canais múltiplos (`:211-231`): `addChannel` faz shift de 8 bits em `start/target/current` (o primeiro canal é o **MSB**); `channelCount()` = 1 quando vazio. `setStart/setTarget/setCurrent(valor, index)` escrevem no byte `[(channelCount-1) - index]` do `quint32` (`:270-323`) — ou seja, índice 0 = MSB, índice 1 = LSB.

### 1.3 Fórmula exata por tick (`fadechannel.cpp:375-406`) `[upstream]`

```cpp
uchar FadeChannel::nextStep(uint ms)
{
    if (elapsed() < UINT_MAX)
        setElapsed(elapsed() + ms);
    return calculateCurrent(fadeTime(), elapsed());
}

uchar FadeChannel::calculateCurrent(uint fadeTime, uint elapsedTime)
{
    if (elapsedTime >= fadeTime || m_ready == true) {
        m_current = m_target;
        setReady(true);
    } else if (elapsedTime == 0) {
        m_current = m_start;
    } else {
        bool rampUp = m_target > m_start ? true : false;
        m_current = rampUp ? m_target - m_start : m_start - m_target;   // d = |target-start| (quint32)
        m_current = m_current * (qreal(elapsedTime) / qreal(fadeTime)); // double → quint32: TRUNCAMENTO p/ zero
        m_current = rampUp ? m_start + m_current : m_start - m_current;
    }
    return uchar(m_current);
}
```

Pontos que o porte precisa preservar (todos verificados por execução):

- **Sem arredondamento**: o produto `d × elapsed/fadeTime` é `double` e a atribuição a `quint32` **trunca para zero** (C++ `double→inteiro`). Ex.: 255×0,5 = 127,5 → **127**. `qreal = double` (Qt 6, `qtypes.h:203-207`).
- A divisão é `qreal(elapsedTime)/qreal(fadeTime)` (double), não inteira.
- `else if (elapsedTime == 0)` só dispara com `elapsed == 0` (canal recém-criado ou após `setElapsed(0)`) e **sobrescreve** `current` com `start` — apagando um `setCurrent()` anterior. No fader isso é inalcançável (`write` recebe `elapsedMs ≥ 1`); quem precisa de `current ≠ start` com `elapsed` recém-zerado tem de fazer na ordem certa (é o que `Scene::processValue` e `GenericFader::setFadeOut` fazem).
- `elapsedTime >= fadeTime` inclui `fadeTime == 0` (com `elapsed == 0`) → **`fadeTime = 0` ⇒ `target` no primeiro `nextStep`**, mas o cálculo só acontece se `nextStep` for chamado (pausa ⇒ congela).
- `m_ready` trava o canal no alvo para sempre (até alguém chamar `setReady(false)`; só `setFadeOut` faz isso).
- `elapsed` satura: o `if (elapsed < UINT_MAX)` compara antes de somar (um `elapsed + ms` pode dar wrap, mas é inalcançável na prática).
- `return uchar(m_current)` trunca para 8 bits — **irrelevante para o DMX** porque o `GenericFader` usa `fc.current()` (quint32 completo, 16 bits quando há canal secundário). Importa só para quem chama `nextStep` esperando o valor.
- Intensidade do fader (`:330-338`): `current(intensity) = quint32(floor(current × intensity + 0.5))` (arredonda **half-up**); versão `uchar` por índice em `:330-333`.

### 1.4 O que muda no fork

O arquivo é upstream. As mudanças do fork são nos **chamadores**:

1. **"fade nunca é 0"**: `Scene::setValue` (edição ao vivo de uma scene rodando) passa a usar `fc.setFadeTime(1)` em vez de 0 (`scene.cpp:155` `[fork]`). Com `fadeTime = 1` o canal nunca entra no ramo "CrossFade + fadeTime == 0" do fader (`genericfader.cpp:267`), e o primeiro tick (`elapsedMs ≥ 1`) já entrega o alvo — mesmo resultado prático do 0, sem a semântica especial de 0.
2. **`preGMValue` em canais `CrossFade`**: em `Scene::processValue`, todo canal da cena (quando não há *blend function*) ganha `FadeChannel::CrossFade` e o `current` = valor **pre-GM atual do universo** no endereço absoluto (`scene.cpp:765-770` `[fork]`):

```cpp
} else {
    uint absAddress = (fixture->universeAddress() + scv.channel) % 512;
    uchar currentValue = universe->preGMValue(absAddress);
    fc.addFlag(FadeChannel::CrossFade);
    fc.setCurrent(currentValue, chIndex);
}
fc.setStart(fc.current(chIndex), chIndex);   // start = valor do universo
fc.setTarget(scv.value, chIndex);
```

   O flag só muda o resultado quando `fadeTime == 0` (ver §2.3); nos demais casos é inerte (equivalente ao upstream, onde `getChannelFader` já inicializava o canal novo com `preGMValue`, `genericfader.cpp:216-218`).

---

## 2. GenericFader

Um `GenericFader` = **um dono × um universo** (scene, RGBMatrix, widget de VC, …). Campos/defaults (`genericfader.cpp:26-40`): `priority = Universe::Auto (0)`, `handleSecondary = false`, `intensity = 1.0`, `parentIntensity = 1.0`, `paused = false`, `enabled = true`, `fadeOut = false`, `deleteRequest = false`, `blendMode = NormalBlend`, `monitoring = false`, `fid = Function::invalidId()`.

### 2.1 Ciclo de vida

- **`requestFader(priority)`** (`universe.cpp:217-243`): insere o fader na lista do universo, **ordenada por prioridade ascendente**, e dentro da mesma prioridade na ordem de inserção (FIFO). Prioridades (`universe.h:332-338`): `Auto=0`, `Override=1`, `Flashing=2`, `SimpleDesk=3`. Faders de prioridade maior são processados **depois** ⇒ vencem conflitos LTP (`universe.cpp:353-354`).
- **`add(ch)`** (`genericfader.cpp:91-107`): chave = `channelHash(fixture, canal) = ((fid & 0xFFFF) << 16) | (canal & 0xFFFF)` (`:86-89`). Se já existe: **checagem HTP** — substitui apenas se `existente.current() <= ch.current()` (empate: o novo ganha).
- **`replace(ch)`** (`:109-114`): sobrescreve sem checagem (usado por `Scene::setValue` com `checkHTP=false`).
- **`remove(ch)`** (`:116-125`), **`removeAll()`** (`:127-132`, limpa também o cache).
- **`getChannelFader` / `channelFaderLocked`** (`:144-148`, `:162-223`): cria um template cacheado (`m_channelCache`) por `(fixture, canal)`, resolve `primaryChannel`; com `handleSecondary` um canal secundário entra no mesmo `FadeChannel` do primário (`addChannel`) e ambos os `current` locais são inicializados de `universe->preGMValue(endereço)` (`:188-190`, `:208-212`). Canal novo: `current = universe->preGMValue(address)` (`:216-218`). `updateChannel(doc, universe, ...)` (`genericfader.h:128-134`) faz o mesmo sob lock (usado pela Scene).
- **Descarte**: `requestDelete()` marca; `Universe::processFaders` remove o fader no tick seguinte **se não estiver em fade-out** (`universe.cpp:338-344`); se `m_fadeOut` e a lista de canais esvaziar, o próprio fader se auto-requer (`genericfader.cpp:318-323`).

### 2.2 `write(universe, elapsedMs)` — a matemática por tick (`genericfader.cpp:225-324`)

```
se monitoring: emit preWriteData(id, universe->preGMValues())
compIntensity = intensity() * parentIntensity()

para cada (hash, fc) em m_channels (QMutableHashIterator):
    address = fc.addressInUniverse();  n = fc.channelCount();  flags = fc.flags()
    se address == invalid: qWarning + continue

    [A] se flags & SetTarget:
          removeFlag(SetTarget); addFlag(AutoRemove)
          para i em 0..n: fc.setTarget(universe->preGMValue(address + i), i)   // "devolve" ao universo

    [B] se !paused: fc.nextStep(elapsedMs)      // se pausado, current congela
    [C] value = fc.current()                    // quint32 (16 bits se n == 2)

    [D] se fc.canFade():
          se (flags & CrossFade) e fc.fadeTime() == 0:
              rampUp = target > start
              value  = |target - start|
              value  = quint32( double(value) * intensity() )                    // trunca
              value  = quint32( double(rampUp ? start + value : start - value)
                                * parentIntensity() )                            // trunca
          senão se flags & Intensity:
              value = fc.current(compIntensity)   // floor(current * comp + 0.5)

    [E] escrita no universo:
          flags & Override  → universe->write(address, value, /*forceLTP*/ true)   ; continue
          flags & Relative  → universe->writeRelative(address, value, n)
          flags & Flashing  → para i: universe->write(address+i, byte(n-1-i do value),
                                                      forceLTP = (flags & ForceLTP))
                              ; continue
          senão             → universe->writeBlended(address, value, n, m_blendMode)

    [F] remoção 1 (só quando (Intensity && HTP && NormalBlend) ou m_fadeOut):
          se fc.current() == 0 && fc.target() == 0 && fc.isReady(): it.remove()
    [G] remoção 2: se (flags & AutoRemove) && value == fc.target(): it.remove()

ao final: se m_fadeOut && m_channels.isEmpty(): m_fadeOut = false; requestDelete()
```

Observações que o porte precisa decidir explicitamente:

- `[C] value = fc.current()` é lido **depois** do `nextStep` e **antes** de qualquer escala; `[D]` só toca canais `canFade()`.
- **`compIntensity` não é aplicado a canais que não podem fade** (mas é aplicado no ramo CrossFade, que exige `canFade`).
- `[F]` olha o `current` cru (não o `value` escalado) e exige os três flags + blend Normal.
- `[G]` compara o `value` **pós-escala** com `target` (com intensidade < 1 isso praticamente nunca casa) — quirk a manter.
- `n == 2`: `writeBlended` recebe o `quint32` completo; a checagem HTP usa o valor de 16 bits.
- O fader **não** escreve em canais cujo valor corrente não mudou (não há short-circuit por igualdade; sempre reescreve).

### 2.3 `fadeTime == 0` no fork — o `return` removido `[fork]`

Upstream (`genericfader.cpp:374-377` antes do diff):

```cpp
void GenericFader::setFadeOut(bool enable, uint fadeTime)
{
    m_fadeOut = enable;
    if (fadeTime == 0)
        return;                      // ← REMOVIDO pelo fork
    ...
```

No fork, o corpo roda sempre (`genericfader.cpp:373-400`):

```
m_fadeOut = enable
para cada fc:
    fc.setStart(fc.current())                       // start = valor corrente congelado
    se (!(flags & Flashing) && !(flags & Intensity)): fc.addFlag(SetTarget)
    fc.setTarget(0)
    fc.setElapsed(0); fc.setReady(false)
    fc.setFadeTime(fc.canFade() ? fadeTime : 0)
    removeFlag(Flashing); removeFlag(Override)      // o Override também é do fork
```

Consequência exata com `fadeTime == 0`: os canais passam a ter `target = 0` e `fadeTime = 0`; no próximo `write` com `elapsedMs ≥ 1`, `[B]` cai em `elapsedTime >= fadeTime` ⇒ `current = target`, `ready = true`; ou seja **salto instantâneo para 0** (canais intensity) — e para canais não-intensity, `[A]` troca o alvo pelo `preGMValue` corrente do universo (a cena "solta" o canal em vez de zerá-lo). Sem o `return`, `setFadeOut(true, 0)` deixa de ser no-op (`m_fadeOut = true` + canais intactos, que era o comportamento upstream) e passa a ser um fade-out de 0 ms com o fader se auto-removendo.

Também `[fork]`: `fc.removeFlag(FadeChannel::Override)` no fade-out (upstream mantinha `Override`, e o canal continuaria entrando em `universe->write(..., forceLTP=true)`).

---

## 3. Universe

512 canais exatos (`universe.h:49`), arrays de 512 bytes (`universe.cpp:57-71`); `Q_ASSERT(address < UNIVERSE_SIZE)` na `write`.

### 3.1 Propriedades de canal (máscara HTP/LTP e defaults)

Registro (feito por `Doc::applyChannelProperties`, `doc.cpp:623-681` `[fork]`, chamado no add/delete/move de fixture — `doc.cpp:466, 495, 618, 800`):

```
Universe::setChannelCapability(endereço, grupo, forcedType = Undefined)      // universe.cpp:799-851
    remove o canal das listas intensity/nonIntensity
    se forcedType != Undefined:
        mask[ch] = char(forcedType)
        se forcedType & HTP:  mask[ch] = HTP | Intensity  (só se grupo == Intensity)
                              entra em m_intensityChannels
        se forcedType & LTP:  entra em m_nonIntensityChannels
    senão:
        grupo == Intensity → mask[ch] = HTP | Intensity (6) e m_intensityChannels
        senão              → mask[ch] = LTP (1)           e m_nonIntensityChannels
    m_totalChannels = max(m_totalChannels, ch+1) (+ flag p/ o plugin)
```

Ou seja: **o grupo do canal da fixture def decide HTP vs LTP**; `Intensity → HTP|Intensity (0b110)`, todos os outros grupos → `LTP (0b001)`. Máscara **default é 0** para canais sem fixture (⇒ comportamento LTP, sem HTP check).

De onde sai o grupo (`.qxf`, `qlcchannel.cpp`):
- `<Channel Preset="...">` → `QLCChannel::setPreset` (`qlcchannel.cpp:154-462`) define **grupo, cor, control byte, nome** (só se o nome estiver vazio) e default de controle. Tabela de presets → grupo (enum `qlcchannel.h:108-184`):

| Presets | Grupo resultante |
|---|---|
| `IntensityMasterDimmer[Fine]`, `IntensityDimmer[Fine]`, `IntensityRed/Green/Blue/Cyan/Magenta/Yellow/Amber/White/UV/Indigo/Lime[Fine]`, `IntensityHue/Saturation/Lightness/Value[Fine]` | `Intensity` (default do switch) |
| `PositionPan`, `PositionPanFine`, `PositionXAxis` | `Pan` |
| `PositionTilt`, `PositionTiltFine`, `PositionYAxis` | `Tilt` |
| `SpeedPan*`, `SpeedTilt*`, `SpeedPanTilt*` | `Speed` |
| `ColorMacro`, `ColorWheel[Fine]`, `ColorRGBMixer`, `ColorCTO/CTC/CTB Mixer` | `Colour` |
| `GoboWheel[Fine]`, `GoboIndex[Fine]` | `Gobo` |
| `ShutterStrobe*`, `ShutterIris*` | `Shutter` |
| `BeamFocus*`, `BeamZoom*` | `Beam` |
| `PrismRotation*` | `Prism` |
| `NoFunction` | `Nothing` |
| `Custom` | nada (usa o `<Group>` do XML) |

  Sufixo `*Fine` ⇒ control byte `LSB` (`qlcchannel.cpp:176-178` e afins) — é o que cria o par de 16 bits.
- `loadXML` (`qlcchannel.cpp:1117-1187`) aplica, na ordem: `Name` → `Default` (`setDefaultValue`) → `Preset` (+ `addPresetCapability()`) → subtags `Capability`/`<Group Byte=..>texto</Group>`/`Colour`. **O `<Group>` explícito sobrescreve o grupo do preset** (`:1169-1174`). Sem preset e sem `Group`, o grupo fica `NoGroup` (INT_MAX) ⇒ cai no ramo `!= Intensity` ⇒ LTP.
- `defaultValue` só vem do atributo `Default` (`qlcchannel.cpp:1133-1137`; default 0).
- `Doc::applyChannelProperties` aplica, por endereço: `setChannelCapability(addr, grupo, forced?)`, `setChannelDefaultValue(addr, channel->defaultValue())`, `setChannelModifier(addr, mod)`; com **endereços sobrepostos, a fixture primária (primeira adicionada) define o canal** (`doc.cpp:641-677` `[fork]`). Endereço sem dono ⇒ default 0 e modifier NULL (`:643-648`).

`setChannelDefaultValue` (`universe.cpp:861-874`) escreve **preGM e postGM** (via `updatePostGMValue`) e cresce `used/totalChannels` — é como o default da fixture aparece na saída antes de qualquer fader.

`setChannelModifier` (`universe.cpp:876-898`) grava `m_modifiedZeroValues[ch] = mod->getValue(0)`.

### 3.2 `write()` e companhia

```cpp
bool Universe::write(int address, uchar value, bool forceLTP = false)   // universe.cpp:942-969
    if (address >= m_usedChannels) m_usedChannels = address + 1
    if (mask[address] & HTP) {
        if (forceLTP == false && value < (uchar)preGM[address]) return false;   // HTP: MENOR perde
    } else {
        blackout[address] = char(value);                                        // LTP preservado no blackout
    }
    preGM[address] = char(value)
    updatePostGMValue(address)
    return true
```

- **HTP**: comparação estrita `<` contra o **preGM**; empate passa (sobrescreve). `forceLTP = true` **pula só** a checagem (o valor ainda entra em preGM; para canal HTP o `blackoutValue` **não** é atualizado).
- **LTP**: sempre escreve; guarda o valor em `m_blackoutValues`.
- **Canal sem máscara (máscara 0)**: LTP.

```cpp
bool Universe::writeMultiple(int address, quint32 value, int channelCount)      // :971-987
    para i: se !(mask[address+i] & HTP): blackout[address+i] = byte(i do value)
            preGM[address+i] = byte(i do value); updatePostGMValue(address+i)
    // NÃO mexe em m_usedChannels (quem chama cuida)
```

Bytes são extraídos como `((uchar*)&value)[channelCount - 1 - i]` (índice 0 = MSB).

```cpp
bool Universe::writeRelative(int address, quint32 value, int channelCount)      // :989-1023
    RELATIVE_ZERO_8BIT = 0x7F ; RELATIVE_ZERO_16BIT = 0x7F00
    n == 1: newVal = short(preGM[a]) + short(value) - 0x7F ; clamp 0..255 ; preGM = blackout = newVal
    n == 2: current = (preGM[a]<<8)|preGM[a+1] ; current = clamp(current + value - 0x7F00, 0, 0xFFFF)
            desmembra em preGM[a], preGM[a+1] (e blackout idem)
    updatePostGMValue em cada canal
```
(Ex.: `0x7F` = neutro, `0x80` = +1, `0x7E` = −1. Sem checagem HTP — a escrita relativa é "soma", não "valor".)

```cpp
bool Universe::writeBlended(int address, quint32 value, int n, BlendMode blend) // :1025-1084
    if (address + n >= m_usedChannels) m_usedChannels = address + n
    currentValue = (preGM[a]<<8|...)  para n canais
    NormalBlend:       se (mask[address] & HTP) && value < currentValue: return false
    MaskBlend:         maxValue = n==1 ? 255 : (n==2 ? 65535 : 255^n)
                       se value: value = currentValue ? float(currentValue)*(value/maxValue) : 0
    AdditiveBlend:     value = fmin(float(currentValue + value), maxValue)
    SubtractiveBlend:  value = (value >= currentValue) ? 0 : currentValue - value
    writeMultiple(address, value, n)
```

- `NormalBlend` cai exatamente na regra HTP do `write` (mas **só olha o bit HTP**, ignorando `forceLTP`), e depois `writeMultiple` (sem repetir a checagem).
- **Blend modes raros (Mask/Additive/Subtractive) são usados por funções com `<BlendMode>`**; ficam fora do v1 (§7), mas a fórmula está aqui para o porte não inventar depois.
- `AdditiveBlend` com `n == 2`: `currentValue + value` pode passar de 65535 → `fmin` corta (float); `SubtractiveBlend` idem.

### 3.3 preGM / postGM e GM

```cpp
uchar Universe::preGMValue(int address) const     // :519-525 — bounds-checked, retorna 0U fora
uchar Universe::updatePostGMValue(int channel)    // :563-574
    value = preGMValue(channel)
    se (value != 0) value = applyGM(channel, value)     // ← o ZERO nunca passa pelo GM
    value = applyModifiers(channel, value)              // modifier (fora do v1); default = identidade
    value = applyPassthrough(channel, value)            // HTP merge com valores de entrada (fora do v1)
    postGM[channel] = char(value)

uchar Universe::applyGM(int channel, uchar value) // :527-539   (fórmula em §4)
```

- **Leitura preGM** é o que as funções usam (`universe->preGMValue`, `preGMValues()`).
- `slotGMValueChanged` (`:193-211`) recomputa todo o postGM quando o slider do GM muda: percorre `m_intensityChannels` e, se `channelMode == AllChannels`, também `m_nonIntensityChannels` (só o postGM — o preGM fica).
- `intensityChannels()` (`:456-465`) devolve `m_intensityChannels` com os valores preGM (usado por VC/monitor).

### 3.4 `reset()` e o zero por tick

```cpp
void Universe::reset()                        // :400-412
    preGM.fill(0); blackout.fill(0)
    postGM = passthrough ? passthroughValues : 0
    m_modifiers.fill(NULL); m_passthrough = false      // a MÁSCARA não é limpa
void Universe::reset(address, range)          // :414-427
    clamp range; preGM[a..] = 0; blackout[a..] = 0
    postGM[a..] = m_modifiedZeroValues[a..]    // = modifier->getValue(0), normalmente 0
    applyPassthroughValues(a, range)
void Universe::zeroIntensityChannels()        // :443-454 — chamado no INÍCIO de todo tick
    updateIntensityChannelsRanges()            // agrupa m_intensityChannels em ranges contíguos (:908-936)
    para cada range: reset(channel, size)
```

⇒ **Todo tick começa zerando os canais de intensidade** (preGM e postGM); os faders os reescrevem em seguida. Canais **LTP nunca são zerados** (persistem entre ticks) — é a diferença de comportamento mais visível entre HTP e LTP no harness.

### 3.5 `dumpOutput()` e o pacote de saída

```cpp
bool Universe::hasChanged()                   // :142-149
    changed = memcmp(lastPostGM, postGM, m_usedChannels) != 0
    se changed: memcpy(lastPostGM, postGM, m_usedChannels)
    return changed

void Universe::dumpOutput(const QByteArray& data, bool dataChanged)   // :722-738
    se outputPatches == 0: return
    para cada patch: se m_totalChannelsChanged: op->setPluginParameter(PLUGIN_UNIVERSECHANNELS, m_totalChannels)
                     op->dump(id, op->blackout() ? m_blackoutValues : data, dataChanged)
    m_totalChannelsChanged = false
```

- O que vai ao plugin é `postGM[0 .. usedChannels)`. **`m_usedChannels` é high-water mark** (`write`: `address+1`; `writeBlended`/`writeRelative`: `address + channelCount`; `setChannelDefaultValue`/`setChannelModifier`: `channel+1`). Ele nunca diminui sozinho.
- `blackout` é um flag **do patch de saída** (`InputOutputMap::setBlackout`, `inputoutputmap.cpp:87-113`): troca o buffer enviado por `m_blackoutValues` (HTP = 0, LTP = último valor escrito) e força `dumpOutput(..., true)` imediatamente. O engine continua calculando normalmente.
- `processFaders` (`:320-362`) emite `universeWritten(id, postGM[0..usedChannels))` quando `dataChanged` — é o gancho do WebAccess/UI, não do plugin.

### 3.6 Faders do universo

```cpp
void Universe::processFaders(uint elapsedMs)     // universe.cpp:320-362
    flushInput()
    zeroIntensityChannels()
    active = faders não-nulos; remove os com deleteRequested && !isFadingOut (removeAll)
             pula os com isEnabled() == false
    para cada fader de active (ordem da lista): fader->write(this, elapsedMs)
    dataChanged = hasChanged()
    postGM = postGMValues[0..usedChannels)
    dumpOutput(postGM, dataChanged)
    se dataChanged: emit universeWritten(id, postGM)
```

`requestFaderPriority` (`:256-282`) não é chamado por ninguém no código ⇒ fora do v1.

---

## 4. GrandMaster

Defaults (`grandmaster.cpp:32-39`): `valueMode = Reduce`, `channelMode = Intensity`, `value = 255`, `fraction = 1.0`. `setValue` (`:145-151`): `m_value = value; m_fraction = clamp(value/255, 0, 1)` e emite `valueChanged`.

```cpp
uchar Universe::applyGM(int channel, uchar value)          // universe.cpp:527-539
{
    if ((gm->channelMode() == Intensity && (mask[channel] & Intensity)) ||
        (gm->channelMode() == AllChannels))
    {
        if (gm->valueMode() == Limit)
            value = MIN(value, gm->value());                               // qlcmacros.h:73
        else
            value = char(floor(double(value) * gm->fraction() + 0.5));     // Reduce: arredonda half-up
    }
    return value;
}
```

- **`Intensity`** (default): aplica só onde a máscara tem o bit `Intensity` (4). Atenção: máscara de intensidade forçada a LTP = `1` (sem bit Intensity) ⇒ **GM não aplica** (não é canais de intensidade segundo a máscara). Intensidade forçada a HTP em canal de outro grupo = `2` (sem bit Intensity) ⇒ idem.
- **`AllChannels`**: aplica a todos os canais (inclusive não-intensity), respeitando o `if (value != 0)` de `updatePostGMValue`.
- **`Reduce`**: `floor(v × gm/255 + 0.5)` — ex. GM=128 ⇒ fator 0,50196; 200 → 100; 255 → 128.
- **`Limit`**: `min(v, gm)`.
- `sliderMode` (`Normal`/`Inverted`) **não entra no engine**: é só apresentação do slider do VC (`grandmaster.h:68-72`, usado em `vcproperties`/`vcdockarea`). O que chega ao engine é o valor 0–255 já invertido pela UI, se for o caso.
- O GM é aplicado na **escrita** (`updatePostGMValue`) e **recomputado inteiro** quando o valor muda (`slotGMValueChanged`).

---

## 5. Scene v1

### 5.1 Start

`Scene` não sobrescreve `start`: usa `Function::start` (`function.cpp:1145-1178`) → registra a fonte, guarda overrides, `timer->startFunction(this)` (fila). A fila é drenada no **fim** de `MasterTimer::timerTickFunctions` (`mastertimer.cpp:286-312`): `m_functionList.append` → `preRun` → **`write()` imediato** → `functionStarted`.

### 5.2 `write()` e o cálculo dos fades por canal (`scene.cpp:827-869`)

```
write(timer, ua):
  se (m_values vazio && m_palettes vazio): stop(master); return
  se m_fadersMap.isEmpty():                              // só na primeira write de cada run
      fadeIn = overrideFadeInSpeed() == defaultSpeed() ? fadeInSpeed() : overrideFadeInSpeed()
      para cada palette: processValue(...)               // paletas fora do v1
      para cada m_values (QMap, ordem de chave): processValue(timer, ua, fadeIn, scv)
  se !isPaused(): incrementElapsed(); se (timer->isBeat() && tempoType == Beats): incrementElapsedBeats()
```

`processValue` (`scene.cpp:723-797`):

```
fixture = doc->fixture(scv.fxi); se NULL: return
universeIndex = floor((fixture->universeAddress() + scv.channel) / 512); se >= ua.count(): return
fader = m_fadersMap[universo->id()]  (se novo: universe->requestFader() [Auto];
        adjustIntensity(getAttributeValue(Intensity)); setBlendMode(blendMode());
        setParentIntensity(getAttributeValue(ParentIntensity)); setHandleSecondary(true);
        setName(nome); setParentFunctionID(id))

updateChannel(doc, universe, scv.fxi, scv.channel, lambda(fc):
    chIndex = fc.channelIndex(scv.channel)
    se blendScene && blendScene->checkValue(scv):   // "blend function" (fora do v1)
        fc.addFlag(CrossFade); fc.setCurrent(blendScene->value(...), chIndex)
    senão:                                          // [fork]
        fc.addFlag(CrossFade); fc.setCurrent(universe->preGMValue((fixture->universeAddress()+scv.channel) % 512), chIndex)
    fc.setStart(fc.current(chIndex), chIndex)
    fc.setTarget(scv.value, chIndex)
    se !fc.canFade():      fc.setFadeTime(0)
    senão se tempoType == Beats:
        fadeInTime = beatsToTime(fadeIn, timer->beatTimeDuration()); beatOffset = timer->nextBeatTimeOffset()
        fc.setFadeTime(fadeInTime - beatOffset > 0 ? fadeInTime - beatOffset : fadeInTime)
    senão:                 fc.setFadeTime(fadeIn)
```

- O **fade por canal é o mesmo** para todos os canais da cena nesta fatia: `fadeIn` (ms). Não há fade por categoria/capability *no Scene* — o "fade por categoria" do inventário vem do `ExcludeFade` da fixture (`canFade() == false ⇒ fadeTime = 0`) e do HTP/LTP por grupo (que decide o que acontece quando dois escritores disputam o canal, §3.2). `CrossFade`/`preGMValue` é o delta do fork e está descrito em §1.4/§2.2.
- `beatsToTime(beats, beatDuration) = (float)beats/1000 × beatDuration` (`function.cpp:567-573`); `nextBeatTimeOffset` (`mastertimer.cpp:406-422`, limiar `LATE_TO_BEAT_THRESHOLD = 25`%).
- `overrideFadeInSpeed()` `[fork]` (`function.cpp:682-687`):

```cpp
uint Function::overrideFadeInSpeed() const {
    if (m_flashing == false && doc() != NULL && doc()->globalTransitionTime() > 0)
        return doc()->globalTransitionTime();
    return m_overrideFadeInSpeed;
}
```

  Ou seja: com transição global ativa, `fadeIn` da cena **vira** `globalTransitionTime` (o ternário em `write` não pega o ramo `defaultSpeed()` porque o valor ≠ `defaultSpeed()`). Flash ignora (`m_flashing == true`).

- **Transição global** (`Doc`, `[fork]`): `m_globalTransitionTime` (ms) em `doc.cpp:239-247`, zerado em `clearContents` (`:195`), alimentado **só** pelo slider do VC em modo `GlobalTransition`: `msTime = value * 5000 / 255` (`vcslider.cpp:1422-1429`), com reset a 0 ao sair do modo (`vcslider.cpp:492-493`). Não vai para o XML (estado de runtime) — reabrir projeto ⇒ 0. Só afeta o **próximo** start/stop de cada função (o valor é lido no início do run e no fim). Para o harness: como o único caminho é o widget, o cenário tem de **dirigir o slider** (o drive por WebSocket entrega `<widgetID>|<valor>`, que cai em `VCSlider::setSliderValue(value, scale=false, external=true)` → `vcslider.cpp:1375-1429`; o mesmo vale para o slider do GM: `GM_VALUE|v`).

### 5.3 Fim: `handleFadersEnd` / `postRun` (`scene.cpp:799-825`, `:871-876`) `[fork]`

```cpp
void Scene::handleFadersEnd(MasterTimer *timer)
{
    uint fadeout = overrideFadeOutSpeed() == defaultSpeed() ? fadeOutSpeed() : overrideFadeOutSpeed();
    if (fadeout == 0)
        fadeout = MasterTimer::tick();                 // ← [fork] 20 ms (era dismissAllFaders())
    if (tempoType() == Beats)
        fadeout = beatsToTime(fadeout, timer->beatTimeDuration());
    foreach (fader em m_fadersMap) fader->setFadeOut(true, fadeout);
    m_fadersMap.clear();
    setBlendFunctionID(Function::invalidId());          // reseta CrossFade se a cena é blend de outra
}

void Scene::postRun(timer, ua) { handleFadersEnd(timer); Function::postRun(timer, ua); }
```

- `handleFadersEnd` também é chamado por `Scene::writeDMX` no caminho de **unflash** (`scene.cpp:714`): soltar o flash de uma cena com `fadeOut == 0` também faz um fade-out de 20 ms, não um corte.
- `Function::postRun` (`function.cpp:1052-1072`): `resetElapsed()`, `resetAttributes()` (se `!m_preserveAttributes`), `m_paused = false`, `m_running = false`, emite `stopped`.
- `Scene::postRun` é chamado pelo MasterTimer quando `function->stopped() == true` (via `Function::stop` → `m_stop = true`, `function.cpp:1188-1210`); o fader **não** é destruído ali — o `Universe` o remove depois (§2.1).

**Detalhe de temporização do fade-out de 20 ms**: o `elapsedMs` de cada tick do universo é ≥ 1 e, num harness de 20 ms, é 20 ⇒ o canal chega a 0 **no primeiro tick do universo após o stop** (mesmo resultado final do upstream, mas passando pelo caminho de fade — e com `SetTarget` para canais LTP, que devolve o canal ao valor corrente do universo em vez de zerá-lo). Com ticks curtos (elapsedMs < 20), o fade-out se espalha por vários ticks.

⚠ Efeito colateral do fork, fácil de esquecer no harness: o `if (fadeout == 0) fadeout = MasterTimer::tick();` entrou **antes** do `if (tempoType() == Beats)`, então uma cena com `tempoType = Beats` e `fadeOut = 0` agora faz `fadeout = beatsToTime(20, beatDuration)` — ex.: 10 ms a 120 BPM (`function.cpp:567-573`) — em vez de destruir o fader. O vetor V7 assume `TempoType` original; com Beats o tempo efetivo muda.

`Scene::writeDMX` (flash) (`scene.cpp:672-717`): se `flashing()` e os faders ainda não existem, cria um fader com prioridade `Universe::Flashing` (ou `Auto` se `m_flashOverrides == false`) e adiciona os canais com flags `Flashing` (+ `ForceLTP` se `m_flashForceLTP`), `setTarget(valor)`; no caso normal (não-flash), chama `handleFadersEnd` e se desregistra como DMXSource.

---

## 6. Ordem intra-tick (o contrato do harness)

### 6.1 MasterTimer (thread própria)

`MasterTimerPrivate::run` (`mastertimer-unix.cpp:83-214`):

```
nsTickTime = 1e9 / frequency           // 20 ms com 50 Hz
finish = agora(CLOCK_MONOTONIC)        // macOS: mach SYSTEM_CLOCK
loop:
    finish += nsTickTime
    agora = ler relógio
    se (finish <= agora) { timerTick(); finish = agora; continue }   // "running late": roda já e RE-BASEIA
    nanosleep(finish - agora) (repete enquanto EINTR e >100 ns)
    timerTick()
```

`s_frequency = 50`, `s_tick = uint(1000.0/50.0) = 20` (`mastertimer.cpp:44-45`, `:73-78`; sobrescrevível por `QSettings "mastertimer/frequency"` — **não** definido na máquina do Eric).

`MasterTimer::timerTick` (`mastertimer.cpp:110-161`):

```
1. beats: Internal → se decorrido >= m_beatTimeDuration: m_beatRequested = true, re-baseia m_beatTimer
          com offset (m_lastBeatOffset = elapsedTime - m_beatTimeDuration), emit beat()
2. universes = inputOutputMap()->claimUniverses()        // LOCK global (m_universeMutex)
3. timerTickFunctions(universes)
4. timerTickDMXSources(universes)
5. inputOutputMap()->releaseUniverses()
6. m_beatRequested = false
7. emit tickReady()                                      // queued p/ cada Universe::tick (inputoutputmap.cpp:160/167)
```

`timerTickFunctions` (`mastertimer.cpp:227-316`):

```
enquanto stoppedAFunction:
    para i em m_functionList (ordem de inserção):
        se (!stopped && !m_stopAllFunctions): se firstIteration: function->write(timer, universes)
        senão: function->postRun(timer, universes); marca i p/ remoção; emit functionStopped
    remove os marcados (de trás p/ frente); firstIteration = false
fila de start (m_startQueue) — ao final: para cada f: se já está na lista → postRun; senão append
    f->preRun(); f->write(this, universes); emit functionStarted
```

⇒ **`write()` de cada função roda no máximo uma vez por tick** (mesmo que outra função a pare no meio do laço); funções paradas recebem `postRun` no mesmo tick; funções iniciadas neste tick já rodam `write()` uma vez.

`timerTickDMXSources` (`mastertimer.cpp:339-355`): percorre `m_dmxSourceList` na ordem de registro → `source->writeDMX(this, universes)`. Fontes: widgets de VC (`vcslider`, `vcxypad`, `simpledeskengine`, …) e a Scene **flashing** (registrada em `Scene::flash`, `scene.cpp:660`). `DMXSource` = interface de 1 método + flag `m_changed` (`dmxsource.h:47`).

### 6.2 Universos (thread por universo)

`Universe::tick()` (`universe.cpp:313-318`) é chamado via **`Qt::QueuedConnection`** a partir de `tickReady` (`inputoutputmap.cpp:160/167`) — no objeto `Universe` (afinidade = thread que o criou) com **no máximo 1 tick pendente** (`if (m_semaphore.available() == 0) release(1)`), e o trabalho de verdade roda na thread do universo (`Universe::run`, `:364-394`):

```
m_running = true; timeout = MasterTimer::tick() * 2 = 40 ms; elapsedTimer.start()
loop:
    se !tryAcquire(1, timeout): continue                   // sem tick → não processa
    elapsedNs = elapsedTimer.nsecsElapsed(); elapsedTimer.restart()
    elapsedMs = uint((elapsedNs + 500000) / 1000000)       // ms, ARREDONDADO half-up
    se elapsedMs == 0: elapsedMs = 1                       // piso de 1 ms
    processFaders(elapsedMs)                               // §3.6
```

**Este `elapsedMs` (tick-a-tick, medido entre aquisições, arredondado, mínimo 1) é o tempo que entra em `FadeChannel::nextStep`** — não o período nominal do MasterTimer. É o contrato que o harness precisa replicar: no Rust, `frame_dt_ms` do tick do universo = `max(1, round_half_up(ns_decorrido / 1e6))`; com replay da linha do tempo do oráculo, usar o delta real entre as linhas; num driver virtual determinístico, 20 ms.

⚠ **O relógio é por universo** (`elapsedTimer` é membro de cada `Universe`, e cada universo tem a sua thread): dois universos podem medir `elapsedMs` diferentes no mesmo frame (tipicamente 19/20/21 ms por escalonamento). Os fades são por universo, então o DMX de dois universos pode avançar de forma ligeiramente diferente no mesmo frame. Com 1 universo patcheado (o caso do corpus) não há ambiguidade; com 2+ o engine Rust single-thread não tem como reproduzir skew — ver a pergunta no fim do arquivo.

Resumo do pipeline por frame:

```
[thread MasterTimer]  beats → write() das funções → writeDMX() dos DMXSources → tickReady
[thread Universo u]   tick() (só sinaliza) → elapsedMs → flushInput → zeroIntensityChannels
                      → faders por prioridade (write/universe->write*) → hasChanged
                      → dumpOutput(postGM[0..usedChannels), dataChanged) → universeWritten
[plugin/patch de saída] recebe (id, buffer (pós-GM ou blackout), dataChanged)
```

---

## 7. Fora do v1 (não portar agora — mas não inventar depois)

| Item | Onde | Por que fora |
|---|---|---|
| Channel modifiers | `universe.cpp:541-547, 876-898`; `applyModifiers` em `updatePostGMValue` | nenhum `.qxf`/`.qxw` do corpus usa; `m_modifiedZeroValues` só importa com modifier |
| Passthrough de universo | `universe.cpp:151-176, 429-441, 549-561, 748-767` | sem entrada de I/O no v1 (ADR/plano: só Art-Net out) |
| Monitor (`preWriteData`) | `genericfader.cpp:227-228` | F1+/monitor básico é outra fatia |
| Feedback patch / RDM | `universe.cpp:664-720` | fora do escopo do ADR-0001 |
| Blend modes `Mask/Additive/Subtractive` | `universe.cpp:1044-1074` | só funções com `<BlendMode>`; v1 = Normal |
| Escrita relativa (`Relative`) e 16 bits / `handleSecondary` | `fadechannel.cpp:211-223`; `genericfader.cpp:162-223`; `universe.cpp:989-1023` | nenhum canal 16 bits no corpus (`Generic-MiniLED.qxf` é 6×8 bits); `Relative` vem de EFX/paletas |
| Flash de cena pela VC (`Flashing`, `ForceLTP`, prioridades) | `scene.cpp:650-717` | é caminho de operação da VC (F1); a fórmula fica registrada §5.3 |
| Blackout (flag do patch de saída) | `inputoutputmap.cpp:87-113` + `universe.cpp:722-738` | **dentro do v1** pelo ticket (é só a troca do buffer); barato portar junto (§3.5) |
| SimpleDesk/CueStack, Chaser/Sequence/EFX/Script/Show/Collection, Audio/Video | outros arquivos | funções opacas no v1 |
| `requestFaderPriority` | `universe.cpp:256-282` | sem chamadores |
| RGBMatrix `SpeedMultiplier`/fase contínua/flash | `rgbmatrix.cpp` | feature própria; o padrão de postRun é o mesmo de §5.3 (`rgbmatrix.cpp:870-902`) |

---

## 8. Vetores de teste

Todos calculados **passo a passo** com a lógica do C++ e conferidos por réplica compilada (`double`). Convenção: `elapsedMs = 20` por tick de universo (harness a 50 Hz), salvo indicação. Fórmula-mãe: `current = start ± trunc(d × elapsed/fadeTime)` (`fadechannel.cpp:383-406`), `trunc` = para zero.

### V1 — rampa subindo 0 → 255, `fadeTime = 1000` ms (fonte: `fadechannel.cpp:396-405`)

| tick | elapsed | conta (double) | current (trunc) |
|---|---|---|---|
| 1 | 20 | 255 × 20/1000 = 5,1 | **5** |
| 10 | 200 | 255 × 0,2 = 51,0 | **51** |
| 25 | 500 | 255 × 0,5 = 127,5 | **127** (⚠ não arredonda) |
| 49 | 980 | 255 × 0,98 = 249,9 | **249** |
| 50 | 1000 | `elapsed >= fadeTime` | **255**, `ready = true` |
| 51 | 1020 | `ready` | **255** |

Variação do mesmo vetor: com intensidade do fader `0.5` (ex.: submaster da cena), `value = floor(current × 0,5 + 0,5)` (`fadechannel.cpp:335-338`): tick 10 → `floor(26,0) = 26`; tick 25 → `floor(64,0) = 64`; tick 50 → `128`.

### V2 — rampa descendo 200 → 0, `fadeTime = 400` (fonte: `fadechannel.cpp:398-401`, `rampUp = false`)

| tick | elapsed | conta | current |
|---|---|---|---|
| 1 | 20 | 200 − trunc(200 × 0,05) = 200 − 10 | **190** |
| 5 | 100 | 200 − trunc(50) | **150** |
| 10 | 200 | 200 − trunc(100) | **100** |
| 19 | 380 | 200 − trunc(190) | **10** |
| 20 | 400 | `elapsed >= fadeTime` | **0**, `ready = true` |

### V3 — `fadeTime == 0`: salto para o alvo no primeiro `nextStep` (fonte: `fadechannel.cpp:385-391`)

`calculateCurrent(0, 0)`: `elapsedTime >= fadeTime` (0 ≥ 0) ⇒ `current = target`, `ready = true`. No fader, `nextStep` é chamado a cada `write` com `elapsedMs ≥ 1` (`genericfader.cpp:259-260`) ⇒ **um tick** para chegar ao alvo, em qualquer direção. Com o fader pausado (`isPaused()`), `nextStep` não roda e o `current` permanece o último calculado (o cálculo só para de evoluir; não há "morph" nenhum).

### V4 — HTP vs LTP com dois escritores no mesmo tick (fonte: `universe.cpp:942-969`; ordem dos faders: `universe.cpp:217-243, 353-354`)

Canal `I` = intensidade (máscara `HTP|Intensity`), canal `S` = shutter (máscara `LTP`); preGM inicial 0.

1. Fader A (prioridade `Auto`) escreve `I = 200`, `S = 200` → preGM `[200, 200]`, blackout `[·, 200]`.
2. Fader B (prioridade `Flashing`, processado **depois**) escreve `I = 100`, `S = 100`:
   - `I`: `mask & HTP` e `100 < 200` ⇒ `write` retorna **false** ⇒ preGM continua **200**.
   - `S`: sem HTP ⇒ preGM = **100**, blackout = 100.
3. Se B escrevesse com `forceLTP = true` (canal `Flashing` + flag `ForceLTP`, `genericfader.cpp:291-297`): `I` também viraria **100** (e o blackout de `I` continuaria no valor antigo, porque o ramo da checagem HTP é pulado).
4. Empate: B escrevendo `I = 200` (igual) ⇒ passa e reescreve (a comparação é `<` estrito).

### V5 — GM `Reduce` (fonte: `universe.cpp:527-539`, `grandmaster.cpp:145-151`)

`gm.value = 128` ⇒ `fraction = 128/255 = 0,50196078...`; canal `I` (máscara com bit Intensity), modo `Intensity`:

| preGM | conta | postGM |
|---|---|---|
| 200 | `floor(200 × 0,50196... + 0,5) = floor(100,892)` | **100** |
| 255 | `floor(128,0 + 0,5) = floor(128,5)` | **128** |
| 0 | `value != 0` é falso ⇒ GM **não** aplica | **0** |

`gm.value = 128`, modo `Limit`: `min(200, 128)` = **128**. `gm.value = 255` (`fraction = 1.0`): `floor(200 + 0,5)` = **200** (identidade). Modo `AllChannels` aplica o mesmo a um canal sem bit Intensity (ex.: shutter 100 → 50); modo `Intensity` deixa o shutter **intocado** (100 → 100).

### V6 — `CrossFade` + `fadeTime == 0` no fork: "morph" por intensidade (fonte: `scene.cpp:765-770` `[fork]` + `genericfader.cpp:267-274` `[fork]`)

Scene com `fadeInSpeed = 0` (caminho comum), universo com preGM atual `100` no endereço, valor da cena `200`: `start = 100`, `target = 200`, `CrossFade` ativo, `fadeTime = 0`. No write: `nextStep` põe `current = 200` (ramo 1), e o ramo CrossFade recalcula:

| intensidade do fader | conta | value |
|---|---|---|
| 1,0 | 100 + trunc(100 × 1,0) | **200** (igual ao upstream) |
| 0,5 | 100 + trunc(50,0) = 150; ×1,0 | **150** (no caminho comum de Intensity seria `floor(200×0,5+0,5) = ` **100**) |
| 0,25 | 100 + trunc(25,0) = 125 | **125** |

Com `parentIntensity = 0.5` a última multiplicação trunca de novo: `trunc(150 × 0,5) = 75`. É a diferença exata que o harness vai ver ao arrastar o submaster mestre de uma cena com fade 0.

### V7 — fim de cena com `fadeOut == 0` no fork: fade-out de 1 tick (fonte: `scene.cpp:806-818` `[fork]` + `genericfader.cpp:373-400` `[fork]`)

Canal de intensidade com `current = 200` no momento do stop. `handleFadersEnd`: `fadeout = MasterTimer::tick()` = **20**; `setFadeOut(true, 20)` ⇒ `start = 200`, `target = 0`, `elapsed = 0`, `ready = false`, `fadeTime = 20` (canal pode fade).

| elapsedMs do tick do universo | conta | current |
|---|---|---|
| 20 | `elapsed >= fadeTime` | **0**, `ready` ⇒ removido do fader em `[F]` |
| 5 | 200 − trunc(200 × 0,25) = 150 | **150** |
| 5+5 | 200 − trunc(100) | **100** |
| 5+5+5 | 200 − trunc(150) | **50** |
| 5+5+5+5 | `elapsed >= fadeTime` | **0** |

(Upstream destruía o fader na hora: o zero aparecia no tick seguinte por `zeroIntensityChannels`, sem passar pelo fade — daí a diferença visível só em ticks curtos e nos canais LTP, que no fork recebem `SetTarget` e voltam ao valor do universo em vez de irem a 0.)

Um canal **não** fadeable (`ExcludeFade`) recebe `fadeTime = 0` (`:394`) ⇒ `current = target = 0` no primeiro tick (e se fosse LTP, `[A]` trocaria o alvo pelo preGM do universo).

### V8 — zero por tick, persistência LTP e escrita relativa (fontes: `universe.cpp:443-454`, `:414-427`, `:989-1005`)

Universo com canal `I` (HTP|Intensity) e `S` (LTP), preGM `[180, 200]` ao fim de um tick sem nenhum fader:

1. `zeroIntensityChannels` percorre os ranges de intensidade e chama `reset(a, n)`: preGM `[0, 200]`, postGM `[0, 200]` (`S` persiste).
2. Nenhum fader escreve `I` ⇒ a saída do frame tem `I = 0`.
3. `writeRelative(a, 0x80, 1)` num canal LTP com preGM 100: `newVal = 100 + (128 − 127) = 101`; com `0x7E`: `99`; clamp em 0/255 nas bordas. (Escrita relativa está fora do v1 — fica como fórmula de referência.)
4. `hasChanged()` compara com o pós-GM do tick anterior ⇒ sem faders e sem mudanças, `dataChanged = false` (o Art-Net "on change" não emite; o refresh de 2 s é política do plugin).

---

## 9. Checklist de fidelidade para o porte Rust

1. Aritmética **inteira/truncada** em todo o caminho do fade; nada de `round()` nem de f32. `elapsed`/`fadeTime`/`start/target/current` são u32 (16 bits quando o fader trata o par MSB/LSB).
2. `fadeTime == 0` ⇒ alvo imediato **no primeiro nextStep**; `m_ready` trava no alvo; `setFadeOut` reinicia `elapsed/ready` e reescreve `fadeTime`.
3. HTP: comparação `<` no **preGM**, empate sobrescreve; `forceLTP` só pula essa checagem. LTP: sempre escreve e alimenta o buffer de blackout.
4. Intensidade zerada **no começo** de cada tick do universo, depois os faders na ordem `(prioridade crescente, FIFO)`.
5. GM aplicado na escrita do postGM, com o guard `value != 0`; `Reduce = floor(v×gm/255 + 0,5)`, `Limit = min`; `Intensity` filtra pela máscara, `AllChannels` não.
6. `elapsedMs` por universo = `max(1, round_half_up(ns/1e6))`, por tick do universo (não o período do MasterTimer).
7. O que sai para o plugin é `postGM[0..usedChannels)`; `dataChanged` = `memcmp` com o último pós-GM (com atualização do cache).
8. Deltas do fork obrigatórios: `setFadeOut` sem early-return + `removeFlag(Override)`; Scene com `CrossFade` + `preGMValue` no start; `fadeout = 20 ms` no fim de cena com `fadeOut == 0`; `globalTransitionTime` substituindo fadeIn/fadeOut (exceto em flash); `setValue` ao vivo com `fadeTime = 1`.
9. Endereços sobrepostos: a fixture **primária** (primeira adicionada) define máscara/default/modifier do endereço (`doc.cpp:623-681`).

---

## Fontes

Fork `qlcplus-LEGACY` @ `93dbe6f7c` (somente leitura):

- `engine/src/fadechannel.h:43-57,116-128,204-211`; `fadechannel.cpp:29-79,132-197,211-264,270-338,375-406`
- `engine/src/genericfader.h:86-89,107,122,128-134,178-192`; `genericfader.cpp:26-40,91-160,162-223,225-324,373-422`
- `engine/src/universe.h:49,92-98,332-338,400-444,507-512,534-571`; `universe.cpp:48-77,142-149,193-211,217-282,313-394,400-465,519-575,722-738,799-898,908-936,942-1084`
- `engine/src/grandmaster.h:50-72`; `grandmaster.cpp:32-39,45-103,145-161`
- `engine/src/scene.h:95-303`; `scene.cpp:116-171,650-717,723-797,799-825,827-876`
- `engine/src/function.cpp:551-573,623-709,847-855,1003-1086,1119-1126,1145-1210`; `function.h:129-132,652-667,714-741,789-793`
- `engine/src/mastertimer.h:71-75,139-174,227-246`; `mastertimer.cpp:44-45,110-161,177-316,322-355,361-434`; `mastertimer-unix.cpp:83-214`
- `engine/src/dmxsource.h:36-55`; `engine/src/inputoutputmap.cpp:87-113,135-210,295-321`
- `engine/src/fixture.cpp:133-209,501-559`; `engine/src/qlcfixturemode.cpp:249-252`
- `engine/src/qlcchannel.h:108-220`; `qlcchannel.cpp:154-462,467-543,683-695,841-852,1078-1187`
- `engine/src/doc.cpp:239-247` (`globalTransitionTime`), `623-681` (`applyChannelProperties`); `engine/src/doc.h:123,365,516`
- `ui/src/virtualconsole/vcslider.cpp:466-478,492-493,1422-1429`, `vcproperties.cpp:167-172,274`
- `plugins/interfaces/qlcmacros.h:48,61,73`
- Qt 6.11.1 `qtypes.h:203-207` (`qreal = double`); `build/CMakeCache.txt` (`Qt6_DIR`); `~/Library/Preferences/org.qlcplus.Q Light Controller Plus.plist` (sem `mastertimer/frequency`)

Diffs/commits: `git diff f442b9882..HEAD -- engine/src/{fadechannel,genericfader,scene,function,doc,universe,mastertimer,inputoutputmap,grandmaster}.cpp` (vazio para fadechannel/universe/mastertimer/inputoutputmap/grandmaster); `git show 688cd1794` ("fix: unexpected behavior while fadeout == 0 on scenes and rgbmatrix"), `46e420f6e` (transição global), `e57bce12e` (LTP no flash), `74720a939` (fadeout no RGBMatrix).

Contexto do projeto: `GLOSSARY.md`, `docs/adr/0002`, `docs/adr/0004`, `.scratch/web-version/research/05-arquitetura-engine-rust.md` §3/§5/§6, `.scratch/web-version/research/03-corpus-qxw.md` §2.2/§3, `.scratch/construcao/issues/04-funcoes-e-universos.md`.

---

## Pergunta para o Eric

**Skew de `elapsedMs` entre universos.** No C++ cada universo mede o próprio intervalo de tick na própria thread (§6.2 ⚠): com 2+ universos patcheados, os fades de universos diferentes podem avançar valores diferentes no mesmo frame (19/20/21 ms). O engine Rust é single-thread e recebe **um** `frame_dt_ms` por frame — a semântica "cada universo mede o seu" é irreproduzível de forma determinística.

- (a) Aceitar **um `frame_dt_ms` por frame para todos os universos** (divergência deliberada, na direção "determinismo"; invisível hoje, porque só o universo 1 está patcheado no corpus e o oráculo mede 20 ms quase sempre), **ou**
- (b) o harness captura o `elapsedMs` **por universo** na linha do tempo do oráculo e o replay o entrega por universo (fiel, mas acopla o harness ao threading do C++)?

Recomendação: **(a)**, com o caveat registrado no ADR-0004 e um cenário de 2 universos no soak para medir o tamanho real do skew. Só o Eric pode fechar a divergência (política do ADR-0004: divergência deliberada exige aviso).
