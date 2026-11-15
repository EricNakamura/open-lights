# Modelo de tempo do engine Rust: 50 Hz, relógio real e relógio virtual

Ticket: input para o **05 — Arquitetura do engine Rust** (`issues/05-...`, ainda não aberto).
Alvo lido: fork `/Users/ericbafa/www/qlcplus-LEGACY`, rev `93dbe6f7c`, somente leitura.
Máquina de medição: darwin arm64 (`machdep.cpu.brand_string = Apple A18 Pro`, `kern.hv_vmm_present = 0`, load 1,7–2,0 durante as medições) — **só macOS**; nada aqui foi medido em Windows.

**Legenda de confiança** — **[L]** lido no código do fork · **[M]** medido nesta máquina nesta sessão · **[DOC]** doc oficial (link ou arquivo:linha citado) · **[D]** desenho/proposta · **[?]** não verificado, precisa de decisão ou medição.

---

## Gist

1. **[L]** O fork tem **50 Hz configuráveis** por um QSettings escondido (`mastertimer/frequency`, lido uma vez no construtor do `MasterTimer`; `s_tick = 1000/frequency`, divisão **inteira**, hoje 20 ms). Esse valor **vaza para a semântica das funções** (espera de Script, velocidade de Scene/EFX, fase da RGBMatrix), não é só taxa de saída.
2. **[L]** O loop do UNIX é um **loop de deadline absoluto**: `finish += 20 ms` fixo, dorme o resto, e em atraso **roda o tick imediatamente e re-baseia o deadline para "agora"** — sem catch-up acumulado, sem rajada.
3. **[L][DOC]** O timer do Win32 é um `CreateTimerQueueTimer` periódico de 20 ms com callback no **thread pool**: não há deadline, nem re-base, e o doc da Microsoft diz que o callback é chamado a cada período *mesmo que o anterior não tenha terminado* → ticks podem **sobrepor-se** e o atraso não é corrigido. Confirma a suspeita do ticket 02: **Win32 não faz catch-up**; e vai além (pode rodar dois ticks ao mesmo tempo).
4. **[M]** Nesta máquina os sleeps são **grosseiros**: `nanosleep(20 ms)` volta p50 **+4,5 ms** atrasado (`mach_wait_until` igual). Mesmo assim o loop do fork mantém **19,985 ms p50 (50,04 Hz)** — porque o *overshoot constante cancela* num loop de deadline absoluto. Sleep relativo repetido, medido: **24,57 ms (40,7 Hz)**.
5. **[M]** Spin é exato (p50 **+0,2 µs**), mas um spin *menor que o overshoot* não conserta a fase (com 1 ms de spin: +3,0 ms em vez de +3,9 ms) e custa ~5% de um núcleo por ms. **Recomendação: sem spin por padrão.**
6. **[D]** Desenho: **o engine não conhece relógio**. Ele recebe por tick `{ índice, period_ms, frame_dt_ms, beat }` — onde `frame_dt_ms` é o **tempo real decorrido desde o frame anterior** (o único lugar onde wall-clock entra nos valores DMX, exatamente como o fork) — e devolve os 512 canais de cada universo. O **driver** (produção) é o único que tem `Instant` e sleep; nos testes/harness o driver é um laço com `dt` fixo de 20 ms ou **com a linha do tempo medida no oráculo** (replay).
7. **[D]** Um único thread de engine (tick → funções → faders → GM/blackout → dump → Art-Net). Isso elimina o handoff do fork `tickReady --Qt::QueuedConnection--> Universe` (que **passa pelo event loop da main thread**, §2.4) e a coalescência que faz o oráculo perder ~1 frame em 250. Em troca, o harness só aceita runs do oráculo **sem gap de `Sequence`** (já é a regra do ticket 02 §5.3) — nesses runs cada lado tem 1 frame por tick e o alinhamento por índice de frame continua valendo.
8. **[D]** Política de catch-up: **replicar o fork** (§5.5) — tick atrasado roda imediatamente, deadline re-baseia para agora, nenhum backlog, nenhuma rajada. Medido com sobrecarga sintética: 45,0 Hz sem rajada (vs 49,7 Hz de um catch-up "que mantém a fase", que emite ticks colados).

---

## 1. Método e o que foi verificado

| Fonte | Como | O que sai daí |
|---|---|---|
| `engine/src/mastertimer*.{cpp,h}` | leitura integral | clock, sleep, atraso, catch-up, frequência |
| `engine/src/universe.cpp` / `universe.h` | leitura das partes relevantes | o segundo relógio (fade em ms reais), coalescência, `min 1 ms` |
| `engine/src/fadechannel.cpp`, `genericfader.cpp` | leitura | aritmética do fade (inteiro de ms, truncamento) |
| `engine/src/rgbmatrix.cpp`, `script.cpp`, `scene.cpp`, `chaserrunner.cpp`, `cuestack.cpp`, `efxfixture.cpp`, `showrunner.cpp` | grep por `MasterTimer::tick()` / `frequency()` | onde o tick e a frequência viram semântica de função |
| `ui/src/app.cpp`, `main/` | leitura | throttling no Win11; onde vive o QSettings |
| docs Microsoft + fontes do Rust std + `spin_sleep` 1.3.3 + guia de energia da Apple | web | o que as APIs prometem |
| **medições próprias** (Python/ctypes, `nanosleep`/`mach_wait_until`/spin) | script inline (§3) | overshoot de sleep desta máquina, loop do fork, overrun, QoS |
| PoC do ticket 02 (`research/02-oraculo-de-conformidade.md`, CSVs em `02-poc/`) | dados já existentes | jitter real do fork medido por Art-Net |

Onde o ticket supunha `engine/src/doc.cpp` para o QSettings `mastertimer/frequency`: **não existe** — grep em toda a árvore acha a chave só em `mastertimer.cpp:40,73-79`, sem nenhum escritor (é uma chave manual, sem UI).

---

## 2. O fork, por plataforma

### 2.1 Constantes, configuração e onde elas vazam **[L]**

- `#define MASTERTIMER_FREQUENCY "mastertimer/frequency"` (`mastertimer.cpp:40`); padrão `s_frequency = 50`, `s_tick = 20` (`:44-45`).
- Lida **uma vez**, no construtor: `QSettings settings; var = settings.value(...); if valid → s_frequency = var.toUInt(); s_tick = uint(1000.0/s_frequency)` (`:73-79`). São **estáticas** — não há reconfiguração em runtime.
- `s_tick` é divisão **inteira**: 50 → 20 ms; 44 → 22 ms (45,45 Hz efetivos); 60 → 16 ms (62,5 Hz efetivos). Qualquer frequência futura precisa replicar essa conta.
- QSettings do fork: `org = "qlcplus"`, domínio `qlcplus.org`, `applicationName = APPNAME` (`ui/src/app.cpp:116-118`).
- Onde `tick()`/`frequency()` vira **semântica** (não taxa de saída): `Function::incrementElapsed()` soma `MasterTimer::tick()` (`function.cpp:1113-1123`), consumido por Scene/Chaser/CueStack/EFX/RGBMatrix/Script/Show (`chaserrunner.cpp:563,810`; `cuestack.cpp:541`; `efxfixture.cpp:459`; `rgbmatrix.cpp:817-819`; `scriptrunner.cpp:493,513`); conversões de "beats" em ms (`scene.cpp:631-632`, `efx.cpp:1073,1074,1080`); fase da RGBMatrix (`rgbmatrix.cpp:765,777`); espera do Script em contagem de ticks (`script.cpp:664`).

### 2.2 Loop do unix (macOS/Linux) **[L]**

`mastertimer-unix.cpp:83-208`, thread própria (`MasterTimerPrivate : QThread`, `mastertimer-unix.h:38-59`), **sem** prioridade elevada (nada de `SCHED_FIFO`/`setPriority`).

- Clock: macOS/iOS `host_get_clock_service(SYSTEM_CLOCK)` + `clock_get_time` (= `mach_absolute_time`); resto `clock_gettime(CLOCK_MONOTONIC)` (`:43-45,113-117`).
- `nsTickTime = 1e9 / frequency()` (`:93`) → 20 000 000 ns.
- Deadline absoluto: `finish += nsTickTime` no topo do laço (`:132-133`), `current` medido (`:136`).
- **Ramo de atraso** (`:148-162`): se `finish <= current` → loga `"MasterTimer is running late!"`, chama `timerTick()` **sem dormir**, re-baseia `finish = agora` (recalibra) e `continue`. Não acumula backlog, não emite rajada.
- Senão: `sleepTime = finish - current` e `nanosleep` com retry em `EINTR` (`:167-183`; a condição do `while` usa `tv_nsec > 100` do pedido, não do restante — bug benigno) e depois `timerTick()` (`:207`).
- `#if 0` (`:185-205`): uma espera de CPU cheia (últimos ~100 ns) existe no código mas está **desligada**.
- Consequência do desenho (confirmada por medição, §3.3): um overshoot **constante** do sleep é absorvido (o próximo sleep encurta); a **taxa** se mantém, o que muda é a **fase** (todos os ticks deslocados pelo overshoot) e o jitter ocasional; quando o atraso passa de um período inteiro, o ramo de atraso roda o tick imediatamente e re-baseia — o tick "perdido" vira um intervalo de ~2 períodos.

### 2.3 Loop do Win32 **[L][DOC]**

`mastertimer-win32.cpp:67-130`:

- `timeGetDevCaps` → `m_systemTimerResolution = MIN(MAX(ptc.wPeriodMin, tick()), ptc.wPeriodMax)` → `timeBeginPeriod(...)` (`:72-88`). Ou seja, o fork **já pede resolução de ~1 ms** no Windows.
- `CreateTimerQueueTimer(&handle, NULL, callback, this, 0, tick() /*20 ms*/, WT_EXECUTELONGFUNCTION)` (`:90-96`): timer **periódico de cadência fixa no kernel**, callback chamado de uma thread do pool (`:127-130` → `MasterTimer::timerTick()`).
- **Não há deadline, nem medição de atraso, nem re-base** — nada equivalente a `compareTime`/`nanosleep`. É a confirmação pedida: **o timer Win32 não faz catch-up**.
- [DOC] MS Learn, `CreateTimerQueueTimer`: *"The callback is called every time the period elapses, **whether or not the previous callback has finished executing**. Callback functions are queued to the thread pool."* → (a) atraso não é corrigido, (b) **callbacks podem sobrepor-se** se um tick demorar > 20 ms (dois `timerTick()` em paralelo — o `MasterTimer` não tem mutex de tick; só a fila de funções tem `m_functionListMutex`). (c) O mesmo doc: tempo em suspensão/hibernação **não** conta para o período.
- `stop()` usa `DeleteTimerQueueTimer(..., INVALID_HANDLE_VALUE)` (`:114`), que espera o callback terminar.
- Mitigação de plataforma que o fork já faz, no lado da UI: `SetProcessInformation(ProcessPowerThrottling, IGNORE_TIMER_RESOLUTION, StateMask=0)` (`ui/src/app.cpp:296-302,333-369`) — necessário porque, [DOC] MS Learn `timeBeginPeriod`, *"Starting with Windows 11, if a window-owning process becomes fully occluded, minimized, or otherwise invisible or inaudible to the end user, Windows does not guarantee a higher resolution than the default"*.

### 2.4 Dois relógios, e a passagem tick → frame **[L]**

- **Funções** avançam por **contagem de ticks** (`incrementElapsed`), **fades** avançam por **ms reais**: `Universe::run()` mede `nsecsElapsed()` por frame e passa `elapsedMs` para `GenericFader::write`/`FadeChannel::nextStep` (`universe.cpp:364-394`; arredondamento `(ns+500000)/1000000`, **mínimo 1 ms** `:384-388`). `FadeChannel` acumula em **inteiro de ms** e trunca o valor em `uchar` (`fadechannel.cpp:375-405`). Ou seja: **só o `elapsedMs` do frame é wall-clock-dependente**, e ele é *load-bearing* (inteiro arredondado).
- Dispatch: `emit tickReady()` no **fim** de `timerTick()` (`mastertimer.cpp:160`) → `connect(tickReady, SLOT(tick()), Qt::QueuedConnection)` por universo (`inputoutputmap.cpp:160,167`) → `Universe::tick()` **coalesce**: só libera o semáforo se estiver vazio (`universe.cpp:313-318`) → `Universe::run()` drena (`:364-394`, timeout `2*tick` = 40 ms; no caminho do timeout o `elapsedTimer` **não** é reiniciado, então o próximo frame carrega o intervalo inteiro).
- Detalhe estrutural: `Universe` é subclasse de `QThread` **sem `moveToThread`** (grep global: só `chaser.cpp:626`, `audio.cpp:364`, `vimeoprovider`/`qmlui`). Logo a afinidade do objeto é a **main thread**, e `Universe::tick()` — a liberação do semáforo de cada universo — **executa no event loop da main thread**. É por isso que uma UI ocupada vira frame perdido (o gap de `Sequence` medido no ticket 02) e por isso a coalescência existe.

### 2.5 Resumo unix × win32 **[L]**

| | macOS/Linux (`mastertimer-unix.cpp`) | Windows (`mastertimer-win32.cpp`) |
|---|---|---|
| Clock | `mach_absolute_time` / `CLOCK_MONOTONIC` | nenhum (o kernel agenda) |
| Sleep/dispatch | `nanosleep` até deadline absoluto | `CreateTimerQueueTimer` periódico, callback no thread pool |
| Deadline recalculado? | sim, `finish += nsTickTime`; re-base em atraso | **não** |
| Tick atrasado | roda **imediato**, re-baseia para agora | já foi enfileirado pelo kernel; pode **sobrepor-se** ao anterior |
| Resolução do sistema | inerente ao SO | `timeBeginPeriod(MIN(MAX(periodMin, tick), periodMax))` |
| Frequência/`s_tick` | iguais | iguais |
| Frame loss | coalescência do semáforo (tick vira 1 frame) | idem + possível concorrência no tick |
| Prioridade da thread | nenhuma | nenhuma |

### 2.6 Consequências para a paridade **[L][M]**

1. Só o `elapsedMs` do frame é dependente de relógio real → **é o único ponto onde a paridade tick a tick é "fuzzy"** e onde a política de tolerância do ticket 02 (§4.3) atua.
2. Como a taxa do fork se mantém por deadline absoluto (e não por "N ticks = N × 20 ms"), o harness **não pode** tratar tick como tempo: a linha do tempo é o índice de frame (§2.4 do ticket 02, §4.1/§4.2 de lá).
3. O oráculo em Windows **não reproduz** o comportamento do oráculo em macOS sob carga (sem re-base, com possível sobreposição). O harness não pode comparar engines assumindo equivalência dos dois oráculos; ele compara Rust × oráculo **na mesma máquina**.

---

## 3. Medições nesta máquina (macOS arm64) **[M]**

Scripts inline (`python3 -c`, sem arquivos), reimplementando exatamente o *shape* do loop do fork com `libc.nanosleep`/`mach_wait_until`; `perf_counter_ns()` para medir. Não é Rust, não é o fork: é a **mesma syscall** no mesmo dispositivo, para caracterizar o ambiente.

### 3.1 Sleeps do SO

| Chamada | n | min | p50 | p95 | p99 | max |
|---|---|---|---|---|---|---|
| `libc.nanosleep(20 ms)` | 150 | +69,8 µs | **+4542,5 µs** | +5060,2 µs | +5432,7 µs | +8764,7 µs |
| `mach_wait_until(+20 ms)` | 150 | +49,4 µs | **+4568,3 µs** | +5035,8 µs | +5050,6 µs | +5052,7 µs |
| spin (`while perf_counter<deadline`) 20 ms | 200 | +0,1 µs | +0,2 µs | +0,5 µs | — | +5,3 µs |
| spin 200 ms | 30 | +0,1 µs | +0,4 µs | +2,0 µs | — | +2,2 µs |
| `nanosleep(20 ms)` em thread com **QoS background** (`pthread_set_qos_class_self_np(0x09)`) | 100 | +45,9 ms | **+94,6 ms** | +99,2 ms | — | +100,1 ms |

Leitura: neste dispositivo os sleeps atrasam ~25% de forma **sistemática** (não é carga: o spin é exato e o load era ~2), `mach_wait_until` não é melhor que `nanosleep`, e uma thread marcada "background" dorme ~5× o pedido. QoS `user-interactive` explícito **não** mudou o overshoot (4,6 ms) — o overshoot desta máquina é do SO, não da classe de prioridade.

### 3.2 O loop do fork (reimplementado), 100 ticks

| Variante | período p50 | p95 | max | fase (tick − deadline) p50 | ramo "late" | cpu |
|---|---|---|---|---|---|---|
| A) sleep **relativo** de 20 ms repetido | **24,57 ms** (40,7 Hz) | 25,07 ms | 25,09 ms | — | — | 0,00 s |
| B) **deadline absoluto** + `+= 20 ms` (fork) | **19,985 ms** (50,04 Hz) | 23,91 ms | 24,85 ms | +3,89 ms | 0/100 | 0,06 s |
| C) B + spin tail de 1 ms | 19,999 ms | 22,64 ms | 23,69 ms | +3,01 ms | 0/100 | 0,06 s |

Overshoot **constante cancela**: B mantém a taxa apesar dos +4,5 ms de cada sleep (o sleep do tick seguinte encurta), ao preço de uma **fase** fixa e do jitter ocasional (p95 ~24 ms). Cruza com o oráculo medido no ticket 02: Δp50 19,84–19,96 ms, Δp95 23,83–25,45 ms, Δmax 26,31–83,39 ms, 49,10–50,22 Hz — **a mesma assinatura** (fase deslocada + cauda de ~4 ms + raros atrasos grandes). C mostra o limite: spin *menor que o overshoot* quase não ajuda a fase e custa ~5% de núcleo por ms.

### 3.3 Sobrecarga (catch-up), 3 s com 35 ms de trabalho a cada 10 ticks

| Política | ticks em 3 s | gap p50 | p95 | max |
|---|---|---|---|---|
| **fork** (tick imediato + re-base) | 135 (**45,0 Hz**) | 20,04 ms | 39,87 ms | 40,04 ms |
| catch-up "que mantém a fase" (não re-baseia) | 149 (49,7 Hz) | 19,95 ms | 38,92 ms | 45,04 ms |

Sem carga, 3 s, as duas dão 149 ticks (49,7 Hz, p50 19,7/19,5 ms, p95 26,2/26,8 ms, max ~30 ms). Leitura: o fork **desiste** de recuperar o tempo perdido (perde ~1 tick por overrun, sem rajada, mantendo o gap em ~2 períodos); a alternativa recupera a taxa **emitindo dois ticks colados** (frame com `dt` ≈ 0..1 ms). Para DMX a rajada não tem valor e distorce a relação entre passo lógico (tick) e interpolação (ms reais) — daí a recomendação de replicar o fork.

### 3.4 Limites destas medições

- **Um dispositivo, um SO.** O overshoot de +4,5 ms é provavelmente específico desta máquina/sandbox (Macs "normais" ficam em sub-ms). Isso é útil como caso-limite: o desenho de deadline absoluto aguenta esse dispositivo, o que é um bom sinal; mas os números **não transferem** para o PC do piso.
- Python/ctypes, não Rust: mede o comportamento do **sistema operacional**, não do código Rust (que usa `nanosleep`/`mach_wait_until`/waitable timer — as mesmas bases).
- Sem medição de Windows (nada de `timeBeginPeriod`, waitable timers, timer queue, EcoQoS) e sem soaks longos (> minutos), sem 2 universos, sem RGBMatrix/Lua rodando junto.
- O fork em si não foi instrumentado (o `qDebug()` de "running late" e os contadores de tick exigiriam patch) — a evidência do fork é a de Art-Net do ticket 02.

---

## 4. Opções em Rust para 50 Hz sustentado

| Opção | Como funciona | Trade-off | Veredito |
|---|---|---|---|
| `std::thread::sleep(d)` relativo repetido | pede 20 ms a cada volta | **[M]** 24,57 ms → 40,7 Hz neste dispositivo | **não usar** para cadência |
| `std::thread::sleep_until(deadline)` | deadline absoluto; Windows usa waitable timer de alta resolução com re-check; Apple `mach_wait_until`; Linux/BSD `clock_nanosleep(TIMER_ABSTIME)` [DOC: doc do `std::thread::sleep_until` + fontes `sys/thread/{unix,windows}.rs`] | **é nightly-only** (`#![feature(thread_sleep_until)]`, issue #113752; std 1.100) | usar só em nightly — ver abaixo |
| **`sleep_until` artesanal (~6 linhas)** | `loop { let Some(left) = deadline.checked_duration_since(now) else { return }; thread::sleep(left) }` (opcional: spin tail) | mesmo shape do fork; zero dependência; re-check evita acumular overshoot | **escolha padrão** |
| `spin_sleep` 1.3.3 | dorme `Duration − native_accuracy` e **gira** até o deadline; accuracy 125 µs (não-Windows) ou `sleep_accuracy()` (Windows: ~700 µs com timer de alta resolução, senão `wPeriodMin`); **no Windows <1803 faz `timeBeginPeriod` sozinho** | spin consome CPU: a 50 Hz, spin de *r* ms por tick = 5·*r* % de um núcleo; **[M]** no dispositivo medido o spin de 1 ms não compensa | útil, **não pela taxa**; ligar só se a fase importar |
| Spin sem dormir | precisão máxima | **[M]** exato, mas 100% de um núcleo | nunca |
| `CreateTimerQueueTimer` (como o fork) | cadência no kernel, callback no pool | [DOC] sobreposição de callbacks, sem deadline, sem controle de fase; thread do pool | **não replicar** |
| `timeBeginPeriod(1)` (Windows) | eleva a resolução do timer do *processo* | [DOC] per-process desde Win10 2004; afeta consumo; **Win11 pode ignorar** se a janela estiver oculta/minimizada | **sim**, com `SetProcessInformation(IGNORE_TIMER_RESOLUTION, StateMask=0)` |
| `CreateWaitableTimerExW(CREATE_WAITABLE_TIMER_HIGH_RESOLUTION)` (Win10 1803+) | timer de alta resolução | já é o que o `thread::sleep` do std (≥1.75) e o `spin_sleep` usam; em <1803 não existe | não fazer à mão; só saber que existe |
| `mach_absolute_time` via `mach2` (macOS) | clock monotônico | **desnecessário**: `Instant` do std no Apple já é `mach_absolute_time` [DOC: `sys/thread/unix.rs`, `into_mach_absolute_time_ceil`] | não |
| `quanta`/`clock`/`libc` direto | clocks de alta precisão (TSC etc.) | precisão que o problema não pede (aqui se decide **ms inteiros**) | não |
| `timerfd`/`select`/`eventfd`/`tokio::time` | espera por evento com timeout | abstração e precisão que o caso não pede (aqui se decide **ms inteiros**) | não |
| `NSProcessInfo beginActivityWithOptions:` (macOS) | assertion que impede **App Nap** | [DOC] App Nap = prioridade, **timer throttling** e I/O throttling; **[M]** thread em QoS background dorme ~95 ms | **obrigatório** enquanto o engine roda |

Notas de plataforma que o desenho precisa carregar:

- **Windows:** o caminho do `thread::sleep` do std para OS <1803 cai em `Sleep()` e faz um `Sleep(1)` extra se dormiu de menos (fonte `sys/thread/windows.rs`) — com quantum de ~15,6 ms isso destrói 20 ms. Por isso: `timeBeginPeriod(1)` explícito no start do engine (como o fork faz) e a assertion de `ProcessPowerThrottling` (como o fork faz). Dependência: `windows-sys`/`windows` (1 dependência para os dois `SetProcessInformation`/`time*Period`).
- **macOS:** segurar um `NSProcessInfo.activity` (`NSActivityUserInitiated`, doc Apple: *"Denoting user-initiated work prevents the system from deferring the operations or putting your app in App Nap"*) durante a operação. `NSActivityLatencyCritical` é o nível mais forte e é o candidato natural, mas **[?]** a semântica exata (coalescência) precisa de conferência no header do SDK antes de virar requisito. Custo: provavelmente só a chamada de `objc2-foundation` (que o Tauri já pode trazer).
- **Ambos:** nada de thread "background"/EcoQoS; nada de prioridade realtime (o fork não usa e não é preciso); `Instant` em todo lugar (o motor não deve usar wall-clock/`SystemTime`, que sofre ajuste de NTP).
- **Suspensão:** `CLOCK_MONOTONIC`/`mach_absolute_time` **não** contam o tempo dormindo, e [DOC] o timer queue do Windows também não conta. Logo, ao acordar, o deadline fica no passado → um tick imediato + re-base (o comportamento desejado), sem rajada de catch-up. Vantagem colateral do §5.5.

---

## 5. Desenho proposto

### 5.1 Princípios

1. **O engine não tem relógio.** Nada de `Instant`, `sleep`, `SystemTime` dentro do núcleo. O tempo entra como **dado** (período do tick + ms reais desde o frame anterior + estado de beat) e sai como DMX.
2. **O período do tick é um parâmetro**, espelhando `MasterTimer::tick()` (`1000/frequency` inteiro, hoje 20 ms). v1: fixo em 50 Hz, afirmado no startup (como o ticket 02 exige do oráculo); a chave de config vem depois, replicando a conta inteira.
3. **Um thread só para o engine** (tick → funções → faders → GM/blackout → dump → saída). Sem o handoff `tickReady`/semáforo, sem coalescência, sem frames perdidos por causa da UI: cada tick produz exatamente um frame por universo.
4. **O único relógio real é o driver**: um laço com deadline absoluto, idêntico ao do fork unix, em ambas as plataformas.

### 5.2 O que o engine recebe (interface mínima) **[D]**

```rust
// esboço — nomes/estrutura definitivos são do ticket 05
pub struct TickCtx {
    pub index: u64,         // contagem de ticks desde o start (== índice de frame)
    pub period_ms: u32,     // MasterTimer::tick(): 1000/frequency (inteiro), hoje 20
    pub frame_dt_ms: u32,   // ms REAIS desde o frame anterior (min 1) — só os faders usam
    pub beat: BeatState,    // is_beat + offset do próximo beat (BPM/Beats; mastertimer.cpp:110-148,401-422)
}

impl Engine {
    /// Um passo lógico. Sem relógio, sem sleep, sem I/O de tempo.
    /// Mesma entrada ⇒ mesmos valores DMX, em qualquer máquina.
    pub fn tick(&mut self, ctx: &TickCtx, out: &mut Frames);
}
```

- `frame_dt_ms` é calculado pelo driver com a **mesma conta do fork** (`((ns + 500_000) / 1_000_000).max(1)`; `universe.cpp:384-388`) e é medido **na emissão do frame**, não na chegada do tick — assim um atraso grande é absorvido pelo frame seguinte, exatamente como o `Universe::run()` (que também inclui o trabalho do tick no intervalo).
- `BeatState` existe porque a geração de beat do fork usa **tempo real** (não contagem de ticks); quem tem relógio é o driver, então o driver calcula o beat. Detalhe de fórmula/consumo: ticket 05.
- A aritmética de fade precisa ser **f64 com o mesmo truncamento** (`calculateCurrent`: `qreal`→`uchar`; `fadechannel.cpp:383-406`) — a única forma de "tick a tick" bater byte a byte; note que `dt` é **inteiro de ms**, então o arredondamento acima é semântico, não cosmético.

### 5.3 Driver de produção (relógio real) **[D]**

```rust
let period = Duration::from_millis(engine.tick_period_ms() as u64);
let mut deadline = Instant::now() + period;
let mut last_frame = Instant::now();
// plataforma: timeBeginPeriod(1) + SetProcessInformation(IGNORE_TIMER_RESOLUTION) no Windows;
//             NSProcessInfo activity (UserInitiated) no macOS.
loop {
    deadline += period;                       // cadência fixa (mastertimer-unix.cpp:132-133)
    if deadline <= Instant::now() {           // ramo de atraso do fork (:148-162)
        overruns += 1;                        // métrica para o painel técnico
        tick_once(&mut engine, &mut last_frame, period, &mut frames);
        deadline = Instant::now() + period;   // re-baseia: sem backlog, sem rajada
        continue;
    }
    sleep_until(deadline);                    // artesanal (6 linhas) — std é nightly
    tick_once(&mut engine, &mut last_frame, period, &mut frames);
}

/// dt = ms REAIS desde o frame anterior, arredondado e com mínimo 1
/// (`universe.cpp:384-388`): ((now - last).as_nanos() + 500_000) / 1_000_000, max(1)
fn tick_once(e: &mut Engine, last: &mut Instant, period: Duration, out: &mut Frames) {
    let dt_ms = ...;
    *last = Instant::now();
    e.tick(&TickCtx { index: e.next_index(), period_ms: period.as_millis() as u32,
                      frame_dt_ms: dt_ms, beat: e.beats.next() }, out);
}
```

`overruns`, taxa medida (`tick/s`), jitter (p50/p95/max por janela) e contador de frames saem como métrica de diagnóstico — o gate de "50 Hz no piso" é o **teste de soak** (abaixo), não uma média silenciosa.

### 5.4 "Relógio virtual": determinismo sem um tipo de relógio **[D]**

Não existe `VirtualClock` — existe **outro driver**. Como o engine é puro em relação ao tempo, os testes trocam o *laço*, não o núcleo:

| Modo | Driver | `frame_dt_ms` | Onde serve |
|---|---|---|---|
| **Pacing fixo** | laço `for i in 0..n` sem sleep | `period_ms` | testes unitários/regressão de função e de fade; roda em ~ms, determinístico em qualquer CPU |
| **Replay da linha do tempo** | lê o CSV do oráculo (`capture.py` já grava `host_ns` monotônico por frame; Δt = a linha do tempo) | Δt medido do oráculo, frame a frame | **gate de conformidade**: sem wall-clock no lado Rust, mas o mesmo `dt` que o C++ viu ⇒ rampas praticamente idênticas (só resta o truncamento), platôs exatos |
| Produção | §5.3 | medido de `Instant` | uso real |

Consequências práticas:

- Nos modos de teste, `tick_index == frame_index` (1 frame por tick) — que é também a situação dos runs **aceitos** do oráculo (sem gap de `Sequence`; ticket 02 §5.3). Eventos da VC/harness entram na fila **antes** do tick de índice *k*, como o harness reaplica no mesmo índice observado no C++.
- No replay, o `dt` do oráculo carrega até o intervalo "duplo" de um tick coalescido — os fades progridem exatamente como progridiram no C++.
- Se algum dia se quiser **paridade por tick do `MasterTimer`** (o que o ticket 02 diz não ser necessário), o replay é o único caminho: a linha do tempo passa a ter um `dt` por *tick*, não por frame.
- Determinismo exige cuidado com qualquer coisa que use `Instant` disfarçado no núcleo (ex.: script Lua com `os.clock`/`os.time`, seed de RNG, `HashMap` sem ordering nos laços que escrevem canais). Fica como regra: **nada de tempo nem de iteração não-determinística dentro do `tick`**.

### 5.5 Política de catch-up **[D]**

Replicar o fork, com um limite explícito:

1. **Atraso de até um período** (o normal): dorme o que falta, ticka. Overshoot constante é absorvido; a fase desloca ~poucos ms e o jitter ocasional aparece — [M] e coerente com o oráculo.
2. **Atraso ≥ 1 período** (overrun): tick **imediato**, deadline **re-baseado para agora**, contador de overrun++. Sem backlog, sem rajada, sem tentar compensar. [M] 45,0 Hz com carga que estoura 1 em cada 10 ticks.
3. **Atraso grande e contínuo** (ex.: > K períodos, i.e. a thread foi suspensa — sleep do SO, debugger, swap): mesmo comportamento (é o que o re-base faz naturalmente) + log/evento de diagnóstico. **Nunca** rodar N ticks em sequência para "alcançar" o relógio.
4. Nunca derivar a cadência de `t0 + k·período` acumulado (isso é a variante catch-up, medida como rajada).

Por que não catch-up: (a) rajada de frames não tem efeito útil no nó Art-Net; (b) um tick "logico" de 20 ms disparado com `dt` real ≈ 0 desalinha passo lógico × interpolação — o tipo de divergência que o contrato do ticket 02 não sabe explicar; (c) o fork já é assim, e paridade é o objetivo.

Efeito sobre "paridade entre engines em máquinas diferentes": com a política acima, a máquina mais lenta **perde ticks** (funções atrasam alguns ms por overrun, fades seguem corretos em ms reais). Como o harness compara por **índice de frame** com o oráculo definindo o tempo, isso é exatamente a tolerância prevista (platôs exatos; rampas com tolerância); a taxa nunca é critério de aprovação do diff.

### 5.6 Mitigações de plataforma (checklist para o ticket 05)

- **Windows:** `timeBeginPeriod(1)` no start / `timeEndPeriod(1)` no stop; `SetProcessInformation(ProcessPowerThrottling)` com `ControlMask = IGNORE_TIMER_RESOLUTION`, `StateMask = 0` (o fork faz; é o que evita o throttling do Win11 com a janela oculta); **não** usar timer queue para o tick; considerar um teste que rode o engine com a janela minimizada.
- **macOS:** assertion `NSProcessInfo` enquanto o engine roda (impede App Nap/timer throttling); thread com QoS padrão ou user-initiated — **nunca** background ([M] ~95 ms de sleep); nada de `Thread::sleep` relativo.
- **Ambos:** monitor de overrun/taxa exposto no painel técnico; o engine não muda de thread (criar o thread do engine no startup, não sob demanda).
- **Teste de aceite "50 Hz no piso"** (dono: ticket de harness/CI): soak no PC alvo medindo taxa média, p95/p99/max do intervalo entre frames, contagem de overruns, %CPU e memória; **aprovar/reprovar contra limites definidos com o PC real** (não prometo números aqui — só macOS foi medido).

---

## 6. Riscos

| Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|
| Windows do piso é anterior a **1803** (sem waitable timer de alta resolução) | média | alto (quantum 15,6 ms) | `timeBeginPeriod(1)` explícito + teste no piso; medir a resolução efetiva no startup |
| Win11/Win10: janela oculta/minimizada derruba a resolução (ou EcoQoS) | alta | alto | `SetProcessInformation` (como o fork) + soak com janela minimizada |
| App Nap no macOS durante show (janela atrás do navegador etc.) | média | alto | assertion `NSProcessInfo` enquanto roda; **[M]** baseline de thread background mostra 5× |
| Device/máquina com sleeps grosseiros (como esta, +4,5 ms) | média | baixo com o desenho, alto sem ele | deadline absoluto (nunca sleep relativo) — **[M]** 50,04 Hz neste dispositivo |
| Overshoot > 1 período num tick (jitter extremo) | baixa | médio | re-base (fork) + métrica de overrun; harness tolera pela política de frame |
| Fase deslocada vs oráculo (alguns ms) confundida com erro de engine | alta | baixo | tolerância por rampa e comparação por índice de frame; a fase não entra no diff |
| Ler `mastertimer/frequency` do QSettings e mudar semântica de funções | baixa | médio | v1 fixa 50 Hz e **afirma** o valor; a chave fica para quando houver caso de uso |
| Alguém "consertar" o loop introduzindo catch-up | média | médio | regra escrita (§5.5) + teste: sob carga, **não** aparecer par de frames com intervalo < 5 ms |
| Rust nightly (`thread::sleep_until`) usado por engano em produção | baixa | baixo | proibido usar API nightly (regra de toolchain do repo) |
| Beat/BPM usando `Instant` dentro do núcleo e vazando indeterminismo | média | médio | beat entra pelo `TickCtx`; nada de relógio no núcleo |

## 7. Perguntas abertas (precisam do Eric ou de medição futura)

1. **PC do piso**: qual build do Windows 10 (1803+ ou anterior?) e qual máquina exata será o gate de 50 Hz? Isso decide se o caminho crítico é `timeBeginPeriod(1)` + waitable timer ou só o primeiro. (Já registrado como pendência no ticket 04.)
2. **Spin**: aceitar o padrão "sem spin" (fase deslocada em poucos ms, 0% de CPU extra) com um *knob* de reserva de spin, ou exigir fase próxima de zero desde v1? Na máquina medida, o spin de 1 ms custa ~5% de núcleo e não resolve a fase (o overshoot é maior) — minha recomendação é **sem spin** até haver medição no piso.
3. **Observabilidade**: overruns/taxa/jitter devem aparecer para o operador (painel técnico / log) ou basta registrar em arquivo para diagnóstico? Afeta a arquitetura do app (não o engine).
4. **[?]** `NSActivityLatencyCritical` no macOS: manter só `NSActivityUserInitiated` (documentado) ou ir para o nível "latency critical" (mais forte, semântica a confirmar no header do SDK)?

---

## 8. Fontes

**Fork (rev `93dbe6f7c`, somente leitura)**
`engine/src/mastertimer.cpp:40,44-45,73-79,110-161`; `mastertimer.h:72-75,86-89,224-226`; `mastertimer-unix.cpp:43-45,93,113-117,129-133,136,148-162,164-183,185-205,207`; `mastertimer-unix.h:38-59`; `mastertimer-win32.cpp:67-106,108-120,127-130`; `mastertimer-win32.h:24`; `universe.cpp:142-149,313-318,320-362,364-394,722-738`; `universe.h:69,377,380`; `inputoutputmap.cpp:160,167,206-209`; `fadechannel.cpp:355-406`; `genericfader.cpp:225-289`; `function.cpp:1113-1123`; `scene.cpp:631-632`; `rgbmatrix.cpp:762-800,817-819`; `script.cpp:664`; `scriptrunner.cpp:493,513`; `chaserrunner.cpp:563,810`; `cuestack.cpp:541`; `efxfixture.cpp:459`; `showrunner.cpp:290`; `efx.cpp:1073-1080`; `ui/src/app.cpp:116-118,296-302,333-369`.
Histórico: `82d358517` (upstream) introduziu o coalescimento do semáforo; `93dbe6f7c` é o topo do fork.

**Docs**
MS Learn: `CreateTimerQueueTimer`, `timeBeginPeriod`, `CreateWaitableTimerExW`, `SetProcessInformation` (ProcessPowerThrottling). Rust std: doc de `std::thread::sleep_until` (nightly, #113752) e fontes `sys/thread/mod.rs`, `sys/thread/windows.rs` (waitable timer de alta resolução, fallback `Sleep`+1 ms), `sys/thread/unix.rs` (nanosleep; Apple = `mach_wait_until`). `spin_sleep` 1.3.3 (docs.rs/`lib.rs`, `windows.rs`). Apple: *Energy Efficiency Guide for Mac Apps* — App Nap e `beginActivityWithOptions:`.

**Medições desta sessão** (macOS arm64, `Apple A18 Pro`, 15/nov/2026): scripts inline `python3 -c` com `libc.nanosleep`, `mach_wait_until`, `pthread_set_qos_class_self_np`, spin por `perf_counter_ns`; 4 experimentos: sleeps do SO, loop do fork (relativo × deadline × spin), catch-up sob sobrecarga, QoS. **Nenhuma medição em Windows.**
