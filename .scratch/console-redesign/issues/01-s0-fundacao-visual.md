# S0 · Fundação visual (tokens, fontes, shell, rota)

Type: implement
Status: done
Blocked by: —

## Escopo

Fundação do redesenho: tokens Tailwind, fontes empacotadas, shell do console (TopBar, SideDock, StatusBar) e rota `show | setup`. Nada antigo sai ainda — esta fatia só adiciona a nova base.

## Notes

- **Tokens** (fonte: `research/01-referencia.md` §Tokens) em `ui/src/styles.css` via `@theme` do Tailwind v4: cores (fundo `#121418`, superfície `#1B1E24`, controle `#22262E`, trilho `#333842`, borda `#2A2E37`, textos `#E6E8EC/#C8CCD4/#9AA1AD/#6E7683`, verde `#00E5A0`, vermelho `#FF4D4D`, âmbar `#FFB020`), raios 3/4/5/6/8/10, famílias `font-ui` (Inter) / `font-mono` (JetBrains Mono).
- **Fontes**: baixar Inter + JetBrains Mono (OFL) woff2 para `ui/public/fonts/` + `@font-face` no topo do `styles.css`. Contexto offline (rig) — sem CDN. CSP do Tauri é `null`, sem ajuste.
- **Shell** (`ui/src/console/`): `Shell.tsx` (grid: header 60px / body / dock 80px), `TopBar.tsx` (SETUP → rota setup; toggle LIVE/EDIT; BPM (placeholder até issue 19); MASTER → `grandmaster.set` (label + track rail/level/thumb + `NN%`); BLACKOUT → `engine.blackout`), `SideDock.tsx` (STORE/UPDATE/CLEAR/BLIND — 58×60, r8, ícone + rótulo 10px; estados âmbar/vermelho), `StatusBar.tsx` (24px: mensagem à esquerda, contagem à direita).
- **Rota**: `App.tsx` mantém `EngineClient`/`AppStore` intactos e troca `Screen` por `view: "show" | "setup"` (+ rotas internas das telas antigas, montadas só quando decidido nas fatias seguintes). LIVE/EDIT é estado de UI (`consoleMode`), **não** mexer em `design/operate` do engine nesta fatia.
- **Estado de console** no cliente (contexto ou hook): `consoleMode: live|edit`, `blind: bool`, `storeArmed: bool`, seleção de pools (até E2b), página da grade.
- Classes utilitárias repetidas podem virar `@utility` no `styles.css` (ex.: `panel`, `chip`) — sem CSS por classe novo.
- Referência visual: regenerar os renders pelo pipeline (`research/01-referencia.md` §pipeline) e comparar header/dock/status.

## Critérios

- Shell renderiza com os tokens e fontes da referência; MASTER e BLACKOUT operam o engine; SETUP navega para a rota (vazia nesta fatia).
- Teste smoke do Shell (renderiza, MASTER emite `grandmaster.set`, BLACKOUT alterna).

## Entrega (22/nov/2026)

- **Tokens** em `@theme` (`ui/src/styles.css`) + `@font-face` (Inter var + JetBrains Mono var, subsets latin, empacotadas em `ui/public/fonts` com README/OFL). CSS antigo intacto (classes das telas clássicas).
- **Shell** (`ui/src/console/`): `Shell/TopBar/SideDock/StatusBar/ConsoleContext` + `ConsoleApp` (rota SHOW ⇄ SETUP) e stubs `ShowScreen`/`SetupScreen` que as fatias S1/S3 preenchem. MASTER → `grandmaster.set`, BLACKOUT → `engine.blackout`; BPM é placeholder (issue 19); UPDATE/CLEAR/BLIND desabilitados com TODO (issues 05/06/13).
- **Telas antigas**: saíram da navegação para `ui/src/legacy/LegacyApp.tsx` (shell antigo completo, com Design/Operate/Panic/GM), alcançáveis pelo botão temporário "Clássicas" no TopBar — some no S5 (issue 22). `App.tsx` agora roteia console ⇄ clássicas e envia `query.groups` no welcome.
- **Cliente**: tipos do `groups.list` (E1) no `protocol.ts`/`store.ts`.
- **Testes**: `ui/src/console/console.test.tsx` (4 casos: copy do shell, MASTER/BLACKOUT, STORE armando + BLIND desabilitado, navegação SETUP/Clássicas). Suíte UI 19 verdes; `cargo test` 181 verdes.
