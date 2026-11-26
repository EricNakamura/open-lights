# DESK (override por canal) no SETUP técnico

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

Veio da issue 22 (quarentena do Simple Desk clássico): o engine tem a camada desk na prioridade máxima (`simpledesk.set_channel` / `simpledesk.reset` no protocolo) e o `ui/src/screens/SimpleDesk.tsx` (quarentena) era a única UI. Decisão do Eric na triage da 22: o desk vira um modo do SETUP técnico (não porta agora).

## Escopo

- Modo/aba DESK no SETUP técnico: canal a canal do universo (bancos de 64, como o `SimpleDesk` clássico), com reset por canal e por universo.
- Reusar o `SimpleDesk.tsx` (quarentena) como referência de comportamento; visual Tailwind do console.

Refs: `issues/22-destino-telas-antigas.md`, `issues/09-s4-setup-tecnico-modais.md` (onde o SETUP técnico foi construído).
