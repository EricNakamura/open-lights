//! Mover em lote para uma página (issue 15): desvincula as funções selecionadas
//! de todas as páginas e as vincula aos primeiros slots livres da página de
//! destino. Os slots livres são os **visíveis** da grade (fill incluso — issue
//! 17), então funções já mostradas no destino contam como "já estão aqui". Sem
//! slots suficientes, o aplicar fica desabilitado.

import { useState } from "react";
import type { ConsolePageInfo, EngineClient, FunctionInfo } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";
import { ModalFooter } from "./fields";
import { TOTAL } from "../grid/constants";
import { consoleSlots } from "../grid/slots";
import { unbindFunctions } from "../grid/unbind";

export function BatchMoveModal({
  selected,
  functions,
  pages,
  currentPage,
  client,
  onClose,
}: {
  selected: FunctionInfo[];
  functions: FunctionInfo[];
  pages: ConsolePageInfo[];
  currentPage: number;
  client: EngineClient;
  onClose: () => void;
}) {
  const [target, setTarget] = useState(currentPage);
  const targetIndex = pages.findIndex((entry) => entry.id === target);
  const slots = consoleSlots(functions, pages, targetIndex);
  const already = new Set(
    slots.filter((fn): fn is FunctionInfo => fn !== undefined).map((fn) => fn.id),
  );
  const toMove = selected.filter((fn) => !already.has(fn.id));
  // Slots visíveis vazios; os 33–47 entram quando a página visível está cheia.
  const free: number[] = [];
  for (let slot = 0; slot < TOTAL; slot++) {
    if (!slots[slot]) free.push(slot);
  }
  const enough = free.length >= toMove.length;
  const apply = () => {
    // Sai das outras páginas (a função pode estar vinculada em mais de uma).
    unbindFunctions(selected, pages, client, { exceptPage: target });
    toMove.forEach((fn, index) => {
      client.send({
        cmd: "console.set_cell",
        page: target,
        slot: free[index],
        function: fn.id,
      });
    });
    onClose();
  };
  return (
    <Modal
      title={`Mover · ${selected.length} ${selected.length === 1 ? "função" : "funções"}`}
      width="w-[460px]"
      onClose={onClose}
      footer={
        <ModalFooter
          onCancel={onClose}
          label="Mover"
          onApply={apply}
          disabled={!enough || toMove.length === 0}
        />
      }
    >
      <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
        Página de destino
        <select
          aria-label="Página de destino"
          value={target}
          onChange={(event) => setTarget(Number(event.target.value))}
          className="h-7 rounded border border-line bg-field px-1.5 text-[10px] text-ink"
        >
          {pages.map((entry) => (
            <option key={entry.id} value={entry.id}>
              {entry.name || `Página ${entry.id + 1}`}
            </option>
          ))}
        </select>
      </label>
      <p className="mt-3 text-[11px] text-ink-label">
        {toMove.length === 0
          ? "As selecionadas já estão nesta página."
          : `${toMove.length} ${toMove.length === 1 ? "função" : "funções"} para ${free.length} ${free.length === 1 ? "slot livre" : "slots livres"}.`}
      </p>
      {!enough && (
        <p className="mt-1 text-[10px] text-danger">
          Sem slots livres suficientes nesta página.
        </p>
      )}
      <p className="mt-1 text-[9px] text-dim">
        As selecionadas saem das outras páginas. As demais funções não mudam de lugar.
      </p>
    </Modal>
  );
}
