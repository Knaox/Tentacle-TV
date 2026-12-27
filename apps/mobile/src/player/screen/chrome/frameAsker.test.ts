import { describe, expect, it } from "vitest";
import { LatestOnly } from "./frameAsker";

describe("une demande à la fois", () => {
  it("garde la dernière place voulue, oublie celles d'entre-deux", async () => {
    const seen: number[] = [];
    const doors: (() => void)[] = [];
    const asker = new LatestOnly<number>((value) => { seen.push(value); return new Promise<void>((open) => { doors.push(open); }); });
    asker.want(1);
    asker.want(2);
    asker.want(3);
    expect(seen).toEqual([1]);
    doors[0]?.();
    await new Promise((go) => setTimeout(go, 0));
    expect(seen).toEqual([1, 3]);
  });

  it("un échec n'arrête pas la suite, et l'arrêt est définitif", async () => {
    const seen: number[] = [];
    const asker = new LatestOnly<number>((value) => { seen.push(value); return Promise.reject(new Error("perdu")); });
    asker.want(1);
    await new Promise((go) => setTimeout(go, 0));
    asker.want(2);
    expect(seen).toEqual([1, 2]);
    asker.stop();
    await new Promise((go) => setTimeout(go, 0));
    asker.want(3);
    expect(seen).toEqual([1, 2]);
  });
});
