import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { VirtualConsole } from "./VirtualConsole";
import ContextMenuRenderer from "../ContextMenus/ContextMenuRenderer";
import type { Command, EngineClient, WidgetInfo } from "../protocol";
import { AppStore } from "../store";

function widget(partial: Partial<WidgetInfo> & { id: number; kind: string }): WidgetInfo {
  return {
    caption: "",
    parent: null,
    x: 0,
    y: 0,
    width: 80,
    height: 80,
    visible: true,
    frame_style: "None",
    background: "Default",
    foreground: "Default",
    font: "Default",
    action: null,
    function: null,
    slider_mode: null,
    widget_style: null,
    inverted: null,
    low_limit: null,
    high_limit: null,
    pages: null,
    page: null,
    disabled: null,
    allow_children: null,
    show_header: null,
    key: null,
    presets: [],
    ...partial,
  };
}

function setup() {
  const sent: Command[] = [];
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const store = new AppStore();
  store.apply({
    event: "widgets.list",
    width: 1920,
    height: 1080,
    widgets: [
      widget({ id: 0, kind: "frame", caption: "F", width: 320, height: 240, show_header: true, frame_style: "Sunken" }),
      widget({ id: 2, kind: "button", caption: "MiniLED ON", parent: 0, action: "toggle", function: 5 }),
      widget({ id: 3, kind: "button", caption: "White pulse", parent: 0, x: 80, action: "flash", function: 15 }),
      widget({ id: 10, kind: "slider", caption: "Global Transition", parent: 0, x: 160, slider_mode: "global_transition" }),
      widget({ id: 9, kind: "speeddial", caption: "Sine", parent: 0, x: 240, presets: [{ id: 19, name: "2x", factor: 2 }] }),
      widget({ id: 99, kind: "xypad", caption: "?", parent: 0 }),
    ],
  });
  store.apply({ event: "widget.button", id: 2, state: 255 });
  store.apply({ event: "widget.speed_dial", id: 9, ms: 818, factor: 1 });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() =>
    root.render(
      <>
        <VirtualConsole store={store} client={client} />
        <ContextMenuRenderer client={client} />
      </>,
    ),
  );
  return { container, sent, root };
}

describe("VirtualConsole", () => {
  it("renderiza o layout do store (frames, botões, slider, dial, fallback)", () => {
    const { container } = setup();
    expect(container.querySelectorAll(".frame.sunken").length).toBe(1);
    expect(container.querySelectorAll(".button").length).toBe(2);
    expect(container.querySelectorAll(".slider").length).toBe(1);
    expect(container.querySelectorAll(".dial").length).toBe(1);
    expect(container.querySelectorAll(".other").length).toBe(1); // fora do v1
    const button = [...container.querySelectorAll(".button")].find(
      (element) => element.textContent === "MiniLED ON",
    )!;
    expect(button.className).toContain("value-active"); // estado veio do store
    expect(button.getAttribute("style")).toContain("left: 0px");
    expect(container.querySelector(".dial-value")!.textContent).toBe("818 ms");
  });

  it("press/release e presets viram comandos", () => {
    const { container, sent } = setup();
    const button = [...container.querySelectorAll(".button")].find(
      (element) => element.textContent === "White pulse",
    )!;
    act(() => {
      button.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
      button.dispatchEvent(new PointerEvent("pointerup", { bubbles: true }));
    });
    expect(sent).toEqual([
      { cmd: "widget.press", id: 3 },
      { cmd: "widget.release", id: 3 },
    ]);

    const preset = container.querySelector(".dial-presets button")!;
    act(() => {
      preset.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(sent[2]).toEqual({ cmd: "widget.preset", id: 9, preset_id: 19 });
  });

  it("slider manda set_value", () => {
    const { container, sent } = setup();
    const range = container.querySelector(".slider input") as HTMLInputElement;
    // O React escuta o `input` do range via `onChange`.
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(range, "128");
      range.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toEqual([{ cmd: "widget.set_value", id: 10, value: 128 }]);
  });

  it("botão direito no modo edição abre o menu do widget e renomeia", () => {
    const { container, sent } = setup();
    act(() => (container.querySelector(".vc-bar button") as HTMLButtonElement).click());
    const button = [...container.querySelectorAll(".button")].find(
      (element) => element.textContent === "MiniLED ON",
    )!;
    act(() => {
      button.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
    });
    const rename = [...container.querySelectorAll(".contexify_item")].find(
      (element) => element.textContent === "Renomear widget",
    )!;
    expect(rename).toBeDefined();
    vi.spyOn(window, "prompt").mockReturnValue("Novo nome");
    act(() => {
      rename.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(sent).toEqual([{ cmd: "vc.set_caption", id: 2, caption: "Novo nome" }]);
  });
});
