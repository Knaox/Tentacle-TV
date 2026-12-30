import { memo, useCallback, useRef } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { Chip } from "../../controls/Chip";
import { FocusSection } from "../../focus/FocusSection";
import { useEntrance } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { DETAIL_LEFT } from "./DetailSection";
import type { MissingSeasonTabModel, SeasonTabModel } from "./detailTypes";
import { MissingSeasonTab } from "./MissingSeasonTab";

/**
 * La bande des saisons, qui tient lieu de titre à la section : une pastille
 * par saison, le nombre d'épisodes en détail. Elle paraît en fondu, montée
 * après l'entrée de la page (`DetailSection`), au pied du premier écran.
 * La saison AFFICHÉE est retenue (`selected`), celle de l'épisode à
 * reprendre porte un point, une saison vue une coche. Jusqu'à 15 saisons et
 * plus : la bande défile, et s'ouvre calée sur la saison affichée.
 *
 * Au bout, les saisons que la bibliothèque n'a PAS (`missing`, série
 * incomplète) : des onglets GRISÉS (`MissingSeasonTab`), un « + » quand
 * elles se demandent — OK la demande —, une horloge quand elles le sont déjà,
 * le camembert d'une demande du compte. Rien à charger au focus : elles ne
 * sont pas là.
 *
 * Contrat : `useSeasonBrowser` — `seasons`, `selectedSeasonId`,
 * `markedSeasonId`, `select`, `prefetch` (au focus d'un onglet).
 * Groupe de focus : `detail:seasons` ; onglets `season:<i>`, les manquants à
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
  onFocusChange,
}: {
  seasons: SeasonTabModel[];
  missing?: MissingSeasonTabModel[];
  selectedId?: string;
  onSelect?: (seasonId: string) => void;
  onFocusSeason?: (seasonId: string) => void;
  onRequestSeason?: (number: number) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const scroll = useRef<ScrollView>(null);
  const placed = useRef(false);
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
      <Animated.View style={appear}>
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
                  icon={season.state === "current" ? "dot" : season.state === "watched" ? "check" : undefined}
                  selected={selected}
                  focusKey={`season:${index}`}
                  onPress={onSelect ? () => onSelect(season.id) : undefined}
                  onFocusChange={(focused) => {
                    onFocusChange?.(focused);
                    if (focused) onFocusSeason?.(season.id);
                  }}
                />
              </View>
            );
          })}
          {missing?.map((season, index) => (
            <MissingSeasonTab
              key={`missing:${season.number}`}
              season={season}
              focusKey={`season:${seasons.length + index}`}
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
  track: { overflow: "visible" },
  content: { gap: 16, paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x, paddingBottom: 10 },
});
