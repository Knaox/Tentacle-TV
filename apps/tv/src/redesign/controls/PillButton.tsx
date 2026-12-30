import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { BrandPill } from "../brand/BrandPill";
import { FocusTarget } from "../focus/FocusTarget";
import { useFocusProgress } from "../focus/useFocusProgress";
import { Icon, type IconName } from "../icons/Icon";
import { pressScale, usePressProgress } from "../motion/pressProgress";
import { focusScale } from "../render/focusScale";
import { alpha, FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { colors, fonts, white } from "../theme/tokens";

/**
 * Le bouton pilule.
 *
 * - `brand` : la LECTURE — le dégradé, texte blanc. Au focus il garde sa
 *   couleur et prend le cadre blanc (`BrandPill`).
 * - `primary`, `glass` : le remplissage de la peau ; au focus, un aplat BLANC
 *   et un texte sombre. Le même habit : au repos, le blanc n'appartient qu'au
 *   focus, l'action principale se dit par sa place, la première.
 *
 * Le blanc se pose d'un coup, avec son texte sombre (un fondu passerait par un
 * gris illisible) ; seul l'agrandissement s'anime, sur Apple TV.
 * `progress` (0 à 1) ajoute la jauge d'un « Reprendre ».
 */

export interface PillButtonProps {
  label: string;
  icon?: IconName;
  variant?: "brand" | "primary" | "glass";
  size?: "lg" | "md";
  progress?: number;
  /** La valeur du bouton, en retrait (« Ranger par  Type »). */
  detail?: string;
  focusKey?: string;
  onPress?: () => void;
  /** L'appui maintenu (le grand panneau du titre, sur le héros). */
  onLongPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
  /** Hors d'atteinte du focus (une page qui s'efface). */
  disabled?: boolean;
  /**
   * VOILÉ : focalisable, à sa place, mais rien ne se dessine tant qu'il n'a
   * pas le focus — les boutons du héros quand une carte a la zone d'aperçu.
   * Le focus arrivé, le bouton se dessine dans la MÊME cible (le focus ne la
   * quitte pas).
   */
  veiled?: boolean;
}

const SIZES = {
  lg: { height: 76, padX: 34, text: 28, icon: 33.6, gap: 14 },
  md: { height: 60, padX: 26, text: 25, icon: 30, gap: 12 },
} as const;
type Size = (typeof SIZES)[keyof typeof SIZES];

const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

function Content({ label, detail, icon, color, soft, size, progress, track }: {
  label: string;
  detail?: string;
  icon?: IconName;
  color: string;
  /** La couleur de la valeur. */
  soft?: string;
  size: Size;
  progress?: number;
  track: string;
}) {
  return (
    <View style={[styles.row, { gap: size.gap, paddingHorizontal: size.padX, height: size.height }]}>
      {icon ? <Icon name={icon} size={size.icon} color={color} /> : null}
      <Text style={[styles.label, { fontSize: size.text, color }]} numberOfLines={1}>{label}</Text>
      {detail ? <Text style={[styles.detail, { fontSize: size.text, color: soft ?? color }]} numberOfLines={1}>{detail}</Text> : null}
      {progress !== undefined ? (
        <View style={[styles.track, { backgroundColor: track }]}>
          <View style={[styles.fill, { backgroundColor: color, width: `${Math.round(Math.min(1, Math.max(0, progress)) * 100)}%` }]} />
        </View>
      ) : null}
    </View>
  );
}

export const PillButton = memo(function PillButton({
  label,
  icon,
  variant = "glass",
  size = "lg",
  progress,
  detail,
  focusKey,
  onPress,
  onLongPress,
  onFocusChange,
  disabled,
  veiled = false,
}: PillButtonProps) {
  const s = SIZES[size];
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} onLongPress={onLongPress} onFocusChange={onFocusChange} accessibilityLabel={label} disabled={disabled}>
      {(focused) =>
        veiled && !focused ? (
          // La place du bouton, sans rien de visible : son contenu, transparent.
          <View style={styles.veiled}>
            <Content label={label} icon={icon} color="transparent" size={s} progress={progress} track={white(0.3)} />
          </View>
        ) : (
          <Body focused={focused} brand={variant === "brand"} s={s} label={label} detail={detail} icon={icon} progress={progress} />
        )
      }
    </FocusTarget>
  );
});

function Body({ focused, brand, s, label, detail, icon, progress }: {
  focused: boolean;
  brand: boolean;
  s: Size;
  label: string;
  detail?: string;
  icon?: IconName;
  progress?: number;
}) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const radius = s.height / 2;
  const content = (color: string, track: string, soft?: string) => (
    <Content label={label} detail={detail} icon={icon} color={color} soft={soft} size={s} progress={progress} track={track} />
  );
  if (brand) {
    return (
      <Animated.View style={lift}>
        <BrandPill progress={p} radius={radius}>{content(colors.onPlay, white(0.32))}</BrandPill>
      </Animated.View>
    );
  }
  return (
    <Animated.View style={[{ borderRadius: radius, borderCurve: "circular", backgroundColor: focused ? FOCUS_WHITE : skin.fill2 }, lift]}>
      {focused ? content(FOCUS_INK, alpha(FOCUS_INK, 0.18), FOCUS_INK_SOFT) : content(skin.ink, white(0.26), skin.ink3)}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center" },
  label: { ...fonts.bold },
  detail: { ...fonts.medium },
  veiled: { opacity: 0 },
  track: { width: 84, height: 6, borderRadius: 3, overflow: "hidden" },
  fill: { height: 6, borderRadius: 3 },
});
