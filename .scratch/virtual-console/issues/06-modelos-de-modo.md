# Modelos de modo: Design, Operate e live edit

Type: grilling
Status: resolved
Blocked by: 02

## Question

Como a UI web deve modelar os modos do fork? Hoje o shell tem Design/Operate globais e a VC tem um toggle local "editar VC", que não conversam. Decidir:

- qual é a fonte da verdade do modo (engine) e o que o toggle local vira;
- o que fica editável em Operate e o que a toolbar/biblioteca/inspetor mostram em cada modo;
- como o live edit do QLC entra (ou não) no fluxo web;
- como isso interage com dirty/save e com o harness/oráculo.

## Answer

Decidido em 17/nov/2026 (Q1–Q4, todas as recomendações):

- **Quem manda é o modo do engine** (`engine.set`): Design edita, Operate opera; o toggle local "editar VC" some (`ui/src/screens/VirtualConsole.tsx:14, 88-92`).
- **Sem live edit separado**: o Design já edita sem parar funções (`f11-semantica-vc.md` §1.3), então há um só modo de edição; o `toggleLiveEdit` do QLC não é reproduzido.
- **Em Operate**: toolbar, biblioteca e inspetor escondidos; canvas só de operação; GM visível (o fork esconde a toolbar em Operate, `virtualconsole.cpp:2709-2818`).
- **Interação em Design**: clique seleciona/arrasta e **não opera**; operação de widget e teclas (`Key`) só em Operate (fork: `vcwidget.cpp:1208-1248`).
- A aba VC passa a reagir a `state.mode`; o switch Design/Operate continua no header global.