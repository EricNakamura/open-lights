# 13 — Fixtures: prioridade por uso no show

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: SETUP › FIXTURES ordena a lista em três grupos: **No show · sem `.qxf`** (primeiro), **No show · carregadas** (definições usadas por fixtures patchadas) e **Restantes** (biblioteca/pasta fora do show). Dentro de cada grupo a ordem alfabética do engine é preservada.
- **Library do SETUP (Simples)**: as linhas da **BIBLIOTECA DE FIXTURES** ganharam a mesma prioridade (`sem def` → `show` → `outras`) e badges **SEM DEF** / **SHOW**; os tipos patchados sem definição aparecem no topo, como já acontecia no editor. O `+` deles fica desabilitado com a dica de criar a definição em SETUP › FIXTURES.
- **Busca**: com termo ativo e nenhum resultado, a mensagem passa a ser “nenhuma definição encontrada”.
- **Arquivos**: `ui/src/setup/fixtures/FixturesView.tsx`, `ui/src/setup/Library.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 107; `npx tsc -b` limpo; `npm run build` ok. Testes novos conferem a ordem dos grupos no editor e que a Library põe o Beam 7R (sem def) primeiro.
- **Gotchas**: o grupo “Restantes” continua com as ~1,7k definições padrão; a busca é o caminho para achar uma específica.
- **Próximo**: no app real, abrir o Templo e conferir a ordem dos três grupos e os badges na Library.

## Escopo

Depois de carregar a biblioteca padrão, dar prioridade ao que o show usa: primeiro os tipos sem definição, depois as definições em uso e por fim o resto.
