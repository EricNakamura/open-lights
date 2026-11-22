import { describe, expect, it } from "vitest";
import { dipOn, dipSummary, formatAddress, lowestOnDip } from "./dip";

describe("dip", () => {
  it("A001 → DIP 1", () => {
    expect(formatAddress(1)).toBe("A001");
    expect([...dipOn(1)]).toEqual([1]);
    expect(lowestOnDip(1)).toBe(1);
    expect(dipSummary(1)).toBe("A001 = DIP 1 ON");
  });

  it("endereço em binário: A022 liga os dips 2, 3 e 5", () => {
    expect([...dipOn(22)]).toEqual([2, 3, 5]);
    expect(lowestOnDip(22)).toBe(2);
    expect(dipSummary(22)).toBe("A022 = DIP 2 ON");
  });

  it("A256 → DIP 9 e a borda A512 não cabe nos dips 1–9", () => {
    expect([...dipOn(256)]).toEqual([9]);
    expect(formatAddress(512)).toBe("A512");
    expect(dipOn(512).size).toBe(0);
    expect(lowestOnDip(512)).toBeNull();
    expect(dipSummary(512)).toBe("A512 = DIP 1–9 OFF");
  });
});