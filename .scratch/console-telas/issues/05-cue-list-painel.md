# 05 — Cue list em painel: GO, timeline e captura do programmer

Type: task
Status: open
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
