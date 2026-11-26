//! Contrato da lib: item executa e fecha; disabled fica fora; foco no primeiro
//! item, setas navegam (com wrap) pulando disabled; Escape e backdrop fecham.

import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { ReactNode } from "react";
import type { Root } from "react-dom/client";
import { ContextMenu } from "./ContextMenu";
import type { MenuItem } from "./ContextMenu";

const roots: Root[] = [];

/// Monta no body; `unmountAll` (e o afterEach) desmonta — sem menu pendurado
/// com listener de teclado vivo entre os testes.
function mount(node: ReactNode) {
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  roots.push(root);
  act(() => root.render(node));
  return container;
}

function unmountAll() {
  for (const root of roots.splice(0)) act(() => root.unmount());
}

afterEach(() => {
  unmountAll();
  document.body.replaceChildren();
});

function setup(items?: MenuItem[]) {
  const onSelect = vi.fn();
  const onDelete = vi.fn();
  const onClose = vi.fn();
  const container = mount(
    <ContextMenu
      x={10}
      y={10}
      items={
        items ?? [
          { label: "Renomear…", onSelect },
          { label: "Bloqueado", onSelect: vi.fn(), disabled: true },
          { label: "Apagar", onSelect: onDelete, danger: true },
        ]
      }
      onClose={onClose}
    />,
  );
  return { container, onSelect, onDelete, onClose };
}

const items = (container: HTMLElement) =>
  [...container.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')];

const key = (name: string) =>
  act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: name })));

describe("ContextMenu", () => {
  it("clicar num item executa a ação e fecha", () => {
    const { container, onDelete, onClose } = setup();
    act(() => items(container)[2].click());
    expect(onDelete).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("disabled não executa e fica fora do teclado", () => {
    const { container, onSelect } = setup();
    expect(items(container)[1].disabled).toBe(true);
    act(() => items(container)[1].click());
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("abre com o foco no primeiro item; setas navegam com wrap e pulam disabled", () => {
    const { container } = setup();
    const [first, , last] = items(container);
    expect(document.activeElement).toBe(first);
    key("ArrowDown");
    expect(document.activeElement).toBe(last); // pulou o disabled
    key("ArrowDown");
    expect(document.activeElement).toBe(first); // wrap
    key("ArrowUp");
    expect(document.activeElement).toBe(last); // wrap para trás
    key("Home");
    expect(document.activeElement).toBe(first);
    key("End");
    expect(document.activeElement).toBe(last);
  });

  it("Escape e clique no backdrop fecham", () => {
    const { container, onClose } = setup();
    key("Escape");
    expect(onClose).toHaveBeenCalledTimes(1);
    act(() =>
      (container.querySelector("[data-context-menu-backdrop]") as HTMLElement).click(),
    );
    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it("devolve o foco ao gatilho quando fecha", () => {
    const trigger = document.createElement("button");
    document.body.append(trigger);
    trigger.focus();
    mount(<ContextMenu x={0} y={0} items={[{ label: "A", onSelect: vi.fn() }]} onClose={vi.fn()} />);
    unmountAll();
    expect(document.activeElement).toBe(trigger);
  });
});
