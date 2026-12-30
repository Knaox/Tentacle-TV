import { memo, useCallback, useRef, type ReactNode } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedRef, useAnimatedScrollHandler, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { Chip } from "../../controls/Chip";
import { FocusSection } from "../../focus/FocusSection";
import { useEntrance } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { DETAIL_LEFT } from "./detailLayout";
import { usePageFocus } from "./DetailStage";
import { PassingCell, type PlaceEvent } from "./PassingCell";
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
  const scroll = useAnimatedRef<Animated.ScrollView>();
  const placed = useRef(false);
  const onFocusChange = usePageFocus();
  // Calée une fois, à l'arrivée : la bande ne saute plus ensuite sous le focus.
  const place = useCallback((x: number) => {
    if (placed.current) return;
    placed.current = true;
    if (x - LEAD > DETAIL_LEFT) scroll.current?.scrollTo({ x: x - DETAIL_LEFT - LEAD, animated: false });
  }, [scroll]);

  const scrollX = useSharedValue(0);
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollX.value = event.contentOffset.x;
  });

  const entrance = useEntrance("reveal");
  const appear = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, entrance.value) }));

  return (
    <FocusSection focusKey="detail:seasons" rowReveal>
      <Animated.View needsOffscreenAlphaCompositing={false} style={appear}>
        <Animated.ScrollView
          ref={scroll}
          horizontal
          onScroll={onScroll}
          scrollEventThrottle={16}
          showsHorizontalScrollIndicator={false}
          style={styles.track}
          contentContainerStyle={styles.content}
        >
          {seasons.map((season, index) => {
            const selected = season.id === selectedId;
            return (
              <Tab key={season.id} scrollX={scrollX} onPlace={selected ? place : undefined}>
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
              </Tab>
            );
          })}
          {missing?.map((season, index) => (
            <Tab key={`missing:${season.number}`} scrollX={scrollX}>
              <Chip
                label={season.label}
                detail={season.requestable ? undefined : season.status}
                icon={season.requestable ? "plus" : "hourglass"}
                focusKey={`season:${seasons.length + index}`}
                accessibilityLabel={`${season.label}, ${season.status}`}
                onPress={onRequestSeason ? () => onRequestSeason(season.number) : undefined}
                onFocusChange={onFocusChange}
              />
            </Tab>
          ))}
        </Animated.ScrollView>
      </Animated.View>
    </FocusSection>
  );
});

/** Une pastille à sa place dans la bande ; passée sous la barre, elle s'efface (`PassingCell`). */
function Tab({ scrollX, onPlace, children }: { scrollX: SharedValue<number>; onPlace?: (x: number) => void; children: ReactNode }) {
  const edge = useSharedValue(Number.MAX_SAFE_INTEGER);
  const onLayout = useCallback(
    (event: PlaceEvent) => {
      const { x, width } = event.nativeEvent.layout;
      edge.value = x + width;
      onPlace?.(x);
    },
    [edge, onPlace],
  );
  return <PassingCell scrollX={scrollX} edge={edge} onLayout={onLayout}>{children}</PassingCell>;
}

const styles = StyleSheet.create({
  // Le débord laisse la place à l'agrandissement de l'onglet focalisé.
  track: { overflow: "visible", flexGrow: 0, marginBottom: 30 },
  content: { gap: 16, paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x },
});
