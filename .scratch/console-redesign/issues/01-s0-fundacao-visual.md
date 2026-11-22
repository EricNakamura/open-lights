# S0 · Fundação visual (tokens, fontes, shell, rota)

Type: implement
Status: ready-for-agent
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
