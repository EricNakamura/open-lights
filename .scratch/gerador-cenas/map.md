# Gerador de cenas por atributos

## Destination

Wizard do SETUP que lê os atributos reais das fixtures e gera cenas por grupo, em páginas separadas por categoria (Dimmer, Cores, Moves, Strobo, Matrizes), com padrões estáticos e efeitos RGBMatrix animados.

## Notes

- Pedido do Eric: separar dimmer de cores, cenas para moves e matrizes, tudo por grupo.
- Reusa a máquina de paletas (`Palette::temporary` + `values_from_fixtures`) e os atributos do programmer (`RuntimeFixture::attributes`).
- Páginas por categoria exigem nome no `<ConsolePage>` (extensão nossa; o fork ignora o bloco).
- Matrizes animadas usam os scripts de `--scripts` (no app, a pasta RGBScripts do QLC+); sem scripts a seção fica desabilitada.

## Decisions so far

- Por grupo existente; sem grupos, o wizard oferece criar Palco/Frente/Aéreo/Piso pela heurística de nome.
- Cores/strobo/matriz não mexem no dimmer por padrão (checkbox “acender o dimmer junto”).
- Re-run atualiza cenas de mesmo nome e reusa páginas (idempotente).
- O `console.generate` antigo sai; o assistente de primeira abertura abre o wizard.

## Not yet specified

- Gobo/zoom/focus/color wheel, EFX/chaser de movimento, cenas globais.

## Comments

<!-- rollup escaneável: uma linha por issue fechada -->

- [01 Wizard de cenas](issues/01-wizard-cenas.md): cenas por grupo (dimmer/cores/moves/strobo/matrizes estáticas) + páginas nomeadas + RGBMatrix animadas; re-run idempotente. Rust 163/27/22, UI 100; smoke WS + save/check.
