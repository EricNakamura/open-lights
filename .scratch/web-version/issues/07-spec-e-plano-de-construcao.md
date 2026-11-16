# Spec final e plano de construção (hand-off)

Type: task
Status: resolved
Blocked by: 06

## Question

Consolidar a **spec de implementação** do Open Lights — destilada dos docs 01–06, ADRs e decisões — e o **plano de construção fatiado**: os tickets de implementação por fase (F0 em diante), cada um com seu gate no harness, prontos para virar o esforço de construção separado. Revisão final com o Eric antes do hand-off.

## Answer

Hand-off fechado com o Eric (revisão final aprovada):

- **Spec consolidada**: `SPEC.md` (raiz) — escopo da v1, arquitetura, protocolo, harness/gates, as 8 decisões fixadas, riscos e índice dos documentos.
- **Plano de construção**: `docs/plano-de-construcao.md` — F0.1–F0.7 e F1.1–F1.7 em tickets com gates; F2–F4 em bloco; regras do esforço.

**Destino do mapa alcançado**: o caminho está claro e nada resta a decidir antes da construção — que vira o esforço separado (tickets em `.scratch/construcao/` quando começar).
