# Interações do canvas na web

Type: grilling
Status: superseded (29/nov/2026 — ver console-redesign, issue 22)
Blocked by: 04, 08

## Status — 29/nov/2026

**Superseded pelo esforço `console-redesign`** (49 issues fechadas): o app adotou o console SHOW/SETUP + programmer e as telas clássicas (Virtual Console, Simple Desk, Monitor, Editores) foram para **quarentena** (issue 22 do `console-redesign` — fora do app, código e testes preservados). A spec da VC em paridade com o fork deixou de ser o destino do produto. O arquivo fica como pesquisa de referência (anatomia, propriedades de XML, contrato de edição); reabrir este ticket só se o VC voltar como tela.

## Question

Definir as interações do canvas:

- zoom/pan/fit (transform CSS vs scroll), mapeamento de coordenadas sob escala e overflow;
- grid, guias, snap e Alt;
- seleção simples/múltipla/rubber band, drag e resize handles, nudge;
- alinhar/distribuir/tamanho e z-order;
- páginas de Frame no canvas;
- alvo 1080p e o que acontece em janelas menores;
- resolver as decisões D5 (marquee/group-drag), D6 (align cross-frame), D9 (Shift+nudge), D10 (nudge em live edit), D11 (posição de widget novo) e D8 (página do widget), herdadas do ticket 04 §10.