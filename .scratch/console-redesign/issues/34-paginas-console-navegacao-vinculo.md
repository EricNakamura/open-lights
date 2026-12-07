# Páginas do console: navegação, criação e vínculo de célula (o `console.set_cell` não tem UI)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

## Relatório — 29/nov/2026

- **Mudou**: navegação de páginas (‹/› no head da grade, estado local da UI sobre as páginas do `.qxw`), botão **+** que cria página (`console.add_page` — comando novo: schema/dispatch/host/engine `console_add_page`; o bloco vazio sobrevive ao round-trip R1/R5) e a grade pula para a página criada. Menu da célula ganhou **Mover para…** (arma o modo — o próximo clique na grade completa; destino ocupado = **troca** de vínculos; Esc cancela) e **Desvincular** (`set_cell` com `null`); célula vazia ganhou menu com **Vincular função…** (modal com a lista de funções). `console.set_cell` finalmente tem UI.
- **Arquivos**: `packages/engine/src/edit.rs` + `workspace.rs` (teste), `packages/protocol/src/schema.rs`/`dispatch.rs` (+testes), `apps/cli/src/lib.rs`, `packages/protocol/README.md`, `ui/src/protocol.ts`, `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/menus/CellMenu.tsx`, `ui/src/console/show.test.tsx`.
- **Verificação**: `cargo test -p openlights-engine -p openlights-protocol -p openlights-cli` → 134/24/13 verdes; `npm --prefix ui test` → 84 (1 novo); `npx tsc -b` → limpo.
- **Gotchas**: decisão do Eric — navegar + criar na UI. Assumidos: funções soltas preenchem as lacunas **só da primeira página** (páginas seguintes são layout explícito; desvincular devolve a função ao preenchimento automático da página 1 — pode "sumir" da página em que estava); mover numa grade legada (sem `<ConsolePage>`) cria o bloco na primeira troca; "Desvincular" aparece só em célula com vínculo explícito.
- **Próximo**: nil — fechada. Verificação visual no app real segue acumulada.

## Contexto

A issue 12 entregou o modelo persistente (bloco `<ConsolePage>`, slots 0-based, capacidade 48) mas deixou explícito "**fora desta fatia**: navegação entre páginas (só existe `PÁGINA 1`; não há comando de criar página)".

Hoje a UI lê **só a página 0** (`ui/src/console/grid/PlaybackGrid.tsx:77` — `pages[0]`) e o rótulo mostra `PÁGINA {id+1}` sem nenhum controle de página. O comando `console.set_cell` existe no protocolo (`ui/src/protocol.ts:212`) mas **nenhum componente o envia**: só os caminhos de criação (`scene.create`/`programmer.store`/`dmxdump.to_scene` com `page`/`slot`) vinculam célula — não há como vincular/mover uma função existente para outra célula, nem desvincular.

## Escopo

- Decidir o protocolo: criar página (ou a página existe por uso?) e trocar de página (`console.set_page`?) — ou expor as páginas no evento atual e a UI navegar.
- UI: `PLAYBACK · PÁGINA N` com anterior/próxima (e/ou seletor); células da página ativa.
- Vincular/desvincular função existente a uma célula (menu da célula: "Vincular à célula…"/"Desvincular") usando `console.set_cell`.
- Decidir o que acontece com a função "solta" que hoje preenche lacunas (issue 12) quando o vínculo muda.

## Aceite

- Criar/alternar páginas com o estado vindo do `.qxw`; gravar e recarregar preserva (round-trip já garantido pela issue 12).
- Mover uma cena da célula 01 para a 07 pelo menu; a célula 01 fica vazia.
- Testes de UI + protocolo/engine para o comando novo (se houver).

Refs: `issues/12-persistencia-pagina-console.md` (fora da fatia), `packages/protocol/README.md` (`console.set_cell`).
