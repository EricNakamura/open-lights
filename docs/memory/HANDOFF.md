# Handoff

> Retrato vivo do **repo inteiro**. Não substitui o `map.md` por esforço em `.scratch/<esforço>/`.
> Atualize ao fechar uma etapa; mantenha objetivo e atual — histórico antigo vai pro Git.

## Estado atual

- Engine Rust + Art-Net + `.qxw` + UI React em shell Tauri: **F0–F2 fechadas**, **F3 em andamento** (chaser/cue list/EFX — ver `docs/plano-de-construcao.md`).
- UI segue o **redesenho do console** (SHOW/SETUP + programmer); mapa e decisões em `.scratch/console-redesign/map.md`. A VC-canvas fica como tela clássica até a issue 22.
- Contrato UI↔engine (todos os comandos/eventos) em `crates/protocol/README.md`; o teste `schema::tests::readme_documents_every_command_and_event` cobra a documentação.
- Rodar: `./openlights` (build + app) · gates de conformidade em `.scratch/construcao/notes/gate-*/run-gate.sh`.

## Feito nesta sessão

- Commits do trabalho pendente da sessão anterior (protocolo de sessão + skills; issue 13 parte STORE) — a árvore estava suja.
- **Issue 13 fechada (UPDATE)**: carregar a cena no programmer (menu de contexto da célula → `programmer.load_scene`) e `programmer.update` gravando **só os canais alterados** desde o load; `programmer.state` ganhou `origin`; STORE/UPDATE reemitem o estado do programmer (corrige a UI que ficava com valores velhos depois do STORE). Decisões com o Eric; origem paleta movida para a issue 21. QA WS real: load «MiniLED BLUE» (32 valores) → alterar 1 canal → UPDATE → só ele mudou → save → reload persistiu. Testes: engine 126, protocol 24, cli 10, UI 63; `tsc -b` limpo. Grafo derivado inalterado (sem nova fronteira de crate/módulo).

## Tentativas descartadas / problemas

- `docs/memory/DECISIONS.md` (log paralelo) — descartado: duplicaria `docs/adr/`.
- `docs/skills/<nome>/SKILL.md` — descartado: não é descoberto pelo OpenCode; skills moram em `.opencode/skills/`.
- Skill `gate-oraculo` e `funcao-engine` — adiadas (regra dos 2×); criar quando o fluxo repetir.
- No teste do host, `Workspace::load(PROJECT)` falhou: `load` recebe **XML**, não caminho — usar `include_str!` (como o engine).
- UPDATE com "só alterados" é merge: canal solto no programmer volta ao valor da cena (não remove o canal da cena) — aceito na v1.

## Próximo passo exato

- Issue 21 (paletas restantes + edição de paleta na UI): tem **decisão em aberto com o Eric** (onde vive a edição de paleta; agora também o STORE/UPDATE com origem paleta) — triar antes de codar.
- Ou seguir para outra aberta em `.scratch/console-redesign/issues/` (11, 14, 17, 18, 20, 22, 23 — todas `needs-triage`).
