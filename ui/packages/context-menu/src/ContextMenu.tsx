//! Renderer do menu de contexto (@openlights/context-menu).
//! Tailwind-first: as classes usam os tokens do console (`bg-surface`,
//! `border-line`, `bg-control`, `text-ink-label`, `text-danger`) — o app
//! consumidor escaneia o pacote com `@source` e define os tokens (bloco pronto
//! no README). Sem CSS próprio para importar.
//! Posição (clamp medido) e teclado ficam por conta da lib.
//!
//! Memória: um único listener de `keydown` na janela (removido no unmount),
//! nenhum timer, nenhum nó retido depois do fechar — ver README > Memória.

import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { CSSProperties } from "react";

export interface MenuItem {
  label: string;
  onSelect: () => void;
  /// Ação destrutiva: usa `text-danger`.
  danger?: boolean;
  /// Fora do alcance do teclado e sem clique.
  disabled?: boolean;
  /// Classes extras do item (Tailwind) — entram depois das padrão.
  className?: string;
  /// Sobreposto ao estilo base do item (vence).
  style?: CSSProperties;
}

export interface ContextMenuProps {
  /// Ponto de abertura (clientX/clientY do clique).
  x: number;
  y: number;
  items: MenuItem[];
  /// Chamado por item escolhido, Escape, clique no backdrop e botão direito fora.
  onClose: () => void;
  /// `aria-label` do menu.
  label?: string;
  /// Camadas: o backdrop fica em `zIndex`, o menu em `zIndex + 1` (padrão 1000).
  zIndex?: number;
  /// Classes extras do menu (Tailwind) — entram depois das padrão.
  className?: string;
  /// Mesclado por último — vence inclusive posição e `zIndex`.
  style?: CSSProperties;
}

const MARGIN = 8;

const MENU_CLASS =
  "fixed min-w-[180px] rounded-lg border border-line bg-surface p-1 text-[11px] text-ink-label shadow-lg";
const ITEM_CLASS = "block w-full rounded px-2 py-1.5 text-left text-[11px] outline-none";

function cx(...parts: Array<string | false | undefined>): string {
  return parts.filter(Boolean).join(" ");
}

function clampToWindow(value: number, size: number, viewport: number): number {
  return Math.max(MARGIN, Math.min(value, viewport - size - MARGIN));
}

export function ContextMenu({
  x,
  y,
  items,
  onClose,
  label,
  zIndex = 1000,
  className,
  style,
}: ContextMenuProps) {
  const menu = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLElement | null>(null);
  const close = useRef(onClose);
  close.current = onClose;
  const [active, setActive] = useState(-1);
  const [position, setPosition] = useState<{ left: number; top: number } | null>(null);

  // Mede o menu de verdade e clampa — antes do paint, para não piscar.
  useLayoutEffect(() => {
    const element = menu.current;
    if (!element) return;
    const { width, height } = element.getBoundingClientRect();
    setPosition({
      left: clampToWindow(x, width, window.innerWidth),
      top: clampToWindow(y, height, window.innerHeight),
    });
  }, [x, y]);

  // Foco: guarda o gatilho, foca o primeiro item habilitado e devolve ao sair.
  useEffect(() => {
    trigger.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    menu.current?.querySelector<HTMLButtonElement>('button[role="menuitem"]:not(:disabled)')?.focus();
    return () => {
      const element = trigger.current;
      if (element?.isConnected && document.activeElement === document.body) {
        element.focus({ preventScroll: true });
      }
    };
  }, []);

  // Teclado: listener único, montado uma vez — `close` via ref não re-inscreve.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        close.current();
        return;
      }
      const buttons = [
        ...(menu.current?.querySelectorAll<HTMLButtonElement>(
          'button[role="menuitem"]:not(:disabled)',
        ) ?? []),
      ];
      if (buttons.length === 0) return;
      const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
      let next = -1;
      if (event.key === "ArrowDown") next = index < 0 ? 0 : (index + 1) % buttons.length;
      else if (event.key === "ArrowUp") next = index < 0 ? buttons.length - 1 : (index + buttons.length - 1) % buttons.length;
      else if (event.key === "Home") next = 0;
      else if (event.key === "End") next = buttons.length - 1;
      if (next >= 0) {
        event.preventDefault();
        buttons[next].focus();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const positionStyle: CSSProperties = position
    ? { left: position.left, top: position.top }
    : { left: x, top: y, visibility: "hidden" };

  return (
    <>
      <div
        data-context-menu-backdrop
        className="fixed inset-0"
        style={{ zIndex }}
        onClick={onClose}
        onContextMenu={(event) => {
          event.preventDefault();
          onClose();
        }}
      />
      <div
        ref={menu}
        role="menu"
        aria-label={label}
        className={cx(MENU_CLASS, className)}
        style={{ ...positionStyle, zIndex: zIndex + 1, ...style }}
      >
        {items.map((item, index) => (
          <button
            key={index}
            role="menuitem"
            disabled={item.disabled}
            onMouseEnter={() => setActive(index)}
            onFocus={() => setActive(index)}
            onBlur={(event) => {
              if (!event.currentTarget.parentElement?.contains(event.relatedTarget as Node | null)) {
                setActive(-1);
              }
            }}
            onClick={() => {
              item.onSelect();
              close.current();
            }}
            className={cx(
              ITEM_CLASS,
              item.disabled ? "cursor-default opacity-50" : "cursor-pointer hover:bg-control",
              active === index && !item.disabled ? "bg-control" : "",
              item.danger ? "text-danger" : "",
              item.className,
            )}
            style={item.style}
          >
            {item.label}
          </button>
        ))}
      </div>
    </>
  );
}
