# 01 — Wizard de cenas por atributos

Type: task
Status: done

## Relatório — 29/nov/2026

- **Mudou**: wizard de cenas no SETUP (botão **Cenas…** + assistente de primeira abertura). O engine lê os atributos reais (dimmer, RGB/RGBW/CMY/W/Âmbar/UV, Pan/Tilt, strobe, geometria) e monta cenas por grupo; o host cria/atualiza as cenas, as páginas nomeadas por categoria (Dimmer, Cores, Moves, Strobo, Matrizes) e as RGBMatrix animadas dos scripts disponíveis. Re-run é idempotente por nome e reusa páginas/células. O `console.generate` antigo saiu.
- **Arquivos**: `packages/engine/src/scene_wizard.rs` (novo), `doc.rs` (`has_def`), `edit.rs` (`scene_replace_values`, página nomeada, `rgbmatrix_create`, `console_function_bound`), `rgbmatrix.rs` (`ScriptCache::names`), `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs` (relatório + geração + testes), `ui/src/{protocol.ts,store.ts}`, `ui/src/setup/{SetupHeader,SetupScreen}.tsx`, `ui/src/setup/modals/{FirstRunModal,SceneWizardModal}.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`, testes.
- **Verificação**: `cargo test --workspace` → engine 163, protocol 27, cli 22, artnet 32, conformance 10; `npm --prefix ui test` → 100 (13 arquivos); `npx tsc -b` limpo. Smoke WS real no `Legacy.qxw` (2 grupos 8×1, scripts do testdata): relatório com 9 fixtures/16 looks por grupo, páginas Dimmer 10 / Cores 14 / Strobo 2 / Matrizes 8 células, 2 RGBMatrix novas, save e `openlights check` no arquivo salvo (55 funções).
- **Gotchas**: fixtures sem `.qxf` ficam de fora e são avisadas (`has_def`); o `ungrouped` também avisa. Cores/strobo/padrões não mexem no dimmer por padrão (checkbox “acender junto”). Matrizes animadas dependem de `--scripts` (no app, a pasta RGBScripts do QLC+); sem scripts a seção fica desabilitada. O nome da página é extensão nossa (`<ConsolePage><Name>`); o fork ignora o bloco. A animada usa 1000 ms, Loop, base branca e `ControlMode=Rgb`; o usuário edita no editor de matriz.
- **Próximo**: validar no app real (SETUP → Cenas… → gerar → SHOW conferir as páginas → salvar/reabrir).

## Escopo

- **Engine** — `scene_wizard`: detecta dimmer, RGB/RGBW/CMY/W/Âmbar/UV, Pan/Tilt, strobe e geometria; monta o plano de cenas por grupo (DIM 0–100%, cores padrão, posições, strobo e padrões de matriz estáticos). Helpers de edição: `scene_replace_values`, página nomeada, `rgbmatrix_create`, vínculo sem duplicar.
- **Protocolo/host** — `query.scene_wizard` → `scene_wizard.state`; `console.generate_scenes`; `ConsolePageInfo.name`; remover `console.generate`.
- **UI** — modal em 2 passos (palco/cenas), botão **Cenas…** no SETUP, assistente de primeira abertura abre o wizard, nome da página na grade.
- **Matrizes animadas** — funções RGBMatrix para os scripts disponíveis em `--scripts`, por grupo.

## Fora de escopo

- Gobo/zoom/focus/color wheel, EFX/chaser de movimento, cenas globais.
- Empacotar scripts RGB no repo (usa os do QLC+).
