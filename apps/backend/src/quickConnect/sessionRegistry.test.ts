import { describe, expect, it, vi } from "vitest";

// La base telle que la voit le registre : sans le modèle (une base simulée), ou en panne.
const db = { prisma: {} as Record<string, unknown> };
vi.mock("../services/db", () => ({ getPrisma: () => db.prisma }));
vi.mock("../services/jellyfinQuickConnect", () => ({ deleteJellyfinDevice: async () => "deleted" }));
vi.mock("../middleware/auth", () => ({ forgetValidatedTokenByHash: () => undefined }));

import { forgetQuickConnectSession } from "./sessionRegistry";

describe("l'oubli d'une session ouverte par code, à la déconnexion", () => {
  it("ne lève jamais — la déconnexion l'appelle sans l'attendre", async () => {
    // Relevé le 24/11 : sans le registre, l'appel levait, et chaque déconnexion des essais laissait un rejet non géré.
    db.prisma = {};
    await expect(forgetQuickConnectSession("jeton")).resolves.toBeUndefined();
    db.prisma = { quickConnectSession: { deleteMany: async () => Promise.reject(new Error("base en panne")) } };
    await expect(forgetQuickConnectSession("jeton")).resolves.toBeUndefined();
  });

  it("retire la ligne par l'EMPREINTE du jeton, jamais le jeton", async () => {
    const calls: unknown[] = [];
    db.prisma = { quickConnectSession: { deleteMany: async (query: unknown) => void calls.push(query) } };
    await forgetQuickConnectSession("jeton-de-l-appareil");
    expect(JSON.stringify(calls)).not.toContain("jeton-de-l-appareil");
    expect(calls).toHaveLength(1);
  });
});
