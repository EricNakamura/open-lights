//! SHOW · LIVE/EDIT (quadros 01/02/03): pools, grade de cenas, bancadas e
//! drawer do programmer (EDIT) ou barra de status (LIVE). Blind vem do engine;
//! o chrome do workspace fica âmbar no EDIT e vermelho no BLIND.
//!
//! A bancada tem uma alça de resize (arraste ou setas) com altura lembrada
//! **por modo** — no EDIT ela começa menor para as 3 linhas de playback caberem.

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { Bank } from "./bank/Bank";
import { useConsole, type ConsoleMode } from "./ConsoleContext";
import { ProgrammerDrawer } from "./drawer/ProgrammerDrawer";
import { PlaybackGrid } from "./grid/PlaybackGrid";
import { EfxEditor } from "./modals/EfxEditor";
import { MatrixEditor } from "./modals/MatrixEditor";
import { Pools } from "./pools/Pools";
import { StatusBar } from "./StatusBar";

const BANK_MIN = 160;
const BANK_MAX = 620;
/// Altura padrão da bancada por modo (a referência tem a bancada menor no EDIT).
const BANK_DEFAULT: Record<ConsoleMode, number> = { live: 380, edit: 200 };

function bankKey(mode: ConsoleMode) {
  return `openlights.bankHeight.${mode}`;
}

function storedBankHeight(mode: ConsoleMode): number {
  const stored = Number(localStorage.getItem(bankKey(mode)));
  if (Number.isFinite(stored) && stored >= BANK_MIN) {
    return Math.min(stored, BANK_MAX);
  }
  return BANK_DEFAULT[mode];
}

export function ShowScreen({
  store,
  client,
}: {
  store: AppStore;
  client: EngineClient;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const { mode, storeArmed, setStoreArmed, shortcutMode } = useConsole();
  const blind = state.blind;
  const [bankHeight, setBankHeight] = useState(() => storedBankHeight(mode));
  const [matrixEditor, setMatrixEditor] = useState<number | null>(null);
  const [efxEditor, setEfxEditor] = useState<number | null>(null);
  const drag = useRef<{ y: number; start: number } | null>(null);

  // Cada modo lembra a própria altura (o EDIT começa menor).
  useEffect(() => setBankHeight(storedBankHeight(mode)), [mode]);

  // `fade_in` das cenas da grade (o `scene.state` fica cacheado no store).
  // Só quando a lista de funções muda: depender de `sceneStates` aqui faria
  // cada resposta re-disparar as queries ainda pendentes (herd O(n²)).
  useEffect(() => {
    for (const fn of state.functions) {
      if (fn.kind === "Scene" && !state.sceneStates[fn.id]) {
        client.send({ cmd: "query.scene", id: fn.id });
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [state.functions, client]);

  const clampBank = (value: number) => Math.max(BANK_MIN, Math.min(BANK_MAX, value));
  const commitBank = (value: number) => {
    const clamped = clampBank(value);
    setBankHeight(clamped);
    localStorage.setItem(bankKey(mode), String(clamped));
  };

  // Clique simples substitui a seleção pelo grupo (as páginas de atributos
  // passam a refletir só ele); Shift/Cmd/Ctrl somam o grupo à seleção.
  const toggleGroup = (id: number, additive: boolean) =>
    client.send({ cmd: "programmer.select", groups: [id], toggle: additive });
  const applyPalette = (id: number) => client.send({ cmd: "programmer.apply_palette", id });
  const selected = state.programmer.selection.length;
  const addGroup = (name: string, fixtures: number[]) =>
    client.send({ cmd: "group.create", name, fixtures });
  // Bancada "alterada" (quadro 02, issue 33): grupo com alguma fixture staged.
  const staged = new Set(state.programmer.values.map((value) => value.fixture));
  const alteredGroups = new Set(
    state.groups
      .filter((group) => group.fixtures.some((id) => staged.has(id)))
      .map((group) => group.id),
  );

  return (
    <div className="flex h-full min-h-0">
      <Pools
        groups={state.groups}
        fixtures={state.fixtures}
        selection={state.programmer.selection}
        onToggleGroup={toggleGroup}
        onAddGroup={addGroup}
        onRenameGroup={(id, name) => client.send({ cmd: "group.rename", id, name })}
        onDeleteGroup={(id) => client.send({ cmd: "group.delete", id })}
        onSetGroupFixtures={(id, fixtures) =>
          client.send({ cmd: "group.set_fixtures", id, fixtures })
        }
        palettes={state.palettes}
        onApplyPalette={applyPalette}
        onCreatePalette={(palette_type, name, value) =>
          client.send({ cmd: "palette.create", palette_type, name, value })
        }
        onCapturePalette={(group, name) => client.send({ cmd: "palette.capture", group, name })}
        onRenamePalette={(id, name) => client.send({ cmd: "palette.rename", id, name })}
        onSetPaletteValue={(id, value) => client.send({ cmd: "palette.set_value", id, value })}
        onDeletePalette={(id) => client.send({ cmd: "palette.delete", id })}
      />
      <section
        className={`flex min-w-0 flex-1 flex-col border ${
          blind ? "border-danger" : mode === "edit" ? "border-edit" : "border-transparent"
        }`}
      >
        <div className="min-h-0 flex-1 overflow-y-auto">
          <PlaybackGrid
            functions={state.functions}
            pages={state.consolePages}
            faders={state.consoleFaders}
            running={state.running}
            sceneStates={state.sceneStates}
            storeArmed={storeArmed}
            hasProgrammer={state.programmer.values.length > 0}
            programmerValues={state.programmer.values}
            onStored={() => setStoreArmed(false)}
            client={client}
            onEditMatrix={setMatrixEditor}
            onEditEfx={setEfxEditor}
          />
        </div>
        <div
          role="separator"
          aria-orientation="horizontal"
          aria-label="Redimensionar bancada"
          aria-valuenow={bankHeight}
          aria-valuemin={BANK_MIN}
          aria-valuemax={BANK_MAX}
          tabIndex={0}
          title="Arraste (ou use as setas) para redimensionar a bancada"
          onPointerDown={(event) => {
            event.preventDefault();
            // Captura para o arraste continuar fora da alça (jsdom não implementa).
            try {
              event.currentTarget.setPointerCapture(event.pointerId);
            } catch {
              /* sem captura: o arraste ainda funciona dentro da alça */
            }
            drag.current = { y: event.clientY, start: bankHeight };
          }}
          onPointerMove={(event) => {
            if (!drag.current) return;
            setBankHeight(
              clampBank(drag.current.start + (drag.current.y - event.clientY)),
            );
          }}
          onPointerUp={() => {
            if (!drag.current) return;
            drag.current = null;
            localStorage.setItem(bankKey(mode), String(bankHeight));
          }}
          onPointerCancel={() => {
            drag.current = null;
          }}
          onKeyDown={(event) => {
            if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
            event.preventDefault();
            commitBank(bankHeight + (event.key === "ArrowUp" ? 16 : -16));
          }}
          className="h-1.5 shrink-0 cursor-row-resize bg-transparent hover:bg-edit/40 focus-visible:bg-edit/40"
        />
        <Bank
          groups={state.groups}
          altered={alteredGroups}
          faders={state.consoleFaders}
          functions={state.functions}
          client={client}
          height={bankHeight}
        />
        {mode === "edit" ? (
          <ProgrammerDrawer store={store} client={client} />
        ) : (
          <StatusBar
            message={
              blind
                ? "BLIND ATIVO · NADA VAI PARA A SAÍDA DMX"
                : shortcutMode === "configure"
                  ? "CONFIGURANDO TECLAS · CLIQUE NA CENA E PRESSIONE A TECLA"
                  : shortcutMode === "play"
                    ? "ATALHOS ATIVOS · DIGITAÇÃO BLOQUEADA"
                    : selected > 0
                      ? "APARELHOS SELECIONADOS"
                      : "NENHUM APARELHO SELECIONADO"
            }
            count={
              blind
                ? "SAÍDA CONGELADA"
                : shortcutMode !== null
                  ? "TECLAS"
                  : `${selected} ${selected === 1 ? "SELECIONADO" : "SELECIONADOS"}`
            }
            tone={blind ? "blind" : "normal"}
          />
        )}
      </section>
      {efxEditor !== null && (
        <EfxEditor
          id={efxEditor}
          store={store}
          client={client}
          onClose={() => setEfxEditor(null)}
        />
      )}
      {matrixEditor !== null && (
        <MatrixEditor
          id={matrixEditor}
          store={store}
          client={client}
          onClose={() => setMatrixEditor(null)}
        />
      )}
    </div>
  );
}
