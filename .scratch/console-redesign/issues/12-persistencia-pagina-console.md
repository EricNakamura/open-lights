# Persistência da página de console (slots, páginas, vínculo no .qxw)

Type: implement
Status: done
Blocked by: —

## Contexto

A grade da referência tem `PLAYBACK · PÁGINA 1`, células numeradas estáveis (01, 02, 04, 06… com vazios no meio) e meta `12/48 CENAS`. Na v1 a numeração é sequencial e não há paging (issue 03).

## Escopo

Modelo persistente do console: páginas, slots numerados, ordem e vínculo `célula ↔ função` gravados no `.qxw` como bloco opcional (compatível: arquivo antigo carrega sem o bloco → grade sequencial). Definir:

- Formato do bloco (candidato: elemento próprio no `VirtualConsole` ou no `Engine`; espelhar o que a fork vier a fazer para escrita em paridade quando existir).
- Capacidade por página (design mostra 48), navegação de páginas, slots vazios nomeados.
- Migração/ida-e-volta: R1/R3 + R5 (nada perdido).

## Em aberto

- Página do console = frame da VC? (decisão de arquitetura; conversa com o esforço `.scratch/virtual-console`).
- "12/48 CENAS": confirmar significado com o Eric na hora de especificar.

Refs: `issues/03-s1-show-live.md`, `issues/13-update-store-celula-ocupada.md`.

## Decisões (26/nov/2026)

- **Bloco no `<Engine>`**: `<ConsolePage ID="0"><Cell Slot="4" Function="21"/></ConsolePage>`, ao lado de `Function`/`FixtureGroup`/`Palette`. O fork/QLC+ descarta elemento desconhecido ao salvar (o R5 já aceita isso); paridade de escrita fica para quando a fork modelar o console.
- **Página independente da VC por enquanto** — o acoplamento com o canvas é decisão da issue 22.
- **`12/48 CENAS`** = slots ocupados / capacidade 48 (confirmado em `research/01-referencia.md`); a grade já mostrava isso na v1.
- **Sem página no `.qxw` → grade sequencial** (arquivo antigo abre idêntico).

## Entrega (26/nov/2026)

- **Engine**: `Engine.console_pages: Vec<Element>` (opcional, preservado como lido); `edit::console_set_cell(page, slot, function)` cria a página se faltar, ordena as células por slot (escrita estável, R1) e valida slot < `CONSOLE_SLOTS` (48) e função existente; `function_delete` limpa a célula da função apagada.
- **Protocolo**: `query.console` → `console.list {pages[{id, cells[{slot, function}]}]}`; `console.set_cell {page, slot, function?}` (`null` limpa). `scene.create`, `programmer.store` e `dmxdump.to_scene` ganharam `page?`/`slot?` opcionais — os três caminhos que criam cena numa célula vinculam o slot.
- **UI**: a grade lê a página (slots 0-based, `PÁGINA {id+1}`); **funções sem vínculo preenchem as lacunas na ordem** — nada some ao migrar um show sequencial. `+`/`GRAVAR AQUI` de uma célula mandam `page`/`slot`.
- **Testes**: engine (`console_set_cell` cria/troca/limpa/valida + round-trip; `function_delete` limpa a célula; workspace round-trip do bloco), protocolo (`query.console`/`console.set_cell`/`scene.create` com vínculo) e UI (slots com lacuna + vínculo no `+`). QA com o engine headless: `scene.create{page:0,slot:4}` → `console.list` com a célula e `<ConsolePage>` gravado no `.qxw`. Rust 203 verdes; UI 60.
- **Fora desta fatia**: navegação entre páginas (só existe `PÁGINA 1`; não há comando de criar página) e STORE/UPDATE em **célula ocupada** (issue 13).

## Comments

- **26/nov/2026 — QA de interface**: o "fora desta fatia" (navegação entre páginas + vínculo de célula com `console.set_cell`, que não tem UI) virou a `issues/34`.
