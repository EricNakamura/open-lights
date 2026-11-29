import { describe, expect, it } from "vitest";
import type { FixtureInfo } from "../protocol";
import {
  blockColor,
  cardGroup,
  channelRange,
  nextFreeAddress,
  occupancy,
  overlaps,
  patchCards,
  resequence,
} from "./patch";

function fixture(partial: Partial<FixtureInfo> & { id: number }): FixtureInfo {
  return {
    name: "",
    universe: 1,
    address: 1,
    channels: 1,
    mode: "1ch",
    manufacturer: "Genérico",
    model: "Par",
    ...partial,
  };
}

const par4 = [
  fixture({ id: 0, name: "Par 01", address: 1, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
  fixture({ id: 1, name: "Par 02", address: 8, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
  fixture({ id: 2, name: "Par 03", address: 15, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
  fixture({ id: 3, name: "Par 04", address: 22, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
];

describe("patch", () => {
  it("agrupa por modelo/modo e faixa contígua, separando buracos", () => {
    const cards = patchCards([
      ...par4,
      fixture({ id: 4, address: 40, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
      fixture({ id: 5, address: 50, channels: 3, mode: "3ch", model: "Par LED RGBW" }),
    ]);
    expect(cards).toHaveLength(3);
    expect(cards[0].fixtures.map((item) => item.id)).toEqual([0, 1, 2, 3]);
    expect([cards[0].start, cards[0].end]).toEqual([1, 28]);
    expect([cards[1].start, cards[1].end]).toEqual([40, 46]);
    expect(cards[2].mode).toBe("3ch");
  });

  it("chip de grupo só quando o grupo tem todas as unidades do card", () => {
    const [card] = patchCards(par4);
    expect(
      cardGroup(card, [{ id: 0, name: "Palco", fixtures: [0, 1, 2, 3], size: { x: 2, y: 2 }, master: 255 }]),
    ).toBe("Palco");
    expect(
      cardGroup(card, [{ id: 0, name: "Palco", fixtures: [0, 1], size: { x: 2, y: 1 }, master: 255 }]),
    ).toBeNull();
  });

  it("ocupação e próximo endereço livre", () => {
    const fixtures = [
      fixture({ id: 0, address: 1, channels: 7 }),
      fixture({ id: 1, address: 10, channels: 5 }),
    ];
    expect(occupancy(fixtures, 1)).toEqual({ used: 12, free: 500 });
    expect(occupancy(fixtures, 2)).toEqual({ used: 0, free: 512 });
    expect(nextFreeAddress(fixtures, 1, 3)).toBe(15);
    expect(nextFreeAddress(fixtures, 1, 2)).toBe(8);
    expect(nextFreeAddress([fixture({ id: 0, address: 500, channels: 13 })], 1, 1)).toBe(1);
    expect(nextFreeAddress([fixture({ id: 0, address: 1, channels: 512 })], 1, 1)).toBeNull();
  });

  it("conflito = interseção no mesmo universo; a primeira no arquivo vence (issue 46)", () => {
    const list = [
      ...par4,
      fixture({ id: 4, name: "Beam 01", address: 22, channels: 16, mode: "16ch", model: "Beam 7R" }),
    ];
    const cards = patchCards(list);
    const [conflict] = overlaps(cards, list);
    expect(conflict).toMatchObject({
      universe: 1,
      start: 22,
      end: 28,
      winner: { id: 3 },
      loser: { id: 4 },
      winnerCard: cards[0].key,
      loserCard: cards[1].key,
    });
    expect(channelRange(conflict.start, conflict.end)).toBe("022–028");

    // Caso invertido: o arquivo declara primeiro a fixture do endereço MENOR
    // (id 1) — o engine dá o canal a ela, não à de endereço maior (id 0).
    const inverted = [
      fixture({ id: 1, name: "Primária", address: 1, channels: 16 }),
      fixture({ id: 0, name: "Tardia", address: 10, channels: 7 }),
    ];
    const [flipped] = overlaps(patchCards(inverted), inverted);
    expect(flipped).toMatchObject({ start: 10, end: 16, winner: { id: 1 }, loser: { id: 0 } });

    const otherUniverse = [
      fixture({ id: 0, address: 1, channels: 7 }),
      fixture({ id: 1, universe: 2, address: 1, channels: 7 }),
    ];
    expect(overlaps(patchCards(otherUniverse), otherUniverse)).toEqual([]);
  });

  it("resolver reendereça em sequência por universo, do menor endereço", () => {
    const cards = patchCards([
      ...par4,
      fixture({ id: 4, name: "Beam 01", address: 22, channels: 16, mode: "16ch", model: "Beam 7R" }),
    ]);
    expect(resequence(cards)).toEqual([
      { id: 0, universe: 1, address: 1 },
      { id: 1, universe: 1, address: 8 },
      { id: 2, universe: 1, address: 15 },
      { id: 3, universe: 1, address: 22 },
      { id: 4, universe: 1, address: 29 },
    ]);
  });

  it("cores dos blocos são determinísticas em ciclo", () => {
    expect(blockColor(0)).toBe(blockColor(4));
    expect(new Set([blockColor(0), blockColor(1), blockColor(2), blockColor(3)]).size).toBe(4);
  });
});