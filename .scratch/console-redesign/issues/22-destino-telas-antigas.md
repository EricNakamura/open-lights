# Destino de Simple Desk, Monitor e VC clássica

Type: decision
Status: needs-triage
Blocked by: —

## Contexto

Decisão 2 do mapa: as telas antigas saem da navegação e ficam como rotas internas sem restyle; a VC-canvas está desmontada. Este ticket decide o destino final de cada uma sob o console novo.

## Opções por tela

- **Monitor** (valores DMX por universo): já parcialmente reabsorvido pela régua do SETUP (`issues/08`) e pelo `DMX OUT` do drawer (`issues/07`). Decidir se morre ou vira uma aba/overlay do SETUP ("UNIVERSOS").
- **Simple Desk** (override por canal): no console não há lugar desenhado. Opções: (a) modo "desk" dentro do SETUP técnico (canal a canal do universo); (b) morre — o programmer + simples desk do engine ficam sem UI; (c) rota interna "avançado". 
- **VC clássica (canvas)**: (a) vira rota legada para projetos antigos; (b) migra para o modelo console (a grade substitui os botões; `issues/12`); (c) vira "editor de página de console" (drag de células). O `.scratch/virtual-console` (M2 biblioteca/M3 inspetor) fica como contexto — decidir se aquele esforço morre ou alimenta (c).

## Em aberto

- Conversa com o Eric: quanto do canvas ele ainda usa (inputs/teclas, furto de layout)?

Refs: `map.md` (decisão 2), `.scratch/virtual-console/map.md`, `issues/12`.
