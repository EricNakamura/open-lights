# Bancadas = master dimmer por grupo + FLASH real

Type: implement
Status: needs-triage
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
