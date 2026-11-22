# Bancadas = master dimmer por grupo + FLASH real

Type: implement
Status: done
Blocked by: —

## Contexto

A referência tem `BANCADAS · FADERS` com um fader por grupo (FRONTAL, CONTRA…) e botão `FLASH` embaixo. A v1 mostra os sliders da VC com botão aproximado (`GO`/`TOGGLE`/`FLASH` de mentira: `set_value 0/255` — `issues/03`).

## Escopo

Master dimmer por grupo no engine: um fator por grupo que **multiplica** os canais de intensidade das fixtures do grupo depois do blend normal. Candidato: fader de prioridade `Override` com `BlendMode::Mask` por canal de intensidade (o `Mask` do `universe.rs` já é a multiplicação do fork); validar contra o `SimpleDesk`/Flash (ordem de precedência) e contra blackout/GM.

FLASH real: pressiona = intensidade 100% do escopo enquanto segura, volta ao valor no release (prioridade `Flashing`, como o flash de cena do fork), para o grupo da bancada.

## Sem oráculo

O C++ não tem bancada de grupo — spec própria aqui + testes de tick (sem harness do fork). Deixar a semântica registrada no mapa na hora de fechar.

## UI

Bancadas deixam de ler sliders da VC e passam a ler grupos (nome/valor/fator), + meta `N BANCADAS`; manter compatibilidade: se o `.qxw` tiver sliders, continuar mostrando? (decidir: bancadas = grupos + sliders da VC viram outra seção/frame — conversa com `issues/22`).

Refs: `issues/03-s1-show-live.md`, `issues/14-assistente-gerar-console.md`, `universe.rs` (Mask), `mastertimer.rs` (faders).

## Entrega (22/nov/2026)

- **Engine**: `MasterTimer` guarda o master por grupo (0–255; ausente = 255) e aplica um fader `Mask` por (grupo, universo) na prioridade **`Flashing`** (2) — multiplica a intensidade acumulada de funções **e do programmer** (Override 1); o Simple Desk (3) vence. Canais: dimmer master + dimmers de head (não mexe em RGB). Fixture em dois grupos recebe as duas máscaras (o corpus tem grupos sobrepostos).
- **Protocolo**: `group.set_master {id, value}` → evento `group.master {id, value}`; `groups.list`/`GroupInfo` passaram a carregar `master` (runtime); o host reemite com os masters.
- **UI**: a bancada virou **um fader por grupo** (nome, %, trilho/level/thumb, FLASH) — como a referência; drag → `group.set_master`; FLASH sobe a 255 no press e restaura no release (ponteiro e teclado). Sem grupos = estado vazio. Os sliders da VC clássica saíram da tela (a VC-canvas segue na issue 22).
- **Testes**: engine (cena 200 × master 128 = 100; programmer dimmado; desk vence; master 0 = 0; 255 remove), protocolo (`group.master`) e UI (drag/FLASH/pool). QA com o engine real: 2 bancadas do corpus, 50%/100%. Rust 194 verdes; UI 53.
