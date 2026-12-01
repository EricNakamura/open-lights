//! Mover em lote para uma página (issue 15): desvincula as funções selecionadas
//! de todas as páginas e as vincula aos primeiros slots livres da página de
//! destino. Sem slots suficientes, o aplicar fica desabilitado.

import { useState } from "react";
import type { ConsolePageInfo, EngineClient, FunctionInfo } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";
import { TOTAL } from "../grid/constants";

export function BatchMoveModal({
  functions,
  pages,
  currentPage,
  client,
  onClose,
}: {
  functions: FunctionInfo[];
  pages: ConsolePageInfo[];
  currentPage: number;
  client: EngineClient;
  onClose: () => void;
}) {
  const [target, setTarget] = useState(currentPage);
  const page = pages.find((entry) => entry.id === target);
  const occupied = new Set((page?.cells ?? []).map((cell) => cell.slot));
  const already = new Set((page?.cells ?? []).map((cell) => cell.function));
  const toMove = functions.filter((fn) => !already.has(fn.id));
  const free: number[] = [];
  for (let slot = 0; slot < TOTAL && free.length < toMove.length; slot++) {
    if (!occupied.has(slot)) free.push(slot);
  }
  const enough = free.length >= toMove.length;
  const apply = () => {
    // Sai das outras páginas (a função pode estar vinculada em mais de uma).
    for (const other of pages) {
      if (other.id === target) continue;
      for (const cell of other.cells) {
        if (functions.some((fn) => fn.id === cell.function)) {
          client.send({
            cmd: "console.set_cell",
            page: other.id,
            slot: cell.slot,
            function: null,
          });
        }
      }
    }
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
      title={`Mover · ${functions.length} ${functions.length === 1 ? "função" : "funções"}`}
      width="w-[460px]"
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="button"
            disabled={!enough || toMove.length === 0}
            onClick={apply}
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
          >
            Mover
          </button>
        </>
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
