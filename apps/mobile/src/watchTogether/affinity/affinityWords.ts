import type { WtAffinityKind } from "@tentacle-tv/core/generated/WtAffinityKind";
import type { WtAffinitySaid } from "@tentacle-tv/core/generated/WtAffinitySaid";

export const AFFINITY_KINDS: readonly WtAffinityKind[] = ["movie", "series", "anime"];
export const KIND_KEY: Record<WtAffinityKind, string> = { movie: "affinityKindMovie", series: "affinityKindSeries", anime: "affinityKindAnime" };

/** Une phrase du moteur, dans la langue de l'app : « Malo a lancé l'affinité · Films ». */
export function affinityWords({ key, name, title, kind }: WtAffinitySaid, t: (key: string, values?: Record<string, unknown>) => string): string {
  return t(`watchTogether:${key}`, { name, title, kind: kind ? t(`watchTogether:${KIND_KEY[kind]}`) : undefined });
}
