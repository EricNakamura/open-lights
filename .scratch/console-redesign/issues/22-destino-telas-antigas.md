# Destino de Simple Desk, Monitor e VC clássica

Type: decision
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: rota legada cortada do app — `App`/`ConsoleApp`/`ShowScreen`/`PlaybackGrid` não montam mais nada clássico; o menu da célula ganhou "Renomear…" (inline) e "Apagar" (confirmação em dois toques; `prompt`/`confirm` não existem no WebView2). `query.widgets` saiu do boot (só a VC usava).
- **Decisões** (com o Eric): Editores → cortar já, migrando renomear/apagar; velocidades da cena → issue 25; editor de matriz → issue 26; Simple Desk → issue 27 (SETUP técnico); Monitor morre (régua do SETUP + DMX OUT cobrem); VC clássica e demais arquivos ficam em **quarentena** no repo (fora do app, código e testes preservados) — o destino da edição de layout segue no esforço `.scratch/virtual-console`.
- **Arquivos**: `ui/src/App.tsx`, `ui/src/console/{ConsoleApp,ShowScreen}.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`; cabeçalhos de quarentena em `ui/src/legacy/`, `ui/src/screens/`, `ui/src/ContextMenus/`; testes `console.test.tsx`/`show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 63 verdes (os testes das telas em quarentena seguem rodando); `npx tsc -b` limpo; `cargo test --workspace` inalterado (engine/host já tinham rename/delete e a limpeza de células).
- **Gotchas**: sem `prompt`/`confirm` no WebView2, o apagar dos Editores provavelmente nem funcionava no app real; o CSS/tokens legados ficam (as telas em quarentena dependem deles) e o console não depende deles.
- **Próximo**: 25/26/27 triadas (`needs-triage`); verificação visual do menu da célula no app real.

## Contexto

Decisão 2 do mapa: as telas antigas saem da navegação e ficam como rotas internas sem restyle; a VC-canvas está desmontada. Este ticket decide o destino final de cada uma sob o console novo.

## Opções por tela

- **Monitor** (valores DMX por universo): já parcialmente reabsorvido pela régua do SETUP (`issues/08`) e pelo `DMX OUT` do drawer (`issues/07`). Decidir se morre ou vira uma aba/overlay do SETUP ("UNIVERSOS").
- **Simple Desk** (override por canal): no console não há lugar desenhado. Opções: (a) modo "desk" dentro do SETUP técnico (canal a canal do universo); (b) morre — o programmer + simples desk do engine ficam sem UI; (c) rota interna "avançado". 
- **VC clássica (canvas)**: (a) vira rota legada para projetos antigos; (b) migra para o modelo console (a grade substitui os botões; `issues/12`); (c) vira "editor de página de console" (drag de células). O `.scratch/virtual-console` (M2 biblioteca/M3 inspetor) fica como contexto — decidir se aquele esforço morre ou alimenta (c).

## Em aberto

- (Resolvido em 26/nov/2026) Quanto do canvas o Eric ainda usa (inputs/teclas, furto de layout): a VC fica em **quarentena** sem retomada; a edição de layout pertence ao esforço `.scratch/virtual-console` se/quando ele voltar.

Refs: `map.md` (decisão 2), `.scratch/virtual-console/map.md`, `issues/12`.
