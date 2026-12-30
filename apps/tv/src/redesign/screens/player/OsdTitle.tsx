import { memo, useEffect, useRef, useState } from "react";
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

/** Une heure comme la dit la langue : « 22 h 14 », « 10:14 PM ». */
export function clockTime(at: number, locale: string): string {
  const end = new Date(at);
  return locale.startsWith("fr")
    ? `${end.getHours()} h ${String(end.getMinutes()).padStart(2, "0")}`
    : end.toLocaleTimeString(locale, { hour: "numeric", minute: "2-digit" });
}

/** Un film qui finit pile sur une minute ferait battre l'affichage, la position
 *  arrivant par à-coups : l'heure ne bouge que si elle change vraiment. */
const SETTLED_MS = 10_000;

/** L'instant où la lecture finira, stable tant qu'elle avance d'elle-même. */
function useEnd(remaining: number | null, shown: boolean): number | null {
  const [, tick] = useState(0);
  const running = shown && remaining !== null;
  useEffect(() => {
    if (!running) return;
    const id = setInterval(() => tick((n) => n + 1), CLOCK_MS);
    return () => clearInterval(id);
  }, [running]);
  const settled = useRef(0);
  if (remaining === null) return null;
  const end = Date.now() + remaining * 1000;
  if (Math.abs(end - settled.current) > SETTLED_MS) settled.current = end;
  return settled.current;
}

export const OsdTitle = memo(function OsdTitle({ media, remaining, shown }: {
  media: PlayerMedia;
  /** Ce qui reste à lire, en secondes ; `null` : durée inconnue. */
  remaining: number | null;
  /** L'habillage est à l'écran : sans lui, l'horloge ne tourne pas. */
  shown: boolean;
}) {
  const { t, i18n } = useTranslation("mueDiscover");
  const end = useEnd(remaining, shown);
  return (
    <View style={styles.row} pointerEvents="none">
      <View style={styles.titles}>
        {media.subtitle ? <Text style={styles.subtitle} numberOfLines={1}>{media.subtitle}</Text> : null}
        <Text style={text.d2} numberOfLines={1}>{media.title}</Text>
      </View>
      <View style={styles.facts}>
        {media.badges?.length ? <MetaLine items={media.badges} size={24} /> : null}
        {end !== null ? <Text style={styles.end}>{t("timeEnd", { time: clockTime(end, i18n.language) })}</Text> : null}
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
