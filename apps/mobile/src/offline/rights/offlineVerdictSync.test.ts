/**
 * Un droit retiré AU BUREAU s'applique au titre gardé sur le téléphone, sans
 * redémarrage : `rights:changed` invalide la requête du verdict
 * (`applyRightsChanged`), le serveur juge le titre caché, il quitte la liste
 * et ne se lit plus — et le dernier verdict tient hors ligne. Le droit rendu,
 * il revient.
 */

import { QueryClient, QueryObserver } from "@tanstack/react-query";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { applyRightsChanged } from "@tentacle-tv/api-client";
import type { LibraryVisibilityDto } from "@tentacle-tv/shared";
import { offlineVerdictsEnabled, offlineVerdictsKey, syncOfflineVerdicts } from "./offlineVerdictSync";

const TOY = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PULP = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/** Ce que le moteur a retenu (il cache ces titres de ses listes : ses propres essais). */
const record = vi.fn(async (_identity: string, _verdict: LibraryVisibilityDto): Promise<unknown> => true);

beforeEach(() => record.mockClear());

const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("titres gardés et droits changés au bureau", () => {
  it("rights:changed → verdict relu et donné au moteur, sans redémarrage", async () => {
    let serverHides: string[] = [];
    const fetcher = vi.fn(async (ids: readonly string[]): Promise<LibraryVisibilityDto> => ({
      visible: ids.filter((id) => !serverHides.includes(id)), hidden: ids.filter((id) => serverHides.includes(id)), gone: [],
    }));
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: 5 * 60_000 } } });
    const observer = new QueryObserver(qc, {
      queryKey: offlineVerdictsKey("membre", `${TOY},${PULP}`),
      queryFn: () => syncOfflineVerdicts("membre", [TOY, PULP], fetcher, record),
    });
    const off = observer.subscribe(() => undefined);
    await flush();
    expect(record).toHaveBeenLastCalledWith("membre", { visible: [TOY, PULP], hidden: [], gone: [] });

    // Au bureau, le propriétaire retire la bibliothèque de Pulp Fiction ; le serveur annonce rights:changed.
    serverHides = [PULP];
    applyRightsChanged(qc);
    await flush();
    expect(fetcher).toHaveBeenCalledTimes(2);
    expect(record).toHaveBeenLastCalledWith("membre", { visible: [TOY], hidden: [PULP], gone: [] });
    off();
  });

  it("une erreur du serveur ne touche pas au dernier verdict", async () => {
    await expect(syncOfflineVerdicts("m", [PULP], async () => { throw new Error("hors ligne"); }, record)).rejects.toThrow();
    expect(record).not.toHaveBeenCalled();
  });

  it("aucun titre gardé : rien à demander, l'entrée s'efface", async () => {
    const fetcher = vi.fn();
    await syncOfflineVerdicts("m", [], fetcher, record);
    expect(fetcher).not.toHaveBeenCalled();
    expect(record).toHaveBeenCalledWith("m", { visible: [], hidden: [], gone: [] });
  });

  it("on ne demande qu'en ligne, à un serveur qui sait juger, pour une identité connue", () => {
    expect(offlineVerdictsEnabled({ online: true, capable: true, identity: "m" })).toBe(true);
    expect(offlineVerdictsEnabled({ online: false, capable: true, identity: "m" })).toBe(false);
    expect(offlineVerdictsEnabled({ online: true, capable: false, identity: "m" })).toBe(false);
    expect(offlineVerdictsEnabled({ online: true, capable: true, identity: null })).toBe(false);
  });
});
