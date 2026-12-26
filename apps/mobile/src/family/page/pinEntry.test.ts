import { describe, expect, it } from "vitest";
import { erase, startPin, typeDigit, type PinEntry, type PinMove } from "./pinEntry";

const type = (entry: PinEntry, code: string): PinMove =>
  [...code].reduce<PinMove>((move, digit) => typeDigit(move.entry, digit), { entry });

describe("poser un code", () => {
  it("un premier code se tape deux fois, sans l'actuel", () => {
    const first = type(startPin(false), "1234");
    expect(first.entry.step).toBe("again");
    expect(first.order).toBeUndefined();
    expect(type(first.entry, "1234").order).toEqual({ current: null, next: "1234" });
  });

  it("deux saisies différentes : on reprend au nouveau code, l'actuel reste acquis", () => {
    const known = type(startPin(true), "0000").entry;
    const move = type(type(known, "1234").entry, "1235");
    expect(move.mismatch).toBe(true);
    expect(move.order).toBeUndefined();
    expect(move.entry).toMatchObject({ step: "next", digits: "", current: "0000", next: null });
  });

  it("le retirer ne demande que l'actuel", () => {
    expect(type(startPin(true, true), "1234").order).toEqual({ current: "1234", next: null });
  });

  it("effacer retire un chiffre, et rien de plus quand il n'y en a pas", () => {
    expect(erase(type(startPin(false), "12").entry).digits).toBe("1");
    expect(erase(startPin(false)).digits).toBe("");
  });
});
