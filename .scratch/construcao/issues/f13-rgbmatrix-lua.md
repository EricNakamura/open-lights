# F1.3 — RGBMatrix + Lua

Type: implement
Status: open
Blocked by: —

## Escopo

Motor de fase contínua 50 Hz + `SpeedMultiplier` + fade-out + flash LTP; runtime Lua com a mesma API (`rgbMap`, `setStepFloat`, propriedades), sandbox + watchdog, JIT com fallback (`jit.off()`), build HRT no macOS. Ref.: `research/05-arquitetura-engine-rust.md` §8 · `research/05-luajit.md`.
