import { describe, expect, it, vi } from "vitest";

vi.mock("@/offline/dataSaverStore", () => ({ isDataSaverActive: () => false }));
vi.mock("@tentacle-tv/core-native", () => ({ stillName: ({ url, col }: { url: string; col: number }) => `${url}:${col}`, knownStill: vi.fn(), cutStill: vi.fn() }));
vi.mock("@/kit", () => ({ setStillSource: vi.fn() }));

import { stillQueue } from "./engineStills";

const frame = (url: string) => ({ url, columns: 10, rows: 10, col: 1, row: 0 });

describe("la file des instants quittés", () => {
  it("lit une planche à la fois, et pas celle d'une carte partie", async () => {
    const answers: (() => void)[] = [];
    const cutOne = vi.fn((one: { url: string }) => new Promise<string>((ok) => answers.push(() => ok(`file:///${one.url}`))));
    const cut = stillQueue(cutOne, () => false);
    const [a, b, c] = ["a", "b", "c"].map((url) => cut(frame(url)));
    await vi.waitFor(() => expect(cutOne).toHaveBeenCalledTimes(1));
    b.stop();
    answers[0]();
    expect(await a.done).toBe("file:///a");
    expect(await b.done).toBeNull();
    await vi.waitFor(() => expect(cutOne).toHaveBeenCalledTimes(2));
    answers[1]();
    expect(await c.done).toBe("file:///c");
  });

  it("ne redemande pas une planche refusée, et ne lit rien en économie de données", async () => {
    const cutOne = vi.fn(async () => null);
    let saving = true;
    const cut = stillQueue(cutOne, () => saving);
    expect(await cut(frame("a")).done).toBeNull();
    expect(cutOne).not.toHaveBeenCalled();
    saving = false;
    await cut(frame("a")).done;
    await cut(frame("a")).done;
    expect(cutOne).toHaveBeenCalledTimes(1);
  });
});
