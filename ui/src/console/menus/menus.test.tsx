//! Contrato do renderer dos menus de contexto (issue 28): item executa e
//! fecha; Escape e backdrop fecham.

import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { ContextMenu } from "./ContextMenu";

function setup() {
  const onSelect = vi.fn();
  const onClose = vi.fn();
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() =>
    root.render(
      <ContextMenu
        x={10}
        y={10}
        items={[
          { label: "Renomear…", onSelect },
          { label: "Apagar", onSelect, danger: true },
        ]}
        onClose={onClose}
      />,
    ),
  );
  return { container, onSelect, onClose };
}

describe("ContextMenu", () => {
  it("clicar num item executa a ação e fecha", () => {
    const { container, onSelect, onClose } = setup();
    const item = [...container.querySelectorAll('[role="menuitem"]')].find(
      (button) => button.textContent === "Renomear…",
    ) as HTMLButtonElement;
    act(() => item.click());
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("Escape e clique no backdrop fecham", () => {
    const { container, onClose } = setup();
    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    });
    expect(onClose).toHaveBeenCalledTimes(1);
    act(() => (container.querySelector(".fixed.inset-0") as HTMLElement).click());
    expect(onClose).toHaveBeenCalledTimes(2);
  });
});
