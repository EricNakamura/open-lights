# 01 — Orçamento de espaço do SHOW (barra única, bancada 300, F9)

Type: task
Status: resolved
Blocked by: —

## Relato (QA do Eric, 01/dez/2026)

> "o stage não me agrada nada como está atualmente, ocupa muito espaço".

Alturas medidas no código, com o Stage aberto no LIVE e a bancada no padrão:

| Camada | Altura | Fonte |
|---|---|---|
| TopBar | 60 | `TopBar.tsx` (`h-[60px]`) |
| Barra do Stage (botão + slider) | ~31 | `ShowScreen.tsx` |
| Busk bar | ~35 | `ShowScreen.tsx` |
| Stage aberto | 200 | `stageHeight` (160–320) |
| Alça da bancada | 6 | `ShowScreen.tsx` |
| Bancada | 380 | `BANK_DEFAULT.live` |
| StatusBar | 24 | `StatusBar.tsx` |
| **Fixo total** | **~736** | |

Uma página da grade pede ~314 px (3 linhas × `h-20` de 80 px + `gap-4`). Em
1040 px de janela sobram ~304 px → a página já rola; em 900 px (13") sobram
~164 px → 1,5 linha visível de 3.

## Correção

1. **Barra única**: apagar a barra dedicada do Stage (botão "▸ Stage" + slider
   de altura) e levar o gatilho para o fim da `BuskBar` (`aria-pressed`,
   `aria-expanded`, `title="Palco 2D (tecla V)"`, `▸ PALCO` / `▾ PALCO`).
2. **Bancada LIVE 300** (era 380) em `BANK_DEFAULT` — o EDIT continua 200. Quem
   já arregaçou a bancada mantém a altura salva.
3. **F9 alterna SHOW ⇄ SETUP** em `ConsoleApp.tsx` (listener `keydown` em
   `window`, sem modificadores, ignorando INPUT/TEXTAREA/SELECT e `[data-modal]`).
   F1–F8 são `console.fader_flash` em `useConsoleHotkeys`; F9 fica livre.
4. `title` no botão do SETUP da `TopBar` ("SETUP · instalação e funções (F9)").

Resultado: fixo ~390 px → uma página inteira de cenas visível em 1040 px.

## Arquivos

`ui/src/console/ShowScreen.tsx`, `ui/src/console/ConsoleApp.tsx`,
`ui/src/console/TopBar.tsx`, `ui/src/console/show.test.tsx` (atualizar
`bancada redimensionável` para a base 300 e o teste E8 do palco).

## Aceite

- LIVE com a bancada no padrão: 3 linhas de playback sem rolar em 1040 px.
- O palco abre/fecha só pela BuskBar e pela tecla V; não existe mais a barra
  própria nem o slider de altura.
- F9 vai ao SETUP e volta ao SHOW, inclusive no modo "Atalhos".
- `npm --prefix ui test` e `npx tsc -b` limpos.

## Fora

- Alturas padrão por tamanho de tela; colapsar a BuskBar; F9 direto na tela de
  matrizes (ver 06).

## Answer

Implementado em 01/dez/2026.

- A barra própria do Stage (botão + slider de altura) saiu; o gatilho virou o
  botão **▸ PALCO / ▾ PALCO** no fim da `BuskBar` (`aria-pressed`,
  `aria-expanded`, `title="Palco 2D (tecla V)"`).
- `BANK_DEFAULT.live` = **300** (o EDIT segue 200); quem já redimensionou
  mantém a altura salva.
- **F9** alterna SHOW ⇄ SETUP em `ConsoleApp.tsx` (listener em `window`, sem
  modificadores, ignorando INPUT/TEXTAREA/SELECT e `[data-modal]`); F1–F8
  seguem como Flash dos faders.
- `title` do botão SETUP da `TopBar`: "SETUP · instalação e funções (F9)".

Fixo do LIVE no padrão: 60 (TopBar) + ~35 (BuskBar) + 6 (alça) + 300 (bancada)
+ 24 (StatusBar) ≈ 425 px → a página inteira de playback cabe em 1040 px.

Arquivos: `ui/src/console/ShowScreen.tsx`, `ui/src/console/ConsoleApp.tsx`,
`ui/src/console/TopBar.tsx`, `ui/src/console/show.test.tsx`.

Testes: `npm --prefix ui test` → 148; `npx tsc -b` limpo; build da UI ok.
