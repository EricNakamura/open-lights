# 15 — Edições em lote para as cenas

Type: task
Status: done

## Escopo

Selecionar várias funções na grade PLAYBACK (Ctrl/Cmd+clique alterna, Shift+clique
soma o intervalo, arrastar o rato desenha uma caixa) e aplicar uma edição a todas
de uma vez, por uma barra de lote com menu:

- **Tempos…** — FadeIn/FadeOut/Duração (campos em branco = manter).
- **Valores do programmer…** — grava os valores staged do programmer nas cenas
  selecionadas (`scene.set_value` por fixture/canal).
- **Renomear…** — prefixo/sufixo no nome de cada função.
- **Mover para página…** — vincula as selecionadas aos slots livres da página
  escolhida e desvincula das demais.
- **Desvincular** — remove as células/faders das selecionadas.
- **Apagar** — confirmação em 2 toques e `function.delete` em cada.

## Decisões

- **Só UI**: reusa os comandos existentes (`function.set_speed`,
  `function.rename`, `function.delete`, `scene.set_value`, `console.set_cell`),
  um pedido por função selecionada. Sem mudança no protocolo/engine Rust.
- **Seleção**: Ctrl/Cmd+clique alterna; Shift+clique **soma** o intervalo de
  células ocupadas a partir da âncora (dois intervalos coexistem); arrastar o rato
  desenha uma caixa e seleciona as células tocadas (Ctrl/Cmd/Shift soma à seleção;
  sem modificador substitui). Clique simples mantém o comportamento atual
  (dispara/grava/move). Esc e troca de página limpam.
- **Valores**: só cenas recebem valores; o modal mostra quantas cenas e quantos
  valores do programmer serão aplicados e fica desabilitado sem programmer.
  Paleta → cena fica como follow-up (o caminho é aplicar a paleta no programmer e
  usar "Valores do programmer").
- **Mover**: desvincula de todas as páginas e vincula aos primeiros slots livres
  da página de destino (48 slots); sem slots suficientes, o aplicar fica
  desabilitado.
- **Estética da seleção**: amarelo (`--color-select`) em borda + tint de fundo +
  barra interna à esquerda, **sem `outline`** (não mexe no layout do grid). A
  barra de lote e o retângulo da caixa usam o mesmo amarelo.

## Relatório — 01/dez/2026

- **Mudou**: seleção múltipla na grade PLAYBACK (Ctrl/Cmd, Shift e arraste em
  caixa) + barra **Lote** com tempos, valores do programmer, renomear
  (prefixo/sufixo), mover para página, desvincular e apagar (2 toques). Seleção
  em amarelo (borda/tint/barra interna, sem `outline`). Tudo em cima dos comandos
  existentes.
- **Arquivos**: `ui/src/console/grid/{constants,BatchBar}.tsx`,
  `ui/src/console/modals/Batch{Times,Values,Rename,Move,Delete}Modal.tsx`,
  `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 120 (10 novos de lote); `npx tsc -b` → limpo.
- **Gotchas**: valores em lote são um `scene.set_value` por cena × valor (N×M
  mensagens); mover para página não reordena os demais (o fill da página 0
  reflui sozinho); a caixa mede por `getBoundingClientRect` (funciona com scroll)
  e só age em células ocupadas.
- **Próximo**: validar no app real com o Templo (selecionar 3 cenas, tempos,
  valores do programmer, mover para a página 2 e apagar).
