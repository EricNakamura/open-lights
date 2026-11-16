# Arquitetura do engine Rust

Type: grilling
Status: resolved
Blocked by: 02, 03, 04

## Question

Desenhar o engine Rust: modelo de tempo (50 Hz, drift/jitter, ticks determinísticos para teste), camadas e módulos, mapa do `.qxw` → modelo de dados, modelo de funções (Scene/Chaser/EFX/RGBMatrix/…), pipeline de saída/universos, interface de plugin de I/O (Art-Net primeiro) e a estratégia LuaJIT (bindings Rust para os scripts `.lua`). Restrições: harness (ticket 02), corpus (03), fatia (04).

## Answer

Desenho completo em `research/05-arquitetura-engine-rust.md` (filosofia, workspace, tempo, `.qxw`, funções, saída, I/O, Lua, integração, verificação, riscos). Decisões carimbadas no caminho:

- **Sem oráculo no Windows** — paridade roda no macOS/CI (engine determinístico por tick; CSV do oráculo grava a linha do tempo); Windows valida relógio (soak) e smoke.
- **Scripts com sandbox + watchdog** (divergência deliberada; fecha `io`/`os`/`ffi`/`debug`/`package`).
- **JIT por padrão com fallback automático** para `jit.off()` (build HRT no macOS, provado).
- **Art-Net**: autoconfig casando **por universo anunciado** com aviso; interface por `Name` → `Line` com aviso.
- **Windows 10 1803+** como alvo assumido (timers de alta resolução); máquina antiga real revalida depois.

ADR-0004 registra o porte estrutural do núcleo semântico. Riscos e pendências na §11 do desenho (MSVC do LuaJIT, ordem intra-tick a provar no harness, watchdog vs JIT com plano B).
