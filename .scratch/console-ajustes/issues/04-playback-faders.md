# 04 — Playback: nomes legíveis + faders atribuíveis

Type: task
Status: done

## Relatório — 30/nov/2026

- **Nomes na grade**: a célula de cena trocou o `truncate` de uma linha por **até três linhas** com `line-clamp-3 break-words` e `font-semibold`; o nome completo continua no `title`/`aria-label`. A altura de 80px e a grade 11×3 do design ficaram iguais.
- **Bancada PLAYBACK**: a bancada ganhou o seletor **Grupos / Playback** (o design continua igual no modo Grupos). No modo Playback há 8 slots atribuíveis; célula vazia abre o modal de configuração, o nome/badge `⚙` reabre, e o trilho manda `console.fader_value`.
- **Modos** (`console.set_fader {slot, function, mode}`):
  - `intensity` (Master): 0 para a função; >0 inicia e escala só o dimmer (HTP do engine entre faders).
  - `temp`: crossfade de **todos** os canais entre a saída atual do palco e a cena alvo; 0 volta ao palco. Vários Temp aplicam na ordem do último movimento (aproximação LTP; sem Off-on-Overwritten/prioridades no v1).
  - `speed`: escala fade/tempo de **cena/matriz** em runtime (0,25×–4×; 128 = 1×), sem editar o `.qxw`; ao remover, os tempos-base voltam.
- **Persistência**: `<Engine><ConsoleFaders><Fader Slot="…" Function="…" Mode="intensity|temp|speed"/></ConsoleFaders></Engine>` (extensão nossa, como `<ConsolePage>`); `console.list` ganhou `faders[{slot, function, mode, value}]` e o movimento ecoa em `console.fader {slot, value}`. `function.delete` limpa faders órfãos.
- **Arquivos**: `packages/engine/src/{workspace,mastertimer,edit,universe}.rs`, `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `apps/cli/src/lib.rs`, `ui/src/{protocol,store}.ts`, `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/bank/{Bank,FaderConfigModal}.tsx`, `ui/src/console/ShowScreen.tsx` (+ testes).
- **Verificação**: `cargo test --workspace` → engine 167, protocol 29, cli 23, artnet 32, conformance 10; `npm --prefix ui test` → 103; `npx tsc -b` limpo; `npm --prefix ui run build` ok.
- **Próximo**: validar no app real o visual das duas linhas e a bancada PLAYBACK (arrastar um Temp sobre uma cena rodando e conferir cor/dimmer).
- **Fora do v1**: XFade entre cues (não temos Sequence/Cue List), prioridades/Off-on-Overwritten e speed para Chaser/EFX; faders são globais (não por página).

## Escopo

Deixar o nome registrado legível na célula e permitir configurar funções nos faders da bancada com os modos Intensidade, Temp (mistura de cenas) e Velocidade.
