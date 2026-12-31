import { describe, expect, it } from "vitest";
import { PAGE_SLOT_COUNT, PAGE_SLOTS, pageSlotOf, pageSlotsAt, rankOfSlot, type PageSlots } from "./pageSlots";

const ranksOf = ({ start, end }: PageSlots) => Array.from({ length: end - start }, (_, i) => start + i);
const placed = (slots: PageSlots) => new Map(ranksOf(slots).map((rank) => [pageSlotOf(rank), rank]));

describe("les places d'une page en rangées", () => {
  it("à l'arrivée, ce que l'écran montre, pas toute la page", () => {
    expect(pageSlotsAt(null, -1, 20)).toEqual({ start: 0, end: PAGE_SLOTS.first });
    expect(pageSlotsAt(null, -1, 2)).toEqual({ start: 0, end: 2 });
    expect(pageSlotsAt(null, -1, 0)).toEqual({ start: 0, end: 0 });
  });

  it("elle grandit d'une rangée par pas, puis glisse", () => {
    let slots = pageSlotsAt(null, -1, 20);
    for (let rank = 0; rank < 20; rank++) {
      const next = pageSlotsAt(slots, rank, 20);
      const [before, after] = [placed(slots), placed(next)];
      expect(after.size).toBe(next.end - next.start);
      expect([...after].filter(([slot, at]) => before.get(slot) !== at).length).toBeLessThanOrEqual(1);
      slots = next;
    }
    expect(slots).toEqual({ start: 20 - PAGE_SLOT_COUNT, end: 20 });
  });

  it("dans les deux sens, la rangée focalisée garde sa place et trouve ses voisines", () => {
    let slots = pageSlotsAt(null, -1, 20);
    for (const rank of [...Array(20).keys(), ...[...Array(20).keys()].reverse()]) {
      const next = pageSlotsAt(slots, rank, 20);
      if (rank < slots.end && rank >= slots.start) expect(placed(next).get(pageSlotOf(rank))).toBe(rank);
      expect(next.start).toBeLessThanOrEqual(Math.max(0, rank - PAGE_SLOTS.behind));
      expect(next.end).toBeGreaterThanOrEqual(Math.min(20, rank + 1 + PAGE_SLOTS.ahead));
      slots = next;
    }
    expect(slots).toEqual({ start: 0, end: PAGE_SLOT_COUNT });
  });

  it("un focus rendu loin dans la page y monte aussitôt de quoi l'entourer", () => {
    expect(pageSlotsAt(null, 10, 20)).toEqual({ start: 7, end: 14 });
  });

  it("une place sait la rangée qu'elle porte", () => {
    for (let start = 0; start < 30; start++) {
      const ranks = Array.from({ length: PAGE_SLOT_COUNT }, (_, slot) => rankOfSlot(slot, start));
      expect([...ranks].sort((a, b) => a - b)).toEqual(ranksOf({ start, end: start + PAGE_SLOT_COUNT }));
      ranks.forEach((rank, slot) => expect(pageSlotOf(rank)).toBe(slot));
    }
  });

  it("rien ne change : le même objet", () => {
    const slots = pageSlotsAt(null, 5, 20);
    expect(pageSlotsAt(slots, 5, 20)).toBe(slots);
  });

  it("une page qui raccourcit (un filtre) ne garde que ses rangées", () => {
    expect(pageSlotsAt({ start: 7, end: 14 }, 10, 4)).toEqual({ start: 0, end: 4 });
  });
});
