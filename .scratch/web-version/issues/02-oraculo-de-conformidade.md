# Oráculo de conformidade executável

Type: research
Status: resolved

## Question

Determinar se (e como) o fork C++ pode servir de **oráculo de conformidade** para o engine Rust: rodar headless e determinístico (offscreen, `--nogui`/`-w`, autoload de `.qxw`), capturar a saída DMX por tick e permitir o diff tick a tick contra o engine Rust.

Investigar: onde instrumentar a captura (plugin `loopback`/`dummy`, sinal `universeWritten`, hook novo); como capturar Art-Net sem patch (ex.: saída unicast para um listener UDP local em 127.0.0.1); quão determinístico o MasterTimer é sob captura (frequência fixa via QSettings, timestamps, cold start); custo do build local (presets CMake macOS, `build.sh fast`); rodar no macOS hoje e o que faltaria no Windows/CI.

Entregar: veredito de viabilidade + desenho mínimo do harness (mesmo `.qxw`, mesma base de tempo, diff DMX por tick) + prova de conceito, se o build local for viável. Documento em `.scratch/web-version/research/02-oraculo-de-conformidade.md`; ao resolver, `## Answer` aponta.

## Answer

Documento: `.scratch/web-version/research/02-oraculo-de-conformidade.md` — artefatos executáveis em `.scratch/web-version/research/02-poc/`.

- **Viável, e provado nesta máquina sem patch no fork.** Headless = `QT_QPA_PLATFORM=offscreen` + `-n -m` (correção: `-w` é o WebAccess, não headless); `.qxw` por `-o` + `-p`, com autostart (`<Engine Autostart="N">`) para cenários passivos e WebSocket `/qlcplusWS` (`setFunctionStatus`, `CH|addr|val`, `GM_VALUE`, `<widgetID>|<val>`) para interativos.
- **Captura por frame sem instrumentar nada:** patch Art-Net com `outputIP=127.0.0.1` + `transmitMode=Full` → 1 pacote ArtDmx por frame de universo, `Sequence` = contador por universo; listener UDP em `127.0.0.1:6454` (SO_REUSEADDR+SO_REUSEPORT) coexiste com o socket do plugin. Medido: 49,1–50,0 Hz, Δp50 ≈ 19,9 ms, ~1 frame perdido por execução (≈0,3%, visível como gap de `Sequence`).
- **Determinismo = dois relógios:** funções avançam por contagem de ticks (determinístico por índice), fades por tempo real decorrido (jitter). Platôs byte-idênticos entre 3 execuções; rampas divergem 1–4 LSB (70,7% frames idênticos, média 0,41 LSB, máx 4 num fade de 1 s). O relógio do harness é o **frame de universo**, nunca o tick do MasterTimer (há coalescência: `Universe::tick()` só libera semáforo se vazio).
- **Diff tick a tick** = índice de frame + igualdade exata em platôs + tolerância `max(1, ceil(LSB/ms × 10 ms))` nas rampas; taxa/jitter são métrica, não gate. Latência do drive WS é 2–4 frames → o oráculo C++ é o relógio de referência (o harness observa o frame do efeito e reaplica o mesmo índice no Rust).
- **Windows/CI:** mesmo desenho; muda a receita — caminhos "noroot" (`<appdir>/Fixtures`, `<appdir>/PlugIns`) → rodar árvore instalada (Linux nem é noroot: caminhos absolutos `/usr/...`), timer Win32 (`timeBeginPeriod`+`CreateTimerQueueTimer`, sem catch-up), semântica de reuse UDP (self-test obrigatório, 0 frames = falha), build = Qt6 + **LuaJIT obrigatório** + fftw3 + ccache (cache do Cellar do luajit invalida o build dir — visto nesta sessão).
- **Patch no fork só se um dia precisar de captura por *tick do MasterTimer*** (não exigido pela paridade DMX): desenho do plugin de I/O `capture` (~150 linhas, grava índice/instante/512 bytes por escrita) na §6 do documento — não implementado, conforme o ticket.
