/**
 * L'image d'un élément, et ce que l'app y pose : ses couleurs qui reviennent, sa part faite en grand, son bandeau d'état, sa
 * note. Jamais deux choses au même endroit : un bandeau prend la place de la note.
 */
import { forwardRef, memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { LinearGradient } from "expo-linear-gradient";
import { useTranslation } from "react-i18next";
import type { ExtViewBand } from "@tentacle-tv/core/generated/ExtViewBand";
import { GiantTitle, Icon, Picture, PictureProgress, PictureTag, Txt, useSkin, type PictureShape, type TextRole } from "@/kit";
import { noteText } from "@/components/titles/words";
import { iconOf } from "../act/looks";
import type { ViewBadge, ViewProgress, ViewTone } from "../types";
import { useLiveShare } from "../view/liveShares";
import { ColorTide } from "./ColorTide";

export interface ViewPictureProps {
  image: string | null | undefined;
  name: string;
  shape?: PictureShape;
  radius?: number;
  /** La part de couleurs que dit la vue ; absente : l'image est entière. */
  reveal?: number | null;
  progress?: ViewProgress | null;
  band?: ExtViewBand | null;
  badge?: ViewBadge | null;
  rating?: number | null;
  origin?: string;
  /** Un pourcentage en grand, sur une affiche assez large. */
  large?: boolean;
  style?: StyleProp<ViewStyle>;
}

export const ViewPicture = memo(forwardRef<View, ViewPictureProps>(function ViewPicture(
  { image, name, shape = "poster", radius = 12, reveal, progress, band, badge, rating, origin, large, style }, ref,
) {
  const { t, i18n } = useTranslation("extensionViews");
  const live = useLiveShare(progress);
  // Avec un avancement, c'est lui qui fait revenir les couleurs ; sinon, ce que la vue en dit.
  const share = reveal === null || reveal === undefined ? null : progress ? live ?? reveal : reveal;
  const percent = progress && share !== null && share > 0 && share < 1 ? Math.floor(share * 100) : null;
  const mark = band ?? (badge ? { ...badge, value: null } : null);
  const bar = band?.value ?? (share === null ? live : null);
  return (
    <Picture ref={ref} source={image || null} name={name} shape={shape} radius={radius} origin={origin} style={[st.isolated, style]}>
      {image && share !== null ? <ColorTide share={share} /> : null}
      {/* L'ombre du haut, celle du bureau : le chiffre se lit aussi sur une affiche claire presque arrivée. */}
      {percent !== null && image ? <LinearGradient pointerEvents="none" colors={SHADE} style={[st.shade, { height: large ? 96 : 68 }]} /> : null}
      {percent !== null ? (
        <View style={large ? st.percentLarge : st.percent} pointerEvents="none">
          <GiantTitle size="caption" max={large ? 38 : 28} lines={1} tone="onAction" width={120}>{t("percent", { value: percent })}</GiantTitle>
        </View>
      ) : null}
      {mark ? <Band label={mark.label} icon={mark.icon} tone={mark.tone} raised={bar !== null} /> : null}
      {!mark && rating ? <PictureTag star raised={bar !== null}>{noteText(rating, i18n.language) ?? ""}</PictureTag> : null}
      {bar !== null && bar < 1 ? <PictureProgress value={bar} /> : null}
    </Picture>
  );
}));

const SHADE = ["rgba(0, 0, 0, 0.66)", "rgba(0, 0, 0, 0)"] as const;

const MARK: Record<ViewTone, TextRole | null> = { neutral: null, info: "key", success: "ok", warning: "warn", danger: "bad", brand: "key" };

/** Le bandeau d'état, au bas de l'affiche : sombre et blanc sur toute image, son icône au ton de l'état. */
function Band({ label, icon, tone, raised }: { label: string; icon: string | null; tone: ViewTone; raised: boolean }) {
  const { styles, color } = useSkin();
  const glyph = iconOf(icon);
  const ink = MARK[tone];
  return (
    <Animated.View pointerEvents="none" style={[st.band, raised && st.raised, styles.fill.badge]}>
      {glyph ? <Icon name={glyph} size={11} color="#ffffff" /> : ink ? <View style={[st.dot, { backgroundColor: color(ink) }]} /> : null}
      <Txt kind="tag" color="#ffffff" lines={2} maxFontSizeMultiplier={1.1} style={st.word}>{label}</Txt>
    </Animated.View>
  );
}

const st = StyleSheet.create({
  // Le voile gris ne mêle sa couleur qu'à CETTE image, pas à ce qui est derrière la carte.
  isolated: { isolation: "isolate" },
  shade: { position: "absolute", left: 0, right: 0, top: 0 },
  percent: { position: "absolute", left: 9, top: 8 },
  percentLarge: { position: "absolute", left: 12, top: 10 },
  band: { position: "absolute", left: 7, bottom: 7, maxWidth: "88%", flexDirection: "row", alignItems: "center", gap: 5, paddingHorizontal: 8, paddingVertical: 4, borderRadius: 9 },
  raised: { bottom: 18 },
  dot: { width: 6, height: 6, borderRadius: 3 },
  word: { flexShrink: 1 },
});
