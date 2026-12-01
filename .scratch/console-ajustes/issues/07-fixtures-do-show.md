# 07 — Fixtures: tipos do show sem `.qxf` no editor

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: SETUP › FIXTURES agora lista duas origens: **Na pasta** (definições `--fixtures`) e **No show · sem .qxf** (tipos fabricante/modelo usados por fixtures patchadas que não têm definição carregada). Definições da pasta usadas pelo show ganham o badge **SHOW**.
- **Criar a partir do show**: clicar num tipo sem `.qxf` abre um rascunho com fabricante/modelo, **modos e contagem de canais** do show; os nomes/presets dos canais entram como placeholders (`Canal 1…N`) e um aviso explica que é preciso completar e **Salvar .qxf**. Salvar grava no diretório `--fixtures` e recarrega catálogo + runtime, então a fixture do show passa a ter definição.
- **Arquivos**: `ui/src/setup/fixtures/FixturesView.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 106; `npx tsc -b` limpo; `npm run build` ok.
- **Próximo**: validar no `Templo 1.qxw` — os modelos Sharpy/Panel/Compact Par sem `.qxf` agora aparecem na lista; completar/importar e conferir o wizard de cenas/Matricks enxergando os looks.
- **Fora do v1**: importar automaticamente o `.qxf` a partir do caminho original do show (o `.qxw` não guarda esse caminho); listar instâncias patchadas (a tela é por definição/tipo); preencher nomes/presets de canal a partir do show (não existem no `.qxw`).

## Escopo

Mostrar no editor de fixtures tanto as definições da pasta quanto os tipos carregados no show, permitindo criar a definição que falta.
