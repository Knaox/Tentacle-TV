import { QueryClient } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";

vi.mock("@tentacle-tv/api-client", () => ({ onCoreDoorReady: () => () => undefined }));
import { heardByOldReads } from "./oldReads";

function kept() {
  const client = new QueryClient();
  for (const key of [["music", "home"], ["hints"], ["app-config", "serveur"], ["core", { domain: "library", type: "libraries" }]]) client.setQueryData(key, "gardé");
  const stale = (key: unknown[]) => client.getQueryState(key)?.isInvalidated;
  return { client, stale };
}

describe("ce que l'app lit encore en TypeScript suit ce que le moteur entend", () => {
  it("un droit changé oublie la musique gardée, jamais la configuration ni les réponses du moteur", () => {
    const { client } = kept();
    heardByOldReads(client, { domain: "freshness", type: "rights" });
    expect(client.getQueryData(["music", "home"])).toBeUndefined();
    expect(client.getQueryData(["app-config", "serveur"])).toBe("gardé");
    expect(client.getQueryData(["core", { domain: "library", type: "libraries" }])).toBe("gardé");
  });

  it("le compte rendu redemande ce qui lui avait été refusé ; bloqué, rien ne part", () => {
    const { client, stale } = kept();
    heardByOldReads(client, { domain: "accounts", type: "access", page: { state: "disabled" } });
    expect(stale(["music", "home"])).toBe(false);
    heardByOldReads(client, { domain: "accounts", type: "access", page: null });
    expect(stale(["music", "home"])).toBe(true);
  });

  it("un rappel masqué sur un autre appareil se relit, et lui seul", () => {
    const { client, stale } = kept();
    heardByOldReads(client, { domain: "freshness", type: "stale", about: ["preferences"], titles: null, names: null, here: false });
    expect([stale(["hints"]), stale(["music", "home"])]).toEqual([true, false]);
  });
});
