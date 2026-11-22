import { describe, expect, it } from "vitest";
import { tapBpm, TAP_WINDOW_MS } from "./tap";

describe("tapBpm", () => {
  it("um toque só acumula; dois a 500 ms dão 120 BPM", () => {
    const first = tapBpm([], 1000);
    expect(first.bpm).toBe(0);
    expect(first.taps).toEqual([1000]);

    const second = tapBpm(first.taps, 1500);
    expect(second.bpm).toBe(120);
    expect(second.taps).toEqual([1000, 1500]);
  });

  it("usa a média dos intervalos e ignora toques antigos", () => {
    const taps = tapBpm([], 0).taps;
    let state = tapBpm(taps, 400);
    state = tapBpm(state.taps, 800);
    state = tapBpm(state.taps, 1200);
    expect(state.bpm).toBe(150); // 400 ms

    const stale = tapBpm([0, 100], TAP_WINDOW_MS + 500);
    expect(stale.bpm).toBe(0);
    expect(stale.taps).toEqual([TAP_WINDOW_MS + 500]);
  });
});