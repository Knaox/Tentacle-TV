import { describe, expect, it, vi } from "vitest";
import type { ViewDocument } from "../types";

vi.mock("@tentacle-tv/api-client", () => ({ subscribeCoreSession: () => () => undefined }));
const { coolSeen, isWarm, keepSeen, seenOf, stateKey } = await import("./seenStates");
const doc = (title: string) => ({ title }) as unknown as ViewDocument;

describe("les états déjà vus d'une vue", () => {
  it("le même état se retrouve dans n'importe quel ordre ; une clé vide ne compte pas", () => {
    expect(stateKey("v", { b: "2", a: "1", c: "" })).toBe(stateKey("v", { a: "1", b: "2" }));
    expect(stateKey("v", { a: "1" })).not.toBe(stateKey("w", { a: "1" }));
  });

  it("une voisine lue à l'instant ne se redemande pas ; après un geste, si", () => {
    keepSeen("s1", doc("semaine 1"), 1000);
    expect(isWarm("s1", 2000)).toBe(true);
    expect(isWarm("s1", 70_000)).toBe(false);
    keepSeen("s1", doc("semaine 1"), 1000);
    coolSeen();
    expect(isWarm("s1", 2000)).toBe(false);
    expect(seenOf("s1")?.title).toBe("semaine 1");
  });

  it("les plus anciennes partent", () => {
    for (let n = 0; n < 40; n++) keepSeen(`n${n}`, doc(String(n)));
    expect(seenOf("n0")).toBeNull();
    expect(seenOf("n39")?.title).toBe("39");
  });
});
