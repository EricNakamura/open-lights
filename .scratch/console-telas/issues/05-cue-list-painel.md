# 05 — Cue list em painel: GO, timeline e captura do programmer

Type: task
Status: resolved
Blocked by: —

## Relato (QA do Eric, 01/dez/2026)

`ui/src/console/modals/ChaserEditor.tsx` (modal 960 px):

- **[ERGONOMIA]** Não há como **tocar** a cue list no editor (nem GO, nem
  "ir para o passo N"): programar sem conferir.
- **[ERGONOMIA]** Criar um passo exige antes criar uma cena; não existe
  "capturar do programmer".
- **[ERGONOMIA]** Fade/Hold/FadeOut são três números soltos em colunas de 70 px —
  não se lê o ritmo da cue list.
- **[ERGONOMIA]** O modal cobre a grade; não dá para disparar e editar junto.
- **[SUGESTÃO]** Reordenar só com ↑/↓ (o `chaser.move_step` já existe).
- **[COPY]** Tempos não mostram "batidas" quando `tempo = Beats`; os três
  "Modo …" merecem um bloco "Avançado" colapsável.

## Proposta

Painel lateral (mesmo padrão do 04), com:

1. Cabeçalho com **⏮ ⏭ ⏹ GO** e o **lead** (passo atual). Requer
   `chaser.goto {index}` (ou GO disparando `function.set_status` e o lead
   marcado localmente — pior, mas sem engine).
2. Lista de passos com **barra proporcional** a FadeIn/Hold/FadeOut (ler o
   respiro de relance), cena, e arraste para reordenar (`chaser.move_step`).
3. Drop de cena **sobre** um passo substitui (hoje cena é `<select>`).
4. **"+ Capturar do programmer"**: `programmer.store` (sem célula) +
   `chaser.add_step` — 2 comandos existentes; ideal `programmer.store_step
   {chaser, index?}` numa transação.
5. Tempos em ms com stepper e, em Batidas, a duração efetiva (`× 60000/BPM`).
6. Paleta de cenas mantida (busca, clique, drop entre passos).

## Aceite

- GO toca a sequência com o lead visível; arrastar reordena; capturar do
  programmer cria o passo no fim sem sair do painel.

## Fora

- XFade entre passos, prioridades/Off-on-Overwritten, Sequence do QLC+.

## Answer

Implementado em 05/dez/2026.

- **Painel lateral** (`ui/src/console/modals/ChaserEditor.tsx` reescrito):
  `aside` de 400 px, altura cheia, montado pelo SETUP › Funções ao lado do grid
  (o mesmo padrão de estado do `EfxEditor`; sem `Modal`). Cabeçalho com nome
  editável (`function.rename`) e transporte **⏮ ⏭ ⏹ GO** + lead.
- **Lead real**: novo `chaser.goto {id, index}` ponta a ponta
  (`schema.rs` → `dispatch.rs` → `MasterTimer::set_chaser_step` → README →
  `ui/src/protocol.ts`). Inicia o cue list se estiver parado, aplica
  `Pending::SetStep` no runner e reemite `chaser.state` (agora com `lead`) e
  `function.state`. GO = `goto 0`; ⏮/⏭ = `goto lead ∓ 1` (com clamp); ⏹ =
  `function.set_status stopped`. O lead não é clique local: o painel consulta
  `query.chaser` a 4 Hz enquanto o cue list está rodando.
- **Passos**: barra proporcional a FadeIn/Hold/FadeOut (verde/trilho/âmbar),
  cena e ✕; o passo atual fica com borda/▶ em accent. Arraste pela alça ⠿
  reordena (`chaser.move_step`); soltar uma cena **sobre** um passo substitui a
  cena (`chaser.set_step` — o `<select>` saiu) e soltar nos vãos insere
  (`chaser.add_step`).
- **Captura**: **+ Capturar do programmer** usa os 2 comandos existentes —
  `programmer.store` (sem célula) e, no `functions.list` seguinte,
  `chaser.add_step` com a cena nova no fim; sem transação nova. Desabilitado
  com o programmer vazio.
- **Tempos**: FadeIn/Duração/FadeOut com stepper. Em **Batidas** Duração/Hold
  aparecem em batidas (milésimos de batida) e a duração efetiva
  (`× 60000/BPM`, BPM 0 = 120) é mostrada abaixo do campo.
- **Avançado** colapsável reúne Direção, Ordem de execução, Tempo e os três
  Modos (Padrão/Comum/Por passo), com copy pt-BR.
- **Paleta de cenas** mantida no rodapé do painel (busca, clique adiciona ao
  fim, arraste para vão/fim).

Limitações honestas: FadeIn/FadeOut seguem em ms mesmo em Batidas (é como o
runner aplica na cena); a barra usa os valores crus, então em Batidas ela é
aproximada. A captura com efeito inline grava Scene + Collection, mas o passo
recebe a Scene (o runner v1 só toca cenas). Se um SingleShot termina sozinho, o
`running` da UI fica stale (limitação pré-existente do console) e o lead
congela no último passo.

Testes: Rust `cargo test -p openlights-engine -p openlights-protocol
-p openlights-cli` → engine 187, protocol 35, cli 32+2, sem falhas de socket;
UI 167 (6 novos em `ChaserEditor.test.tsx`); `npx tsc -b` e
`npm --prefix ui run build` limpos.

