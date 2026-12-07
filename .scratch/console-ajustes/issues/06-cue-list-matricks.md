# 06 — Criação de cue lists + gerador Matricks

Type: task
Status: done

## Relatório — 30/nov/2026

- **Onde**: SETUP › Funções ganhou **+ Cue list vazio** e **Gerar com Matricks…**.
- **Cue list vazio**: `chaser.create {name}` cria um Chaser sem passos, abre o editor e emite `cue.generated` (a tela de Funções abre o editor sozinha).
- **Gerador Matricks**:
  - Fonte: grupos do show (ou grupos sugeridos quando não há grupos).
  - Look base por categoria: Dimmer, Cor, Posição e Strobo; combina as categorias e, sem dimmer explícito, acende em 100% para o look aparecer.
  - Matricks: **Blocks** (fixtures por passo), **Wings** (asas espelhadas), **Groups + Interleave** (ordem), **Phase** (suaviza a borda da janela; 0 = corte seco), direção e passos.
  - Preview passos × fixtures vem do engine (`console.preview_matricks`).
  - Saída: uma Scene por passo + um Chaser; re-run com o mesmo nome reusa cenas/chaser (idempotente). Vincula à primeira célula livre da página 0 e abre o editor.
- **Protocolo/engine**: `packages/engine/src/matricks.rs` (ordem + janela, testes), `cue_generator.rs` (resolve look e monta os valores por passo), `edit::chaser_create`/`chaser_set_steps`, comandos `chaser.create`, `console.preview_matricks`, `console.generate_cue_list`; eventos `matricks.preview`, `cue.generated`.
- **Arquivos**: `packages/engine/src/{matricks,cue_generator,edit,lib}.rs`, `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs`, `ui/src/{protocol,store}.ts`, `ui/src/setup/functions/{FunctionsView,CueGeneratorModal}.tsx` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 174, protocol 31, cli 24, artnet 32, conformance 10; `npm --prefix ui test` → 105; `npx tsc -b` limpo; `npm run build` ok. Smoke WS real no `Legacy.qxw`: preview 4×8, `cue.generated` com `bound: 0`, arquivo salvo com 4 Scenes + 1 Chaser e `<Cell Slot="0" Function="25"/>`.
- **Próximo**: validar no app real com `Templo 1.qxw` **depois de apontar `--fixtures` para as definições `.qxf` do show** — hoje o diretório carregado só tem 3 genéricas e o wizard reporta as fixtures do Templo como `without_def` (sem looks); com o Legacy o smoke já passou.
- **Fora do v1**: portar o tipo QLC+ **Sequence**; capturar o look do programmer; variar cor/posição por passo (v1 mantém o look base e anima a janela de dimmer); criar EFX; escolher a página do vínculo (fixo na página 0); Phase como fase por fixture (v1 é suavização de borda).

## Escopo

Criar cue lists do zero e gerar cue lists com padrões Matricks a partir dos grupos/looks do palco, com preview e vínculo na grade.
