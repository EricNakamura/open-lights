# Oráculo de conformidade executável — o fork C++ como referência tick a tick

Ticket: `.scratch/web-version/issues/02-oraculo-de-conformidade.md`
Fonte de verdade: fork `/Users/ericbafa/www/qlcplus-LEGACY` (rev `93dbe6f7c`, 28 commits sobre o upstream `f442b9882` + alterações locais não commitadas em `ui/src`), lido em modo somente-leitura; binário testado: `build/main/qlcplus` (Qt 6.11.1 Homebrew, Ninja, Debug).
Método: leitura do código do fork (MasterTimer, Universe, GenericFader, InputOutputMap, plugins Art-Net/loopback/dummy, WebAccess, `main/`, `ui/src/app.cpp`) + **PoC executada nesta máquina em 15/nov/2026** com captura de Art-Net real; artefatos em `.scratch/web-version/research/02-poc/`.

---

## Gist

1. **Veredito: viável, e já provado localmente sem tocar no código do fork.** Headless = `QT_QPA_PLATFORM=offscreen` + `-n -m` (correção de recon: `-w` **não** é headless, é o servidor WebAccess — `main/main.cpp:255-270`). Carga de `.qxw` com `-o`, operação com `-p`.
2. **A captura por frame sai de graça pelo próprio protocolo.** Com `transmitMode=Full` no patch Art-Net, o plugin emite **um pacote ArtDmx por frame de universo** (`artnetcontroller.cpp:335-383`) e o campo `Sequence` é um contador por universo (`artnetpacketizer.cpp:138-159`) — ou seja, o índice de frame vem no fio, e gap de sequência denuncia frame perdido. Apontando `outputIP=127.0.0.1`, um listener UDP local (`SO_REUSEADDR|SO_REUSEPORT`) coexiste com o socket do plugin e grava tudo: **nenhum patch no fork, nenhum plugin novo**.
3. **O engine tem dois relógios, e isso decide o contrato de diff.** Funções avançam por **contagem de ticks** (`Function::incrementElapsed()` → `+MasterTimer::tick()`; `function.cpp:1113-1123`, chamado de `scene.cpp:865`, `chaser.cpp:677`, `rgbmatrix.cpp:807`, `script.cpp:365`…), mas fades avançam por **tempo real decorrido** entre frames de universo (`Universe::run` mede `nsecsElapsed()` e passa `elapsedMs` para `GenericFader::write`/`FadeChannel::nextStep`; `universe.cpp:364-394`, `genericfader.cpp:225-262`, `fadechannel.cpp:375-405`).
4. **Consequência medida:** estado estacionário (platôs) é **byte-idêntico entre execuções** (3 execuções, 244 frames alinhados, zero diferença); durante rampas as duas execuções divergem em **1–4 LSB** (jitter de tempo real), sem crescimento — 70,7% dos frames idênticos, média 0,41 LSB, máximo 4 LSB num fade de 1 s.
5. **O relógio do harness é o índice de frame de universo, nunca o tick do MasterTimer.** Os dois não coincidem: `tickReady()` chega ao `Universe` por `Qt::QueuedConnection` e `Universe::tick()` **coalesce** (só libera o semáforo se ele está vazio; `universe.cpp:313-318`), então em atraso um tick não gera frame. Medido: 1 frame perdido em 259, e um atraso de 83 ms num run.
6. **Drive headless sem patch, dois caminhos:** (a) **autostart** — `<Engine Autostart="N">` dispara a função N ao entrar em Operate (`doc.cpp:345-375`, `1380-1382`), então o cenário pode ser 100% passivo; (b) **WebSocket `/qlcplusWS`** do WebAccess (`-w -wp <porta>`, `webaccessbase.cpp:373`): `QLC+API|setFunctionStatus|id|0|1`, `CH|endereçoAbsoluto|valor`, `GM_VALUE|v`, `<widgetID>|<valor>` (botão/slider/cue list), e `QLC+API|getChannelsValues|uni|ini|n` para ler os valores **pré-GM** de cada canal como contraprova (`webaccess.cpp:118-570`; `simpledesk.cpp:388-402` — devolve o valor escrito pelas funções/VC, antes de grand master/blackout, e o valor do próprio Simple Desk quando o canal está sobrescrito).
7. **A latência do drive é de 2–4 frames** (≈40–90 ms, medido), não é exata por tick. O desenho do harness assume o **oráculo C++ como relógio de referência**: o harness observa em que frame o efeito de um evento aparece e reaplica o mesmo evento no mesmo índice no engine Rust.
8. **Windows/CI não mudam o desenho, mudam a receita:** caminhos "noroot" (`<appdir>/Fixtures`, `<appdir>/PlugIns` no Windows; `Resources/Fixtures` no macOS) → rodar a árvore instalada; timer Win32 (`mastertimer-win32.cpp:67-106`) usa `timeBeginPeriod`+`CreateTimerQueueTimer` no período fixo, **sem** recalibração de "running late" → jitter diferente, medir, não assumir; reuse UDP no Windows tem semântica de socket mais específico; build = Qt6 + **LuaJIT (obrigatório)** + fftw3 + ccache.
9. **Patch no fork só se for preciso captura por *tick do MasterTimer*** (não por frame de universo) — o que a paridade DMX **não exige**. Deixo o desenho do plugin de captura na §6, não implementado (conforme o ticket).

---

## 1. Veredito

**Sim, o fork serve de oráculo de conformidade — hoje, headless, determinístico o suficiente para "DMX idêntico tick a tick" se "tick" for lido como "frame de universo", com uma política explícita de tolerância nas rampas.**

O que é executável sem nenhum patch:

| Necessidade | Caminho | Status |
|---|---|---|
| Rodar sem GUI | `QT_QPA_PLATFORM=offscreen ./qlcplus -n -m -o cenário.qxw -p` | provado |
| Carregar o cenário | `-o` + autostart (`<Engine Autostart>`) | provado |
| Dirigir eventos (interativo) | WebSocket `ws://127.0.0.1:9999/qlcplusWS` (com `-w -wp 9999`) | provado |
| Capturar DMX por frame | Art-Net unicast → listener UDP em `127.0.0.1:6454` (`outputIP=127.0.0.1`, `transmitMode=Full`) | provado |
| Ler o DMX sob demanda | `QLC+API\|getChannelsValues` (pré-GM, por canal) | provado (contraprova) |
| Índice de frame | campo `Sequence` do ArtDmx (por universo) | provado |

O que **não** é executável sem patch e provavelmente nunca será preciso: captura amarrada ao contador de ticks do `MasterTimer` e captura de dados que não chegam a um universo de saída (ex.: feedback de MIDI/OSC).

---

## 2. Prova de conceito local (evidência)

Artefatos: `.scratch/web-version/research/02-poc/` — `capture.py` (listener ArtDmx → CSV), `drive_ws.py` (cliente WebSocket mínimo, só stdlib), `diff_runs.py` (diff por frame), `oracle-static.qxw`, `oracle-fade.qxw`, `oracle-driven.qxw` e os CSV/logs das execuções.

### 2.1 Cenário estático (autostart de uma Scene, 1 fixture PAR56, 5 canais)

```
python3 capture.py --seconds 12 --out static1.csv &          # listener em 127.0.0.1:6454
QT_QPA_PLATFORM=offscreen build/main/qlcplus -n -m -o "$PWD/oracle-static.qxw" -p
```

| Run | frames | taxa sustentada | Δ p50 | Δ p95 | Δ máx | gaps de `Sequence` |
|---|---|---|---|---|---|---|
| static1 | 259 | 49,10 Hz | 19,84 ms | 25,45 ms | 83,39 ms | 1 frame perdido |
| static2 | 246 | 49,97 Hz | 20,00 ms | 23,83 ms | 26,31 ms | 0 |
| static3 | 295 | 50,00 Hz | 19,88 ms | 24,00 ms | 26,57 ms | 1 frame perdido |

Payload dos 512 canais: `00 ff 80 40 00 …` — exatamente os valores da Scene (`R=255,G=128,B=64`) — mais um único frame zerado no começo (flush inicial do plugin). **As 3 execuções, alinhadas no primeiro frame, são byte-idênticas (244 frames, zero diferença).**

Nas 6 execuções capturadas (≈250–400 frames cada) 5 tiveram **exatamente 1 frame perdido** (gap de `Sequence` = 2, ≈0,3% dos frames) e uma teve zero. É o custo de medir por rede: o harness tem de detectar isso (o gap é visível) e não confundir com divergência de engine.

**Verificação com o binário recém-construído** (logo após um build incremental completo nesta sessão): 50,02 Hz, Δp50 19,7 ms, e os 69 frames do platô **byte-idênticos** ao run static1 feito com o binário de 27/out — o oráculo reproduz a saída do mesmo fonte.

### 2.2 Cenário com fade (Chaser em loop: fade-in 1 s → hold 0,5 s → fade-out 0,5 s → fade-in 0,5 s → hold 1 s → fade-out 1 s), 2 execuções

| Run | frames | taxa | Δ p50 | Δ máx | frames perdidos |
|---|---|---|---|---|---|
| fade1 | 299 | 50,22 Hz | 19,96 ms | 35,14 ms | 1 |
| fade2 | 344 | 50,04 Hz | 19,83 ms | 25,27 ms | 1 |

Alinhando pela primeira diferença não-zero (marcador grosseiro de início da função): 297 pares comparados, **210 idênticos (70,7%)**, `mean |ΔR| = 0,41 LSB`, **máximo 4 LSB**, histograma `{0:210, 1:62, 2:17, 3:6, 4:2}` — todas as diferenças caem nas rampas; platôs são sempre idênticos. Sem alinhamento (lag 0) a média sobe para 3,46 LSB, porque as duas execuções estão defasadas por ~1 frame de progresso de fade.

### 2.3 Cenário dirigido por WebSocket (`oracle-driven.qxw`, `-w -wp 9999`)

403 frames capturados; 4 eventos aplicados pelo driver e o efeito observado na captura:

| Evento (WS) | frame do efeito | payload após o evento |
|---|---|---|
| `QLC+API\|setFunctionStatus\|0\|1` (inicia Scene) | 168 | `00 ff 80 40 00 …` |
| `QLC+API\|setFunctionStatus\|0\|0` (para Scene) | 269 | zeros |
| `CH\|1\|77` (Simple Desk, canal absoluto 0) | 320 | `4d 00 …` (77 = 0x4d) |
| `CH\|1\|0` | 370 | zeros |

Latência comando→frame ≈ 2–4 frames, com clock de driver e captura independentes: o harness **não** deve tratar o comando como exato por tick (daí o §5.3).

---

## 3. Como o DMX sai do fork (e onde daria para espiar)

```
MasterTimerPrivate::run()            mastertimer-unix.cpp:129-208   (nanosleep sobre relógio monotônico)
  └─ MasterTimer::timerTick()        mastertimer.cpp:110-161
       ├─ timerTickFunctions()       → Function::write()  (por função; avança por tick, não por tempo)
       ├─ timerTickDMXSources()      → VCWidget/SimpleDesk escrevem no universo
       └─ emit tickReady()           mastertimer.cpp:160   ──Qt::QueuedConnection──▶ Universe::tick()
                                                                                      inputoutputmap.cpp:160,167
Universe (QThread)                   universe.h:69
  └─ Universe::run()                 universe.cpp:364-394   (mede elapsedNs de verdade → elapsedMs)
       └─ processFaders(elapsedMs)   universe.cpp:320-362
            ├─ faders escrevem no universo (GenericFader::write)
            ├─ hasChanged()          universe.cpp:142-149
            ├─ dumpOutput()          universe.cpp:722-738
            │     └─ OutputPatch::dump → QLCIOPlugin::writeUniverse   outputpatch.cpp:208-225
            │           └─ ArtNetPlugin::writeUniverse → ArtNetController::sendDmx → UDP:6454
            └─ emit universeWritten()  apenas se mudou   universe.cpp:356-362
```

Pontos de observação possíveis:

| Onde | O que dá | Por que (não) serve |
|---|---|---|
| **Saída Art-Net (UDP)** | 1 pacote ArtDmx por frame de universo, com `Sequence` por universo | ✅ escolhido: sem patch, fora de processo, é o que o nó real vê |
| `InputOutputMap::universeWritten(quint32, QByteArray)` | valor pós-GM a cada **mudança** | ❌ sem patch o harness não está dentro do processo; e só emite quando muda (`hasChanged` guarda `m_lastPostGMValues`), então perde ticks |
| Plugin `loopback` | copia saída→entrada dentro do próprio processo | ❌ sem visibilidade externa (`loopback.cpp:87-113,183`) |
| Plugin `dummy` | descarta os dados | ❌ nada para ler (`dummyplugin.cpp:129`) |
| Plugin novo de captura | log binário por tick, timestamps, contadores | ⚠️ só se precisar de tick do MasterTimer (§6) |
| `getChannelsValues` (WS) | snapshot **pré-GM** por canal, sob demanda | 🔶 contraprova dos valores de entrada; **não** aplica grand master/blackout e não serve de stream por tick |

Nota de precisão: o campo `Sequence` é por **universo de saída** (`QHash<int,uchar> m_sequence`, `artnetpacketizer.h:148`), começa em 1 e volta de 255→1 (`artnetpacketizer.cpp:155-158`) — o harness precisa desembrulhar o wrap usando os timestamps (frames a 20 ms).

---

## 4. Determinismo: o que é exato e o que não é

### 4.1 Os dois relógios

| Caminho | Base de tempo | Implicação |
|---|---|---|
| Funções: Scene, Chaser/CueStack, EFX, RGBMatrix, Script, Show, Collection | **contagem de ticks** — `incrementElapsed()` soma `MasterTimer::tick()`; runners usam `MasterTimer::tick()` (`function.cpp:1113-1123`, `chaserrunner.cpp:563,810`, `efxfixture.cpp:459`, `cuestack.cpp:541`, `rgbmatrix.cpp:765-819`, `scriptrunner.cpp:493`, `showrunner.cpp:290`) | mesmo índice de frame ⇒ mesmos valores-alvo, independente de jitter |
| Fades/interpolação (GenericFader → FadeChannel) | **tempo real** — `Universe::run()` mede `elapsedNs` e passa `elapsedMs` (arredondado, mínimo 1) | a progressão do fade depende do intervalo real entre frames (19–25 ms, picos de 80 ms) ⇒ 1–4 LSB de diferença entre execuções |
| MasterTimer (o tick em si) | relógio monotônico real (Unix: `clock_get_time`/`CLOCK_MONOTONIC` + `nanosleep`, com ramo de recuperação "running late"); Win32: timer queue no período fixo | taxa média 49,1–50,2 Hz; jitter p95 ≈ 24 ms; nunca tratar "N ticks" como "N×20 ms" |

O ponto sutil: o `m_elapsed` das **funções** é contagem de ticks, mas quem avança o fade é o `GenericFader` do **universo**, em ms reais. Ou seja, a *decisão* de quando começar/terminar um fade é por índice de tick; a *interpolação* dele é por tempo real.

### 4.2 Coalescência: frame de universo ≠ tick do MasterTimer

`tickReady()` chega por fila (thread por universo); `Universe::tick()` só libera o semáforo se ele estiver vazio (`universe.cpp:313-318`). Em atraso, o tick é absorvido e **não sai frame** — visto na prática (1 gap de `Sequence` em 259 frames; um único atraso de 83 ms). Portanto: comparar "por tick do MasterTimer" exigiria patch; comparar **por frame de universo** é o que o DMX de fato define.

### 4.3 Política de tolerância (proposta)

| Tipo de frame | Critério |
|---|---|
| Platô (nenhum canal em rampa) | igualdade **exata**, byte a byte |
| Início de rampa / troca de passo | o valor-alvo tem de aparecer no **mesmo índice de frame** no oráculo e no Rust |
| Frame dentro de rampa | `abs(Δ) ≤ max(1, ceil(LSB_por_ms × 10 ms))`, com `LSB_por_ms = abs(alvo − inicial) / duração_da_rampa_em_ms`. Num fade de 1 s sobre 255 níveis: `ceil(0,255 × 10) = 3 LSB` (medido ≤ 4) |
| Contagem de frames | igual (com gaps declarados: `Sequence` do oráculo informa frame perdido; o harness deve **falhar alto** se houver gap, não silenciar) |
| Taxa de frames | métrica reportada (Hz, Δp50/p95/max), **nunca** critério de aprovação do harness — o gate de "50 Hz no piso de hardware" é outro teste (§8) |

### 4.4 Frequência e "cold start"

- Frequência: padrão **50 Hz**, sobrescrevível por QSettings `mastertimer/frequency` (`mastertimer.cpp:40,44,73-79`). O harness **deve** rodar com um perfil de preferências limpo ou afirmar o valor efetivo; nesta máquina não há a chave e o padrão valeu (medido 49,1–50,0 Hz).
- Cold start: o binário leva ~1,5–2 s até abrir a saída Art-Net (cache de fixtures, plugins, construção da VC). O harness deve **esperar o primeiro frame** antes de começar a linha de tempo (§5.2), nunca contar segundos de parede.
- Preferências do usuário podem injetar patch default (`outputmap.universeN.*` em `QSettings` → `InputOutputMap::loadDefaults()`, `inputoutputmap.cpp:1265-1293`). No `.qxw` derivado, declarar `<Output Plugin="None"/>` em todo universo sem saída zera esse vazamento (`universe.cpp:setOutputPatch` com plugin NULL remove o patch).

---

## 5. Desenho mínimo do harness

### 5.1 Artefatos

```
cenários/                          # versionados no Open Lights, não no fork
  <nome>.qxw                       # canônico: usado pelos DOIS engines
  <nome>.events                    # roteiro de eventos (passivo = vazio)
harness/
  derive_oracle.py                 # <nome>.qxw -> <nome>.oracle.qxw (só o patch de captura muda)
  capture.py                       # UDP 127.0.0.1:6454 -> CSV (frame,uni,seq,t,512 bytes)
  drive_ws.py                      # cliente WS: aplica o roteiro, registra o frame do efeito
  run_oracle.sh                    # offscreen + -n -m -o -p (+ -w -wp)
  diff_frames.py                   # diff por frame com a política §4.3
```

`derive_oracle.py` grava, no universo alvo de captura:

```xml
<Output Plugin="ArtNet" UID="" Line="0">
  <PluginParameters outputIP="127.0.0.1" outputUni="0" transmitMode="Full"/>
</Output>
```

e `<Output Plugin="None"/>` nos demais universos (repetido para os índices 0..3, porque o `InputOutputMap::loadDefaults()` do `QSettings` pode ter deixado patch herdado em qualquer um; `<Output Plugin="None"/>` no índice apaga o patch existente — `universe.cpp:setOutputPatch`). Esses parâmetros **só afetam a captura** (destino unicast, modo de transmissão) — a semântica DMX é a mesma (`artnetplugin.h:47-49`, `artnetcontroller.cpp:335-383`). O `.qxw` canônico fica intacto e é o que o engine Rust lê.

### 5.2 Fluxo de uma execução do oráculo

1. Subir `capture.py` (bind `127.0.0.1:6454`, `SO_REUSEADDR|SO_REUSEPORT`) — **antes** do app.
2. Subir o fork: `QT_QPA_PLATFORM=offscreen qlcplus -n -m -o <cenário>.oracle.qxw -p [-w -wp 9999]`.
3. Esperar o **frame 0** (o flush zerado do plugin) — é a barra de início da linha de tempo.
4. Aplicar o roteiro de eventos via WS. Para eventos no tick *k*, esperar o contador de frames alcançar *k* (o harness lê o CSV em streaming) e então enviar o comando; **registrar o índice do frame em que o efeito aparece**.
5. Capturar N frames, encerrar o processo, fechar o CSV.
6. Rodar o engine Rust com o **mesmo `.qxw`** e o mesmo roteiro, mas com os **índices de frame observados no passo 4** (o oráculo define o tempo).
7. `diff_frames.py`: diff frame a frame do frame 0 ao N, com §4.3. Saída: relatório com primeiros divergentes, contagens por classe, taxa e jitter dos dois lados.

### 5.3 O que conta como "mesma base de tempo"

- O eixo compartilhado é **índice de frame de universo**, começando no primeiro frame após a abertura da saída. Não é tempo de parede nem contagem de ticks.
- Eventos entram nos dois lados no **mesmo índice de frame** (o observado no C++), então a latência de drive do WebAccess (2–4 frames) não contamina o diff.
- Cenários passivos (autostart) não precisam de passo 4: a função começa junto do primeiro tick em Operate; o alinhamento é o frame do primeiro efeito.
- O harness deve rejeitar a execução (falha alta) se: não chegou nenhum frame, houve gap de `Sequence`, o processo morreu, ou o número de frames em qualquer lado for < N.

### 5.4 O lado Rust

Dois caminhos, em ordem de preferência:

1. **Mesma abstração dos dois lados (recomendado):** o engine Rust envia Art-Net de verdade (unicast/local) no mesmo modo `Full`; o `capture.py` grava a saída dos dois engines no mesmo CSV. O diff então também cobre o mapeamento de porta do Art-Net (uni ↔ sub-uni/net) e o formato dos pacotes — o que é parte da paridade.
2. **Sink de captura interno (mais barato):** o engine Rust escreve o mesmo CSV direto (frame, universo, 512 bytes) por frame de universo. Um teste separado cobre o pacote Art-Net (comparação com uma amostra capturada do fork).

Nos dois casos o Rust deve reportar o **próprio** índice de frame e o `Sequence` equivalente, para o harness detectar frames perdidos lá também.

### 5.5 Roteiro de eventos (formato sugerido)

```
# <nome>.events
tick 50   scene-start 3      # índice de frame alvo (o C++ pode aplicar 2-4 frames depois; o observado manda)
tick 300  scene-stop 3
tick 450  slider 2 180       # widget id 2 = valor 180
tick 600  gm 200
```

Passivo (`oracle-static.qxw`) é o caso base do gate por feature; ativo (WS) é o que cobre VC: slider, botão, cue list, XY pad.

---

## 6. Se for preciso captura por *tick do MasterTimer* (ou capturar sem rede)

Desenho (não implementado, conforme o ticket). Duas opções, ambas aditivas:

**A. Plugin de I/O `capture` (recomendado se um dia precisar)** — segue a receita documentada no `AGENTS.md` do fork ("Adding an I/O plugin"): `plugins/capture/{CMakeLists.txt,src/…}` com `QLCIOPlugin`, capabilities `Output | Infinite`, sem GUI. `writeUniverse(universe, output, data, dataChanged)` grava um registro binário de tamanho fixo num arquivo (`openOutput` lê o caminho do arquivo de `PluginParameters`, com `setParameter`). Registro: `uint64 frameIndex` (próprio contador, incrementa a cada escrita, por universo de saída), `uint64 hostNs`, `uint32 universe`, `uint16 len`, `uint8[512] data`. Vantagens: nenhum patch no engine; um `.qxw` derivado troca o plugin de saída; o contador é o índice de frame do universo (independente de rede). Custo: ~150 linhas + registro no `plugins/CMakeLists.txt` + `.ts`/metainfo se seguir o padrão.

**B. Hook no engine** (evitar): um `DMXSource`/escuta de `universeWritten` gravando tudo — mas `universeWritten` só dispara quando muda, então precisaria de gancho em `Universe::processFaders`, mexendo no arquivo mais quente do engine. Só se A for insuficiente (ex.: capturar *antes* do plugin, ou por tick do MasterTimer e não por frame).

O que **nenhuma** dessas opções resolve: captura de comportamento que não chega a um universo de saída (áudio, vídeo, MIDI/OSC de entrada, RDM). Para isso o harness precisa de outro instrumento (por exemplo o WebAccess como observador, ou plugins de teste).

---

## 7. Windows e CI

| Tema | macOS (hoje) | Windows | Linux (CI barato) |
|---|---|---|---|
| Headless | `QT_QPA_PLATFORM=offscreen` + `-n -m` ✅ | mesmo (plugin `offscreen` do Qt6 existe) | mesmo, com `xvfb` como alternativa |
| Caminhos de recurso | `noroot`: `<appdir>/../Resources/Fixtures`, plugins em `<appdir>/../plugins` (setado em `main/main.cpp:312-318`) — funciona na árvore `build/` | `noroot`: `<appdir>/Fixtures` e `<appdir>/Plugins` (`variables.cmake:240-297`, `qlcfile.cpp:181-205`) → **rodar a árvore instalada** (`C:\qlcplus`) ou copiar recursos ao lado do exe | **não** é noroot: caminhos absolutos `/usr/...` (`qlcconfig.h.in`) → `cmake --install` com `INSTALL_ROOT` e rodar de lá |
| Timer | `nanosleep` + relógio monotônico, com recalibração em atraso (`mastertimer-unix.cpp:150-162`) | `timeBeginPeriod(tick)` + `CreateTimerQueueTimer` no período fixo, **sem** catch-up (`mastertimer-win32.cpp:67-106`); o app desativa throttling de resolução no Win11 (`ui/src/app.cpp:296-302`) | como macOS |
| Captura UDP | listener `127.0.0.1:6454` com `SO_REUSEADDR+SO_REUSEPORT` provado, **subindo antes do app** | ambos os sockets precisam de `SO_REUSEADDR` (o Qt usa `ShareAddress|ReuseAddressHint`, `artnetplugin.cpp:486`); a entrega vai para o bind mais específico/último — **self-test obrigatório** (0 frames = falha do harness) | SO_REUSEPORT no Linux escolhe o socket pelo hash do fluxo → pode entregar tudo ao socket do QLC+; mesma mitigação (listener primeiro + self-test); se falhar, capturar em `127.0.0.2` (todo o `127/8` é local) ou usar o plugin de captura (§6) |
| Build | Qt6 (brew) + **LuaJIT obrigatório** + fftw3 + Ninja + ccache; presets em `CMakePresets.json`, `./build.sh fast` | Qt6 (aqt/MSVC) + LuaJIT + fftw3; `-Werror -Wextra -Wall` ativos (avisos quebram) | idem; ver `AGENTS.md` do fork |
| Custo de build | árvore já construída: build incremental de **783 ações em ~7 min** (`ninja -j 3`, ccache com 67% de hit) e o binário resultante reproduz a saída byte a byte; build frio é o maior custo → cachear `build/`+ccache no runner | idem | idem |
| Gate de 50 Hz | medir taxa/jitter como **métrica** | idem, com jitter maior esperado (timer do Win32 não recupera atraso) | não medir em runner compartilhado |

Notas de campo desta sessão (relevantes para CI):

- Nesta máquina o build quebrou com `lua.h not found`: o cache CMake guardava o caminho de uma versão antiga do Cellar do LuaJIT (brew atualizou o pacote). `cmake --preset macos-debug -U "LUAJIT_*" -U "pkgcfg_lib_LUAJIT_*"` resolve. É exatamente o tipo de coisa que CI com cache de build dir vai encontrar.
- O ambiente desta sessão tem `ulimit -u 1333`, o que fez `ninja -j 6` falhar com `fork: Resource temporarily unavailable` (não é problema do fork). CI precisa de `-j` compatível.
- A árvore do fork tem alterações locais não commitadas em `ui/src` (14 arquivos mais novos que o binário de 27/out). **O oráculo tem de ser construído e pinado na mesma revisão do alvo de paridade** e o harness deve registrar a revisão + o hash do binário em cada relatório.

---

## 8. O que o oráculo já fixa no desenho do engine Rust

1. **Fades progridem em ms reais**, não em "1 tick = 20 ms" (`FadeChannel::nextStep(elapsedMs)`, arredondamento `(ns+500000)/1000000`, mínimo 1 ms; `universe.cpp:384-388`).
2. **Funções progridem em ticks** de 20 ms fixos (`MasterTimer::tick()`), independentemente do tempo real decorrido.
3. **Universo coalesce ticks**: no máximo um frame pendente; sob atraso, frames podem faltar.
4. **`dataChanged` governa a saída**: em modo `Standard` o plugin só emite quando o universo muda; `Full` emite sempre. O Rust tem de reproduzir a distinção (afeta nós Art-Net reais).
5. **Valores pós-GM** (grand master, blackout, universos em blackout/pause) são o que sai no fio — e são o único jeito de casar com um nó real. O `getChannelsValues` do WebAccess devolve **pré-GM**, então não substitui a captura Art-Net para verificar GM/blackout.
6. **A taxa de ticks é configurável** (`mastertimer/frequency`); o Rust deve tratar 50 Hz como configuração, não como constante (o piso de hardware tem de aguentar 50 Hz, mas a paridade é com o que está configurado).

---

## 9. Limitações, riscos e o que não foi testado

- **Uma máquina só.** Jitter e casos de coalescência foram medidos sob esta carga (macOS arm64). Nada aqui autoriza assumir o mesmo perfil em Win10 antigo; o harness mede.
- **Rede**: a captura é UDP no loopback; frame perdido aparece como gap de `Sequence` — o harness deve falhar alto. Não foi testado sob carga alta nem com muitos universos (só 1).
- **Não foram testados** (fora do escopo desta PoC): EFX, RGBMatrix em Lua, Script, Show, Cue List, XY Pad, 2 universos simultâneos, cenários com `transmitMode=Standard`, `.qxw` de produção (`~/Documents/Legacy.qxw`), áudio/vídeo, RDM.
- **Drive por WS não é tick-exato** (2–4 frames). Cenários que exijam "evento no tick k exato" precisariam do plugin de captura (§6) ou de um `-p` + autostart (que é tick-exato no início).
- **Recursos que dependem da UI**: só funcionam headless os widgets que o WebAccess sabe operar (`webaccess.cpp:471-570`); o resto exige UI real e sai do escopo do harness.
- **Estado do usuário**: preferências (`org.qlcplus.Q Light Controller Plus.plist`) podem injetar patch default e frequência; mitigado por `<Output Plugin="None"/>` + afirmar a frequência.
- **Revisão**: o binário desta PoC é de 27/out e a árvore tem edições locais não commitadas — resultados são do engine, mas o oráculo de produção precisa ser pinado por commit + rebuild.

---

## 10. Reprodução (macOS, nesta máquina)

```bash
cd /Users/ericbafa/www/open-lights/.scratch/web-version/research/02-poc

# 1) captura + oráculo passivo (autostart)
python3 capture.py --seconds 12 --out static1.csv &
QT_QPA_PLATFORM=offscreen /Users/ericbafa/www/qlcplus-LEGACY/build/main/qlcplus \
  -n -m -o "$PWD/oracle-static.qxw" -p
# ... alguns segundos ... e depois feche o app

# 2) oráculo dirigido por WebSocket
python3 capture.py --seconds 13 --out driven1.csv &
QT_QPA_PLATFORM=offscreen /Users/ericbafa/www/qlcplus-LEGACY/build/main/qlcplus \
  -n -m -o "$PWD/oracle-driven.qxw" -p -w -wp 9999 &
python3 drive_ws.py --port 9999 --wait-before 1.0

# 3) diff de duas execuções
python3 diff_runs.py fade1.csv fade2.csv --universe 0

# 4) build do oráculo (se precisar reconstruir)
cd /Users/ericbafa/www/qlcplus-LEGACY
cmake --preset macos-debug -U "LUAJIT_*" -U "pkgcfg_lib_LUAJIT_*"   # só se o brew atualizou luajit
ninja -C build -j 4
```

---

## 11. Fontes (arquivo:linha no fork, rev `93dbe6f7c`)

- `main/main.cpp:189-296` (opções), `:304-383` (fluxo: `-o` antes de `-p`)
- `engine/src/mastertimer.cpp:40-79` (frequência/QSettings), `:110-161` (`timerTick`, `tickReady`)
- `engine/src/mastertimer-unix.cpp:83-208` (loop, nanosleep, ramo "running late")
- `engine/src/mastertimer-win32.cpp:67-130` (timer Win32)
- `engine/src/inputoutputmap.cpp:140-174` (criação dos universos, `tickReady`→`tick()` por fila), `:490-531` (patch por UID/nome/linha), `:1265-1293` (patch default via QSettings)
- `engine/src/universe.cpp:142-149` (`hasChanged`), `:313-318` (`tick()` coalescido), `:320-362` (`processFaders`, `universeWritten`), `:364-394` (`run`, `elapsedMs`), `:722-738` (`dumpOutput`), `:1158-1249` (patch no XML + `PluginParameters`)
- `engine/src/outputpatch.cpp:158-225` (`setPluginParameter`, `dump`)
- `engine/src/genericfader.cpp:225-262` (`write(universe, elapsedMs)`), `engine/src/fadechannel.cpp:375-405` (`nextStep`, `calculateCurrent`)
- `engine/src/function.cpp:1113-1123` (`incrementElapsed` = `+MasterTimer::tick()`), `:836+` (`saveXMLSpeed`); `scene.cpp:865`, `chaser.cpp:677`, `chaserrunner.cpp:563,810`, `efxfixture.cpp:459`, `rgbmatrix.cpp:765-819`, `script.cpp:365`, `cuestack.cpp:541`, `showrunner.cpp:290`
- `engine/src/doc.cpp:345-375` (Operate dispara a função de autostart), `:1380-1382` (grava `Autostart`)
- `plugins/artnet/src/artnetplugin.cpp:35-79` (linhas = IPs das interfaces), `:131-141`, `:181-236`, `:341-386` (`outputIP`/`outputUni`/`transmitMode`), `:475-495` (bind 6454 `ShareAddress|ReuseAddressHint`)
- `plugins/artnet/src/artnetcontroller.cpp:50-59` (127.0.0.1 → unicast local), `:110-147`, `:305-383` (`Full` vs `Standard`)
- `plugins/artnet/src/artnetpacketizer.cpp:138-159` (`setupArtNetDmx`, `Sequence`), `artnetpacketizer.h:148`
- `plugins/artnet/src/artnetplugin.h:47-49` (nomes dos parâmetros)
- `webaccess/src/webaccessbase.cpp:373` (`/qlcplusWS`); `webaccess/src/webaccess.cpp:118-146` (lista de funções), `:180-197` (`setFunctionStatus`), `:387-402` (`getChannelsValues`), `:438-457` (`CH`, `GM_VALUE`), `:471-570` (widgets); `ui/src/simpledesk.cpp:388-400` (leitura do valor do universo)
- `ui/src/app.cpp:187-190` (`disableGUI`), `:220-228` (geometria 1×1), `:520-532` (`startUniverses` + `masterTimer()->start()`), `:296-302` (Win11 throttling)
- `engine/src/qlcfile.cpp:181-205` (`systemDirectory` por plataforma); `variables.cmake:240-297` e `engine/src/CMakeLists.txt:182-186` (`noroot` em WIN32/APPLE); `AGENTS.md:32-63` (build/testes) e `:109-117` (receita de plugin)
- Fork: `CMakePresets.json`, `build.sh` (presets `macos-debug`, `macos-debug-fast`)
