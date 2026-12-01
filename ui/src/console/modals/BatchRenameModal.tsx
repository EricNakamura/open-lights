//! Renomear em lote (issue 15): prefixo/sufixo aplicados ao nome de cada função
//! selecionada. O preview mostra o resultado antes de aplicar.

import { useState } from "react";
import type { EngineClient, FunctionInfo } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";
import { ModalFooter } from "./fields";

export function BatchRenameModal({
  functions,
  client,
  onClose,
}: {
  functions: FunctionInfo[];
  client: EngineClient;
  onClose: () => void;
}) {
  const [prefix, setPrefix] = useState("");
  const [suffix, setSuffix] = useState("");
  const renamed = functions.map((fn) => ({
    fn,
    name: `${prefix}${fn.name}${suffix}`.trim(),
  }));
  const changed = renamed.filter((entry) => entry.name && entry.name !== entry.fn.name);
  const apply = () => {
    for (const entry of changed) {
      client.send({ cmd: "function.rename", id: entry.fn.id, name: entry.name });
    }
    onClose();
  };
  return (
    <Modal
      title={`Renomear · ${functions.length} ${functions.length === 1 ? "função" : "funções"}`}
      width="w-[460px]"
      onClose={onClose}
      footer={
        <ModalFooter
          onCancel={onClose}
          label="Renomear"
          onApply={apply}
          disabled={changed.length === 0}
        />
      }
    >
      <div className="flex flex-wrap gap-4">
        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          Prefixo
          <input
            aria-label="Prefixo"
            value={prefix}
            onChange={(event) => setPrefix(event.target.value)}
            className="h-7 w-[160px] rounded border border-line bg-field px-1.5 text-[10px] text-ink"
          />
        </label>
        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          Sufixo
          <input
            aria-label="Sufixo"
            value={suffix}
            onChange={(event) => setSuffix(event.target.value)}
            className="h-7 w-[160px] rounded border border-line bg-field px-1.5 text-[10px] text-ink"
          />
        </label>
      </div>
      <div className="mt-3 rounded border border-line bg-field/60 p-2">
        <p className="text-[9px] tracking-[0.08em] text-dim uppercase">Prévia</p>
        <ul className="mt-1 flex flex-col gap-0.5">
          {renamed.slice(0, 6).map((entry) => (
            <li key={entry.fn.id} className="truncate font-mono text-[10px] text-ink-label">
              {entry.fn.name} → <span className="text-ink">{entry.name || "(vazio)"}</span>
            </li>
          ))}
          {renamed.length > 6 && (
            <li className="font-mono text-[9px] text-dim">+{renamed.length - 6}…</li>
          )}
        </ul>
      </div>
    </Modal>
  );
}
