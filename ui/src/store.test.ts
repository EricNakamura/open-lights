import { describe, expect, it } from "vitest";
import { AppStore, initialState, reduce } from "./store";
import type { Event } from "./protocol";

describe("store", () => {
  it("aplica o snapshot de state", () => {
    const state = reduce(initialState, {
      event: "state",
      mode: "operate",
      blackout: false,
      grandmaster: 255,
      global_transition_ms: 0,
      blind: false, bpm: 0,
      universes: 4,
      running: [5],
      buttons: [{ id: 2, value: 255 }],
      sliders: [{ id: 10, value: 42 }],
      speed_dials: [{ id: 9, ms: 818, factor: 1 }],
      frames: [{ id: 0, page: 1 }],
      project: { path: "/tmp/show.qxw", dirty: false },
    });
    expect(state.mode).toBe("operate");
    expect(state.buttons[2]).toBe(255);
    expect(state.sliders[10]).toBe(42);
    expect(state.dials[9]).toEqual({ ms: 818, factor: 1 });
    expect(state.frames[0]).toBe(1);
    expect(state.running.has(5)).toBe(true);
    expect(state.projectPath).toBe("/tmp/show.qxw");
  });

  it("reduz eventos incrementais de widget", () => {
    let state = initialState;
    const events: Event[] = [
      { event: "widget.button", id: 2, state: 255 },
      { event: "widget.slider", id: 10, value: 200 },
      { event: "widget.speed_dial", id: 9, ms: 2000, factor: 2 },
      { event: "widget.frame", id: 0, page: 1 },
      { event: "function.state", id: 5, running: true },
    ];
    for (const event of events) {
      state = reduce(state, event);
    }
    expect(state.buttons[2]).toBe(255);
    expect(state.sliders[10]).toBe(200);
    expect(state.dials[9]).toEqual({ ms: 2000, factor: 2 });
    expect(state.frames[0]).toBe(1);
    expect(state.running.has(5)).toBe(true);

    state = reduce(state, { event: "function.state", id: 5, running: false });
    expect(state.running.has(5)).toBe(false);
  });

  it("guarda o layout e o canvas", () => {
    const state = reduce(initialState, {
      event: "widgets.list",
      width: 1920,
      height: 1080,
      widgets: [
        {
          id: 1, kind: "button", caption: "B", parent: null, x: 0, y: 0, width: 80, height: 80,
          visible: true, frame_style: "None", background: "Default", foreground: "Default",
          font: "Default", action: "toggle", function: 5, slider_mode: null, widget_style: null,
          inverted: null, low_limit: null, high_limit: null, pages: null, page: null,
          disabled: null, allow_children: null, show_header: null, key: null, presets: [],
        },
      ],
    });
    expect(state.canvas).toEqual({ width: 1920, height: 1080 });
    expect(state.widgets[0].id).toBe(1);
  });

  it("notifica os assinantes", () => {
    const store = new AppStore();
    let notified = 0;
    const unsubscribe = store.subscribe(() => {
      notified += 1;
    });
    store.apply({ event: "widget.button", id: 1, state: 255 });
    expect(notified).toBe(1);
    unsubscribe();
    store.apply({ event: "widget.button", id: 1, state: 0 });
    expect(notified).toBe(1);
  });

  it("canal do stream: valor por índice", () => {
    const state = reduce(
      { ...initialState, channels: { universe: 0, from: 0, values: [10, 20, 30] } },
      { event: "channels.values", universe: 0, from: 0, values: [10, 20, 30] },
    );
    expect(state.channels?.values[1]).toBe(20);
  });
});
