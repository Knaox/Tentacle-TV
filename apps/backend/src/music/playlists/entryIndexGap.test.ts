/**
 * Vague 4M, M-19 — une entrée de playlist dont l'élément manque à l'index n'est plus cachée : il y entre à la lecture.
 */

import { beforeEach, describe, expect, it } from "vitest";
import { GAP_PER_READ, GAP_RETRY_MS, indexMissingEntries, resetEntryIndexGapForTests, type GapDeps } from "./entryIndexGap";

function deps(known: string[], at = 0): GapDeps & { asked: string[][]; clock: { at: number } } {
  const asked: string[][] = [];
  const clock = { at };
  return {
    asked,
    clock,
    known: async () => new Set(known),
    index: async (ids) => void asked.push(ids),
    now: () => clock.at,
  };
}

beforeEach(() => resetEntryIndexGapForTests());

describe("une entrée que l'index ignore", () => {
  it("entre dans l'index à la lecture de la playlist ; les connues ne coûtent rien", async () => {
    const d = deps(["a", "b"]);
    expect(await indexMissingEntries(["a", "jane", "b"], d)).toBe(1);
    expect(d.asked).toEqual([["jane"]]);
    expect(await indexMissingEntries(["a", "b"], d)).toBe(0);
  });

  it("une entrée d'ailleurs (jamais indexable) n'est retentée qu'au bout de dix minutes", async () => {
    const d = deps([]);
    await indexMissingEntries(["x"], d);
    d.clock.at += GAP_RETRY_MS - 1;
    expect(await indexMissingEntries(["x"], d)).toBe(0);
    d.clock.at += 1;
    expect(await indexMissingEntries(["x"], d)).toBe(1);
  });

  it("borné par lecture, doublons comptés une fois", async () => {
    const d = deps([]);
    const ids = Array.from({ length: GAP_PER_READ + 10 }, (_, k) => `i${k}`);
    expect(await indexMissingEntries([...ids, "i0"], d)).toBe(GAP_PER_READ);
    expect(d.asked[0]).toHaveLength(GAP_PER_READ);
  });

  it("Jellyfin muet : la lecture continue", async () => {
    const d = deps([]);
    d.index = async () => {
      throw new Error("muet");
    };
    expect(await indexMissingEntries(["y"], d)).toBe(1);
  });
});
