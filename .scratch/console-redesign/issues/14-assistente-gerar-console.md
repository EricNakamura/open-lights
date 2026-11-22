# Assistente "gerar console automático"

Type: implement
Status: needs-triage
Blocked by: 12, 15

## Contexto

Modal B do SETUP (`SEU PALCO ESTÁ PRONTO!`): gerar pools de grupos (Palco, Frente, Aéreo, Piso), um fader de Master Dimmer por grupo e 4 cenas (Branco Quente, Azul Culto, Roxo/Magenta, Strobo Rápido). Desabilitado na v1 (`issues/09`).

## Escopo

Comando/ação "gerar console": a partir das fixtures patchadas (ou de uma seleção), inferir/agrupar por posição do nome? (o design sugere grupos por região) — na prática: criar grupos por agrupamento escolhido, criar as 4 cenas usando paletas Color (Branco Quente/Amarelo, Azul, Roxo/Magenta, + Strobo como matriz/efeito) aplicadas aos grupos, criar as bancadas (issue 15) e a página de console (issue 12).

## Em aberto

- De onde vêm os grupos (nome heurístico das fixtures? escolha do usuário? fixo Palco/Frente/Aéreo/Piso?).
- "Strobo Rápido" é cena ou matriz? (no design está entre as cenas).
- Confirmar com o Eric o fluxo real dele na montagem de um culto.

Refs: `issues/12`, `issues/14`, `issues/15`, quadro 06 da referência.
