# 03 — File dialog nativo e show novo sem arquivo

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: o shell Tauri ganhou o `tauri-plugin-dialog` (capability `dialog:allow-open`/`dialog:allow-save`). **Abrir show…** usa o seletor nativo do sistema; se o shell não estiver disponível (browser de dev/testes), cai no modal de caminho que já existia. **Novo show…** não pede caminho nem grava nada: o host cria um `Workspace::empty()` em memória, adota com `path: ""` e marca `dirty`; o header mostra **Novo show**. **Salvar** com caminho vazio abre o diálogo nativo de salvar (`Novo Show.qxw`) e o host grava/adota o arquivo; `engine.save_project { path? }` aceita o destino (`Salvar como`) e `engine.new_project` deixou de receber caminho. Novo com alterações não salvas pede confirmação em modal (2 botões).
- **Arquivos**: `crates/protocol/src/{schema,dispatch}.rs` + `README.md`, `crates/cli/src/lib.rs`, `crates/app/{Cargo.toml,src/main.rs,capabilities/default.json}`, `ui/{package.json,package-lock.json}`, `ui/src/{protocol.ts,projectFiles.ts}`, `ui/src/setup/{SetupScreen.tsx,modals/ProjectPathModal.tsx}`, `ui/src/console/{ConsoleApp,TopBar}.tsx` (+ testes/UI).
- **Verificação**: `cargo test --workspace` → engine 163, protocol 27, cli 22, artnet 32, conformance 10; `npm --prefix ui test` → 102; `npx tsc -b` limpo; `npm --prefix ui run build` ok.
- **Próximo**: validar no app real o seletor nativo (Abrir e primeiro Save), inclusive permissão do macOS; sem shell, o modal de caminho continua sendo o fallback.
- **Gotchas**: no browser de dev, Ctrl/Cmd+S num show novo sem arquivo não abre o modal (o botão **Salvar** abre); no app Tauri o diálogo nativo cobre os dois. O estado do runner (`./openlights`) continua no projeto do launch — após um Save As, reabra pelo **Abrir**.

## Escopo

Usar o padrão do sistema operacional para escolher/gravar o `.qxw`; show novo passa a existir só em memória até o primeiro save, que pergunta onde gravar.

## Fora de escopo

- Diálogo nativo para importar `.qxf` (o `<input type=file>` já abre o seletor do sistema).
- Atualizar o projeto lembrado pelo runner depois de Abrir/Salvar.
- Aviso ao fechar a janela (ou abrir outro show) com alterações não salvas — hoje só o **Novo** confirma a perda.
