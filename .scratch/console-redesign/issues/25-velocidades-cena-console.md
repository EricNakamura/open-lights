# Velocidades da cena no console (FadeIn/FadeOut/Duration)

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

Veio da issue 22 (quarentena dos Editores clássicos): o console não tem UI para as velocidades da cena. O seletor `TEMPO` do drawer do EDIT está desenhado (FADE/DELAY, desabilitados em `ui/src/console/drawer/ProgrammerDrawer.tsx`) e o protocolo já tem `function.set_speed {id, fade_in?, fade_out?, duration?}` + `scene.state {fade_in, fade_out, duration}`.

## Escopo

- Decidir de onde o TEMPO edita: da **cena carregada no programmer** (a origem do UPDATE, issue 13) ou de outra seleção.
- Habilitar FADE/DELAY (e Duration?) no drawer, emitindo `function.set_speed`; refletir o `scene.state` de volta no drawer.
- O fade mostrado na célula da grade (`ShowScreen` → `scene.state.fade_in`) deve acompanhar sem query extra.

## Em aberto

- O design mostra FADE/DELAY em segundos; Duration não aparece — decidir se entra (Duration é o tempo do passo em Chaser/RGBMatrix).

Refs: `issues/22-destino-telas-antigas.md`, `ui/src/screens/Editors.tsx` (quarentena, referência de comportamento).
