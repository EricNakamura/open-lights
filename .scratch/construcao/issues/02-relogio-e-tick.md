# F0.2 — Relógio e tick

Type: implement
Status: done
Blocked by: 01

## Escopo

`Tick {index, period_ms, frame_dt_ms}`, driver real (deadline absoluto + re-base, sem rajada) e driver virtual (dt fixo / replay). Ref.: `research/05-tempo-50hz.md`, `research/05-arquitetura-engine-rust.md` §3.

## Notes

- `packages/engine/src/clock.rs`: `Tick`, `RealClock` (deadline + re-base), `VirtualClock` (`fixed`/`replay`); 4 testes verdes (inclui soak curto de 50 Hz).
- Política de deadline **exata** do fork portada após o primeiro soak (re-base só quando já atrasado; overshoot pequeno encurta o próximo sono — `mastertimer-unix.cpp:129-162`), com 2 testes determinísticos; soak real ficou em **49,99 Hz**.
- Windows: timer de alta resolução fica para quando o gate Windows existir (shortcut comentado no código).
