//! Barra de edições em lote da grade PLAYBACK (issue 15): aparece quando há
//! funções selecionadas e abre o menu de lote (tempos, valores do programmer,
//! renomear, mover para página, desvincular e apagar). O menu usa a lib local
//! `@openlights/context-menu`; cada ação abre um modal em `../modals/`.

import { useState } from "react";
import type {
  ConsoleFaderInfo,
  ConsolePageInfo,
  EngineClient,
  FunctionInfo,
  ProgrammerValue,
} from "../../protocol";
import { ContextMenu, useContextMenu, type MenuItem } from "@openlights/context-menu";
import { BatchDeleteModal } from "../modals/BatchDeleteModal";
import { BatchMoveModal } from "../modals/BatchMoveModal";
import { BatchRenameModal } from "../modals/BatchRenameModal";
import { BatchTimesModal } from "../modals/BatchTimesModal";
import { BatchValuesModal } from "../modals/BatchValuesModal";
import { unbindFunctions } from "./unbind";

type BatchModal = "times" | "values" | "rename" | "move" | "delete" | null;

export function BatchBar({
  selected,
  functions,
  pages,
  faders,
  currentPage,
  programmerValues,
  client,
  onClear,
}: {
  selected: FunctionInfo[];
  /// Todas as funções do projeto (o "Mover para página" calcula os slots
  /// visíveis do destino com o mesmo fill da grade — issue 17).
  functions: FunctionInfo[];
  pages: ConsolePageInfo[];
  faders: ConsoleFaderInfo[];
  currentPage: number;
  programmerValues: ProgrammerValue[];
  client: EngineClient;
  onClear: () => void;
}) {
  const [modal, setModal] = useState<BatchModal>(null);
  const [menu, openMenu, closeMenu] = useContextMenu();
  const sceneIds = selected.filter((fn) => fn.kind === "Scene").map((fn) => fn.id);
  const bound = new Set(pages.flatMap((page) => page.cells.map((cell) => cell.function)));
  const anyBound = selected.some((fn) => bound.has(fn.id));

  // Desvincular: remove a função de todas as páginas (pode estar em mais de
  // uma) e dos faders (issue 21).
  const unbind = () => unbindFunctions(selected, pages, client, { faders });

  const items: MenuItem[] = [
    { label: "Tempos…", onSelect: () => setModal("times") },
    {
      label: "Valores do programmer…",
      onSelect: () => setModal("values"),
      disabled: sceneIds.length === 0 || programmerValues.length === 0,
    },
    { label: "Renomear…", onSelect: () => setModal("rename") },
    {
      label: "Mover para página…",
      onSelect: () => setModal("move"),
      disabled: pages.length === 0,
    },
    { label: "Desvincular", onSelect: unbind, disabled: !anyBound },
    { label: "Apagar", onSelect: () => setModal("delete"), danger: true },
    { label: "Limpar seleção", onSelect: onClear },
  ];

  return (
    <>
      <div className="mt-2 flex items-center gap-2 rounded border border-select/40 bg-select/10 px-2 py-1">
        <span className="font-mono text-[10px] text-select">
          {selected.length} {selected.length === 1 ? "selecionada" : "selecionadas"}
        </span>
        <button
          type="button"
          aria-label="Menu de lote"
          onClick={(event) => openMenu(event)}
          className="h-6 cursor-pointer rounded border border-select/60 px-2 text-[9px] font-medium tracking-[0.08em] text-select uppercase hover:bg-select/20"
        >
          Lote ▾
        </button>
        <button
          type="button"
          onClick={onClear}
          className="h-6 cursor-pointer rounded px-2 text-[9px] tracking-[0.08em] text-dim uppercase hover:text-ink-label"
        >
          Limpar
        </button>
      </div>
      {menu && (
        <ContextMenu
          x={menu.point.x}
          y={menu.point.y}
          items={items}
          label="Edições em lote"
          onClose={closeMenu}
        />
      )}
      {modal === "times" && (
        <BatchTimesModal
          ids={selected.map((fn) => fn.id)}
          client={client}
          onClose={() => setModal(null)}
        />
      )}
      {modal === "values" && (
        <BatchValuesModal
          sceneIds={sceneIds}
          values={programmerValues}
          client={client}
          onClose={() => setModal(null)}
        />
      )}
      {modal === "rename" && (
        <BatchRenameModal
          functions={selected}
          client={client}
          onClose={() => setModal(null)}
        />
      )}
      {modal === "move" && (
        <BatchMoveModal
          selected={selected}
          functions={functions}
          pages={pages}
          currentPage={currentPage}
          client={client}
          onClose={() => setModal(null)}
        />
      )}
      {modal === "delete" && (
        <BatchDeleteModal
          functions={selected}
          client={client}
          onClose={() => setModal(null)}
        />
      )}
    </>
  );
}
