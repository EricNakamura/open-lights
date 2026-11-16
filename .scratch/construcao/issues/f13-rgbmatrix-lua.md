# F1.3 — RGBMatrix + Lua

Type: implement
Status: open
Blocked by: —

## Escopo

Motor de fase contínua 50 Hz + `SpeedMultiplier` + fade-out + flash LTP; runtime Lua com a mesma API (`rgbMap`, `setStepFloat`, propriedades), sandbox + watchdog, JIT com fallback (`jit.off()`), build HRT no macOS. Ref.: `research/05-arquitetura-engine-rust.md` §8 · `research/05-luajit.md`.

## Notes

- **Fatia A (feita)**: `lua_script.rs` — `mlua 0.12 + luajit + vendored` compilando no workspace; contrato do script (`apiVersion`/`name`/`rgbMap`/`rgbMapStepCount`; propriedades como globais com `QString::toDouble`, incl. hexa); leitura **crua** do mapa (string numérica vale, resto 0, `-1` wrap); linha não-tabela **mantém o frame anterior**; erro do script mantém o frame; sem `rgbMapStepCount` → `-1`; **sandbox** (sem `io`/`os`/`package`/`debug`/`ffi` — divergência deliberada do ticket 05). 7 testes com os scripts reais (`step_count(5,5)=16`, idêntico ao spike).
- **Falta**: `rgbmatrix.rs` (fase contínua + `SpeedMultiplier` + reset no `preRun` + `updateMapChannels` — precisa de `FixtureGroup`/heads no `Doc`), watchdog de tempo e o gate do harness (script sensível a borda; receita HRT/`jit.off()` fica pro empacotamento da F1.6).
- **Spec do motor pronta** (`notes/f13b-semantica-rgbmatrix.md`, 536 linhas): `roundCheck` roda **depois** do render (resync de fase comentado); `m_stepsCount = rgbMapStepCount` (12 no corpus); cores do `RGBMatrixStep` (branca constante no corpus); `updateMapChannels` por `ControlMode`; fade-out de 860 ms no `postRun`; flash liga a matriz. Vetores conferidos por réplica clang + LuaJIT (fase `0.022004889975550123`/tick; DMX do tick 1 = `247,246,247,250,254,255,254,250`).
- **Decisões do Eric**: `Subtractive` + `Dimmer` na Function 4 = **intencional** (onda escura por cima de cena — replicar); Dimmer escrevendo só o canal 0 = desenho esperado.
- **Pré-requisitos revelados**: portar os blends **Mask/Additive/Subtractive** no `universe.rs` (hoje só Normal) e `FixtureGroup`/heads no `Doc`. Gate da matriz no harness: **Collection `[Scene, RGBMatrix]`** (a ordem dos faders importa).
