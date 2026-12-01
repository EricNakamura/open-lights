# 20 — Arraste em caixa: capturar o pointer e não ficar preso

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: o arraste em caixa trata `pointermove/up/cancel` no próprio grid e captura o pointer quando o arraste começa; `pointercancel` limpa a caixa sem suprimir o clique.
- **Arquivos**: `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129 (testes de caixa atualizados + cancel/supressão); `npx tsc -b` → limpo.
- **Gotchas**: capturar no pointerdown faria o `click` mirar a grade no Chrome; por isso a captura é no primeiro movimento >4px.
- **Próximo**: validar no app real soltando o botão fora da janela.

## Escopo

O arraste em caixa não pode ficar ativo quando o botão é solto fora da janela
do app; a caixa e a seleção não podem continuar seguindo o rato.

## Causa

O arraste usa listeners de `window` (`ui/src/console/grid/PlaybackGrid.tsx:177-223`,
linhas do commit 77a493a) sem `setPointerCapture`; o `pointerdown` só monta
`dragRef` e `dragging` (289-301). Soltar o botão fora da janela pode não entregar
`pointerup`; o estado fica `dragging`, a caixa segue o rato e a seleção muda no
hover até o próximo clique.

## Correção

- No `onPointerDown` do grid, `event.currentTarget.setPointerCapture(event.pointerId)`
  (try/catch — jsdom não implementa).
- Tratar `onPointerMove`, `onPointerUp` e `onPointerCancel` no próprio grid
  (reusar a lógica de `onMove`/`onUp`); remover o `useEffect` e os listeners de
  window.
- Manter `dragging` para `select-none`/overlay e `suppressClick` para o clique
  seguinte; `pointercancel` limpa a caixa e não suprime clique.
- Seguir o padrão do resize da bancada (`ui/src/console/ShowScreen.tsx:148-153`).

## Aceite

- [ ] Testes de caixa existentes continuam verdes (com o guard do
  `setPointerCapture`).
- [ ] Teste novo: `pointerdown` na célula, `pointermove` >4px, `pointerup` →
  seleção e o `click` seguinte no grid suprimido; `pointercancel` → caixa some,
  `dragging` false e a próxima seleção funciona normal.
- [ ] `npm --prefix ui test` verde.

## Arquivos

`ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
