# Inventário de features para o faseamento

> Ticket: [01-inventario-de-features.md](../issues/01-inventario-de-features.md) · Data: 2026-11-15 · Status: resolved
>
> **Fontes primárias**: código do fork em `/Users/ericbafa/www/qlcplus-LEGACY` (**working tree**, leitura apenas), `README.md`, `docs/RGB-SCRIPTS-LUA.md`, `docs/VC-REDESIGN-TODO.md`, `AGENTS.md`, `git diff f442b9882..HEAD` (+ diff não commitado). Decisões do Open Lights: `GLOSSARY.md`, `docs/adr/0001..0003`, `.scratch/web-version/map.md`.
>
> **Ressalva de baseline**: o checkout não tem remote do upstream. O último commit do upstream presente é `f442b9882` (autor Massimo Callegari); os 28 commits seguintes são do fork. Tudo que este documento chama de **upstream** é o estado em `f442b9882`, não o QLC+ de hoje.
>
> **Alvo de paridade é o working tree**, não o `HEAD`: há 27 arquivos modificados não commitados (+1.844/−98) que implementam o redesign da VC (M1/M1.5 do `docs/VC-REDESIGN-TODO.md`).

---

## 0. Como ler

**Colunas**

- **Arq/LOC** — arquivos e linhas de **código** (`.cpp`/`.h`); quando houver `.ui` (Qt Designer), vem separado como `+N ui`. Valores medidos com `wc -l` no working tree, arredondados; excluem arquivos gerados (`qrc_*`, `qlcconfig.h`, PCH) e traduções (`.ts`/`.qm`).
- **Depende de** — blocos do próprio inventário que precisam existir antes.
- **Essencial** — essencial para **operação ao vivo num rig Art-Net de ≤2 universos**, com a fatia v1 fixada no mapa (mouse/teclado; Art-Net como única saída): `Sim` / `Não` / `Cond.` (condicional ao rig — só importa se aquele tipo de equipamento/programação existir). Isto é um **insumo** para o corte da fase 1 (ticket 04), não o corte.
- **Origem** — `fork` (exclusivo do fork), `upstream` (QLC+ LEGACY 4.x), `ambos` (upstream com modificações do fork).

**Números globais do alvo** (working tree)

| Área | Arquivos | LOC código | .ui | Comentário |
|---|---|---|---|---|
| `engine/src` | 151 | 52.116 | — | engine sem UI (Doc, funções, universos, fixtures) |
| `engine/audio` | 38 | 7.164 | — | render/decoder/capture + beat tracker |
| `ui/src` | 260 | 85.802 | 17.471 (53 arq.) | UI QtWidgets 4.x |
| `plugins/*` | 198 (sem testes) | 38.200 | — | 18 plugins + `interfaces/` |
| `webaccess` | 25 | 8.547 | — | HTTP+WebSocket embutido (1.959 = `qhttpserver`) |
| `fixtureeditor` | 23 | 4.559 | — | editor de fixtures standalone |
| `hotplugmonitor` | 11 | 1.007 | — | detecção de hotplug |
| `main` | 1 | 383 | — | `qlcplus` (CLI + bootstrap) |
| **subtotal produto** | | **≈197.800** | | |
| `engine/test` | 127 | 29.896 | — | testes Qt Test (engine) |
| `ui/test` | 66 | 10.579 | — | testes Qt Test (UI) |
| **total** | | **≈238.000** | | |

Dados versionados: 1.730 `.qxf` (147 fabricantes), 43 perfis de entrada `.qxi`, 13 templates de modificador `.qxmt`, 6 templates MIDI `.qxm`, 9 diretórios de gobos, 80 páginas de ajuda HTML, 294 ícones, 5 fontes, 10 idiomas (`.ts`), 1 workspace de exemplo (`resources/samples/Sample.qxw`).

---

## 1. Sumário executivo

**Tamanho do alvo**: ~198k LOC de produto C++/Qt (mais ~40k de testes). É engine + UI + 18 plugins de I/O + editor de fixtures + servidor web embutido.

**Achados que mudam o plano** (detalhados na §7):

1. **O fork permite sobrepor endereços DMX** — `Doc::addFixture()` deixou de rejeitar overlaps; múltiplas fixtures podem dividir o mesmo endereço, e a *primeira* define as propriedades do canal compartilhado (`doc.h`). O `AddFixture` do fork avisa em vez de bloquear (`ui/src/addfixture.ui`). Isso muda regras de patch, de HTP/LTP e de edição de cena.
2. **O motor de RGB scripts do fork é LuaJIT, não JS** — `rgbscriptscache` devolve `RGBLua`, `rgbscript.cpp` (QtScript) **não é mais compilado**, `LuaJIT` é dependência obrigatória (`FATAL_ERROR` sem ela) e **só 2 scripts `.lua`** acompanham o fork (`sine.lua`, `test_script.lua`); os 43 `.js` do upstream estão comentados no `resources/rgbscripts/CMakeLists.txt`. Paridade com o fork ⇒ runtime Lua no engine Rust + esse corpus mínimo (mais os scripts pessoais do Eric, que precisam ser inventariados no ticket 03).
3. **RGBMatrix roda a 50 Hz com fase contínua** — a fase avança `tickMs/duração × SpeedMultiplier` por tick, injetada nos scripts via `setStepFloat()`; `SpeedMultiplier` é campo novo no `.qxw`; `previewMap()` no editor passou a receber a fase (`engine/src/rgbmatrix.{h,cpp}`).
4. **Fork: fades nunca são 0** — `Scene::postRun` usa `fadeout = MasterTimer::tick()` (mínimo de 1 tick) e canais com `CrossFade` guardam `preGMValue()`; `GenericFader` perdeu o `return` para `fadeTime == 0`. Comportamento diferente do upstream ao pé da letra.
5. **Transição global** — `Doc::globalTransitionTime()` sobrepõe fadeIn/fadeOut de qualquer função **que não esteja em flash**, e um `VCSlider` em modo `GlobalTransition` escreve nele (`vcslider.cpp`). Estado global que entra no `.qxw` (via VC).
6. **Autoconfiguração Easy Art-Net** — o plugin Art-Net descobre nós via ArtPollReply, filtra `oem`/shortName (Easy ArtNet), exige mesma sub-rede e **só sobrescreve IP se o usuário não tiver definido um**; unicast por universo. Precedente direto do hub `easy-artnet-interface` citado no mapa.
7. **O fork traz o fluxo de fixtures para dentro do app** — `FixtureEditorDialog` embutido + `FixtureDefWatcher` (reload a quente de `.qxf`) + `fixturedefio` compartilhado com o editor standalone + `fixturedefutils` (reaplica a definição às fixtures patchadas preservando o modo).
8. **A aba Fixtures foi reescrita** — `FixtureManager` agora tem as abas **Patch** (matriz visual de canais, arrastar bloco, realce de sobreposição), **Fixtures** (tabela ordenável com endereço editável inline), **Groups**, **Channel Groups**, **RDM**; o painel HTML de informação virou `FixtureInspector`.
9. **`webaccess` é precedente utilizável** — servidor HTTP+WebSocket embutido que já renderiza a Virtual Console e o Simple Desk como HTML/CSS/JS e expõe uma API de funções/widgets. Não é o alvo, mas é prova de conceito do que "UI web sobre o engine" significa neste domínio.
10. **`Script` (tipo de função) no 4.x é lista de comandos, não JavaScript** — `scriptrunner`/`scriptv4` (QJSEngine) só são compilados com `qmlui=ON`; o Script do v4 executa `startfunction`, `stopfunction`, `wait`, `waitkey`, `setfixture`, `systemcommand` (roda processo do SO), `blackout`, `label`, `jump` (`engine/src/script.cpp`).

**Resposta curta à pergunta "o que é essencial ao vivo"** (§8): engine (tempo/universos/patch/fades) → Art-Net out → **Scene** → **VC com Button/Slider/Frame/SoloFrame/Label/GrandMaster + páginas + atalhos** → **`.qxw` round-trip** → **Chaser/Cue List** → **Simple Desk** (rede de segurança do operador) → **Monitor** (setup/diagnóstico). Todo o resto (EFX, RGBMatrix, Show, áudio, scripts, entradas externas, plugins não-Art-Net, RDM, webaccess) é **faseável**.

---

## 2. Engine (`engine/src`, 151 arquivos, 52.116 LOC)

### E1. Núcleo, tempo e faders — 12.668 LOC

| Item | Arquivos | LOC | Origem |
|---|---|---|---|
| `doc.{h,cpp}` (documento, fixtures, funções, grupos, paletas, modo, autosave, `globalTransitionTime`) | 2 | 2.171 | ambos |
| `function.{h,cpp}` (base de todas as funções: tipo, fadeIn/Hold/fadeOut/duração, blend, beats, flash, clone, XML) | 2 | 2.500 | ambos |
| `mastertimer.{h,cpp}` + `mastertimer-unix/win32` | 4 | 684+277+183 | ambos |
| `bus` (bus timing legado), `fadechannel`, `genericfader`, `genericdmxsource`, `dmxsource`, `gradient` | | 466+622+621+245+59+141 | upstream |
| `grandmaster` (modos de canal/valor/slider) | | 321 | upstream |
| `channelmodifier` (curvas), `qlcmodifierscache` | | 295+207 | upstream |
| `qlcpalette` (modelo de paletas; **sem UI no v4**) | | 1.403 | upstream |
| `dmxdumpfactoryproperties`, `keypadparser`, `qlcfile`, `qlcclipboard`, `qlci18n`, `monitorproperties` | | 206+277+418+183+159+1.437 | upstream |

- **Depende de**: nada.
- **Essencial**: **Sim** (tempo 50 Hz, função/fades, GM, blackout). `tick` é fixo em 50 Hz por padrão, configurável por `QSettings` `mastertimer/frequency` (`mastertimer.cpp:40-78`).
- **Notas de paridade**: fades são por `FadeChannel` dentro de `GenericFader`; a ordem/prioridade (LTP/HTP, `forceLTP`, `Override`, `CrossFade`) é o coração do "DMX idêntico tick a tick". `Scene::postRun` e `GenericFader` divergem do upstream no fork (§7.4). Paletas existem no engine mas **não têm UI** no v4 — entram no `.qxw` de arquivos feitos no QLC+ 5.

### E2. Universos e mapa de I/O — 5.216 LOC

| Item | LOC | Origem |
|---|---|---|
| `universe.{h,cpp}` (512 canais; HTP/LTP por tipo de canal; GM; modificadores; valores default; passthrough; monitor; escrita simples/múltipla/relativa/**blended**; `preGMValue`/`postGMValue`) | 1.995 | ambos |
| `inputoutputmap.{h,cpp}` (universos, patches in/out/feedback, perfis de entrada, **gerador de batida** BPM/tap, network server config, blackout, GM value/mode) | 2.170 | ambos |
| `inputpatch`, `outputpatch`, `ioplugincache` | 481+364+206 | upstream |

- **Depende de**: E1.
- **Essencial**: **Sim** (1–2 universos + patch de saída Art-Net).
- **Notas de paridade**: `Universe::BlendMode` (`NormalBlend`, `MaskBlend`, `AdditiveBlend`, `SubtractiveBlend`) é usado por coleções/paletas de cena; HTP/LTP deriva do grupo de canal (`QLCChannel::Group`). O mapa mantém `QLCInputSource` (par universo/canal) usado por todos os widgets da VC. "Network server" (`setNetworkServerType`) é resíduo de configuração salva — não há plugin de rede embarcado neste checkout.

### E3. Modelo de fixtures e dados — 12.820 LOC

| Item | LOC | Origem |
|---|---|---|
| `fixture.{h,cpp}` (instância: endereço, universo, modo, heads, canais forçados HTP/LTP, grupo, potência, alias, XML) | 1.988 | ambos |
| `qlcfixturedef`, `qlcfixturemode`, `qlcfixturehead`, `qlcchannel`, `qlccapability`, `qlcphysical`, `qlcfixturedefcache` | 871+809+424+1.584+870+573+668 | upstream |
| `qlcinputprofile`, `qlcinputchannel`, `qlcinputsource`, `qlcinputfeedback` | 896+629+480+142 | upstream |
| `fixturegroup` + `grouphead`, `channelsgroup` (grupos de canais com endereços absolutos e níveis) | 599+112+460 | upstream |
| `fixtureremapper` (remap de fixtures preservando cenas/funções) | 461 | upstream |
| `avolitesd4parser` (importar personalidades Avolites `.d4`) | 953 | upstream |
| `qlcpoint` | 94 | upstream |

- **Depende de**: E1.
- **Essencial**: **Sim** (sem `Fixture`/`QLCFixtureDef` não há patch nem cena). O parser `.d4` é **Não**.
- **Notas**: `Doc::m_addresses` virou `QHash<quint32, QList<quint32>>` no fork (endereços compartilhados); `applyChannelProperties()` reaplica capability/default/modificador com a *primeira* fixture como primária. O corpus de 1.730 `.qxf` é **dado reusado**, não reimplementado (ADR-0002).

### E4. Funções de cena, chaser, coleção e cue stack — 6.045 LOC

| Item | LOC | Origem | Notas |
|---|---|---|---|
| `scene` + `scenevalue` | 1.262+234 | ambos | valores por canal, fades por categoria (definida pela capability), blend mode, `CrossFade` (fork) |
| `chaser` + `chaserrunner` + `chaserstep` + `chaseraction` | 1.043+1.083+419+44 | ambos | run order Loop/PingPong/Random/SingleShot, direção, tempo (Time/Beats), crossfade, passthrough HTP/LTP, "steps" com fadeIn/Hold/fadeOut/duração |
| `collection` | 655 | upstream | agrupa funções, blend mode |
| `cuestack` + `cue` | 964+341 | upstream | pilha de cues com nomes, fadeIn/out por cue, played/preRun/write/postRun, **usada pela VC Cue List e pelo Simple Desk** |

- **Depende de**: E1, E2, E3.
- **Essencial**: **Scene = Sim**; **Chaser = Sim** (é o cue list "de verdade" do operador); **Collection = Sim/barato**; **CueStack = Sim** (base do widget Cue List e do Simple Desk).
- **Notas de paridade**: `ChaserRunner` é uma máquina de estados com "dismiss/fade" por passo e timing por batida; é onde o diff tick a tick mais engana. O `Chaser` do fork herda `Sequence` (E7) — `Sequence` é um `Chaser` com cena vinculada.

### E5. EFX — 2.700 LOC

`efx.h/.cpp` (1.817) + `efxfixture.h/.cpp` (883). 10 algoritmos: `Circle`, `Eight`, `Line`, `Line2`, `Diamond`, `Square`, `SquareChoppy`, `SquareTrue`, `Leaf`, `Lissajous`; propagação relativa/absoluta, offsets por head, controle de dimmer/pan/tilt/zoom, preview (usado pelo editor e pelo Monitor).

- **Depende de**: E1–E3.
- **Essencial**: **Cond.** — essencial se o rig tiver moving heads/scanners.
- **Origem**: upstream.

### E6. RGBMatrix e algoritmos RGB — 4.722 LOC

| Item | LOC | Origem | Notas |
|---|---|---|---|
| `rgbmatrix.{h,cpp}` | 1.866 | **fork (motor/tempo)** | fase contínua 50 Hz, `SpeedMultiplier`, flash/unFlash LTP, fade-out restaurado, `previewMap(step, phase)`, `currentMap()` |
| `rgblua.{h,cpp}` | 626 | **fork** | LuaJIT: `load()`, `evaluate()`, props, `rgbMap*`, `setStepFloat`, XML |
| `rgbscriptscache` | 178 | fork (tipo alterado) | carrega `.lua` do diretório de scripts |
| `rgbalgorithm` (base + `algorithms()`), `rgbplain`, `rgbimage`, `rgbtext`, `rgbaudio`, `rgbscriptproperty` | 297+229+548+535+381+62 | upstream | Plain (cor sólida), Text (7 estilos), Image (13 estilos/animações), Audio (reativo a áudio; depende de FFTW3/`HAS_FFTW3`) |
| `rgbscript.{h,cpp}` (JS, QtScript) — **não compilado** | 768 | upstream (morto) | manter só como referência de comportamento |
| `rgbscriptv4.{h,cpp}` (JS, QJSEngine) — só `qmlui` | 816 | upstream (fora de escopo) | |

- **Depende de**: E1–E3 (+ E9 para o algoritmo Audio).
- **Essencial**: **Cond.** — é *o* recurso do fork; essencial para rigs com barras/painéis RGB.
- **Riscos**: runtime Lua no engine Rust; corpus efetivo = 2 scripts; a "fase contínua" altera a semântica de duração (velocidade em vez de step time) — o oráculo precisa de casos com `SpeedMultiplier` ≠ 1.

### E7. Show e Sequence — 3.316 LOC

`show` (762), `showrunner` (434), `track` (541), `sequence` (474), `showfunction` (343), `video` (762). Um Show tem trilhas; cada trilha tem itens (cena, chaser, EFX, RGBMatrix, áudio, vídeo, **sequence**) com tempo de início/duração; a Sequence é um Chaser vinculado a uma cena (usada no dump de DMX e no Show).

- **Depende de**: E4, E5, E6, E9.
- **Essencial**: **Cond.** (programação de teatro/show). **Sequence**: Cond.
- **Origem**: upstream (Sequence é upstream, usada por `dmxdumpfactory`).

### E8. Script (lista de comandos) — 2.184 LOC

`script.{h,cpp}` (1.295) — **modelo de dados + execução por comandos** no v4: `stoponexit`, `startfunction`, `stopfunction`, `blackout`, `wait`, `waitkey`, `waitfunctionstart`, `waitfunctionstop`, `setfixture`, `systemcommand` (executa processo do SO!), `label`, `jump`, `random()`. `scriptrunner` (860) e `scriptv4` (768) são **QML-only** (JS/QJSEngine) e não entram nesta build.

- **Depende de**: E1, E4.
- **Essencial**: **Não** (automação; o `systemcommand` é risco de segurança e deve ser tratado com cuidado no engine Rust).
- **Origem**: upstream.

### E9. Áudio (`engine/audio`, 7.164 LOC)

Rendering (`audiocapture_*`: ALSA/PortAudio/Qt5/Qt6/WaveIn; `audiorenderer_*`: ALSA/CoreAudio/PortAudio/Qt/WaveOut/null), decodificação por plugin (`audiodecoder`, `audioplugincache`), parâmetros, e `beattracker` (batida por áudio, com FFTW3 opcional).

- **Depende de**: E1.
- **Essencial**: **Não** (o rig v1 é DMX puro; áudio serve a Shows/Audio triggers/beat por áudio).
- **Origem**: upstream.

### E10. Suporte de engine

`qlcfile` (paths/`.qxw`/`.qxf`/`.qxi`, detecção de window manager), `qlci18n`, `qlcclipboard`, `ioplugincache` (carrega plugins por `QPluginLoader`), `hotplugmonitor` (1.007 LOC; usado por dmxusb/hid/midi para hotplug). **Essencial: Sim** (paths/dados/i18n) — o `ioplugincache` é substituído pelo I/O nativo em Rust (só Art-Net na v1).

---

## 3. I/O — plugins (198 arquivos de código, 38.200 LOC)

Contrato: `plugins/interfaces/` (1.819 LOC) — `QLCIOPlugin` com capabilities `Output`, `Input`, `Feedback`, `Infinite`, `RDM`, `Beats`; `RDMServer`/`RDMProtocol`; patch com parâmetros livres por linha; `PluginUniverseDescriptor`.

| Plugin | LOC | Capabilities (medidas no código) | Essencial (Art-Net ≤2u) | Origem |
|---|---|---|---|---|
| `artnet` | 2.564 (+~330 de autoconfig no fork) | Output, Input, Infinite, RDM | **Sim** — é a única saída da v1 | ambos (autoconfig Easy Art-Net = fork) |
| `E1.31` (sACN) | 1.943 | Output, Input, Infinite | Não (upstream; rigs do escopo usam Art-Net) | upstream |
| `loopback` | 319 | Output, Input, Feedback | Não (ponte saída→entrada; útil como *harness*) | upstream |
| `dummy` | 495 | Output, Input (**não** listado em `plugins/CMakeLists.txt` — ver nota) | Não | upstream |
| `osc` | 1.784 | Output, Input, Feedback, Infinite | Não | upstream |
| `os2l` | 544 | Input, Feedback, Beats | Não (batida do Resolume) | upstream |
| `midi` | 5.286 | Output, Input, Feedback, Beats (+ templates `.qxm`) | Não (v1 é mouse/teclado) | upstream |
| `hid` | 5.616 | Input, Output | Não | upstream |
| `dmxusb` | 7.214 | Output, Input, RDM (FTDI/Enttec Pro/uDMX/...; hotplug) | Não | upstream |
| `enttecwing` | 1.895 | Output, Input, Feedback (wings com faders motorizados) | Não | upstream |
| `peperoni` | 3.799 | Output (+ Input no unix) | Não | upstream |
| `udmx` | 678 | Output | Não | upstream |
| `velleman` | 289 | Output | Não | upstream |
| `dmx4linux` | 212 | Output (Linux) | Não | upstream |
| `spi` | 725 | Output, Infinite | Não | upstream |
| `gpio` | 1.119 | Output, Input (Raspberry) | Não | upstream |
| `uart` | 550 | Output (Input comentado no código) | Não | upstream |
| `ola` | 986 | Output via libola | Não (Linux) | upstream |

Notas: a lista de plugins compilados depende da plataforma (`plugins/CMakeLists.txt`): no Windows/macOS entram artnet, E1.31, loopback, osc, os2l, dmxusb, peperoni, udmx, midi, enttecwing, hid (+ velleman fora do Windows + spi/ola/dmx4linux só Linux/libola). `uart` e `gpio` estão comentados no CMake (`# add_subdirectory(uart)`), apesar de existir fonte; `dummy` aparece com fonte mas sem `add_subdirectory` no arquivo atual — **verificar antes de citar como feature ativa**.

---

## 4. UI (`ui/src`, 260 arquivos de código, 85.802 LOC + 53 `.ui`, 17.471 LOC)

### C0. Shell do app — 3.204 LOC código + 751 `.ui`

`app.{h,cpp}` (2.115) + `app.ui` (fork extraiu a janela principal para `.ui` e `App` passou a herdar `Ui_App`), `apputil`, `aboutbox`, `debugbox`, `main/main.cpp` (383).

O que ele faz: 6 abas (**Fixtures, Functions, Shows, Virtual Console, Simple Desk, Inputs/Outputs**), modo Design/Operate (+ kiosk, fullscreen, overscan, `--nogui`, close button), blackout, "panic" (parar tudo), fade-and-stop-all com timeout, DMX dump, "live edit" de função e da VC, autosave, arquivos recentes, detach/reattach de contexto, resolução de timer no Windows, i18n.

- **Depende de**: tudo.
- **Essencial**: **Sim** (modos, blackout, panic, `.qxw`, autosave). Kiosk/overscan/detach = Não.
- **Origem**: ambos (refatoração do `app.ui` = fork).

### C1. Aba Fixtures (overhaul do fork) — 12.551 LOC + 2.833 `.ui`

| Item | LOC | Origem |
|---|---|---|
| `fixturemanager` (5 abas: Patch / Fixtures / Groups / Channel Groups / RDM; toolbar, filtros, resumo, warnings) | 2.861 | fork (reescrito) |
| `patchgridwidget` (matriz visual do universo: 1 célula/canal, cor por fixture, sobreposição realçada, arrastar bloco, zoom, orientação, read-only, busca) | 819 | **fork** |
| `fixturepatchmodel` (tabela ordenável, endereço editável inline `u:a[-fim]`, role de overlap) | 471 | **fork** |
| `patchrenumber` + `patchcolor` (renumerar/reempacotar endereços; paleta de cores de patch) | 543+72 | **fork** |
| `fixtureinspector` (substitui o painel HTML: resumo, mapa de canais, dados físicos) | 667 | **fork** |
| `addfixture` (diálogo de escolha + patch; aviso de sobreposição; botão "Create Fixture") | 1.301 | fork (modificado) |
| `fixtureremap` + `remapwidget` | 1.279+134 | upstream |
| `fixturegroupeditor`, `createfixturegroup`, `addchannelsgroup`, `channelsselection`, `groupsconsole`, `fixturetreewidget`, `fixtureselection` | 605+248+513+636+155+644+377 | upstream |
| `fixtureeditordialog` (editor embutido) + `fixturedefutils` + `fixturedefwatcher` | 404+155+317 | **fork** |
| `addrgbpanel` (assistente de painel RGB) | 786 | upstream |
| `channelmodifiereditor` + `channelmodifiergraphicsview` (editor de curvas) | 547+529 | upstream |
| `rdmmanager` (RDM discovery, UID, addresses, sensores) | 1.321 | upstream |

- **Depende de**: E3 (e E2 para universos).
- **Essencial**: patch/tabela/grid/inspector/grupos = **Sim** (é o fluxo de setup); editor embutido e watcher = **Cond.** (rig novo); RDM = **Não**; modificadores/curvas = **Não**.
- **Nota**: aqui está a maior parte do delta do fork em UI (≈5k linhas novas de código). É também o bloco que **mais diverge** do upstream em regras (overlap).

### C2. Aba Functions e editores — 13.467 LOC + 4.590 `.ui`

| Item | LOC | Origem |
|---|---|---|
| `functionmanager` (árvore, filtros, folders, copy/paste, delete, rename) + `functionstreewidget` + `functionselection` + `functionliveeditdialog` + `functionwizard` | 1.173+539+883+156+1.892 | upstream |
| `sceneeditor` (por fixture/canal, categorias, fades por categoria, blend) | 2.145 | ambos |
| `chasereditor` (steps, tempos, crossfade, run order) | 2.350 | ambos |
| `efxeditor` + `efxpreviewarea` | 2.006+307 | upstream |
| `rgbmatrixeditor` + `rgbitem` + `palettegenerator` | 2.519+134+759 | fork (motor/preview/fase) + upstream |
| `collectioneditor` | 482 | upstream |
| `scripteditor` (editor de comandos com checagem de sintaxe) | 906 | upstream |
| `audioeditor` + `videoeditor` + `cuestackmodel` | 757+612+437 | upstream |

- **Depende de**: E4–E8.
- **Essencial**: Function Manager + Scene + Chaser = **Sim**; EFX = Cond.; RGBMatrix = Cond.; Script/Áudio/Vídeo/Collection editor = Não/Cond.
- **Fork-specific**: o `rgbmatrixeditor` passou a exibir preview dirigido por fase contínua (`previewMap(step, phase)` e `currentMap()`), e `MainTimer::tick()` alimenta o timer de preview.

### C3. Aba Shows — 6.080 LOC

`showmanager` (2.013), `multitrackview` (806), `showitem` (626), `audioitem` (510), `showeditor` (379), `headeritems` (349), `trackitem` (346), `videoitem` (284), `sequenceitem` (280), `efxitem` (238), `rgbmatrixitem` (227), `timingstool` (182). **Origem**: upstream. **Essencial**: Não (Cond. para teatro). **Depende de**: E7 + áudio/vídeo.

### C4. Aba Virtual Console — 33.054 LOC (+2.419 em arquivos de apoio: `grandmasterslider`, `speeddial`, `speeddialwidget`, `knobwidget`, `audiobar`, `audiotriggerwidget`)

| Widget / peça | LOC | Origem | Essencial |
|---|---|---|---|
| `virtualconsole` (canvas, páginas, criação/toolbar, dock, seleção, alinhar/distribuir, nudge, snap, undo/redo, propriedades) | 3.493 (+1.024 não commitado) | ambos | **Sim** |
| `vcwidget` (base: ID, tipo, página, disabled, geometria, key binding, aparência, **input source** universos/canais/feedback, `createCopy`/`restoreFrom`) | 2.423 (+252) | ambos | **Sim** |
| `vcbutton` + properties (estados Inactive/Monitoring/Active; ações Toggle/Flash/Blackout/StopAll; bindings de função, input, tecla; feedback) | 1.660+716 | ambos | **Sim** |
| `vcslider` + properties (modos `Level`, `Playback`, `Submaster`, **`GlobalTransition`**; submaster por grupo de canais; knob/preset) | 2.705+1.851 | ambos (**GlobalTransition = fork**) | **Sim** |
| `vcframe` + `vcframeproperties` + `vcframepageshortcut` (frames com páginas) | 1.884+656+196 | ambos | **Sim** |
| `vcsoloframe` + `vcsoloframeproperties` (frames solo: exclusividade por página) | 392+123 | ambos | Cond. |
| `vccuelist` + properties (play/stop/pause, next/prev, side fader, crossfade, notas, bindings) — em cima de `cuestack`/`CueStackModel` | 2.266+735 | upstream | **Sim** |
| `vcxypad` + area + fixture + fixtureeditor + presets + properties | 1.617+623+828+474+400+1.784 | upstream | Cond. |
| `vcspeeddial` + preset + function + properties (dial com 1/2x/2x/4x, funções vinculadas, **speed factor = fork**) | 1.489+247+227+1.260 | ambos | Cond. |
| `vcmatrix` + control + presetselection + properties (**Animation widget** sobre RGBMatrix) | 1.864+439+430+1.172 | ambos | Cond. (juntamente com E6) |
| `vcclock` + properties | 862+564 | upstream | Não |
| `vcaudiotriggers` + properties, `audiobar`, `audiotriggerwidget` | 947+657+482+217 | upstream | Não |
| `vclabel` (+ `vcwidgetproperties` compartilhado) | 242 (+234) | upstream | **Sim** (barato) |
| `vcproperties` + editor (tamanho da VC, **grid X/Y/visível/snap = fork**, Grand Master visível/modos/input) | 1.676+573 | ambos | **Sim** |
| `vcdockarea`, `vcwidgetselection`, `addvcbuttonmatrix`, `addvcslidermatrix` | 119+280+681+312 | upstream | Cond. (matrizes = conveniência) |

- **Depende de**: E2 (input sources), E4/E6 (funções vinculadas).
- **Notas de paridade**: cada widget **lê/injeta no engine a cada tick** (nível/prioridade via `GenericFader`/`Universe::write`) — o desenho do protocolo UI↔engine (ticket 06) tem que preservar isso. O fork adiciona (working tree) undo/redo (`QUndoStack` com `VCLayoutCommand`, `VCCaptionCommand`, `VCWidgetVisibilityCommand`, snapshot de propriedades por `createCopy`) e snap de grade.

### C5. Aba Simple Desk — 3.748 LOC (+ `ctkrangeslider` 1.062 e `grandmasterslider` 314, compartilhados)

`simpledesk` (2.066), `simpledeskengine` (570), `consolechannel` (882, também usado pelo `fixtureconsole`), `playbackslider` (230). `ctkrangeslider` é usado por editores de cena/áudio e `grandmasterslider` pela VC e pelo Simple Desk. Recursos: sliders por canal de cada universo, reset de canal/universo, grupos de canais, page up/down, "view mode" completo/compacto, playback sliders, **cue stack** próprio com anteriores/próximos/replace, speed dials, alias de canal.

- **Depende de**: E2, E4 (cuestack).
- **Essencial**: **Sim** — é a rede de segurança do operador (override manual direto). Origem: upstream.

### C6. Monitor (2D) e diagnóstico — 3.447 LOC (+ `monitorproperties` 1.437 no engine)

`monitor` (1.061), `monitorfixtureitem` (797), `monitorbackgroundselection` (484), `monitorgraphicsview` (474), `monitorfixturepropertieseditor` (401), `monitorfixture` (366), `monitorlayout` (279). Dois modos comutáveis: **DMX** (valores por canal, estilo de canal/valor, fonte) e **Graphics** (fixtures num layout 2D com arrastar, labels, escala, fundo/imagem); em ambos, **"Always on top"** (fork).

- **Depende de**: E1/E2 + `MonitorProperties` (persistido no `.qxw`).
- **Essencial**: **Sim para setup/diagnóstico** (não produz saída). Origem: ambos.

### C7. Aba Inputs/Outputs — 4.449 LOC + 2.039 `.ui`

`inputoutputmanager` (551) + `inputoutputpatcheditor` (1.647, patch por universo com parâmetros do plugin, feedback, perfil) + `universeitemwidget` (185) + `inputprofileeditor` (1.536) + `inputchanneleditor` (684) + `inputselectionwidget` (571) + `selectinputchannel` (505) + `customfeedbackdialog` (531) + `assignhotkey` (278).

- **Depende de**: E2, plugins.
- **Essencial**: patch de **saída** = Sim; perfil de entrada/feedback/editor de perfil/hotkeys = **Não** (v1 mouse/teclado; teclas de widget continuam necessárias, o editor de hotkey é conveniência).

### C8. Utilitários de operador — 4.721 LOC + 636 `.ui`

`dmxdumpfactory` (748; dump do DMX ao vivo para Scene/Chaser/Sequence/VC Button/VC Slider, com máscara de canais e "só não-zero"), `addresstool` (625; calculadora de endereço + DIP switches), `fixtureconsole` (487; grade de canais por fixture usado em cenas), `clickandgowidget`/`clickandgoslider` (669+197; sliders/pads click-and-go), `flowlayout` (292), `positiontool` (234), `aboutbox`/`debugbox`.

- **Depende de**: E4 (dump), E2, C2.
- **Essencial**: DMX dump = Cond. (muito usado ao vivo por alguns operadores; é o jeito de "gravar" um look); addresstool = Cond.; resto = Não.

### C9. Editor de fixtures — `fixtureeditor/` (23 arq., 4.559 LOC) + embutido (C1)

Aplicativo standalone (QtWidgets, `app.cpp` 578→ refatorado no fork para usar `fixturedefio`): cria/edita `QLCFixtureDef`: fabricante/modelo/tipo, modos, canais (grupo, default, capabilities com wizard), heads, dados físicos, cópia/cola de canais (`fixtureeditorclipboard` = fork), import `.d4`, salvar `.qxf`. Desde o fork, o mesmo editor roda **dentro** do app principal (`FixtureEditorDialog`) e as definições salvas são recarregadas a quente (`FixtureDefWatcher`) e reaplicadas às fixtures patchadas (`FixtureDefUtils`).

- **Depende de**: E3.
- **Essencial**: **Cond.** — o corpus de 1.730 `.qxf` cobre a maioria dos rigs; o editor é necessário quando aparece um modelo novo. Note que **a paridade com o fork inclui** esse fluxo (criar/editar fixture sem sair do app).

---

## 5. Dados e recursos (reusados, não reimplementados — ADR-0002)

| Recurso | Volume | Usado por | Essencial |
|---|---|---|---|
| Fixtures `.qxf` | 1.730 (147 fabricantes) | patch, cenas, editor | **Sim** (dado) |
| Perfis de entrada `.qxi` | 43 | patch de entrada, feedback | Não |
| Templates de modificador `.qxmt` | 13 | curvas de canal | Não |
| Templates MIDI `.qxm` | 6 (APC20/40/40MK2/mini/miniMK2) | plugin MIDI | Não |
| Scripts RGB | `sine.lua`, `test_script.lua` (**2**); 43 `.js` desativados | RGBMatrix | Cond. |
| Gobos / meshes / fontes / ícones | 9 dirs / meshes 3D (qmlui) / 5 / 294 | Monitor/meshes/UI | Não/Cond. |
| Ajuda HTML | 80 páginas (`resources/docs/html_en_EN`) | `Help` do app | Não |
| Traduções | 10 idiomas `.ts` (~370k LOC somados) | i18n | Não (o fork/documentos são pt-BR; i18n é "depois" no mapa) |
| Workspace de exemplo | `resources/samples/Sample.qxw` | testes/demo | Não |
| Schemas XSD | `fixture.xsd`, `fixturesmap.xsd`, `inputprofile.xsd`, `modifiertemplate.xsd` | validação/referência de formato | **Sim** (referência para o parser Rust) |

---

## 6. Precedentes e infraestrutura

### `webaccess/` — UI web do upstream (25 arq., 8.547 LOC, 1.959 = qhttpserver)

Servidor HTTP + WebSocket embutido (`-w`, `-wp`, `-wa`, `-a`), com: renderização da **Virtual Console** como HTML/CSS/JS (frames, botões, sliders, labels, cue list, clock, matrix, grand master — `getVCHTML()` e `get*HTML()` por widget), **Simple Desk** web, páginas de **configuração** e **rede**, **DMX keypad**, autenticação básica e API WebSocket textual (`QLC+CMD|opMode`, `QLC+API|getFunctionsList`, `setFunctionStatus`, status de widgets...) além de carregar/baixar projeto por HTTP.

- **Essencial**: **Não** — mas é a **referência conceitual mais próxima** do destino do Open Lights (UI web sobre o mesmo engine) e uma fonte de casos de comportamento esperado (o que a UI precisa do engine: subscribe de widget, start/stop de função, modo, valores).
- **Origem**: upstream (nada de fork).

### `hotplugmonitor/` (11 arq., 1.007 LOC)

Detecção de entrada/saída de dispositivos multiplataforma (usado por dmxusb/hid/midi). **Essencial: Não** (só Art-Net na v1).

### Testes e harness

`engine/test` (127 arq., 29.896 LOC) cobre todos os blocos do engine; `ui/test` (66 arq., 10.579) cobre widgets e modelos da VC e da aba Fixtures; `plugins/*/test` cobre artnet/enttecwing/midi/velleman. O fork **adicionou** testes para `fixturepatchmodel`, `fixturedefutils`, `fixtureeditordialog`, `rgbmatrixeditor` e removeu 445 linhas do teste de RGBScript JS. Para o oráculo: estes testes são uma **especificação executável** do comportamento por feature e podem gerar casos para o harness (ticket 02).

### Empacotamento (fora do escopo imediato)

`platforms/{linux,macos,windows,android,ios}` + `create-*.sh` (deb/rpm/AppImage/dmg/exe), `CMakePresets.json` + `build.sh` (fork), `check-licenses.sh`, `translate.sh`, `.github/` (CI/workflows + instruções/skills de agente).

---

## 7. O que é específico do fork (delta consolidado)

`git diff f442b9882..HEAD`: 183 arquivos, **+22.295 / −7.265** (inclui `.ts`, docs, build). Não commitado: 27 arquivos, **+1.844 / −98**. Por área:

| Área | +/− | O que mudou | Implicação para o oráculo/paridade |
|---|---|---|---|
| `ui/src` | +15.816 / −5.917 | overhaul de patch/fixtures (~4.5k), VC (grid, snap, global transition, speed factor, undo/redo não commitado), `app.ui`, revisões de diálogos | regras de patch e comportamento de VC divergem do upstream |
| `engine/src` | +1.086 / −180 | `rgblua.*` (626), RGBMatrix fase/velocidade/fade/flash, `doc.*` (overlap + `globalTransitionTime`), `function.cpp` (transição global), `genericfader.cpp`, `scene.cpp` (crossfade/`fadeout=tick`), `rgbalgorithm.h` (`setStepFloat`) | **semântica de DMX diferente do upstream em fades/LTP** |
| `plugins/artnet` | +1.016 / −285 (~900 é `.ts`) | autoconfig Easy Art-Net (unicast por universo, subnet, `SETTINGS_AUTOCONF`), `sendPoll()`, `nodeDiscovered`, normalização de IPv4-mapped | discovery/config são parte da paridade de campo |
| `resources/rgbscripts` | +245 / −38 | `sine.lua`, `test_script.lua`; `.js` comentados | corpus RGB efetivo |
| `engine/test` / `ui/test` | +156/−452 e +1.071/−16 | testes JS removidos; testes novos de patch/editor | especificação por feature |
| `fixtureeditor` | +330 / −110 | `fixturedefio` (compartilhado), `fixtureeditorclipboard`, `app` enxuto | fluxo de fixtures dentro do app |
| build/docs | +~1.400 | `CMakePresets.json`, `build.sh`, `AGENTS.md`, `docs/RGB-SCRIPTS-LUA.md`, `.github/skills`, `.vscode` | não é feature de produto |

**Onde o fork *não* mexeu** (paridade = upstream 4.14.x puro): E1/E2 no essencial, EFX, Show, Simple Desk, Monitor (exceto always-on-top), I/O plugins que não o Art-Net, editor de fixtures (exceto o `fixturedefio` extraído), webaccess, i18n.

**Ambos** (upstream com modificações do fork): `Doc`, `Function`, `Scene`, `GenericFader`, `RGBMatrix`, `RGBScriptsCache`, `FixtureManager`, `AddFixture`, `VirtualConsole`/`VCWidget`/`VCSlider`, `FixtureEditor`, build.

---

## 8. Essencialidade para o rig Art-Net ≤2 universos

**Sim — precisa na v1** (nada disso pode faltar para o app substituir o fork num show):

1. Tempo 50 Hz determinístico e engine de fades (E1) + universos/HTP-LTP/GM/blackout (E2).
2. Patch: fixture → universo/endereço, 1–2 universos, saída **Art-Net** (E3 + `artnet`).
3. **Scene** com fades e valores default (E4).
4. **Virtual Console**: Frame, SoloFrame, Button, Slider (Level/Playback/Submaster), Label, GrandMaster, páginas, bindings de tecla, estados (monitor/flash), modo edição + modo operação (C4).
5. **`.qxw` round-trip** (load+save sem perda) + autosave (C0/E1).
6. Operador: Blackout, Panic/stop-all, fade-and-stop-all (C0).
7. **Monitor** (valores DMX e/ou 2D) — para setup e diagnóstico em tempo real (C6). *Não produz saída, mas sem ele o técnico fica cego.*
8. **Simple Desk** — override manual por canal; é a rede de segurança quando algo dá errado no meio do show (C5).

**Sim, se o rig usar** (`Cond.`):

9. **Chaser** + **VC Cue List** se a operação for por cue list/teatro (E4 + C4 `vccuelist`). *Na prática: quase sempre sim.*
10. **EFX** se houver moving heads/scanners (E5 + C2/C4 `vcxypad`).
11. **RGBMatrix + Animation widget** se houver barras/painéis RGB (E6 + `vcmatrix`); no fork exige Lua e scripts `.lua`.
12. **Fixture groups / Channel groups / DMX dump** (C1/C8) se a operação usa grupos e gravar looks ao vivo.
13. **Editor de fixture embutido** se aparecer modelo novo no rig (C9).
14. **Show** (E7/C3) se houver programa cronometrado com áudio/vídeo.
15. **Collection** (E4) — barato e comum em projetos reais.
16. **Monitor "always on top"** (fork) se o operador quer o monitor fixo sobre outros apps.

**Não — faseável para depois** (não bloqueiam show): E1.31, MIDI/OSC/HID/OS2L/DMX USB/wings/OLA/SPI/GPIO, perfis de entrada e feedback, RDM, Script (comandos), áudio/áudio triggers/beat por áudio, vídeo, kiosk/overscan/detach, i18n, `webaccess`, import `.d4`, remap de fixtures.

---

## 9. Blocos candidatos a fase (política estreito-e-fiel, ADR-0002)

Cada fase tem **escopo fechado**, **gate no harness** (mesmos `.qxw`, DMX idêntico tick a tick; 50 Hz no piso) e o que ela destrava. Tamanho = LOC do alvo naquela área (referência de esforço, não estimativa de implementação).

### F0 — Alicerce: engine, oráculo e Art-Net (sem UI)

- **Escopo**: harness de conformidade (ticket 02) · `MasterTimer` 50 Hz + `Function`/fades (`FadeChannel`/`GenericFader`) · `Universe` (HTP/LTP, GM, defaults, modificadores) · patch mínimo (fixture → universo/endereço, overlap **incluído**) · loader/saver `.qxw`+`.qxf` (ticket 03) · **Art-Net out** (broadcast e unicast, 1–2 universos) · modos Design/Operate · blackout.
- **LOC de referência**: E1 (12.668) + E2 (5.216, parte) + E3 (parte) + `artnet` (2.564) ≈ 20k.
- **Depende de**: nada.
- **Gate**: `oracle-static.qxw` e `oracle-fade.qxw` (já no acervo do ticket 02) idênticos tick a tick; perfil de jitter/50 Hz no piso de hardware.
- **Riscos**: determinismo e *cold start* do timer; ordem HTP/LTP; valores default/patch dos canais; `fadeTime == 0` nunca acontecer no fork.

### F1 — Live mínimo: Scene + Virtual Console núcleo

- **Escopo**: Scene completa (fades por categoria, defaults, blend, **CrossFade/preGMValue do fork**, transição global) · VC: Frame/SoloFrame + páginas, Button, Slider (Level/Playback/Submaster), Label, Grand Master, bindings de tecla, blackout/panic, modo edição básico (selecionar/mover/redimensionar/snap)`*` · Operate/Design · salvar.
- **LOC de referência**: E4-Scene (1.496) + C4 núcleo (~12k dos 33k) + `vcproperties`.
- **Depende de**: F0.
- **Gate**: `.qxw` real do Eric com VC e scenes → DMX idêntico; teste de widget (estado monitor/flash) → DMX.
- **Riscos**: modelo de *input/priority* do widget injetando no barramento de faders; `GlobalTransition` (estado global); undo/redo da VC (working tree não commitado) — se ficar fora, o modo edição da web UI fica mais pobre que o fork.
- **`*` Nota**: "modo edição básico" pode ser cortado da F1 (corta ~40% da VC); sem ele, o operador não ajusta o workspace pela web — decisão do ticket 04.

### F2 — Operação por listas: Chaser, Collection, Cue List, Simple Desk

- **Escopo**: `ChaserRunner` (run order, tempo Time/Beats, crossfade, steps) · `Collection` · `CueStack` + widget Cue List (play/stop/pause/next/prev, side fader, notas) · Simple Desk (sliders por canal, reset, grupos de canais, playback sliders, cue stack, speed dials) · tap tempo/BPM manual.
- **LOC de referência**: E4 resto (~4.5k) + `vccuelist` (~3k) + C5 (3.748 + apoio).
- **Depende de**: F1.
- **Gate**: chaser com fade e batidas; cue list com crossfade; override do Simple Desk coexistindo com funções rodando.

### F3 — Patch e fixtures completos (overhaul do fork)

- **Escopo**: tabela de patch com endereço inline, matriz visual do universo (drag, overlap realçado, zoom), inspector, renumber/repack, grupos de fixtures e de canais, diálogo de adicionar fixture no fluxo do fork, reload a quente de `.qxf`, editor de fixture embutido (+ `fixturedefio` compartilhado).
- **LOC de referência**: C1 (12.551 + 2.833 ui) — engine já pago em F0/F1.
- **Depende de**: F1 (F0 para o modelo).
- **Gate**: suite de patch (endereços sobrepostos, remap); round-trip de `.qxf` editado.
- **Risco**: sobreposição de endereços (fork) é regra nova, não upstream.

### F4 — Monitor e diagnóstico

- **Escopo**: Monitor 2D (layout, unidades, intensidade/cor, fundo/imagem, fontes) + valores DMX por canal + "always on top" (fork) + `MonitorProperties` no `.qxw` · Address tool.
- **LOC de referência**: C6 (3.447) + `monitorproperties` (1.437) + `addresstool` (~625).
- **Depende de**: F1.
- **Gate**: layout persistido e leitura de valores ao vivo consistente com o fork.

### F5 — Movimento: EFX + XY Pad

- **Escopo**: 10 algoritmos, propagação, offsets por head, controle de dimmer/pan/tilt/zoom, preview, editor, widget XY Pad (+ presets, fixtures, propriedades).
- **LOC de referência**: E5 (2.700) + `efxeditor`/`efxpreviewarea` (2.313) + `vcxypad*` (~5.7k).
- **Depende de**: F1 (+F3 para seleção de fixtures/grupos).
- **Gate**: EFX por N ticks idêntico (ângulos acumulados são o ponto delicado).

### F6 — RGBMatrix (Lua) + Animation widget

- **Escopo**: motor de fase contínua 50 Hz + `SpeedMultiplier` + fade-out + flash LTP; **runtime Lua** com a mesma API dos scripts (`rgbMap`, `rgbMapStepCount`, propriedades, `setStepFloat`); carregamento de `.lua`; algoritmos Plain/Text/Image/Audio; editor com preview dirigido por fase; palette generator; widget Animation; atributos de estilo do RGBMatrix.
- **LOC de referência**: E6 (4.722, sem `rgbscript*`) + `rgbmatrixeditor`/`rgbitem`/`palettegenerator` (3.412) + `vcmatrix*` (~3.9k).
- **Depende de**: F1 (+F11/áudio para o algoritmo Audio).
- **Gate**: `sine.lua` e `test_script.lua` com `SpeedMultiplier` 1/2/0.5 idênticos tick a tick; matriz grande no piso de hardware a 50 Hz.
- **Risco alto**: dependência LuaJIT/lua-sys em Rust e semântica de float; corpus de scripts mínimo (só 2) — **pedir os scripts pessoais do Eric ao ticket 03**.

### F7 — Shows

- **Escopo**: Show/Track/itens (scene, chaser, EFX, RGBMatrix, Sequence, áudio, vídeo), `ShowRunner`, Show Manager (multitrack, timingstool), `Sequence` + dump para Sequence.
- **LOC de referência**: E7 (3.316) + C3 (6.080).
- **Depende de**: F1, F2, F5, F6 (+F8 para áudio/vídeo).
- **Gate**: show de exemplo com itens em trilhas → DMX idêntico por tick.

### F8 — Scripts e áudio

- **Escopo**: Script (comandos: start/stop function, wait/waitkey/waitfunction*, setfixture, blackout, label/jump, random) · áudio (decoder/renderer/capture, Audio function, áudio triggers da VC, beat por áudio/BPM, FFTW3 opcional) · OS2L/beats.
- **LOC de referência**: E8 (2.184) + E9 (7.164) + `audioeditor`/`audiobar`/`vcaudiotriggers*` (~2.4k).
- **Depende de**: F1 (+F7 se dentro de shows).
- **Gate**: script com waits e disparos de função; áudio toca e o trigger dispara no mesmo tick.
- **Risco**: pilha de áudio nativa (QtMultimedia vs. alternativas em Rust); `systemcommand` = execução de processo (segurança).

### F9 — Entradas externas, demais plugins, utilitários e rede

- **Escopo**: plugins MIDI/OSC/HID/dmxusb/enttecwing/E1.31/OLA/loopback/udmx/peperoni/velleman/spi/gpio · perfis de entrada + editor + feedback + hotkeys · RDM · DMX dump (Scene/Chaser/Sequence/VC button/slider com máscara) · remap de fixtures · import `.d4` · `webaccess` como referência (ou "UI remota" futura) · i18n · kiosk/overscan/detach.
- **LOC de referência**: plugins não-Art-Net (~35.6k) + C7 (4.448) + C8 (4.721) + `webaccess` (8.547).
- **Depende de**: F1..F8 (itens independentes entre si; fatiar por hardware real do Eric).
- **Gate**: por plugin, com o hardware/destino correspondente (o harness só cobre Art-Net; os outros precisam de outro gate — provavelmente comparar o que o engine recebe/emite, não o meio).

### Notas de sequenciamento

- F0–F2 são o **núcleo irreduzível** para substituir o fork num show — e o corte exato (ex.: Simple Desk dentro ou fora, edit mode dentro ou fora) é do **ticket 04**.
- F3–F6 são "por hardware": cada um destrava um tipo de rig/acessório. Podem ser reordenados conforme o próximo show do Eric.
- F7–F9 são de longo prazo; nada neles bloqueia o uso real.
- Todo bloco tem gate próprio; a tentação de "adiantar" EFX/RGB/Show antes de F1 fechar contraria a política estreito-e-fiel.

---

## 10. Incógnitas e dependências (para os tickets seguintes)

1. **Quais tipos de função o(s) rig(s) usam ao vivo** (Chaser/Cue List? EFX? RGBMatrix? Show?) — determina se F2/F5/F6/F7 entram na v1. **Insumo para o ticket 04** (é o ticket que faz o corte com o Eric).
2. **Os scripts `.lua` pessoais do Eric** (fora do repo? o fork só traz 2) — determinam o corpus do RGBMatrix e a API Lua que o engine Rust precisa suportar. **Insumo para o ticket 03**.
3. **Workspaces `.qxw` reais** — o acervo em `02-poc/` tem dois arquivos sintéticos; o inventário de campos do fork (`SpeedMultiplier`, `GlobalTransition`, `Grid`, sobreposições) precisa de arquivos reais. **Ticket 03**.
4. **Como capturar entradas** para o oráculo nos blocos que não geram DMX (Monitor, patch, editor de fixture): provavelmente comparar estado serializado (`.qxw` normalizado), não DMX. Decisão de desenho do harness. **Ticket 02/05**.
5. **Modelo de tempo/limites no piso de hardware** (Windows 10 ~2015 e macOS antigos) — quanto do jitter do fork é reproduzível/necessário. **Ticket 05**.
6. **Reuso do hub Rust do `easy-artnet-interface`** para a autoconfiguração (mapa, "Not yet specified") — o lado C++ só faz discovery + unicast por universo; verificar o que o hub oferece antes de desenhar.
7. **Acessibilidade/1 operador por máquina**: `webaccess` mostra que a UI web funciona com WebSocket; falta definir a taxa de atualização e o que a UI precisa assinar (ticket 06).
8. **`dummy` plugin** aparece com código mas sem `add_subdirectory` no `plugins/CMakeLists.txt` — confirmar se é feature ativa antes de incluí-lo em qualquer fase.

---

## Apêndice A — maiores arquivos (para conferência dos blocos)

**engine/src (código)**: `function` 2.500 · `doc` 2.171 · `inputoutputmap` 2.170 · `universe` 1.995 · `fixture` 1.988 · `rgbmatrix` 1.866 · `efx` 1.817 · `qlcchannel` 1.584 · `monitorproperties` 1.437 · `qlcpalette` 1.403 · `script` 1.295 · `scene` 1.262 · `chaserrunner` 1.083 · `chaser` 1.043 · `cuestack` 964 · `avolitesd4parser` 953 · `qlcinputprofile` 896 · `efxfixture` 883 · `qlcfixturedef` 871 · `qlccapability` 870 · `rgblua` 626 · `sequence` 474 · `show` 762 · `rgbaudio` 381.

**ui/src (código)**: `fixturemanager` 2.861 · `rgbmatrixeditor` 2.519 · `chasereditor` 2.350 · `sceneeditor` 2.145 · `app` 2.115 · `simpledesk` 2.066 · `efxeditor` 2.006 · `functionwizard` 1.892 · `inputoutputpatcheditor` 1.647 · `inputprofileeditor` 1.536 · `rdmmanager` 1.321 · `addfixture` 1.301 · `fixtureremap` 1.279 · `functionmanager` 1.173 · `ctkrangeslider` 1.062 · VC: `virtualconsole` 3.493 · `vcslider` 2.705 · `vcwidget` 2.423 · `vccuelist` 2.266 · `vcframe` 1.884.

**Fork (novos arquivos)**: `patchgridwidget` 819+158 · `fixturepatchmodel` 471 · `fixtureinspector` 667+251 ui · `patchrenumber` 543+159 ui · `fixtureeditordialog` 404 · `fixturedefwatcher` 317 · `fixturedefutils` 155 · `rgblua` 626 · `fixturedefio` 159 · `configureartnet` ~170 · `app.ui` 300.

## Apêndice B — plugins, resumo

`artnet` 2.564 (Sim) · `E1.31` 1.943 · `dmxusb` 7.214 · `hid` 5.616 · `midi` 5.286 · `peperoni` 3.799 · `enttecwing` 1.895 · `osc` 1.784 · `gpio` 1.119 · `ola` 986 · `spi` 725 · `udmx` 678 · `os2l` 544 · `uart` 550 · `loopback` 319 · `velleman` 289 · `dmx4linux` 212 · `dummy` 495 (não adicionado ao build) · `interfaces` 1.819.
