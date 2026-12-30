import { memo, useEffect, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MetaLine } from "../../hero/MetaLine";
import { fonts, text } from "../../theme/tokens";
import { PLAYER_EDGE, TITLE_BOTTOM } from "./playerLayout";
import type { PlayerMedia } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Ce qu'on regarde, au-dessus de la barre : à gauche le titre (la série d'un
 * épisode, « S1 · E3 · Nom » au-dessus) ; à droite les pastilles de la source
 * (4K, Dolby Vision, Atmos) et l'heure de fin. Rien n'y est focalisable.
 */

/** En pause, l'heure de fin recule avec l'horloge : relue à cette cadence. */
const CLOCK_MS = 20_000;

/** L'heure où `remaining` secondes seront passées, comme la dit la langue : « 22 h 14 », « 10:14 PM ». */
export function endTimeOf(remaining: number, now: number, locale: string): string {
  const end = new Date(now + remaining * 1000);
  return locale.startsWith("fr")
    ? `${end.getHours()} h ${String(end.getMinutes()).padStart(2, "0")}`
    : end.toLocaleTimeString(locale, { hour: "numeric", minute: "2-digit" });
}

function useClock(running: boolean): void {
  const [, tick] = useState(0);
  useEffect(() => {
    if (!running) return;
    const id = setInterval(() => tick((n) => n + 1), CLOCK_MS);
    return () => clearInterval(id);
  }, [running]);
}

export const OsdTitle = memo(function OsdTitle({ media, remaining, shown }: {
  media: PlayerMedia;
  /** Ce qui reste à lire, en secondes ; `null` : durée inconnue. */
  remaining: number | null;
  /** L'habillage est à l'écran : sans lui, l'horloge ne tourne pas. */
  shown: boolean;
}) {
  const { t, i18n } = useTranslation("mueDiscover");
  useClock(shown && remaining !== null);
  return (
    <View style={styles.row} pointerEvents="none">
      <View style={styles.titles}>
        {media.subtitle ? <Text style={styles.subtitle} numberOfLines={1}>{media.subtitle}</Text> : null}
        <Text style={text.d2} numberOfLines={1}>{media.title}</Text>
      </View>
      <View style={styles.facts}>
        {media.badges?.length ? <MetaLine items={media.badges} size={24} /> : null}
        {remaining !== null ? (
          <Text style={styles.end}>{t("timeEnd", { time: endTimeOf(remaining, Date.now(), i18n.language) })}</Text>
        ) : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  row: {
    position: "absolute", left: PLAYER_EDGE, right: PLAYER_EDGE, bottom: 1080 - TITLE_BOTTOM,
    flexDirection: "row", alignItems: "flex-end", gap: 60,
  },
  titles: { flex: 1 },
  subtitle: { ...fonts.text[500], fontSize: 28, lineHeight: 40, color: PLAYER.ink2 },
  facts: { flexDirection: "row", alignItems: "center", gap: 22 },
  end: { ...fonts.text[500], fontSize: 28, lineHeight: 40, color: PLAYER.ink2, fontVariant: ["tabular-nums"] },
});
