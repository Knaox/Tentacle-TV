import { describe, expect, it } from "vitest";
import { ROW_SLOTS, rowSlotCount, rowSlotsAnchor, rowSlotsAt, slotOf } from "./rowSlots";

const HEAD = 7;
const list = (...ids: string[]) => ids.map((id) => ({ id }));
const COUNT = HEAD + ROW_SLOTS.behind + ROW_SLOTS.ahead;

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
    let window = rowSlotsAt(null, 0, HEAD, 40);
    for (const at of [...Array(40).keys(), ...[...Array(40).keys()].reverse()]) {
      window = rowSlotsAt(window, at, HEAD, 40);
      expect(window.end - window.start).toBe(COUNT);
      expect(window.start).toBeLessThanOrEqual(Math.max(0, at - 1));
      expect(window.end).toBeGreaterThanOrEqual(Math.min(40, at + HEAD));
    }
  });

  it("un pas ne change qu'une place, et jamais celle qui a le focus", () => {
    for (let at = 1; at < 40; at++) {
      const before = rowSlotsAt(null, at - 1, HEAD, 40);
      const after = rowSlotsAt(before, at, HEAD, 40);
      const cardOf = ({ start, end }: typeof before) => new Map(Array.from({ length: end - start }, (_, i) => [slotOf(start + i, COUNT), start + i]));
      const [a, b] = [cardOf(before), cardOf(after)];
      expect(a.size).toBe(COUNT);
      expect(b.size).toBe(COUNT);
      const changed = [...b].filter(([slot, card]) => a.get(slot) !== card);
      expect(changed.length).toBeLessThanOrEqual(1);
      expect(changed.map(([, card]) => card)).not.toContain(at);
      expect(b.get(slotOf(at - 1, COUNT))).toBe(at - 1);
    }
  });

  it("rien ne change : le même objet, la rangée ne se redessine pas", () => {
    const window = rowSlotsAt(null, 0, HEAD, 40);
    expect(rowSlotsAt(window, 2, HEAD, 40)).toBe(window);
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
