# DESK (override por canal) no SETUP técnico

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: o SETUP ganhou o terceiro modo do header: **SIMPLES | TÉCNICO | DESK**. O DESK porta o Simple Desk clássico (quarentena) para Tailwind: universo + banco de 64 canais, valores pelo stream do Monitor (~25 Hz), slider + valor + soltar canal (⟲) e Reset universo; a régua não aparece no modo DESK.
- **Decisão (assumida)**: vive como **modo do header do SETUP** (não modal/aba interna) — é onde o operador já alterna a densidade do patch.
- **Arquivos**: `ui/src/setup/desk/DeskView.tsx` (novo), `ui/src/setup/SetupHeader.tsx`, `ui/src/setup/SetupScreen.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 66 verdes; `npx tsc -b` limpo. Engine/host já tinham `simpledesk.set_channel`/`reset` (testados no protocolo/engine).
- **Gotchas**: o stream continua assinado ao sair do modo (quem re-assina é o próximo consumidor — drawer/DESK); mesmo comportamento da tela clássica.
- **Próximo**: issues abertas restantes (11, 14, 17, 18, 20, 21, 23).

## Contexto

Veio da issue 22 (quarentena do Simple Desk clássico): o engine tem a camada desk na prioridade máxima (`simpledesk.set_channel` / `simpledesk.reset` no protocolo) e o `ui/src/screens/SimpleDesk.tsx` (quarentena) era a única UI. Decisão do Eric na triage da 22: o desk vira um modo do SETUP técnico (não porta agora).

## Escopo

- Modo/aba DESK no SETUP técnico: canal a canal do universo (bancos de 64, como o `SimpleDesk` clássico), com reset por canal e por universo.
- Reusar o `SimpleDesk.tsx` (quarentena) como referência de comportamento; visual Tailwind do console.

Refs: `issues/22-destino-telas-antigas.md`, `issues/09-s4-setup-tecnico-modais.md` (onde o SETUP técnico foi construído).
