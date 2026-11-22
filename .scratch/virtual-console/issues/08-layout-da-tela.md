# Layout da tela: biblioteca, canvas, inspetor, GM e toolbar

Type: prototype
Status: resolved
Blocked by: 02

## Question

Provar em protótipo HTML/CSS (sem integrar no app) o layout da aba VC em 1080p:

- biblioteca à esquerda (~320px, expande ~480), canvas central, toolbar de edição no topo, inspetor overlay à direita e GM no dock (lado a decidir);
- proporções, colapso, overflow e comportamento em janelas menores;
- modo foco (F11) e o que ele esconde;
- onde ficam o menu de contexto, o VC settings e o seletor de páginas;
- resolver a divergência do dock do GM: no fork ele fica à **esquerda** (`virtualconsole.cpp`, `initDockArea` antes do contents), e o charting fixou à direita; com a biblioteca à esquerda, decidir paridade vs a escolha do redesign.

Reagir ao protótipo e fechar a decisão de layout.

## Answer

Decidido em 17/nov/2026 a partir do protótipo [`prototype/08-layout.html`](../prototype/08-layout.html) (3 variantes estruturais comutáveis).

Vencedora: **A — Paridade estreita**:

- **GM no dock esquerdo**, como no fork (`initDockArea` antes do contents) — resolve o ponto aberto do ticket 01 (o inspetor é que fica à direita).
- **Biblioteca fixa** à esquerda, 320px, expandindo para 480 (o rail de ícones da variante B fica de fora).
- **Toolbar completa** de edição no topo, como o fork (o `⋯` minimalista da B fica de fora).
- **Inspetor overlay** colapsável à direita (o inspetor fixo da C fica de fora).
- **GM vertical no dock**, não no rodapé (a barra horizontal da C fica de fora).
- **Foco (F11)** esconde header, toolbar, biblioteca, inspetor e GM; o canvas ocupa tudo.
- **Menu de contexto** flutua sobre o canvas no cursor; **VC settings** é um botão `⚙ VC` na toolbar; **seletor de páginas** mora no header do Frame.

Descartadas: **B** (biblioteca rail, GM direita, toolbar mínima) e **C** (GM no rodapé, inspetor fixo).