//! Campo de caminho do `.qxw` — usado quando o diálogo nativo não está
//! disponível (WebView de dev/testes). O padrão do sistema é o caminho normal.

import { useState } from "react";
import { Modal } from "./Modal";

export function ProjectPathModal({
  title,
  inputLabel,
  submitLabel,
  initial,
  onSubmit,
  onClose,
}: {
  title: string;
  inputLabel: string;
  submitLabel: string;
  initial: string;
  onSubmit: (path: string) => void;
  onClose: () => void;
}) {
  const [path, setPath] = useState(initial);
  return (
    <Modal title={title} width="w-[520px]" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const trimmed = path.trim();
          if (!trimmed) return;
          onSubmit(trimmed);
          onClose();
        }}
        className="flex flex-col gap-2"
      >
        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          {inputLabel}
          <input
            autoFocus
            aria-label={inputLabel}
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder="/Users/…/Show.qxw"
            className="h-8 rounded border border-line bg-field px-2 font-mono text-[10px] text-ink"
          />
        </label>
        <div className="mt-2 flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="submit"
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase"
          >
            {submitLabel}
          </button>
        </div>
      </form>
    </Modal>
  );
}
