import { memo, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useMotion } from "../../motion/useMotion";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fitTitleLines } from "../../text/fitTitle";
import { textWidth } from "../../text/titleFit";
import { fonts } from "../../theme/tokens";
import { wallClock } from "./formatClock";
import { TIMELINE_WIDTH } from "./playerLayout";
import type { PlayerMedia } from "./playerTypes";
import { PLAYER, shade } from "./surfaces";

/**
 * Ce qu'on regarde, au-dessus de la barre : à gauche le titre (la série d'un
 * épisode, « Saison 1, épisode 3 · Llamigos » au-dessus) ; à droite l'heure de
 * fin. Rien d'autre, et rien n'y est focalisable.
 *
 * `clear` : la place qu'il faut laisser libre, d'un bord à l'autre de la barre
 * — la vignette de l'avance, qui suit la cible. Ce qu'elle recouvrirait
 * s'efface devant elle.
 */

/** En pause, l'heure de fin recule avec l'horloge : relue à cette cadence. */
const CLOCK_MS = 20_000;
/** Ce que l'heure de fin prend à droite, espace compris. */
const END_WIDTH = 288;
const TITLE_WIDTH = TIMELINE_WIDTH - END_WIDTH;
const TITLE = 62;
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

/** Un des deux côtés, qui s'efface quand la vignette vient sur lui. */
function Side({ hidden, children }: { hidden: boolean; children: ReactNode }) {
  const p = useMotion(!hidden, "reveal");
  const fade = useAnimatedStyle(() => ({ opacity: p.value }));
  return <Animated.View style={fade}>{children}</Animated.View>;
}

/** La place que prend un titre à l'écran : ses lettres, pas sa boîte, qui fait toute la largeur permise. */
export function titleSpan(title: string): { width: number; lines: number } {
  const { lines, size, cut } = fitTitleLines(title, TITLE, TITLE_WIDTH, 2);
  return { width: Math.max(0, ...lines.map((line) => textWidth(line, cut))) * size, lines: lines.length };
}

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

export const OsdTitle = memo(function OsdTitle({ media, remaining, shown, clear }: {
  media: PlayerMedia;
  /** Ce qui reste à lire, en secondes ; `null` : durée inconnue. */
  remaining: number | null;
  /** L'habillage est à l'écran : sans lui, l'horloge ne tourne pas. */
  shown: boolean;
  clear?: { from: number; to: number };
}) {
  const { t, i18n } = useTranslation("mueDiscover");
  const end = useEnd(remaining, shown);
  const [widths, setWidths] = useState({ subtitle: 0, end: 0 });
  const measure = (side: "subtitle" | "end") => ({ nativeEvent }: LayoutChangeEvent) =>
    setWidths((was) => (was[side] === nativeEvent.layout.width ? was : { ...was, [side]: nativeEvent.layout.width }));
  const span = useMemo(() => titleSpan(media.title), [media.title]);
  // Au-dessus d'un titre de deux lignes, l'épisode monte là où le voile est plus clair : il s'écrit alors à l'encre vive.
  const high = span.lines > 1;
  const overTitle = clear !== undefined && clear.from < Math.max(span.width, media.subtitle ? widths.subtitle : 0);
  const overEnd = clear !== undefined && clear.to > TIMELINE_WIDTH - widths.end;
  return (
    <View style={styles.row} pointerEvents="none">
      <Side hidden={overTitle}>
        {media.subtitle ? <Text style={[styles.line, styles.subtitle, high && styles.high]} numberOfLines={1} onLayout={measure("subtitle")}>{media.subtitle}</Text> : null}
        <DisplayTitle max={TITLE} width={TITLE_WIDTH} style={styles.title}>{media.title}</DisplayTitle>
      </Side>
      <Side hidden={overEnd}>
        {end !== null ? <Text style={[styles.line, styles.end]} onLayout={measure("end")}>{t("timeEnd", { time: clockTime(end, i18n.language) })}</Text> : null}
      </Side>
    </View>
  );
});

const styles = StyleSheet.create({
  row: { width: TIMELINE_WIDTH, flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between" },
  // Le halo ne se voit que sur une image claire, où cette teinte se perdrait.
  line: { ...fonts.text[500], fontSize: 28, lineHeight: LINE, color: PLAYER.ink3, textShadowColor: shade(0.6), textShadowRadius: 12, textShadowOffset: { width: 0, height: 0 } },
  end: { fontVariant: ["tabular-nums"], textAlign: "right", marginRight: 1, marginBottom: 1 },
  // iOS pose cette police un point plus bas que l'artefact.
  title: { marginTop: -1, marginBottom: 1 },
  subtitle: { alignSelf: "flex-start", maxWidth: TITLE_WIDTH },
  high: { color: PLAYER.ink },
});
