//! Casca comum dos modais do SETUP: X, esc e click fora fecham. O esc é
//! capturado para não limpar a seleção da tabela técnica por baixo.

import { useEffect, useRef } from "react";

export function Modal({
  title,
  width,
  align = "center",
  border = "border-line",
  closeOnOutside = true,
  onClose,
  footer,
  children,
}: {
  title: string;
  width: string;
  align?: "center" | "left";
  border?: string;
  /// Popovers de preenchimento não fecham com clique fora (item 6, issue 42).
  closeOnOutside?: boolean;
  onClose: () => void;
  footer?: React.ReactNode;
  children: React.ReactNode;
}) {
  const dialog = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== "Tab" || !dialog.current) return;
      // Focus trap: Tab/Shift+Tab cicla só dentro do modal.
      const focusable = [...dialog.current.querySelectorAll<HTMLElement>(
        'button:not([disabled]), input:not([disabled]), select:not([disabled]), [href]',
      )];
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [onClose]);
  useEffect(() => {
    dialog.current?.querySelector<HTMLElement>("input, select, button")?.focus();
  }, []);

  return (
    <div
      data-modal
      onClick={(event) => {
        if (closeOnOutside && event.target === event.currentTarget) onClose();
      }}
      className={`fixed inset-0 z-50 flex bg-black/60 p-6 ${
        align === "left" ? "items-start justify-start pl-[340px] pt-[76px]" : "items-center justify-center"
      }`}
    >
      <div
        ref={dialog}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        onClick={(event) => event.stopPropagation()}
        className={`${width} max-h-[85vh] overflow-y-auto rounded-lg border ${border} bg-surface shadow-2xl`}
      >
        <header className="flex h-[52px] items-center justify-between border-b border-line px-4">
          <h2 className="text-[11px] font-medium tracking-[0.1em] text-ink uppercase">{title}</h2>
          <button
            type="button"
            aria-label="Fechar"
            onClick={onClose}
            className="flex h-6 w-6 cursor-pointer items-center justify-center rounded text-[16px] text-dim hover:bg-control hover:text-ink"
          >
            ×
          </button>
        </header>
        <div className="px-4 py-4">{children}</div>
        {footer && (
          <footer className="flex items-center justify-end gap-2 border-t border-line px-4 py-3">
            {footer}
          </footer>
        )}
      </div>
    </div>
  );
}