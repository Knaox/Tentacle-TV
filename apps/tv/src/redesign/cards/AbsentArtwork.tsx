import { memo, useCallback, useState } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { SoftGradient } from "../background/SoftGradient";
import { ProgressPie } from "../brand/ProgressPie";
import { useFocusProgress } from "../focus/useFocusProgress";
import { Icon, type IconName } from "../icons/Icon";
import { ArrivalArtwork } from "../requests/ArrivalArtwork";
import type { ArrivalModel, ArrivalState } from "../requests/arrivalTypes";
import { useArrivalPercent } from "../requests/useArrivalPercent";
import { BRAND_SKIN, type SkinColors } from "../skin/skin";
import { useSkinColors } from "../skin/SkinProvider";
import { colors, fonts, scrim, white } from "../theme/tokens";
import type { AbsentModel, AbsentTone } from "./cardTypes";
import { MARK_BG } from "./cardMarkerGeometry";
import { GreyscaleImage } from "./GreyscaleImage";

/**
 * Le visage d'un titre ABSENT de la bibliothèque, dans le cadre de sa carte :
 * son affiche (TMDB) en niveaux de gris, un peu assombrie. Au FOCUS, elle
 * reprend ses couleurs et le voile s'allège (en fondu d'opacité : la couche
 * grise s'efface sur l'affiche en couleurs, montée au premier focus) —
 * l'affiche se montre telle qu'elle est, avant même sa bande-annonce. Une recommandation (`absent.inColor`) garde ses
 * couleurs au repos, sous un voile léger : le badge dit seul l'absence. Sans
 * affiche (serveur plus ancien, titre sans image chez TMDB) : un cadre qui
 * écrit le titre et l'année, jamais une fausse affiche.
 *
 * Le badge, en bas à gauche, dit l'état que l'extension donne du titre ; le ton
 * choisit la couleur et le glyphe, le texte porte toujours le sens. « Pas dans
 * la bibliothèque » ne s'écrit au repos que sur une affiche en couleurs : le
 * gris le dit déjà. Au focus, le badge s'écrit toujours — sauf dans une carte
 * qui s'ouvre et le dit elle-même (`wordless`).
 *
 * Un titre que le COMPTE a demandé (`absent.arrival`) arrive façon Apple
 * (`ArrivalArtwork`) : l'affiche grise reprend sa couleur au prorata de
 * l'avancement, le camembert au centre — le signe de l'état, à sa place —, et
 * le badge dit le mot, avec le pour cent qui avance à la même seconde.
 */

/** Le voile : au repos, l'affiche recule ; au focus, elle se lit. Sur un cadre
 *  sans affiche, plus léger : le titre écrit doit se lire au repos. */
const VEIL = {
  image: { rest: 0.28, focused: 0 },
  /** Une affiche en couleurs au repos (une recommandation) : à peine reculée. */
  colored: { rest: 0.14, focused: 0 },
  lettered: { rest: 0.22, focused: 0 },
};
/** Le badge, au pied de l'image : la place de la note sur les autres cartes. */
const BADGE_INSET = 12;
/** Le camembert d'une demande en cours, dans un badge (état de l'extension). */
const PIE_SIZE = 34;
/** Le camembert au centre d'une affiche demandée : cette part de sa largeur. */
const SIGN_RATIO = 0.28;

/** Les états se disent à la couleur vive du THÈME, quel que soit le film de la page. */
const toneColor = (tone: AbsentTone, { key }: SkinColors): string =>
  ({ neutral: white(0.92), pending: key, active: key, ready: colors.successFg, blocked: colors.warningFg })[tone];

const TONE_GLYPH: Partial<Record<AbsentTone, IconName>> = {
  pending: "clock",
  ready: "check",
  blocked: "alert",
};

/** Le mot d'une demande du compte : sa couleur suit l'état (jamais seule : le signe est au centre). */
const arrivalColor = (state: ArrivalState, { key, ink }: SkinColors): string =>
  ({ pending: key, arriving: ink, importing: key, blocked: colors.warningFg, arrived: colors.successFg })[state];

const Badge = memo(function Badge({ absent, maxWidth }: { absent: AbsentModel; maxWidth: number }) {
  const color = toneColor(absent.tone, useSkinColors(BRAND_SKIN));
  const glyph = TONE_GLYPH[absent.tone];
  // En cours, avancement su : le camembert de la marque et son pour cent,
  // façon App Store — le mot reste dit aux lecteurs d'écran.
  if (absent.tone === "active" && absent.progress !== undefined) {
    return (
      <View style={[styles.badge, { maxWidth }]} accessibilityLabel={absent.label}>
        <ProgressPie percent={absent.progress * 100} size={PIE_SIZE} />
      </View>
    );
  }
  return (
    <View style={[styles.badge, { maxWidth }]}>
      {absent.tone === "active" ? <ProgressPie percent={null} size={PIE_SIZE} showValue={false} /> : null}
      {glyph ? <Icon name={glyph} size={20} color={color} strokeWidth={2.4} /> : null}
      <Text style={[styles.badgeText, { color }]} numberOfLines={2}>{absent.label}</Text>
    </View>
  );
});

/** Le badge d'une demande du compte : le mot, puis le pour cent à l'instant. */
function ArrivalBadge({ arrival, label, percent, maxWidth }: { arrival: ArrivalModel; label: string; percent: number | null; maxWidth: number }) {
  const { t } = useTranslation();
  const skin = useSkinColors(BRAND_SKIN);
  const value = arrival.state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : null;
  return (
    <View style={[styles.badge, { maxWidth }]}>
      <Text style={[styles.badgeText, { color: arrivalColor(arrival.state, skin) }]} numberOfLines={2}>
        {label}
        {value ? <Text style={styles.badgePercent}>{` · ${value}`}</Text> : null}
      </Text>
    </View>
  );
}

/** Le cadre d'un titre sans affiche : son nom et son année, écrits. */
function Lettered({ title, year, width, height }: { title: string; year?: string; width: number; height: number }) {
  const { ink2 } = useSkinColors(BRAND_SKIN);
  return (
    <View style={StyleSheet.absoluteFill}>
      <SoftGradient width={width} height={height} colors={[white(0.1), white(0.03)]} />
      <View style={styles.lettered}>
        <Icon name="film" size={34} color={white(0.42)} />
        <View style={styles.letteredText}>
          <Text style={styles.letteredTitle} numberOfLines={4}>{title}</Text>
          {year ? <Text style={[styles.letteredYear, { color: ink2 }]}>{year}</Text> : null}
        </View>
      </View>
    </View>
  );
}

interface ArtworkProps {
  absent: AbsentModel;
  uri?: string;
  title: string;
  year?: string;
  width: number;
  height: number;
  focused: boolean;
  /** Focalisée, la carte dit l'état ailleurs que sur l'image (la carte ouverte). */
  wordless?: boolean;
  /** L'affiche ne se lit pas. */
  onError?: () => void;
}

/** Une demande du compte : l'affiche qui arrive, son camembert, son mot. */
function Arriving({ absent, arrival, uri, title, year, width, height, focused, wordless = false, onError }: ArtworkProps & { arrival: ArrivalModel }) {
  const percent = useArrivalPercent(arrival);
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      <ArrivalArtwork
        uri={uri}
        width={width}
        height={height}
        arrival={arrival}
        percent={percent}
        onError={onError}
        signSize={Math.round(width * SIGN_RATIO)}
        veil={uri ? VEIL.image : VEIL.lettered}
        focused={focused}
        placeholder={<Lettered title={title} year={year} width={width} height={height} />}
      />
      {focused && wordless ? null : <ArrivalBadge arrival={arrival} label={absent.label} percent={percent} maxWidth={width - 2 * BADGE_INSET} />}
    </View>
  );
}

function Grey({ absent, uri, title, year, width, height, focused, wordless = false, onError }: ArtworkProps) {
  const p = useFocusProgress(focused);
  const inColor = absent.inColor === true;
  const { rest, focused: lit } = !uri ? VEIL.lettered : inColor ? VEIL.colored : VEIL.image;
  const said = focused ? !wordless : inColor || absent.tone !== "neutral";
  const veil = useAnimatedStyle(() => ({ opacity: rest + (lit - rest) * p.value }));
  const grey = useAnimatedStyle(() => ({ opacity: 1 - p.value }));
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      {uri && !inColor ? (
        <Animated.View style={[StyleSheet.absoluteFill, grey]}>
          <GreyscaleImage uri={uri} width={width} height={height} onError={onError} />
        </Animated.View>
      ) : null}
      {uri ? null : <Lettered title={title} year={year} width={width} height={height} />}
      <Animated.View style={[StyleSheet.absoluteFill, styles.veil, veil]} />
      {said ? <Badge absent={absent} maxWidth={width - 2 * BADGE_INSET} /> : null}
    </View>
  );
}

export const AbsentArtwork = memo(function AbsentArtwork(props: ArtworkProps) {
  const { absent: { arrival, inColor }, focused } = props;
  // Une affiche qui ne se lit pas (retirée de TMDB, réseau coupé) : le titre s'écrit, jamais un cadre sans nom.
  const [unread, setUnread] = useState(false);
  const uri = unread ? undefined : props.uri;
  const onError = useCallback(() => setUnread(true), []);
  const art = { ...props, uri, onError };
  // L'affiche en couleurs, sous la couche grise : montée au premier focus (le
  // temps du retour compris, elle reste), d'emblée pour une recommandation.
  // Demandé sous les yeux, le titre la garde : l'affiche qui arrive se pose dessus en
  // fondu, au lieu de laisser un cadre vide le temps qu'elle se charge.
  const [colorShown, setColorShown] = useState(!arrival && inColor === true);
  if (!arrival && focused && !colorShown) setColorShown(true);
  return (
    <>
      {uri && colorShown ? <Image source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} onError={onError} /> : null}
      {arrival ? <Arriving {...art} arrival={arrival} /> : <Grey {...art} />}
    </>
  );
});

const styles = StyleSheet.create({
  veil: { backgroundColor: scrim(1) },
  badge: {
    position: "absolute",
    left: BADGE_INSET,
    bottom: BADGE_INSET,
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    minHeight: 34,
    paddingHorizontal: 12,
    paddingVertical: 4,
    borderRadius: 14,
    backgroundColor: MARK_BG,
  },
  badgeText: { ...fonts.text[650], fontSize: 22, lineHeight: 27, flexShrink: 1 },
  badgePercent: { fontVariant: ["tabular-nums"] },
  // Le titre en haut, sous le pictogramme : le pied appartient au badge.
  lettered: { flex: 1, padding: 22, gap: 16 },
  letteredText: { gap: 6 },
  letteredTitle: { ...fonts.displayText, fontSize: 32, lineHeight: 38, color: white(0.78) },
  letteredYear: { ...fonts.text[500], fontSize: 24 },
});
