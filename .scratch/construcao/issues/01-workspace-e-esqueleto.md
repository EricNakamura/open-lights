# F0.1 — Workspace e esqueleto

Type: implement
Status: done
Blocked by: —

## Escopo

Workspace Rust (crates `engine`/`artnet`/`cli`) + CI mínimo (build + test). Ref.: `docs/plano-de-construcao.md` F0.

## Notes

- Workspace criado com `crates/engine`; `artnet` nasce na F0.5, `cli` na F0.7, `app`/`ui` na F1 — sem casca vazia.
- CI: `.github/workflows/ci.yml` (Ubuntu, `cargo test --workspace`); macOS/Windows entram quando o harness precisar.
