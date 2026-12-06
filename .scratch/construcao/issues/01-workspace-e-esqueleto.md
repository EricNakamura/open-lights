# F0.1 — Workspace e esqueleto

Type: implement
Status: done
Blocked by: —

## Escopo

Workspace Rust (crates `engine`/`artnet`/`cli`) + CI mínimo (build + test). Ref.: `docs/plano-de-construcao.md` F0.

## Notes

- Workspace criado com `packages/engine`; `artnet` nasce na F0.5, `cli` na F0.7, `app`/`ui` na F1 — sem casca vazia.
- CI: `.github/workflows/ci.yml` (Ubuntu, `cargo test --workspace`); macOS/Windows entram quando o harness precisar.
- **CI em trigger manual**: runs de repo privado estão bloqueadas no nível da conta (startup_failure em todos os repos privados do Eric desde ~12/nov, inclusive workflows do Dependabot; arquivo validado no `actionlint`). Provável cota/billing — conferir `github.com/settings/billing`. Testes rodam local; reativar o push quando resolvido.
