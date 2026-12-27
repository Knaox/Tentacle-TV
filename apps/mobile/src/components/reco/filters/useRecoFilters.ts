import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryRecoFilters } from "@tentacle-tv/core/generated/DiscoveryRecoFilters";
import type { DiscoveryRecoPlatform } from "@tentacle-tv/core/generated/DiscoveryRecoPlatform";

const FILTERS = { domain: "discovery", type: "recoFilters" } as const;

/** Les plateformes de la région et celles que le compte a choisies. Le choix suit le compte : ordinateur et TV compris. */
export function useRecoFilters(enabled = true) {
  const filters = useCoreQuery(FILTERS, { enabled });
  const gesture = useCoreGesture({
    ask: (platform: DiscoveryRecoPlatform | null) => ({ domain: "discovery", type: "toggleRecoPlatform", ...(platform ? { id: platform.id } : {}) }),
    show: (platform, cache) => cache.patch(FILTERS, (view) => toggled(view, platform)),
  });
  return { filters: filters.data, toggle: gesture.run };
}

/** Ce qui se voit en attendant la réponse. `null` : toutes les plateformes. */
function toggled(view: DiscoveryRecoFilters, platform: DiscoveryRecoPlatform | null): DiscoveryRecoFilters {
  const platforms = view.platforms.map((one) => ({ ...one, active: platform ? (one.key === platform.key ? !one.active : one.active) : false }));
  return { platforms, activeCount: platforms.filter(({ active }) => active).length };
}
