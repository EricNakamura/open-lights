# Arquitetura do engine Rust

> Ticket: [05-arquitetura-engine-rust.md](../issues/05-arquitetura-engine-rust.md) · Status: rascunho para confirmação · Data: 2026-11-16
>
> **Fontes**: research/02 (oráculo), 03 (corpus), 05-tempo-50hz, 05-luajit, 05-artnet; inventário 01; ADR-0001/0002/0003; corte da v1 (ticket 04).

## 0. Objetivo e restrições

Desenhar o engine Rust do Open Lights com o gate do ADR-0002: **DMX idêntico tick a tick** no harness de conformidade, com faseamento **estreito-e-fiel**. Restrições fixadas:

- **v1 = operar** (ticket 04): F0 (engine 50 Hz, universos/fades, patch mínimo, `.qxw`/`.qxf` round-trip semântico, Art-Net out, harness) + F1-operação (Scene + VC) + RGBMatrix-Lua rodando + Simple Desk/Monitor básicos.
- **App**: processo local por máquina, shell Tauri-like + UI React (ADR-0003); piso ~2015 / 4–8 GB / Windows 10 **1803+** (timers de alta resolução; máquina antiga real revalida depois) + macOS.
- **Sem oráculo no Windows**: paridade roda no macOS/CI (o engine é determinístico por tick; o CSV do oráculo grava a linha do tempo) — Windows valida relógio (soak) e smoke.
- **Lua**: sandbox + watchdog por frame (decisão do Eric), JIT por padrão com fallback automático para `jit.off()`.
- **Art-Net**: autoconfig casando **por universo anunciado** (NetSwitch/SubSwitch/SwOut) com aviso, caindo no comportamento do fork quando nada casar (decisão do Eric).

## 1. Filosofia: porte estrutural do núcleo semântico

O **núcleo semântico** (modelo de faders, prioridades HTP/LTP, ciclo de vida das funções, ordem intra-tick, pipeline pós-GM) **espelha deliberadamente a decomposição do C++** — mesmo quando isso não é o Rust mais idiomático. É o preço (consciente) da paridade tick a tick: o harness compara comportamento, e desvios estruturais escondem desvios semânticos.

Fora do núcleo, idiomas Rust: erro/Result nas fronteiras, testes de unidade comuns, parser por biblioteca XML, app, ferramentas. O que **não** se faz: "melhorar" a semântica do núcleo (ex.: arredondar fades, reordenar ticks, trocar LTP por outra regra). Divergências só entram quando o fork falha em silêncio — e aí ficam explícitas e com aviso (ex.: autoconfig por universo; interface por `Name` com aviso).

→ Vira **ADR-0004** quando este desenho for confirmado.

## 2. Layout do workspace (monorepo)

```
packages/
  engine/        # núcleo sem I/O e sem UI: tick, funções, universos, fixtures, .qxw/.qxf, lua
  artnet/        # módulo Art-Net (saída/entrada + autoconfig) — único plugin da v1
apps/
  cli/           # runner headless: carrega .qxw, roda N ticks, grava captura (harness/soak)
  desktop/       # binário Tauri: hospeda o engine + UI (o protocolo é do ticket 06)
  viewer/        # tela viva do Art-Net
  conformance/   # comparador do harness: replay, diff por frame, golden de datagrama
ui/              # frontend React + Vite
resources/       # dados reusados do fork: 1730 .qxf, scripts .lua, schemas XSD
```

Regra YAGNI: **um único módulo de I/O na v1** (`artnet`), com a costura mínima para os futuros (F9) — sem trait de plugin genérico agora.

## 3. Tempo e determinismo

**O engine não conhece relógio.** Ele recebe por tick:

```
Tick { index: u64, period_ms: u32 /*20*/, frame_dt_ms: f64 /*decorrido real*/, beat: Option<BeatInfo> }
```

e devolve a escrita de DMX. Quem dorme é só o **driver**:

- **Driver real**: `sleep_until` artesanal (std só tem `sleep`; ~6 linhas) com **deadline absoluto + re-base**, espelhando a política unix do fork (`finish += period; late → roda já e re-baseia`). **Sem catch-up com rajada** (a política do fork sob carga: ~45 Hz sem rajada).
  - Windows: `timeBeginPeriod(1)` + waitable timer de alta resolução (1803+). A política de re-base vale **em todas as plataformas** — o fork no win32 (timer queue sem re-base, com sobreposição possível) fica deliberadamente divergente; sem oráculo Windows, ninguém depende daquela semântica.
  - macOS: thread do engine em QoS user-interactive (o estudo mediu **~95 ms/tick** em background QoS — App Nap precisa ser neutralizado).
- **Driver virtual** (testes/harness): `frame_dt_ms` fixo (20 ms) **ou replay da linha do tempo do oráculo** (o CSV do ticket 02 grava `host_ns` — as rampas replicam o que o C++ viu).

Contrato de diff (do ticket 02): platôs byte-idênticos por **índice de frame**; rampas com tolerância `max(1, ceil(LSB/ms × 10 ms))`; taxa/jitter é métrica de soak, não gate. O comparador está em `apps/conformance` (contrato §4.3 codificado).

**Divergência deliberada (decisão de 2026-11-16)**: o C++ mede `elapsedMs` **por universo** (threads separadas, com skew); o engine Rust usa **um `frame_dt_ms` por frame para todos os universos** — single-thread e determinístico. Hoje só o universo 1 está patcheado no corpus, então a diferença é invisível na prática.

Ordem intra-tick (espelha o C++; validada pelo harness): beats → `tick` das funções → `writeDMX` das DMXSources (funções + VC) → serviço dos universos (drain de faders com `elapsedMs` medido → escrita → sinal de saída).

## 4. Modelo de dados e `.qxw`

**Contrato de round-trip (do corpus, ticket 03):** R1 idempotência semântica (segunda escrita estável), R2 equivalência DMX, R3 mesmos avisos, R4 preserva o que o fork preserva (ids com buracos, etc.), **R5 conteúdo legível-mas-não-modelado volta como XML opaco** (Monitor, Palette, Chaser/EFX/Show/… — cada fatia "promove" um elemento de opaco a modelado).

- **Parser**: biblioteca XML (quick-xml) + captura de **subdocumentos crus** por subárvore desconhecida; reemissão estável (a segunda escrita do Open Lights é byte-estável — R1). Tabela de aceitação/perdas e os 21 casos de canto: corpus §4.2/§4.3 (referência normativa).
- **Modelo v1 tipado**: `Workspace/Creator/Engine` (InputOutputMap, Fixture, FixtureGroup, ChannelsGroup, Palette*, Function*), `Scene` e `RGBMatrix` modelados; `VirtualConsole` (Frame, Button, Slider, SpeedDial, Label, Properties+Grid, Appearance, WindowState, Input) e `SimpleDesk` vazio. `*` Palette fica opaco na v1.
- **Preservação de ids** exatamente como o arquivo (sem renumerar); `UINT_MAX` = id inválido.
- **`.qxf`**: catálogo de presets de canal (~74) e de capability **portados verbatim**; resolução usuário → sistema (índice próprio substitui `FixturesMap.xml`) → pasta do projeto; modo ausente degrada como o fork (dimmer genérico + aviso).
- **Scripts RGB**: carregados por **nome declarado** (`name = "…"`), usuário sobre sistema; `apiVersion > 0`.

## 5. Funções (motor)

Trait `Function` espelhando o C++: `preRun / run(tick) / postRun / writeDMX(tick, universes) / clone / XML`, com `fadeIn/Hold/fadeOut/duração`, blend, flash, beats.

- **v1 modelado**: `Scene` (fades por categoria, defaults, blend, **CrossFade/preGMValue do fork**, fade mínimo de 1 tick, **transição global** sobrepondo funções não-flash) e `RGBMatrix` (fase contínua 50 Hz, `SpeedMultiplier`, fade-out, flash que não sobrescreve por padrão).
- **Opaco na v1**: Chaser/Sequence/Collection/Script/EFX/Show/Audio/Video (voltam intactos no save; promovidos em fases seguintes).
- Faders: porta estrutural de `FadeChannel`/`GenericFader` (a regra "fade nunca é 0" do fork incluída).

## 6. Universos e saída

`Universe` (512 canais; HTP/LTP pelo grupo do canal; Grand Master com modos; valores default; modificadores; `preGMValue`/`postGMValue`; blend modes para uso futuro). Saída **pós-GM** por frame de universo, com `usedChannels` e detecção de mudança.

**Módulo Art-Net** (spec completa em research/05-artnet.md):

- Subconjunto: **ArtDmx** (envio) + **ArtPoll/ArtPollReply** (descoberta); ArtSync/sACN fora (o fork não emite; o firmware ignora).
- Modos do fork no fio: `Standard` (on-change + refresh 2 s), `Full` (todo frame, 512 bytes), `Partial` (enxuto) — layout byte a byte com as quirks de `Sequence` (1→255; 0 para universo ≥4).
- **Autoconfig Easy ArtNet**: regras do fork + a decisão do Eric — **casar por universo anunciado** (NetSwitch/SubSwitch/SwOut), aviso quando cair no comportamento antigo; nunca sobrescreve IP definido pelo usuário; não persiste no `.qxw`.
- Interface de saída: resolver por `Name` (IP) → fallback por `Line` (índice) **com aviso** quando divergir.
- Implementação direta (~250–350 linhas); `artnet_protocol` só como dev-dependency para teste diferencial; **golden do datagrama cru** no harness (melhoria barata apontada no 05-artnet).
- 8 garantias ao harness (bind não derruba saída, etc.): 05-artnet §2.

## 7. I/O: costura mínima

`artnet` expõe: `OutputSink` (escreve frame de universo) + descoberta/config. O app liga universos → patches → sinks. Na v1 não há trait de plugin dinâmico nem entrada (mouse/teclado é UI, não plugin). F9 generaliza quando existir o segundo plugin.

## 8. Lua (RGBMatrix)

- **Binding**: `mlua` 0.12 + feature `luajit` + `vendored` (LuaJIT estático; caminho MSVC próprio). Fidelidade provada: 200/200 frames idênticos nos scripts do corpus.
- **macOS**: build LuaJIT com `LUAJIT_ENABLE_OSX_HRT` (hardened runtime; receita assinada provada) e **fallback automático para `jit.off()`** se o JIT falhar em runtime — números idênticos nos scripts conhecidos. Windows/Linux: JIT normal.
- **VM nova por RGBMatrix** (como o fork); cache de scripts por nome declarado.
- **Sandbox (divergência deliberada, decisão do Eric)**: abre base/math/string/table/coroutine (+ `jit` para controle); **fecha `io`/`os`/`ffi`/`debug`/`package`**. O fork não sandboxa nada — registrar como divergência intencional na direção segura.
- **Watchdog por frame**: orçamento de tempo por avaliação; estouro → aviso + mantém o frame anterior (mesma política de erro do fork), sem travar o tick. Mecanismo exato (hook de contagem do LuaJIT vs custo no JIT) → **spike na construção**; se o hook degradar o JIT, o watchdog vira aviso pós-frame com fallback ao comportamento do fork.
- Erros de script: logar + manter frame anterior (paridade).
- API exata (tabela completa em research/05-luajit §1) e a correção do corpus: adicionar ao diff um **script sensível a borda** (`test_script.lua` já diverge com 1 ULP em 43/200 frames; `sine.lua` não).

## 9. App e integração (stub — o ticket 06 fecha)

Processo único: o binário Tauri (Rust) hospeda o engine numa thread dedicada; a UI React conecta pelo protocolo local a definir no ticket 06. Restrições que o 06 herda daqui:

- widgets da VC leem/injetam no engine **por tick** (não por request/response);
- taxa de atualização da UI é desacoplada do tick (subscribe com coalescência);
- 1 operador por máquina; modos Design/Operate portados;
- macOS: neutralizar App Nap/QoS para a thread do engine (ver §3).

## 10. Verificação (o harness)

- **Comparador**: replay por índice de frame; platôs exatos + tolerância de rampa; **self-test via `Sequence`** (não confundir frame perdido de rede com divergência); golden de datagrama cru; R1/R3 de round-trip como testes baratos.
- **Soak de relógio**: 50 Hz sustentado (medição local já: 50,04 Hz); Windows 1803+ entra depois com timers de alta resolução.
- **Gates por feature** (ADR-0002): F0 = `oracle-static`/`oracle-fade` + corpus real; F1 = `Legacy.qxw` inteiro em modo operação.
- Corpus de Lua ganha um script sensível a borda (§8).

## 11. Riscos e pendências

1. **Windows antigo real ainda não testado** (só doc): revalidar quando a máquina do piso aparecer; caminho crítico = timers de alta resolução.
2. **Build MSVC do mlua/LuaJIT não testado** (só inspeção): spike no início da construção.
3. **Ordem intra-tick exata** do fork (inclusive threading dos universos) só será *provada* pelo harness — é o primeiro gate do F0.
4. **Performance de RGBMatrix grande no piso** (com JIT) não medida.
5. **Watchdog do LuaJIT** (§8) pode conflitar com o JIT — tem plano B.

## Fontes

research/02-oraculo-de-conformidade.md · research/03-corpus-qxw.md · research/05-tempo-50hz.md · research/05-luajit.md · research/05-artnet.md · research/01-inventario-de-features.md · docs/adr/0001..0003 · issues/04-fatia-v1.md
