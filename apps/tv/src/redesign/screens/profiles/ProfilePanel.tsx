import { memo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { STAGE_SIZE } from "../../background/SoftGradient";
import { Icon } from "../../icons/Icon";
import { useMotion } from "../../motion/useMotion";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { cutOf } from "../../text/titleFit";
import { fitTitle } from "../../text/fitTitle";
import { colors, fonts } from "../../theme/tokens";
import { panelWidths, STAGE_WIDTH } from "./panelLayout";
import { ProfilePortrait } from "./ProfilePortrait";
import type { ProfileTileModel } from "./profilesTypes";
import { edgeAt, type PanelEdges } from "./usePanelEdges";

/**
 * Un profil de « Qui regarde ? » : son portrait PLEIN CADRE, d'un bord à
 * l'autre de l'écran en hauteur, et son nom au pied. Désigné, il s'élargit et
 * s'éclaire, son nom grandit ; les autres se resserrent dans la pénombre.
 *
 * Rien que des transformations : chaque portrait est posé PAR-DESSUS le
 * précédent et glisse jusqu'à sa frontière gauche ; le suivant le recouvre à
 * sa droite. Aucune largeur ne s'anime.
 */

const PORTRAIT = STAGE_SIZE.height;
/** Au-delà de la largeur visible : ce que le ressort dépasse, sous le voisin. */
const SPARE = 40;

export const ProfilePanel = memo(function ProfilePanel({ model, index, count, edges, lit, whole }: {
  model: ProfileTileModel;
  index: number;
  count: number;
  edges: PanelEdges;
  /** Désigné, ou choisi : en pleine lumière. */
  lit: boolean;
  /** Choisi : il va prendre tout l'écran. */
  whole: boolean;
}) {
  const skin = useSkin();
  const light = useMotion(lit, "recede");
  const place = useAnimatedStyle(() => ({ transform: [{ translateX: edgeAt(edges, index) }] }));
  const image = useAnimatedStyle(() => {
    const width = edgeAt(edges, index + 1) - edgeAt(edges, index);
    return { transform: [{ translateX: (width - PORTRAIT) / 2 }, { scale: Math.max(1, width / PORTRAIT) }] };
  });
  const shade = useAnimatedStyle(() => ({ opacity: 0.55 * (1 - light.value) }));
  // Choisi une fois, il garde sa pleine largeur : refusé, il se retire sans découvrir le fond à sa droite.
  const [wide, setWide] = useState(whole);
  if (whole && !wide) setWide(true);
  const width = wide ? STAGE_WIDTH : Math.min(STAGE_WIDTH, panelWidths(count).lit + SPARE);
  return (
    <Animated.View pointerEvents="none" style={[styles.panel, { width, backgroundColor: skin.bg }, place]}>
      <Animated.View style={[styles.image, image]}>
        <ProfilePortrait subject={{ id: model.id, name: model.name, color: model.color, uri: model.avatarUri }} width={PORTRAIT} height={PORTRAIT} />
      </Animated.View>
      <Animated.View style={[StyleSheet.absoluteFill, { backgroundColor: skin.bg }, shade]} />
    </Animated.View>
  );
});

const NAME = { lit: 128, quiet: 72 } as const;
/** Le nom d'un profil dans la pénombre. */
const QUIET_NAME = 0.66;
const faceOf = (size: number) => ({ large: fonts.display, mid: fonts.displayMid, text: fonts.displayText })[cutOf(size)];

/** Le nom d'un profil, centré sous son portrait, et ce qu'il faut savoir avant d'y entrer. */
export const ProfileName = memo(function ProfileName({ model, index, count, edges, lit, chrome }: {
  model: ProfileTileModel;
  index: number;
  count: number;
  edges: PanelEdges;
  lit: boolean;
  /** L'opacité des noms des autres pendant l'entrée dans un profil. */
  chrome: SharedValue<number>;
}) {
  const { t } = useTranslation(["familyTv", "family"]);
  const widths = panelWidths(count);
  const room = Math.min(widths.lit, 1200) - 40;
  const size = fitTitle(model.name, NAME.lit, room);
  const quiet = Math.min(1, fitTitle(model.name, NAME.quiet, widths.quiet - 32) / size);
  const grown = useMotion(lit, "panel");
  const place = useAnimatedStyle(() => {
    const left = edgeAt(edges, index);
    const right = edgeAt(edges, index + 1);
    return { opacity: chrome.value * (QUIET_NAME + (1 - QUIET_NAME) * Math.min(1, Math.max(0, grown.value))), transform: [{ translateX: (left + right - room) / 2 }] };
  });
  const scale = useAnimatedStyle(() => ({ transform: [{ scale: quiet + (1 - quiet) * grown.value }] }));
  const box = Math.round(size * 1.2);
  return (
    <Animated.View pointerEvents="none" style={[styles.name, { width: room }, place]}>
      <Animated.Text style={[styles.nameText, faceOf(size), { fontSize: size, lineHeight: box }, scale]} numberOfLines={1} allowFontScaling={false}>
        {model.name}
      </Animated.Text>
      <View style={[styles.facts, { width: Math.min(room, widths.quiet - 16) }]}>
        {model.lockedLabel ? (
          <Fact icon="lock" text={model.lockedLabel} color={colors.warningFg} />
        ) : model.hasPin ? (
          <Fact icon="lock" text={t("familyTv:ownPin.title")} />
        ) : model.guest ? (
          <Fact text={t("family:kindGuest")} />
        ) : null}
      </View>
    </Animated.View>
  );
});

function Fact({ icon, text, color = alpha("#ffffff", 0.86) }: { icon?: "lock"; text: string; color?: string }) {
  return (
    <>
      {icon ? <Icon name={icon} size={30} color={color} filled /> : null}
      <Text style={[styles.fact, { color }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.7}>{text}</Text>
    </>
  );
}

const styles = StyleSheet.create({
  panel: { position: "absolute", left: 0, top: 0, height: STAGE_SIZE.height, overflow: "hidden" },
  image: { position: "absolute", left: 0, top: 0, width: PORTRAIT, height: PORTRAIT, transformOrigin: "50% 30%" },
  name: { position: "absolute", left: 0, bottom: 214, alignItems: "center" },
  nameText: { color: "#fff", textAlign: "center", transformOrigin: "50% 88%", alignSelf: "stretch" },
  facts: { height: 38, flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 10 },
  fact: { ...fonts.semibold, fontSize: 26, lineHeight: 34, flexShrink: 1 },
});
