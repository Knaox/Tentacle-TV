import { describe, expect, it } from "vitest";
import { ROW_SLOTS, rowSlotCount, rowSlotsAnchor, rowSlotsAt, slotIndexes, slotOf } from "./rowSlots";

const HEAD = 7;
const list = (...ids: string[]) => ids.map((id) => ({ id }));
const COUNT = HEAD + ROW_SLOTS.behind + ROW_SLOTS.ahead + ROW_SLOTS.batch - 1;

describe("les places d'une rangée recyclée", () => {
  it("au début, la rangée monte ses premières cartes", () => {
    expect(rowSlotsAt(null, 0, HEAD, 40)).toEqual({ start: 0, end: COUNT });
  });

  it("une rangée courte est montée entière, où que soit le focus", () => {
    expect(rowSlotsAt(null, 0, HEAD, 5)).toEqual({ start: 0, end: 5 });
    expect(rowSlotsAt(null, 4, HEAD, 5)).toEqual({ start: 0, end: 5 });
    expect(rowSlotsAt(null, 0, HEAD, 0)).toEqual({ start: 0, end: 0 });
  });

  it("d'un bout à l'autre, chaque pas trouve sa voisine et ce que l'écran montre", () => {
    let slots = rowSlotsAt(null, 0, HEAD, 40);
    for (const at of [...Array(40).keys(), ...[...Array(40).keys()].reverse()]) {
      slots = rowSlotsAt(slots, at, HEAD, 40);
      expect(slots.end - slots.start).toBe(COUNT);
      expect(slots.start).toBeLessThanOrEqual(Math.max(0, at - 1));
      expect(slots.end).toBeGreaterThanOrEqual(Math.min(40, at + HEAD));
    }
  });

  it("une rangée traversée : les vues se reprennent par lots, jamais celle qui a le focus", () => {
    const cardOf = ({ start, end }: { start: number; end: number }) => new Map(Array.from({ length: end - start }, (_, i) => [slotOf(start + i, COUNT), start + i]));
    let renders = 0;
    for (let at = 1; at < 40; at++) {
      const before = rowSlotsAt(null, at - 1, HEAD, 40);
      const after = rowSlotsAt(before, at, HEAD, 40);
      if (after !== before) renders++;
      const [a, b] = [cardOf(before), cardOf(after)];
      expect(a.size).toBe(COUNT);
      expect(b.size).toBe(COUNT);
      const changed = [...b].filter(([slot, card]) => a.get(slot) !== card);
      expect(changed.length).toBeLessThanOrEqual(ROW_SLOTS.batch);
      expect(changed.map(([, card]) => card)).not.toContain(at);
      expect(b.get(slotOf(at - 1, COUNT))).toBe(at - 1);
    }
    // Vingt-quatre cartes à découvrir après les premières : huit rendus, pas vingt-quatre.
    expect(renders).toBe(Math.ceil((40 - COUNT) / ROW_SLOTS.batch));
  });

  it("de quoi voir venir : la suite est montée avant d'entrer à l'écran, dans les deux sens", () => {
    for (let at = 0; at < 40; at++) {
      const { start, end } = rowSlotsAt(null, at, HEAD, 40);
      expect(end).toBeGreaterThanOrEqual(Math.min(40, at + HEAD + ROW_SLOTS.ahead));
      expect(start).toBeLessThanOrEqual(Math.max(0, at - ROW_SLOTS.behind));
    }
  });

  it("les cartes se rendent dans l'ordre de leurs places, dans les deux sens : aucune vue ne change de rang d'enfant", () => {
    for (const at of [...Array(40).keys(), ...[...Array(40).keys()].reverse()]) {
      const slots = rowSlotsAt(null, at, HEAD, 40);
      const indexes = slotIndexes(slots, COUNT, Infinity);
      expect(indexes.map((index) => slotOf(index, COUNT))).toEqual(Array.from({ length: COUNT }, (_, slot) => slot));
      expect([...indexes].sort((a, b) => a - b)).toEqual(Array.from({ length: COUNT }, (_, i) => slots.start + i));
    }
  });

  it("l'échelonnement ne rend que les premières", () => {
    expect(slotIndexes(rowSlotsAt(null, 0, HEAD, 40), COUNT, 7)).toEqual([0, 1, 2, 3, 4, 5, 6]);
    expect(slotIndexes(rowSlotsAt(null, 0, HEAD, 0), 0, 7)).toEqual([]);
  });

  it("rien ne change : le même objet, la rangée ne se redessine pas", () => {
    const slots = rowSlotsAt(null, 0, HEAD, 40);
    expect(rowSlotsAt(slots, 2, HEAD, 40)).toBe(slots);
  });

  it("une liste neuve : la fenêtre suit le titre, sinon garde sa place, sinon la dernière carte", () => {
    expect(rowSlotsAnchor(3, "d", list("a", "b", "c", "d", "e"))).toBe(3);
    expect(rowSlotsAnchor(3, "d", list("d", "a", "b", "c", "e"))).toBe(0);
    expect(rowSlotsAnchor(3, "x", list("a", "b", "c", "d", "e"))).toBe(3);
    expect(rowSlotsAnchor(9, "x", list("a", "b"))).toBe(1);
    expect(rowSlotsAnchor(0, null, [])).toBe(0);
  });

  it("combien de vues, au plus", () => {
    expect(rowSlotCount(HEAD, 1200)).toBe(COUNT);
    expect(rowSlotCount(HEAD, 3)).toBe(3);
  });
});
