import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { WhoCaption } from "@tentacle-tv/core/generated/WhoCaption";
import type { WhoMessage } from "@tentacle-tv/core/generated/WhoMessage";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";

const NAMESPACES = ["familyMobile", "profilePicker", "family", "familyDirect", "familyTv", "common"];

/** Les mots de « Qui regarde ? » : le moteur rend une clé et l'heure qu'elle cite, à écrire à celle de l'appareil. */
export function useWhoWords() {
  const { t, i18n } = useTranslation(NAMESPACES);
  const clock = useCallback(
    (ms: number | null) => (ms === null ? "" : new Date(ms).toLocaleTimeString(i18n.language, { hour: "2-digit", minute: "2-digit" })),
    [i18n.language],
  );
  const message = useCallback((said: WhoMessage) => t(said.key, { count: said.count ?? undefined, time: clock(said.untilMs) }), [t, clock]);
  const caption = useCallback((said: WhoCaption) => t(said.key, { time: clock(said.untilMs) }), [t, clock]);
  /** Ce que lit VoiceOver : le geste, le nom, et ce qui l'attend. */
  const label = useCallback((tile: WhoTile) => {
    const key = tile.current ? "profilePicker:tileLabelCurrent" : tile.needsPin ? "profilePicker:tileLabelPin" : "profilePicker:tileLabel";
    return [t(key, { name: tile.name }), tile.caption && !tile.current ? caption(tile.caption) : null].filter(Boolean).join(", ");
  }, [t, caption]);
  return { t, message, caption, label };
}
