import { memo, useCallback, useRef } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { Chip } from "../../controls/Chip";
import { FocusSection } from "../../focus/FocusSection";
import { useEntrance } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { DETAIL_LEFT } from "./detailLayout";
import { usePageFocus } from "./DetailStage";
import type { MissingSeasonTabModel, SeasonTabModel } from "./detailTypes";

/**
 * Les saisons en PASTILLES, qui tiennent lieu de titre à la section : son nom,
 * son nombre d'épisodes à côté ; celle qu'on regarde est retenue (`selected`).
 * Au-delà de l'écran la bande défile, et s'ouvre calée sur la saison affichée.
 *
 * Au bout, les saisons que la bibliothèque n'a PAS (`missing`) : un « + » —
 * OK ouvre le volet où l'on coche celles qu'on demande —, un sablier et son
 * état quand elle l'est déjà. Rien à charger au focus : elles ne sont pas là.
 *
 * Contrat : `useSeasonBrowser` — `seasons`, `selectedSeasonId`, `select`,
 * `prefetch` (au focus d'une pastille).
 * Groupe de focus : `detail:seasons` ; pastilles `season:<i>`, les manquantes à
 * la suite.
 */

/** Les onglets qui précèdent la saison affichée restent en vue, à gauche. */
const LEAD = 260;

export const SeasonTabs = memo(function SeasonTabs({
  seasons,
  missing,
  selectedId,
  onSelect,
  onFocusSeason,
  onRequestSeason,
}: {
  seasons: SeasonTabModel[];
  missing?: MissingSeasonTabModel[];
  selectedId?: string;
  onSelect?: (seasonId: string) => void;
  onFocusSeason?: (seasonId: string) => void;
  onRequestSeason?: (number: number) => void;
}) {
  const scroll = useRef<ScrollView>(null);
  const placed = useRef(false);
  const onFocusChange = usePageFocus();
  // Calée une fois, à l'arrivée : la bande ne saute plus ensuite sous le focus.
  const place = useCallback((x: number) => {
    if (placed.current) return;
    placed.current = true;
    if (x - LEAD > DETAIL_LEFT) scroll.current?.scrollTo({ x: x - DETAIL_LEFT - LEAD, animated: false });
  }, []);

  const entrance = useEntrance("reveal");
  const appear = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, entrance.value) }));

  return (
    <FocusSection focusKey="detail:seasons">
      <Animated.View needsOffscreenAlphaCompositing={false} style={appear}>
        <ScrollView
          ref={scroll}
          horizontal
          showsHorizontalScrollIndicator={false}
          style={styles.track}
          contentContainerStyle={styles.content}
        >
          {seasons.map((season, index) => {
            const selected = season.id === selectedId;
            return (
              <View key={season.id} onLayout={selected ? (event) => place(event.nativeEvent.layout.x) : undefined}>
                <Chip
                  label={season.label}
                  detail={season.episodeCount ? String(season.episodeCount) : undefined}
                  selected={selected}
                  focusKey={`season:${index}`}
                  onPress={onSelect ? () => onSelect(season.id) : undefined}
                  onFocusChange={(focused) => {
                    onFocusChange(focused);
                    if (focused) onFocusSeason?.(season.id);
                  }}
                />
              </View>
            );
          })}
          {missing?.map((season, index) => (
            <Chip
              key={`missing:${season.number}`}
              label={season.label}
              detail={season.requestable ? undefined : season.status}
              icon={season.requestable ? "plus" : "hourglass"}
              focusKey={`season:${seasons.length + index}`}
              accessibilityLabel={`${season.label}, ${season.status}`}
              onPress={onRequestSeason ? () => onRequestSeason(season.number) : undefined}
              onFocusChange={onFocusChange}
            />
          ))}
        </ScrollView>
      </Animated.View>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place à l'agrandissement de l'onglet focalisé.
  track: { overflow: "visible", flexGrow: 0, marginBottom: 30 },
  content: { gap: 16, paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x },
});
