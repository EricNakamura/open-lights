//! Apagar em lote (issue 15): confirmação em dois toques (o WebView2 não tem
//! `confirm`) e `function.delete` em cada função selecionada.

import { useState } from "react";
import type { EngineClient, FunctionInfo } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";
import { ModalFooter } from "./fields";

export function BatchDeleteModal({
  functions,
  client,
  onClose,
}: {
  functions: FunctionInfo[];
  client: EngineClient;
  onClose: () => void;
}) {
  const [armed, setArmed] = useState(false);
  const apply = () => {
    if (!armed) {
      setArmed(true);
      return;
    }
    for (const fn of functions) {
      client.send({ cmd: "function.delete", id: fn.id });
    }
    onClose();
  };
  return (
    <Modal
      title={`Apagar · ${functions.length} ${functions.length === 1 ? "função" : "funções"}`}
      width="w-[460px]"
      border="border-danger"
      onClose={onClose}
      footer={
        <ModalFooter
          onCancel={onClose}
          label={armed ? "Confirmar apagar" : "Apagar"}
          onApply={apply}
          danger
        />
      }
    >
      <p className="text-[11px] text-danger">
        {armed
          ? "Toque de novo para apagar de vez."
          : "As funções abaixo serão apagadas e saem das células e faders."}
      </p>
      <ul className="mt-2 flex flex-col gap-0.5">
        {functions.slice(0, 8).map((fn) => (
          <li key={fn.id} className="truncate font-mono text-[10px] text-ink-label">
            {fn.name}
          </li>
        ))}
        {functions.length > 8 && (
          <li className="font-mono text-[9px] text-dim">+{functions.length - 8}…</li>
        )}
      </ul>
    </Modal>
  );
}
