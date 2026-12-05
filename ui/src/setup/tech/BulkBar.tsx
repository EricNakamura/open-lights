//! Barra de ações em lote do SETUP técnico (referência quadro 05).

import { useState } from "react";

export function BulkBar({
  count,
  modes,
  modeHint,
  onResequence,
  onDelete,
  onSetMode,
}: {
  count: number;
  /// Modos disponíveis nas definições das fixtures selecionadas (interseção).
  modes: string[];
  /// Explicação quando não há modo em comum (modelos mistos).
  modeHint?: string;
  onResequence: () => void;
  onDelete: () => void;
  onSetMode: (mode: string) => void;
}) {
  const disabled = count === 0;
  const [modeOpen, setModeOpen] = useState(false);
  const [targetMode, setTargetMode] = useState("");
  // Excluir em lote em 2 toques (issue 40): `fixture.delete` limpa cenas, sem undo.
  const [armed, setArmed] = useState(false);
  return (
    <div className="flex flex-wrap items-center gap-2 rounded-md border border-edit/60 bg-edit/5 px-3 py-2">
      <span className="mr-2 text-[10px] font-medium tracking-[0.06em] text-edit uppercase">
        {count} {count === 1 ? "selecionado" : "selecionados"}
      </span>
      <BulkButton
        disabled={disabled || modes.length === 0}
        title={modes.length === 0 ? modeHint : undefined}
        onClick={() => {
          setTargetMode(modes[0] ?? "");
          setModeOpen(true);
        }}
      >
        Trocar modo DMX
      </BulkButton>
      {modeHint && <span className="text-[9px] text-dim">{modeHint}</span>}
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
      {modeOpen && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-app/70" onClick={() => setModeOpen(false)}>
          <div
            role="dialog"
            aria-label="Trocar modo DMX em lote"
            className="flex w-[280px] flex-col gap-3 rounded-lg border border-line bg-surface p-4"
            onClick={(event) => event.stopPropagation()}
          >
            <p className="text-[10px] tracking-[0.08em] text-muted uppercase">
              Modo destino · {count} {count === 1 ? "aparelho" : "aparelhos"}
            </p>
            <select
              aria-label="Modo destino"
              value={targetMode}
              onChange={(event) => setTargetMode(event.target.value)}
              className="h-8 rounded border border-line bg-field px-2 text-[10px] text-ink"
            >
              {modes.map((mode) => (
                <option key={mode} value={mode}>
                  {mode}
                </option>
              ))}
            </select>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => {
                  onSetMode(targetMode);
                  setModeOpen(false);
                }}
                className="h-7 flex-1 cursor-pointer rounded bg-edit text-[10px] font-medium text-app uppercase"
              >
                Aplicar
              </button>
              <button
                type="button"
                onClick={() => setModeOpen(false)}
                className="h-7 cursor-pointer rounded border border-line bg-control px-3 text-[10px] text-dim"
              >
                Cancelar
              </button>
            </div>
          </div>
        </div>
      )}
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