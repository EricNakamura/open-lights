# 05 — Funções: editor de cue lists e EFX

Type: task
Status: done

## Relatório — 30/nov/2026

- **Onde**: SETUP ganhou o modo **Funções** (pill no header). A tela lista os **cue lists (Chaser)** e **EFX** do show e abre o editor de cada um. É o lugar que faltava para as meta-funções que não tinham casa.
- **Cue list**: editor com nome, `FadeIn`/`FadeOut`/`Duração` comuns, direção, run order, tempo (Time/Beats), modos de velocidade (Default/Common/PerStep) e lista de passos — adicionar (cena), remover, mover ↑/↓ e editar `FadeIn`/`Hold`/`FadeOut` de cada passo. Cada edição grava no `.qxw` (`chaser.*`) e reemite `chaser.state`.
- **EFX**: o editor que já existia no menu da célula agora também abre por **Funções**; ganhou **adicionar/remover fixture (head)** do efeito, além de algoritmo/geometria/velocidades/propagação.
- **Protocolo/engine**: `query.chaser` + `chaser.set_property/add_step/remove_step/move_step/set_step`; `efx.add_fixture/remove_fixture`; eventos `chaser.state`/`efx.state`. Engine: `Chaser::from_element` via templates + `reload_chaser`, edição XML dos passos e membros do EFX; `function.rename` recarrega cue list/EFX para o estado não ficar velho.
- **Arquivos**: `packages/engine/src/{edit,mastertimer}.rs`, `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs`, `ui/src/protocol.ts`, `ui/src/store.ts`, `ui/src/setup/{SetupHeader,SetupScreen}.tsx`, `ui/src/setup/functions/FunctionsView.tsx`, `ui/src/console/modals/{ChaserEditor,fields,EfxEditor}.tsx` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 169, protocol 30, cli 23, artnet 32, conformance 10; `npm --prefix ui test` → 104; `npx tsc -b` limpo; `npm --prefix ui run build` ok.
- **Próximo**: validar no app real com `Templo 1.qxw` (8 chasers + 1 EFX): editar passos/tempos, adicionar/remover fixture do EFX, salvar e reabrir.
- **Fora do v1**: criar cue list/EFX novos; tipo QLC+ **Sequence** (o engine ainda não o executa — a tela mostra a linha sem editor); editar modo/direção/offset por fixture dentro do EFX; `Note` por passo.

## Escopo

Dar uma casa para configurar as funções que existem no show mas não tinham editor: cue lists (Chaser) completos e EFX (propriedades + membros).
