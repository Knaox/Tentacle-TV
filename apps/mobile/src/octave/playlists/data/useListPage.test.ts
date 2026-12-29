import { describe, expect, it, vi } from "vitest";

vi.mock("@tentacle-tv/api-client", () => ({ useCoreGesture: () => ({}), useCoreQuery: () => ({}) }));

const { movedRows } = await import("./useListPage");

const row = (rowKey: string) => ({ rowKey });
const suggested = (rowKey: string) => ({ rowKey, suggestion: { id: rowKey } });
const keys = (rows: readonly { rowKey: string }[]) => rows.map((one) => one.rowKey).join("");

describe("l'image d'un glisser, sous le doigt", () => {
  const rows = [row("a"), row("b"), row("c"), row("d")];

  it("la rangée se pose à sa place, les autres se serrent", () => {
    expect(keys(movedRows(rows, "a", 2))).toBe("bcad");
    expect(keys(movedRows(rows, "d", 0))).toBe("dabc");
    expect(keys(movedRows(rows, "b", 99))).toBe("acdb");
  });

  it("une rangée partie entre-temps ne change rien", () => {
    expect(keys(movedRows(rows, "x", 0))).toBe("abcd");
  });

  it("les suggestions gardent leur place", () => {
    expect(keys(movedRows([suggested("s"), row("a"), row("b"), suggested("t"), row("c")], "c", 0))).toBe("scatb");
  });
});
