//! Renderer único dos menus de contexto do console (issue 28): posição com
//! clamp na janela, backdrop que fecha, Escape e tokens do design — um lugar só
//! para todo menu.
//!
//! Padrão: a área guarda `{ x, y, payload }` no `onContextMenu` e renderiza o
//! menu `<Área>Menu.tsx` desta pasta; markup de menu nunca mora na tela.

import { useEffect } from "react";

export interface MenuItem {
  label: string;
  onSelect: () => void;
  /// Vermelho para ação destrutiva (Apagar).
  danger?: boolean;
}

/// Menu aberto numa posição da janela: clicar num item executa e fecha.
export function ContextMenu({
  x,
  y,
  items,
  onClose,
}: {
  x: number;
  y: number;
  items: MenuItem[];
  onClose: () => void;
}) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <>
      <div
        className="fixed inset-0 z-40"
        onClick={onClose}
        onContextMenu={(event) => {
          event.preventDefault();
          onClose();
        }}
      />
      <div
        role="menu"
        className="fixed z-50 min-w-[180px] rounded-lg border border-line bg-surface p-1 shadow-lg"
        style={{
          left: Math.min(x, window.innerWidth - 200),
          top: Math.min(y, window.innerHeight - 80),
        }}
      >
        {items.map((item) => (
          <button
            key={item.label}
            role="menuitem"
            onClick={() => {
              item.onSelect();
              onClose();
            }}
            className={`w-full rounded px-2 py-1.5 text-left text-[11px] hover:bg-control ${
              item.danger ? "text-danger" : "text-ink-label"
            }`}
          >
            {item.label}
          </button>
        ))}
      </div>
    </>
  );
}
