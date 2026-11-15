# Arquitetura do engine Rust

Type: grilling
Status: claimed
Blocked by: 02, 03, 04

## Question

Desenhar o engine Rust: modelo de tempo (50 Hz, drift/jitter, ticks determinísticos para teste), camadas e módulos, mapa do `.qxw` → modelo de dados, modelo de funções (Scene/Chaser/EFX/RGBMatrix/…), pipeline de saída/universos, interface de plugin de I/O (Art-Net primeiro) e a estratégia LuaJIT (bindings Rust para os scripts `.lua`). Restrições: harness (ticket 02), corpus (03), fatia (04).
