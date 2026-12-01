# 12 — Fixtures: carregar a biblioteca padrão do QLC+

Type: task
Status: done

## Relatório — 30/nov/2026

- **Mudou**: o host ganhou `--fixtures-lib <dir>` (somente leitura, varre subpastas por fabricante) além do `--fixtures` (diretório do usuário, onde o editor grava). O `./openlights` descobre a biblioteca padrão em `~/QLC+.app`, `/Applications/QLC+.app` e `~/Applications/QLC+.app` (`Contents/Resources/Fixtures`) e passa a flag; o `tauri dev` faz o mesmo. O diretório do usuário vence o par fabricante/modelo, então salvar cria um override em `Fixtures` do QLC+.
- **UI**: a lista do SETUP › FIXTURES passou a incluir a biblioteca + pasta (o #13 depois separou em **No show · sem `.qxf`**, **No show** e **Restantes**); os tipos do Templo (Sharpy, Flood Light Panel, Compact Par 18 MKII, Wash Lagoinha) deixam de aparecer em **No show · sem `.qxf`**.
- **Arquivos**: `openlights`, `crates/cli/src/{lib,main}.rs`, `crates/app/src/main.rs`, `ui/src/setup/fixtures/FixturesView.tsx`.
- **Verificação**: `cargo test --workspace` → engine 175, protocol 31, cli 25+2, artnet 32, conformance 10, app 6; `npm --prefix ui test` → 107; `npx tsc -b` limpo; smoke WS real no `Templo 1.qxw` com as duas pastas → 1733 defs e `query.fixture_def` OK para Clay Paky Sharpy, Showlite Flood Light Panel, Showtec Compact Par 18 MKII e Generic Wash Lagoinha.
- **Gotchas**: a biblioteca é relida a cada save/import/delete (~0,7 s com 1,7k `.qxf` em release); `shortcut` marcado no `load_defs_with_library`. Excluir uma definição que veio só da biblioteca agora explica que é preciso salvar uma cópia antes. O `.qxf` salvo vai para o diretório do usuário (o app bundle é read-only).
- **Próximo**: abrir o `Templo 1.qxw` no app real e conferir que os tipos padrão aparecem na lista carregada, sem a seção “sem `.qxf`”.

## Escopo

O Templo 1 usa fixtures da biblioteca padrão do QLC+, mas o app só lia o diretório de usuário e sem subpastas — por isso marcava Sharpy/Showtec/Showlite como sem definição.
