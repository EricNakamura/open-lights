//! Renderer do menu de contexto (@openlights/context-menu).
//! React + inline styles com CSS vars (zero CSS import): posição mede e clampa
//! na janela, teclado ↑↓/Home/End/Escape com foco devolvido ao gatilho.
//!
//! Memória: um único listener de `keydown` na janela (removido no unmount),
//! nenhum timer, nenhum nó retido depois do fechar — ver README > Memória.

import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { CSSProperties } from "react";

export interface MenuItem {
  label: string;
  onSelect: () => void;
  /// Ação destrutiva: usa `--cm-danger`.
  danger?: boolean;
  /// Fora do alcance do teclado e sem clique.
  disabled?: boolean;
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
  className?: string;
  /// Mesclado por último — vence inclusive posição e `zIndex` do menu.
  style?: CSSProperties;
}

const MARGIN = 8;

function clampToWindow(value: number, size: number, viewport: number): number {
  return Math.max(MARGIN, Math.min(value, viewport - size - MARGIN));
}

const backdropStyle: CSSProperties = {
  position: "fixed",
  inset: 0,
  background: "transparent",
};

const menuStyle: CSSProperties = {
  position: "fixed",
  minWidth: "var(--cm-min-width, 180px)",
  padding: "var(--cm-padding, 4px)",
  background: "var(--cm-bg, #1b1e24)",
  color: "var(--cm-fg, #d8dbe2)",
  border: "1px solid var(--cm-border, #2a2e37)",
  borderRadius: "var(--cm-radius, 8px)",
  boxShadow: "var(--cm-shadow, 0 10px 30px rgba(0, 0, 0, 0.35))",
  fontFamily: "inherit",
  fontSize: "var(--cm-font-size, 12px)",
};

const itemStyle: CSSProperties = {
  display: "block",
  width: "100%",
  padding: "var(--cm-item-padding, 6px 8px)",
  border: 0,
  borderRadius: "var(--cm-item-radius, 4px)",
  background: "transparent",
  textAlign: "left",
  outline: "none",
  font: "inherit",
};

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
        style={{ ...backdropStyle, zIndex }}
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
        className={className}
        style={{ ...menuStyle, ...positionStyle, zIndex: zIndex + 1, ...style }}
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
            style={{
              ...itemStyle,
              background: active === index && !item.disabled ? "var(--cm-hover, rgba(255, 255, 255, 0.08))" : "transparent",
              ...(item.danger ? { color: "var(--cm-danger, #ff6b6b)" } : null),
              opacity: item.disabled ? 0.45 : undefined,
              cursor: item.disabled ? "default" : "pointer",
              ...item.style,
            }}
          >
            {item.label}
          </button>
        ))}
      </div>
    </>
  );
}
