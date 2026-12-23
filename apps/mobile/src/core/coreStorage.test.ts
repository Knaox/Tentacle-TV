import { describe, expect, it, vi } from "vitest";
import { coreStorage } from "./coreStorage";

/** L'adaptateur de l'app : une mémoire qui n'a préchargé que `tentacle_user`. */
function appStorage() {
  const memory = new Map([["tentacle_user", "moi"]]);
  return {
    getItem: (key: string) => memory.get(key) ?? null,
    setItem: vi.fn((key: string, value: string) => void memory.set(key, value)),
    removeItem: vi.fn((key: string) => void memory.delete(key)),
    clear: () => memory.clear(),
  };
}

describe("le stockage de l'app vu par le moteur", () => {
  it("une clé préchargée répond de la mémoire, sans toucher le disque", async () => {
    const disk = { getItem: vi.fn(async () => "vieux") };
    expect(await coreStorage(appStorage(), disk).getItem("tentacle_user")).toBe("moi");
    expect(disk.getItem).not.toHaveBeenCalled();
  });

  it("une clé hors de la liste préchargée se retrouve au lancement suivant", async () => {
    const disk = { getItem: async (key: string) => (key === "tentacle_last_session_mode" ? "server" : null) };
    const storage = coreStorage(appStorage(), disk);
    expect(await storage.getItem("tentacle_last_session_mode")).toBe("server");
    expect(await storage.getItem("tentacle_direct_session")).toBeNull();
  });

  it("les écritures passent par l'adaptateur, qui sait où va chaque clé", () => {
    const app = appStorage();
    const storage = coreStorage(app, { getItem: async () => null });
    storage.setItem("tentacle_token", "jeton");
    storage.removeItem("tentacle_user");
    expect(app.setItem).toHaveBeenCalledWith("tentacle_token", "jeton");
    expect(app.removeItem).toHaveBeenCalledWith("tentacle_user");
  });
});
