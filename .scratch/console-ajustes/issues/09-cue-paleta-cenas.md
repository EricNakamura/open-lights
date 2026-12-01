# 09 — Cue list: paleta de cenas em grid + arrastar

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: o modal do cue list virou duas colunas. À esquerda, **paleta de cenas** em grid (2 colunas, busca por nome); clicar numa cena adiciona um passo ao fim, e arrastar permite soltar no fim ou **entre os passos** (insere na posição). Cada card mostra nome e id.
- **Direita**: nome/tempos/direção/run order/tempo/modos e a lista de passos; cada passo continua com o select da cena e os campos FadeIn/Hold/FadeOut. O antigo select “Cena do novo passo” + botão “Adicionar passo” saiu.
- **Drag-and-drop**: MIME próprio (`application/x-openlights-scene`), destaque da linha de destino, drop entre passos (`chaser.add_step` com `index`) e zona de “soltar no fim”. Clique na cena é o caminho acessível/teclado.
- **Layout**: modal `w-[960px] max-w-[calc(100vw-48px)]`, `h-[600px] max-h-[70vh]`; paleta e passos rolam independentes. O modal maior cabe em 1024 com margem.
- **Arquivos**: `ui/src/console/modals/ChaserEditor.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 107; `npx tsc -b` limpo; `npm run build` ok.
- **Próximo**: validar no app real com um cue list grande (muitas cenas), clicar, arrastar para o meio/fim, reordenar e salvar.
- **Fora do v1**: arrastar os passos já existentes para reordenar (continua ↑/↓); arrastar uma cena para substituir um passo existente (usa o select); favoritos/pastas na paleta.

## Escopo

Facilitar escolher cenas no cue list com uma paleta em grid à esquerda, clique para adicionar e arrastar para posições.
