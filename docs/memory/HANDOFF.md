# Handoff

> Retrato vivo do **repo inteiro**. Não substitui o `map.md` por esforço em `.scratch/<esforço>/`.
> Atualize ao fechar uma etapa; mantenha objetivo e atual — histórico antigo vai pro Git.

## Estado atual

- Engine Rust + Art-Net + `.qxw` + UI React em shell Tauri: **F0–F2 fechadas**, **F3 em andamento** (chaser/cue list/EFX — ver `docs/plano-de-construcao.md`).
- UI segue o **redesenho do console** (SHOW/SETUP + programmer); mapa e decisões em `.scratch/console-redesign/map.md`. A VC-canvas fica como tela clássica até a issue 22.
- Contrato UI↔engine (todos os comandos/eventos) em `crates/protocol/README.md`; o teste `schema::tests::readme_documents_every_command_and_event` cobra a documentação.
- Rodar: `./openlights` (build + app) · gates de conformidade em `.scratch/construcao/notes/gate-*/run-gate.sh`.

## Feito nesta sessão

- Protocolo de trabalho do repo: `AGENTS.md` (início de sessão, forma de trabalhar, grafo/memória, skills), `docs/memory/HANDOFF.md`, `docs/graph/PROJECT_GRAPH.md` + `docs/graph/generate.mjs`, skills em `.opencode/skills/{protocolo,feature-padrao,qxw-edicao,console-ui}`.
- Removidos os placeholders vazios `docs/memory/decisions.md` e `docs/memory/graph.json` (decisões ficam nos ADRs).
- **Issue 13 (parte) — STORE sobre célula ocupada**: reescreve a cena vinculada em vez de criar outra (antes ficava órfã). `edit.rs` (`console_cell_scene`, `scene_clear_values`) + host `ProgrammerStore` + UI (`PlaybackGrid`). Testes: engine 124, cli 9, UI 61; `cargo test --workspace` verde. Grafo derivado inalterado (sem nova fronteira de crate/módulo) e conferido contra `cargo metadata`.

## Tentativas descartadas / problemas

- `docs/memory/DECISIONS.md` (log paralelo) — descartado: duplicaria `docs/adr/`.
- `docs/skills/<nome>/SKILL.md` — descartado: não é descoberto pelo OpenCode; skills moram em `.opencode/skills/`.
- Skill `gate-oraculo` e `funcao-engine` — adiadas (regra dos 2×); criar quando o fluxo repetir.
- No teste do host, `Workspace::load(PROJECT)` falhou: `load` recebe **XML**, não caminho — usar `include_str!` (como o engine).

## Próximo passo exato

- Issue 13 (resto): UPDATE do dock — exige rastrear a "cena carregada no programmer" e decidir "só alterados vs. todos"; depois STORE de paleta.
- Ou seguir para outra aberta em `.scratch/console-redesign/issues/` (11, 14, 17, 18, 20–23 — todas `needs-triage`).
