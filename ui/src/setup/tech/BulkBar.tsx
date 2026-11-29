//! Barra de ações em lote do SETUP técnico (referência quadro 05).

import { useState } from "react";

export function BulkBar({
  count,
  onResequence,
  onDelete,
}: {
  count: number;
  onResequence: () => void;
  onDelete: () => void;
}) {
  const disabled = count === 0;
  // Excluir em lote em 2 toques (issue 40): `fixture.delete` limpa cenas, sem undo.
  const [armed, setArmed] = useState(false);
  return (
    <div className="flex flex-wrap items-center gap-2 rounded-md border border-edit/60 bg-edit/5 px-3 py-2">
      <span className="mr-2 text-[10px] font-medium tracking-[0.06em] text-edit uppercase">
        {count} {count === 1 ? "selecionado" : "selecionados"}
      </span>
      <BulkButton disabled title="TODO issue 23">
        Inverter pan
      </BulkButton>
      <BulkButton disabled title="TODO issue 23">
        Inverter tilt
      </BulkButton>
      <BulkButton disabled title="TODO issue 23">
        Trocar modo DMX
      </BulkButton>
      <BulkButton disabled={disabled} onClick={onResequence}>
        Reendereçar sequencial
      </BulkButton>
      {armed && !disabled ? (
        <span className="flex items-center gap-2">
          <span className="text-[9px] text-danger">
            excluir {count} {count === 1 ? "aparelho" : "aparelhos"}? cenas que os usam perdem os
            valores
          </span>
          <button
            type="button"
            aria-label="Confirmar exclusão"
            onClick={() => {
              onDelete();
              setArmed(false);
            }}
            className="h-7 cursor-pointer rounded bg-danger px-3 text-[9px] font-medium text-app uppercase"
          >
            Excluir
          </button>
          <button
            type="button"
            aria-label="Cancelar exclusão"
            onClick={() => setArmed(false)}
            className="h-7 w-7 cursor-pointer rounded border border-line bg-control text-[9px] text-dim"
          >
            ✕
          </button>
        </span>
      ) : (
        <button
          type="button"
          disabled={disabled}
          onClick={() => setArmed(true)}
          className="h-7 cursor-pointer rounded border border-danger/60 px-3 text-[9px] font-medium tracking-[0.06em] text-danger uppercase hover:bg-danger/10 disabled:cursor-not-allowed disabled:border-line disabled:text-dim"
        >
          Excluir
        </button>
      )}
      <span className="ml-auto text-[9px] text-dim">esc para limpar a seleção</span>
    </div>
  );
}

function BulkButton({
  disabled,
  title,
  onClick,
  children,
}: {
  disabled?: boolean;
  title?: string;
  onClick?: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      title={title}
      onClick={onClick}
      className="h-7 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.06em] text-ink-label uppercase hover:border-hover hover:text-ink disabled:cursor-not-allowed disabled:text-dim"
    >
      {children}
    </button>
  );
}