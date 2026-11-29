# Páginas do console: navegação, criação e vínculo de célula (o `console.set_cell` não tem UI)

Type: implement
Status: needs-triage
Blocked by: —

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

Refs: `issues/12-persistencia-pagina-console.md` (fora da fatia), `crates/protocol/README.md` (`console.set_cell`).
