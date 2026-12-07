# F1.3 — RGBMatrix + Lua

Type: implement
Status: done (29/nov/2026) — watchdog implementado; receita HRT fixada no Cargo.toml
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: **watchdog de tempo** no runtime Lua (`lua_script.rs`) — hook de instruções do mlua (`every_nth_instruction(10_000)`) com orçamento de 50 ms armado em cada chamada (carga, `rgbMap`, `rgbMapStepCount`); estouro vira erro (script descartado na carga, frame anterior mantido no render). Teste com laço infinito na carga e dentro do `rgbMap`.
- **HRT/empacotamento**: a receita já estava provada em `.scratch/web-version/research/05-luajit.md` §4.2/§5.3; a condição (LuaJIT com `-DLUAJIT_ENABLE_OSX_HRT` ou `jit.off()` em macOS assinado) agora está fixada em comentário no `packages/engine/Cargo.toml` para o empacotamento não tropeçar de novo. Empacotamento/assinatura do bundle segue fora do v1 (f16).
- **Verificação**: `cargo test -p openlights-engine` → 140 verdes.
- **Próximo**: nil — fechada.

## Escopo

Motor de fase contínua 50 Hz + `SpeedMultiplier` + fade-out + flash LTP; runtime Lua com a mesma API (`rgbMap`, `setStepFloat`, propriedades), sandbox + watchdog, JIT com fallback (`jit.off()`), build HRT no macOS. Ref.: `research/05-arquitetura-engine-rust.md` §8 · `research/05-luajit.md`.

## Notes

- **Fatia A (feita)**: `lua_script.rs` — `mlua 0.12 + luajit + vendored` compilando no workspace; contrato do script (`apiVersion`/`name`/`rgbMap`/`rgbMapStepCount`; propriedades como globais com `QString::toDouble`, incl. hexa); leitura **crua** do mapa (string numérica vale, resto 0, `-1` wrap); linha não-tabela **mantém o frame anterior**; erro do script mantém o frame; sem `rgbMapStepCount` → `-1`; **sandbox** (sem `io`/`os`/`package`/`debug`/`ffi` — divergência deliberada do ticket 05). 7 testes com os scripts reais (`step_count(5,5)=16`, idêntico ao spike).
- **Spec do motor pronta** (`notes/f13b-semantica-rgbmatrix.md`, 536 linhas): `roundCheck` roda **depois** do render (resync de fase comentado); `m_stepsCount = rgbMapStepCount` (12 no corpus); cores do `RGBMatrixStep` (branca constante no corpus); `updateMapChannels` por `ControlMode`; fade-out de 860 ms no `postRun`; flash liga a matriz. Vetores conferidos por réplica clang + LuaJIT (fase `0.022004889975550123`/tick; DMX do tick 1 = `247,246,247,250,254,255,254,250`).
- **Decisões do Eric**: `Subtractive` + `Dimmer` na Function 4 = **intencional** (onda escura por cima de cena — replicar); Dimmer escrevendo só o canal 0 = desenho esperado.
- **Pré-requisitos revelados**: portar os blends **Mask/Additive/Subtractive** no `universe.rs` (hoje só Normal) e `FixtureGroup`/heads no `Doc`. Gate da matriz no harness: **Collection `[Scene, RGBMatrix]`** (a ordem dos faders importa).
- **Fatia 2/2 (feita, `c09fe44`)**: `rgbmatrix.rs` (fase nominal com `SpeedMultiplier` e wrap por `while`; `roundCheck` **depois** do render; `RGBMatrixStep` com divisão inteira; `updateMapChannels` por `ControlMode` com o `channelFaderLocked`/`setStart(current)` do fork; fade-in/fade-out; flash) + `collection.rs` + integração no `MasterTimer`: **fila de start drenada no fim da fase de funções** (é o que faz a matriz renderizar o tick 1 com `comp=20/550`), `RunningFunction::{Scene,RgbMatrix,Collection}`, stop diferido (postRun no tick seguinte), coleção para quando os filhos param, `--scripts` no CLI. **Gate da sine PASSOU** (`.scratch/construcao/notes/gate-f13/`): **0 divergências** do engine (ruído do próprio oráculo: 1; delta máx 9 nas rampas).
- **Achados do gate** (ver o README do gate): (a) o motor bate o oráculo tick a tick quando os dois usam **o mesmo `sine.lua`** — a cópia instalada em `~/Library/Application Support/QLC+/RGBScripts` era uma versão ANTIGA do script (sem `resolution`, `x-1`, `-local_phase`, sem rescale) e o corpus referencia por **nome**: RGBScripts são estado externo, como os `.qxf`; (b) `<ChannelGroupsVal>` de cena **não escreve DMX** (metadado do editor — corrigido no `scene.rs`); (c) o vetor de cor do spec §8 V3 tinha o número errado (4294901760 é vermelho, não ciano); (d) contrato do comparador refinado: platô exige constância em ±3 frames e a inclinação é o **maior** dos deltas de 1 frame (ponto de virada da onda).
- **Jitter do oráculo**: o `elapsedMs` **medido** por tick de universo (19–25 ms) faz o fader do fork interpolar e deslocar 1–4 LSB nas cristas/vales; o oráculo **não reproduz a si mesmo** (1 divergência numa janela de 250 frames, na crista). O engine Rust usa 20 ms nominal — a comparação usa o ruído do oráculo como baseline.
- **Falta**: watchdog de tempo Lua e a receita HRT/`jit.off()` do empacotamento (F1.6); `rgbMapGetColors` (cor por script) fora do v1.
