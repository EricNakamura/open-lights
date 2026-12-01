# 11 — Fixtures: testar canais no editor de definição

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: SETUP › FIXTURES ganhou a barra **Testar no show** — escolhe uma fixture patchada (pré-selecionada quando a definição aberta casa com o fabricante/modelo) e mostra um slider por canal no endereço da fixture. Os valores vão por `simpledesk.set_channel` (prioridade máxima) e cada canal tem **⟲** para soltar. **Soltar todos**, trocar de alvo, salvar e sair do editor resetam os canais testados.
- **Wizard**: no fluxo “No show · sem `.qxf`”, o rascunho abre com a fixture do show já selecionada; dá para deslizar cada canal e ir nomeando/presets na mesma lista, sem passar pelo DESK.
- **Arquivos**: `ui/src/setup/fixtures/FixturesView.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 107; `npx tsc -b` limpo; `npm run build` ok.
- **Gotchas**: o teste usa a ordem de canais do **modo** da fixture patchada; canais do rascunho fora desse modo não mostram slider. O reset devolve os canais ao que as cenas escrevem (não restaura overrides manuais anteriores do Simple Desk).
- **Próximo**: validar no app real com o `Templo 1.qxw` — abrir um tipo sem `.qxf`, testar canais e salvar.

## Escopo

Descobrir o que cada canal de uma fixture faz enquanto se cria/edita a definição `.qxf`, no espírito do wizard do Lumikit.
