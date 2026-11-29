//! Toast de erro do engine (issue 32): mostra a última mensagem do evento
//! `error` (comando + motivo) e limpa sozinho; o × fecha antes.

import { useEffect, useSyncExternalStore } from "react";
import { AppStore } from "../store";

export function ErrorToast({ store }: { store: AppStore }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const error = state.lastError;
  useEffect(() => {
    if (!error) return;
    const timer = setTimeout(() => store.update((s) => ({ ...s, lastError: null })), 6000);
    return () => clearTimeout(timer);
  }, [error, store]);
  if (!error) return null;
  const clear = () => store.update((s) => ({ ...s, lastError: null }));
  return (
    <div
      role="alert"
      className="fixed bottom-4 left-1/2 z-[60] flex max-w-[560px] -translate-x-1/2 items-center gap-3 rounded-md border border-danger bg-surface px-4 py-2.5 shadow-2xl"
    >
      <span className="shrink-0 text-[9px] font-medium tracking-[0.1em] text-danger uppercase">
        {error.command ? `erro · ${error.command}` : "erro"}
      </span>
      <span className="min-w-0 text-[11px] text-ink">{error.reason}</span>
      <button
        type="button"
        aria-label="Fechar aviso"
        onClick={clear}
        className="h-5 w-5 shrink-0 cursor-pointer rounded text-[13px] text-dim hover:bg-control hover:text-ink"
      >
        ×
      </button>
    </div>
  );
}
