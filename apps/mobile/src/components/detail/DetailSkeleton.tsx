import { View, useWindowDimensions } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { GradientOverlay, Skeleton } from "@/components/ui";
import { OpeningArt, useOpeningImage } from "@/kit/navigation/ArrivingArt";
import { spacing, RADIUS, DETAIL_MAX_WIDTH, useTheme } from "@/theme";

/**
 * Skeleton MediaDetailScreen — backdrop, poster overlay, ligne titre/meta,
 * CTA placeholder. Aligné sur la layout réelle pour éviter le content jump.
 */
export function DetailSkeleton({ top }: { top: number }) {
  const opening = useOpeningImage();
  const { colors } = useTheme();
  const { width: sw, height: sh } = useWindowDimensions();
  // Bornés comme la scène réelle (70 %, cap 680) + colonne 920 centrée → pas de saut
  // de contenu à l'arrivée des données sur iPad.
  const backdropH = Math.min(680, Math.round(sh * 0.7));
  if (opening) return <ArrivingSkeleton backdropH={backdropH} />;
  const posterW = Math.min(200, Math.round(sw * 0.32));
  const posterH = Math.round(posterW * 1.5);
  return (
    <View style={{ flex: 1, backgroundColor: colors.surface.s0, paddingTop: top }}>
      <View style={{ width: "100%", maxWidth: DETAIL_MAX_WIDTH, alignSelf: "center" }}>
        <Skeleton width="100%" height={backdropH} radius={0} />
        <View style={{ flexDirection: "row", paddingHorizontal: spacing.screenPadding, marginTop: -(posterH * 0.55) }}>
          <Skeleton width={posterW} height={posterH} radius={RADIUS.lg} />
          <View style={{ flex: 1, marginLeft: spacing.lg, justifyContent: "flex-end", gap: spacing.sm }}>
            <Skeleton width="85%" height={26} />
            <Skeleton width="55%" height={14} />
            <Skeleton width="42%" height={14} />
          </View>
        </View>
        <View style={{ paddingHorizontal: spacing.screenPadding, marginTop: spacing.xl, maxWidth: 420 }}>
          <Skeleton width="100%" height={52} radius={RADIUS.pill} />
        </View>
      </View>
    </View>
  );
}

/**
 * Venue d'une affiche : elle reste, floutée, là où viendra le décor, sous les mêmes voiles que la scène. Ni bloc gris à
 * sa place, ni bloc clair posé dessus.
 */
function ArrivingSkeleton({ backdropH }: { backdropH: number }) {
  const theme = useTheme();
  const insets = useSafeAreaInsets();
  return (
    <View style={{ flex: 1, backgroundColor: theme.colors.surface.s0 }}>
      <View style={{ width: "100%", height: backdropH, overflow: "hidden" }}>
        <OpeningArt />
        <GradientOverlay direction="top" height={120 + insets.top} intensity="soft" />
        <GradientOverlay direction="bottom" height={backdropH * 0.8} intensity="detail" color={theme.isDark ? undefined : `rgb(${theme.colors.onMedia.scrimRgb})`} />
      </View>
      <View style={{ paddingHorizontal: spacing.screenPadding, marginTop: spacing.xl, width: "100%", maxWidth: DETAIL_MAX_WIDTH, alignSelf: "center" }}>
        <Skeleton width="100%" height={52} radius={RADIUS.pill} />
      </View>
    </View>
  );
}
