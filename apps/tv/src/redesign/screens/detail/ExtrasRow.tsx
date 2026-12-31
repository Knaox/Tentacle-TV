import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFrame } from "../../cards/CardFrame";
import { CardPicture } from "../../cards/CardPicture";
import { useCardFrame } from "../../cards/cardSizeMode";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { FocusSection } from "../../focus/FocusSection";
import { useStagedRow } from "../../rows/rowStage";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { scrim, white } from "../../theme/tokens";
import { DETAIL_LEFT } from "./detailLayout";
import { usePageFocus } from "./DetailStage";
import type { ExtraModel } from "./detailTypes";
import { PassingCell } from "../../rows/PassingCell";
import { StillCaption } from "./StillCaption";

/**
 * « Bandes-annonces et extras » : les vidéos locales, les bonus, celles du
 * catalogue du serveur (TMDB, AlloCiné) — le carrousel du bureau
 * (`ficheExtraTiles`). Vignettes 16:9, le titre et la langue dessous. Une vidéo retirée reste à sa place, grisée,
 * « Indisponible ».
 *
 * Contrat : `useFicheExtras` (le carrousel de la fiche), `ficheExtraTiles`
 * (l'ordre, les libellés, ce que lance chaque tuile).
 * Groupe de focus : `detail:extras` ; éléments `extra:<i>`.
 */

/** La vignette d'un extra, en taille Normale. */
export const EXTRA_CARD = { width: 414, height: 233, radius: 16 } as const;
const R = EXTRA_CARD.radius;

function MissingImage() {
  const { bg2, ink3 } = useSkin();
  return (
    <View style={[styles.missing, { backgroundColor: bg2 }]}>
      <Icon name="trailer" size={44} color={ink3} />
    </View>
  );
}

/** Un extra : la vignette suit le pouce, sa légende reste droite (`CardShell`) ; à son focus, la rangée monte la suite. */
const ExtraCell = memo(function ExtraCell({
  extra,
  index,
  onOpen,
  onFocusChange,
}: {
  extra: ExtraModel;
  index: number;
  onOpen?: (extra: ExtraModel) => void;
  onFocusChange: (focused: boolean) => void;
}) {
  const { t } = useTranslation();
  const { width, height } = useCardFrame(EXTRA_CARD);
  const focusKey = `extra:${index}`;
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, onFocusChange);
  return (
    <CardShell
      focusKey={focusKey}
      width={width}
      frameHeight={height}
      onPress={onOpen && !extra.unavailable ? () => onOpen(extra) : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={extra.title}
      frame={
        <CardFrame width={width} height={height} radius={R} focused={focused} clip={false}>
          {extra.imageUri ? (
            <CardPicture uri={extra.imageUri} radius={R} />
          ) : (
            <MissingImage />
          )}
          {extra.unavailable ? (
            <View style={[StyleSheet.absoluteFill, styles.unavailable]}>
              <Icon name="eyeOff" size={40} color={white(0.7)} />
            </View>
          ) : null}
        </CardFrame>
      }
    >
      <StillCaption title={extra.title} detail={extra.unavailable ? t("common:trailerUnavailableShort") : extra.subtitle} />
    </CardShell>
  );
});

export const ExtrasRow = memo(function ExtrasRow({
  extras,
  stageRank,
  onOpen,
}: {
  extras: ExtraModel[];
  /** Sa place dans une page échelonnée (`rowStage`, Android TV). */
  stageRank?: number;
  onOpen?: (extra: ExtraModel) => void;
}) {
  const onPageFocus = usePageFocus();
  const { width } = useCardFrame(EXTRA_CARD);
  const scrollX = useSharedValue(0);
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollX.value = event.contentOffset.x;
  });
  const { shown, demand } = useStagedRow(stageRank, extras.length);
  const onItemFocus = useCallback(
    (focused: boolean) => {
      if (focused) demand();
      onPageFocus(focused);
    },
    [demand, onPageFocus],
  );
  return (
    <FocusSection focusKey="detail:extras" rowReveal>
      <Animated.ScrollView
        horizontal
        onScroll={onScroll}
        scrollEventThrottle={16}
        showsHorizontalScrollIndicator={false}
        style={styles.track}
        contentContainerStyle={styles.content}
      >
        {extras.slice(0, shown).map((extra, index) => (
          <PassingCell key={extra.id} scrollX={scrollX} left={DETAIL_LEFT + index * (width + TV_STAGE.row.gap)}>
            <ExtraCell extra={extra} index={index} onOpen={onOpen} onFocusChange={onItemFocus} />
          </PassingCell>
        ))}
      </Animated.ScrollView>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  track: { overflow: "visible", flexGrow: 0 },
  content: { gap: TV_STAGE.row.gap, paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x + 14 },
  missing: { flex: 1, borderRadius: R, borderCurve: "circular", justifyContent: "flex-end", padding: 20 },
  unavailable: { borderRadius: R, borderCurve: "circular", alignItems: "flex-end", justifyContent: "flex-start", padding: 16, backgroundColor: scrim(0.62) },
});
