# Bancada de faders redimensionável (QA do Eric: grade cortada no EDIT)

Type: implement
Status: done
Blocked by: —

## Relato (QA, 25/nov/2026)

> "quando entro em edit mode eu não consigo mais ver os botões do playback; eu gostava que fosse resize."

**Repro** (1920×1080, projeto com 21 cenas, app real):
1. Abrir o console em LIVE → EDIT.
2. A grade `PLAYBACK · PÁGINA 1` fica com 410 px (60→470): mostra a 1ª e a 2ª linha (pitch 190) e a **3ª linha começa em ~480 → fica fora da área** (só com rolagem).
3. Causa medida: bancada fixa de **390 px** + drawer **220 px** = 610 dos 1020 da seção; a grade fica com o resto.

## Correção

- Alça de resize (`role=separator`, `aria-label="Redimensionar bancada"`) entre a grade e a bancada: arraste (com captura de ponteiro) e setas ↑/↓ (16 px), clamp **160–620 px**.
- Altura **lembrada por modo** em `localStorage` (`openlights.bankHeight.live` = 380 padrão; `openlights.bankHeight.edit` = 200 padrão — como o design do quadro 02, que tem a área de faders menor no EDIT).
- A bancada virou flexível: o trilho do fader é `flex-1` (min 40 px) e a coluna usa `h-full`, então alturas menores não cortam os faders.

## Aceite (QA)

- EDIT no padrão (200 px): grade 60→653 → a **3ª linha de playback aparece**; arraste real de +120 px no browser → bancada 320 px (grade 533); reload → altura persistida; LIVE mantém a sua (380 px).
- Setas ↑/↓ ajustam e persistem; clamp inferior respeitado no arraste exagerado.
- Testes: `show.test.tsx > bancada redimensionável` (drag, clamp, teclado, memória por modo) — UI 57 verdes.

## Fora

- Resize do drawer do programmer (fica nos 220 px do design); reordenar/ocultar a bancada.
