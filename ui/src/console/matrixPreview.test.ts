import { describe, expect, it } from "vitest";
import { previewStep } from "./matrixPreview";

describe("previewStep", () => {
  it("avança pelo tempo decorrido, não por um passo fixo", () => {
    const matrix = { tempo: "Time" as const, duration: 1000, speed_multiplier: 1 };
    expect(previewStep(matrix, 120, 50)).toBeCloseTo(0.05);
    expect(previewStep(matrix, 120, 120)).toBeCloseTo(0.12);
  });

  it("segue o Speed Master e a velocidade base", () => {
    const matrix = {
      tempo: "Time" as const,
      duration: 1000,
      speed_multiplier: 2,
      effective_speed: 4,
    };
    expect(previewStep(matrix, 120, 100)).toBeCloseTo(0.4);
  });

  it("usa Batidas com BPM 0 = 120", () => {
    const matrix = { tempo: "Beats" as const, duration: 4000, speed_multiplier: 1 };
    // 4 batidas a 120 BPM = 2000 ms; 100 ms = 0,05 da fase.
    expect(previewStep(matrix, 0, 100)).toBeCloseTo(0.05);
  });

  it("congela com Duração 0 ou pausada e limita tick atrasado", () => {
    expect(
      previewStep({ tempo: "Time", duration: 0, speed_multiplier: 1 }, 120, 50),
    ).toBe(0);
    expect(
      previewStep({ tempo: "Time", duration: 1000, speed_multiplier: 1, paused: true }, 120, 50),
    ).toBe(0);
    expect(previewStep({ tempo: "Time", duration: 1000, speed_multiplier: 1 }, 120, 10000)).toBe(
      0.5,
    );
  });
});
