# Velocidades da cena no console (FadeIn/FadeOut/Duration)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: o TEMPO do drawer do EDIT ficou funcional — FADE/DELAY editam a **cena carregada no programmer** (origem do UPDATE, issue 13) via `function.set_speed`; commit no blur/Enter (não dispara por tecla); sem cena carregada os campos ficam desabilitados. A célula da grade já acompanha (`scene.state` reemitido pelo host).
- **Decisão (assumida)**: o engine não tem "delay" — o par do design mapeia o par de fades da cena: FADE = `FadeIn`, DELAY = `FadeOut` (tooltips dizem qual é qual). Duration fica de fora (não aparece no design).
- **Arquivos**: `ui/src/console/drawer/ProgrammerDrawer.tsx` (`SpeedInput` + bloco TEMPO), `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 64 verdes; `npx tsc -b` limpo. (Host/engine já tinham `function.set_speed` + `scene.state`.)
- **Gotchas**: `value` do FADE/DELAY vem do `sceneStates` cacheado (a grade já faz `query.scene` de todas as cenas).
- **Próximo**: issue 26 (editor de matriz).

## Contexto

Veio da issue 22 (quarentena dos Editores clássicos): o console não tem UI para as velocidades da cena. O seletor `TEMPO` do drawer do EDIT está desenhado (FADE/DELAY, desabilitados em `ui/src/console/drawer/ProgrammerDrawer.tsx`) e o protocolo já tem `function.set_speed {id, fade_in?, fade_out?, duration?}` + `scene.state {fade_in, fade_out, duration}`.

## Escopo

- Decidir de onde o TEMPO edita: da **cena carregada no programmer** (a origem do UPDATE, issue 13) ou de outra seleção.
- Habilitar FADE/DELAY (e Duration?) no drawer, emitindo `function.set_speed`; refletir o `scene.state` de volta no drawer.
- O fade mostrado na célula da grade (`ShowScreen` → `scene.state.fade_in`) deve acompanhar sem query extra.

## Em aberto

- O design mostra FADE/DELAY em segundos; Duration não aparece — decidir se entra (Duration é o tempo do passo em Chaser/RGBMatrix).

Refs: `issues/22-destino-telas-antigas.md`, `ui/src/screens/Editors.tsx` (quarentena, referência de comportamento).
