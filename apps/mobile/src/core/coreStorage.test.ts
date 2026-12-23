import { describe, expect, it, vi } from "vitest";
import { coreStorage } from "./coreStorage";

/** L'adaptateur de l'app : une mémoire qui n'a préchargé que la session. */
function appStorage() {
  const memory = new Map([["tentacle_user", "moi"], ["tentacle_token", "jeton"], ["tentacle_credentials", "secret"]]);
  return {
    memory,
    getItem: (key: string) => memory.get(key) ?? null,
    setItem: vi.fn((key: string, value: string) => void memory.set(key, value)),
    removeItem: vi.fn((key: string) => void memory.delete(key)),
    clear: () => memory.clear(),
  };
}

const empty = { getItem: async () => null };

describe("le stockage de l'app vu par le moteur", () => {
  it("une clé préchargée répond de la mémoire, sans toucher le disque", async () => {
    const disk = { getItem: vi.fn(async () => "vieux") };
    expect(await coreStorage(appStorage(), disk).getItem("tentacle_user")).toBe("moi");
    expect(disk.getItem).not.toHaveBeenCalled();
  });

  it("une clé hors de la liste préchargée se demande au disque", async () => {
    const disk = { getItem: async (key: string) => (key === "tentacle_last_session_mode" ? "server" : null) };
    const storage = coreStorage(appStorage(), disk);
    expect(await storage.getItem("tentacle_last_session_mode")).toBe("server");
    expect(await storage.getItem("tentacle_direct_session")).toBeNull();
  });

  it("le moteur ne peut ni écrire ni effacer une clé de l'app : la session reste", () => {
    const app = appStorage();
    const storage = coreStorage(app, empty);
    for (const key of ["tentacle_token", "tentacle_user", "tentacle_server_url", "tentacle_device_id", "tentacle_direct_session"]) {
      expect(() => storage.removeItem(key)).toThrow();
      expect(() => storage.setItem(key, "autre")).toThrow();
    }
    expect(app.setItem).not.toHaveBeenCalled();
    expect(app.removeItem).not.toHaveBeenCalled();
    expect(app.memory.get("tentacle_token")).toBe("jeton");
  });

  it("les identifiants gardés ne lui sont pas montrés : l'app seule se reconnecte", async () => {
    expect(await coreStorage(appStorage(), empty).getItem("tentacle_credentials")).toBeNull();
  });

  it("sa clé d'essai s'écrit et s'efface", () => {
    const app = appStorage();
    const storage = coreStorage(app, empty);
    storage.setItem("tentacle_core_bench", "1");
    storage.removeItem("tentacle_core_bench");
    expect(app.setItem).toHaveBeenCalledWith("tentacle_core_bench", "1");
    expect(app.removeItem).toHaveBeenCalledWith("tentacle_core_bench");
  });
});
