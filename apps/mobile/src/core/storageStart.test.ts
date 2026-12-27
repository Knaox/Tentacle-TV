import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { STORAGE_PATIENCE_MS, whenStorageRead } from "./storageStart";

const after = (ms: number) => () => new Promise<void>((resolve) => { setTimeout(resolve, ms); });

describe("relire le stockage au lancement", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); });

  /** Ce qui s'est passé, dans l'ordre. */
  function run(hydrate: () => Promise<void>) {
    const seen: string[] = [];
    void whenStorageRead(hydrate, () => { seen.push("lu"); }).then(() => { seen.push("ouverte"); });
    return seen;
  }

  it("lu en huit secondes, sur un téléphone lent : l'app ne s'ouvre qu'après, sur sa session", async () => {
    const seen = run(after(8_000));
    await vi.advanceTimersByTimeAsync(7_900);
    expect(seen).toEqual([]);
    await vi.advanceTimersByTimeAsync(200);
    expect(seen).toEqual(["lu", "ouverte"]);
  });

  it("muet : elle s'ouvre à bout de patience, et la session reparaît quand il répond enfin", async () => {
    const seen = run(after(STORAGE_PATIENCE_MS + 5_000));
    await vi.advanceTimersByTimeAsync(STORAGE_PATIENCE_MS);
    expect(seen).toEqual(["ouverte"]);
    await vi.advanceTimersByTimeAsync(5_000);
    expect(seen).toEqual(["ouverte", "lu"]);
  });

  it("en échec : elle s'ouvre tout de suite, sans moteur", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const seen = run(() => Promise.reject(new Error("disque")));
    await vi.advanceTimersByTimeAsync(0);
    expect(seen).toEqual(["ouverte"]);
  });

  it("ne laisse aucun minuteur derrière elle", async () => {
    run(after(10));
    await vi.advanceTimersByTimeAsync(10);
    expect(vi.getTimerCount()).toBe(0);
  });
});
