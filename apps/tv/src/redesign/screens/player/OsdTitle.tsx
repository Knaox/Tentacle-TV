import { memo, useEffect, useRef, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { wallClock } from "./formatClock";
import { TIMELINE_WIDTH } from "./playerLayout";
import type { PlayerMedia } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Ce qu'on regarde, au-dessus de la barre : à gauche le titre (la série d'un
 * épisode, « Saison 1, épisode 3 · Llamigos » au-dessus) ; à droite l'heure de
 * fin. Rien d'autre, et rien n'y est focalisable.
 */

/** En pause, l'heure de fin recule avec l'horloge : relue à cette cadence. */
const CLOCK_MS = 20_000;
/** Ce que l'heure de fin prend à droite, espace compris. */
const END_WIDTH = 288;
const LINE = 40;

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
  const end = wallClock.now() + remaining * 1000;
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
      <View>
        {media.subtitle ? <Text style={[styles.line, styles.subtitle]} numberOfLines={1}>{media.subtitle}</Text> : null}
        <DisplayTitle max={62} width={TIMELINE_WIDTH - END_WIDTH}>{media.title}</DisplayTitle>
      </View>
      {end !== null ? <Text style={[styles.line, styles.end]}>{t("timeEnd", { time: clockTime(end, i18n.language) })}</Text> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  row: { width: TIMELINE_WIDTH, flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between" },
  line: { ...fonts.text[500], fontSize: 28, lineHeight: LINE, color: PLAYER.ink3 },
  end: { fontVariant: ["tabular-nums"], textAlign: "right" },
  subtitle: { maxWidth: TIMELINE_WIDTH - END_WIDTH },
});
