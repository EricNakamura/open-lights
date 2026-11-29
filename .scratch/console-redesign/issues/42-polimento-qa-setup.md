# Polimento de QA do SETUP (controles/copy verificados)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: 7 dos 8 nits do polimento do SETUP — (1) rótulo do locate reflete o estado (`○ Locate` ↔ `● Locate ativo`), (2) TODOs vencidos "issue 16" → "issue 23", (3) a busca da Library filtra também por canais (`7ch`), (4) select de modo sem definição fica vermelho com `title` explicativo, (5) "Testar" responde a Enter/Espaço (locate enquanto pressionado), (6) Modal com foco inicial e Tab trap; popover ADICIONAR não fecha no clique fora (`closeOnOutside`), (8) assistente por **projeto** (não só uma vez por sessão).
- **Arquivos**: `ui/src/setup/patch/FixtureCard.tsx`, `ui/src/setup/tech/BulkBar.tsx`, `ui/src/setup/tech/TechTable.tsx`, `ui/src/setup/Library.tsx`, `ui/src/setup/modals/Modal.tsx`, `ui/src/setup/modals/AddFixtureModal.tsx`, `ui/src/setup/SetupScreen.tsx`, `ui/src/setup/setup.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 87; `npx tsc -b` → limpo.
- **Gotchas**: item 7 (trocar SIMPLES↔TÉCNICO↔DESK perde seleção/banco) **fora** — é redesign de estado, não polimento; segue como follow-up. Busca por canais usa o sufixo `ch` (`"7ch"`), não número solto ("7" casa com outros campos).
- **Próximo**: nil — fechada.

Nits da varredura de QA (26/nov/2026) que não valem issue própria:

1. **"● Locate ativo" fixo** no card do SIMPLES (`ui/src/setup/patch/FixtureCard.tsx:66-68`): o texto é o mesmo com o locate desligado (só a cor muda). Alternar o rótulo (ex.: `LOCATE` ↔ `LOCATE ATIVO`), como o design.
2. **TODOs vencidos "issue 16"**: `BulkBar.tsx:18,21,24` e `TechTable.tsx:214,257` (inverter pan/tilt, trocar modo, curva dimmer) — a 16 fechou o LOCATE e moveu o resto para a `issues/23`. Atualizar o title.
3. **Busca da Library promete canais** (`ui/src/setup/Library.tsx:156`: "Buscar fixture, fabricante ou canais...") mas o filtro não olha `channels` (`:136-143`). Filtrar por canais (ex.: "7ch") ou ajustar o placeholder.
4. **Modo sem definição**: se a def da fixture não está em `fixture_defs`, o select de modo do TÉCNICO tem só a opção atual, sem aviso (`TechTable.tsx:128-134`).
5. **"Testar" só por ponteiro** (`FixtureCard.tsx:117-132`): Enter/Espaço disparam `click`, que o botão não trata — teste de unidade não funciona por teclado.
6. **Modal sem focus trap e clique fora fecha tudo** (`modals/Modal.tsx:37-49`): `aria-modal` sem foco inicial/trap e o popover ADICIONAR FIXTURE fecha no clique fora no meio do preenchimento.
7. **Trocar de modo perde estado da tela** (`SetupScreen.tsx:36`): modo é `useState` — trocar SIMPLES↔TÉCNICO↔DESK desmonta a view e perde seleção da tabela, card expandido e banco do DESK.
8. **Assistente só uma vez por sessão de app** (`SetupScreen.tsx:19,54-61`): carregar outro projeto na mesma sessão não reabre o "Seu palco está pronto!".

## Aceite

- Sem teste para a maioria (copy/estado visual); 3 e 5 com teste de UI se mudarem.

Refs: `issues/09-s4-setup-tecnico-modais.md`, `issues/23-invert-swap-curva-lote-modo.md`, `issues/27-desk-setup-tecnico.md`.
