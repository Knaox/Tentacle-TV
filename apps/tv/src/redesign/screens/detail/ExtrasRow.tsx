import { memo, useCallback, useMemo } from "react";
import { Image, ScrollView, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFrame } from "../../cards/CardFrame";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { FocusSection } from "../../focus/FocusSection";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { useStagedRow } from "../../rows/rowStage";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { useRowFocus } from "../../motion/useRowRecede";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, scrim, white } from "../../theme/tokens";
import { DETAIL_LEFT } from "./DetailSection";
import type { ExtraModel } from "./detailTypes";
import { CARD_FOCUS_SCALE } from "../../cards/cardFocus";

/**
 * Les extras : bandes-annonces locales, bonus, vidéos du catalogue du serveur
 * (TMDB, AlloCiné) — le carrousel du bureau (`ficheExtraTiles`). Vignettes 16:9,
 * le titre et le genre dessous. Une vidéo retirée reste à sa place, grisée,
 * « Indisponible ».
 *
 * Contrat : `useFicheExtras` (le carrousel de la fiche), `ficheExtraTiles`
 * (l'ordre, les libellés, ce que lance chaque tuile).
 * Groupe de focus : `detail:extras` ; éléments `extra:<i>`.
 */

/** La vignette d'un extra, et l'espace entre deux. */
export const EXTRA_CARD = { width: 414, height: 233, radius: 16 } as const;
const GAP = 24;
const { width: W, height: H, radius: R } = EXTRA_CARD;
const SHIFT = H * (CARD_FOCUS_SCALE - 1);

function Caption({ extra, focused }: { extra: ExtraModel; focused: boolean }) {
  const { t } = useTranslation();
  const p = useFocusProgress(focused);
  const { ink, ink2, ink3 } = useSkin();
  const shift = useAnimatedStyle(() => ({ transform: [{ translateY: SHIFT * p.value }] }));
  return (
    <Animated.View style={[styles.caption, shift]}>
      <Text style={[styles.title, { color: focused ? ink : ink2 }]} numberOfLines={1}>{extra.title}</Text>
      <Text style={[styles.subtitle, { color: ink3 }]} numberOfLines={1}>
        {extra.unavailable ? t("common:trailerUnavailableShort") : extra.subtitle ?? ""}
      </Text>
    </Animated.View>
  );
}

function MissingImage() {
  const { bg2, ink3 } = useSkin();
  return (
    <View style={[styles.missing, { backgroundColor: bg2 }]}>
      <Icon name="trailer" size={44} color={ink3} />
    </View>
  );
}

/** Un extra : la vignette suit le pouce, sa légende reste droite (`CardShell`). */
const ExtraCell = memo(function ExtraCell({
  extra,
  index,
  row,
  onOpen,
  onItemFocusChange,
  onFocusChange,
}: {
  extra: ExtraModel;
  index: number;
  row: SharedValue<number>;
  onOpen?: (extra: ExtraModel) => void;
  onItemFocusChange: (index: number, focused: boolean) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const focusKey = `extra:${index}`;
  const report = useCallback(
    (focused: boolean) => {
      onItemFocusChange(index, focused);
      onFocusChange?.(focused);
    },
    [index, onItemFocusChange, onFocusChange],
  );
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, report);
  const place = useMemo(() => ({ row, index }), [row, index]);
  return (
    <CardShell
      focusKey={focusKey}
      width={W}
      frameHeight={H}
      onPress={onOpen && !extra.unavailable ? () => onOpen(extra) : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={extra.title}
      frame={
        <CardFrame width={W} height={H} radius={R} focused={focused} place={place}>
          {extra.imageUri ? (
            <Image source={{ uri: extra.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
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
      <Caption extra={extra} focused={focused} />
    </CardShell>
  );
});

export const ExtrasRow = memo(function ExtrasRow({
  extras,
  stageRank,
  onOpen,
  onFocusChange,
}: {
  extras: ExtraModel[];
  /** Sa place dans une page échelonnée (`rowStage`, Android TV). */
  stageRank?: number;
  onOpen?: (extra: ExtraModel) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const forced = useForcedFocusKey();
  const forcedIndex = forced?.startsWith("extra:") ? Number(forced.slice(6)) : null;
  const { row, onItemFocusChange } = useRowFocus(forced !== null, forcedIndex);
  const { shown, demand } = useStagedRow(stageRank, extras.length);
  const onItem = useCallback(
    (index: number, focused: boolean) => {
      onItemFocusChange(index, focused);
      if (focused) demand();
    },
    [onItemFocusChange, demand],
  );
  return (
    <FocusSection focusKey="detail:extras">
      <ScrollView horizontal showsHorizontalScrollIndicator={false} style={styles.track} contentContainerStyle={styles.content}>
        {extras.slice(0, shown).map((extra, index) => (
          <ExtraCell
            key={extra.id}
            extra={extra}
            index={index}
            row={row}
            onOpen={onOpen}
            onItemFocusChange={onItem}
            onFocusChange={onFocusChange}
          />
        ))}
      </ScrollView>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  track: { overflow: "visible" },
  content: { gap: GAP, paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x, paddingTop: 12, paddingBottom: 24 },
  missing: { flex: 1, justifyContent: "flex-end", padding: 20 },
  unavailable: { alignItems: "flex-end", justifyContent: "flex-start", padding: 16, backgroundColor: scrim(0.62) },
  caption: { marginTop: 20 },
  title: { ...fonts.text[650], fontSize: 27, lineHeight: 36 },
  subtitle: { ...fonts.text[500], fontSize: 24, lineHeight: 32 },
});
