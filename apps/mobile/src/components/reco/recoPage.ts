import type { DiscoveryRecoPageView } from "@tentacle-tv/core/generated/DiscoveryRecoPageView";

/** LA page des recommandations : une seule question pour l'accueil et « Pour vous », donc une seule réponse. */
export const RECO_PAGE = { domain: "discovery", type: "recoPageView" } as const;

/** La page sans ce titre : une rangée qu'il laisse vide part avec lui. */
export function withoutReco(page: DiscoveryRecoPageView, key: string): DiscoveryRecoPageView {
  const kept = <T extends { key: string }>(list: T[]) => list.filter((one) => one.key !== key);
  return {
    ...page,
    rows: page.rows.map((row) => ({ ...row, items: kept(row.items) })).filter((row) => row.items.length > 0),
    spotlight: page.spotlight ? { choices: kept(page.spotlight.choices) } : null,
  };
}

/** `movie:603` : le genre et l'identifiant TMDB d'une recommandation. */
export function recoKeyParts(key: string): { mediaType: "movie" | "tv"; tmdbId: number } {
  const [kind, id] = key.split(":");
  return { mediaType: kind === "tv" ? "tv" : "movie", tmdbId: Number(id) };
}
