import { memo, useCallback, useMemo } from "react";
import { Image, ScrollView, StyleSheet, Text } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFrame } from "../../cards/CardFrame";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { FocusSection } from "../../focus/FocusSection";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { useStagedRow } from "../../rows/rowStage";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { useRowFocus } from "../../motion/useRowRecede";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, white } from "../../theme/tokens";
import { DETAIL_LEFT } from "./DetailSection";
import type { PersonModel } from "./detailTypes";
import { CARD_FOCUS_SCALE } from "../../cards/cardFocus";

/**
 * La distribution : les portraits RONDS (nom, rôle), focalisables — OK ouvre
 * la filmographie. Le reste du générique est du texte seul (`Billing`).
 * Sans portrait, le disque garde la lumière de la personne (son BlurHash) et
 * ses initiales : jamais une silhouette grise, jamais une fausse photo.
 *
 * Contrat : `useMediaItem` (`People`, `Studios` — déjà dans l'item), l'image
 * `Primary` de chaque personne et son BlurHash (`paletteFromBlurHash`).
 * Groupe de focus : `detail:cast` ; éléments `cast:<i>`.
 */

const SIZE = TV_STAGE.card.person.size;
const CELL = SIZE + 36;
const NAME_SHIFT = SIZE * (CARD_FOCUS_SCALE - 1);

function initials(name: string): string {
  const words = name.split(/\s+/).filter(Boolean);
  return ((words[0]?.[0] ?? "") + (words.length > 1 ? words[words.length - 1][0] : "")).toUpperCase();
}

function Portrait({ person }: { person: PersonModel }) {
  if (person.imageUri) {
    return <Image source={{ uri: person.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />;
  }
  return <Initials person={person} />;
}

/** Sans portrait : ses initiales, dans sa lumière — sinon dans la couleur du titre. */
function Initials({ person }: { person: PersonModel }) {
  const { bg2, bg3 } = useSkin();
  const [a, b] = person.palette?.glows ?? [bg3, bg2];
  return (
    <LinearGradient colors={[a, b]} start={{ x: 0.1, y: 0 }} end={{ x: 0.9, y: 1 }} style={[StyleSheet.absoluteFill, styles.center]}>
      <Text style={styles.initials}>{initials(person.name)}</Text>
    </LinearGradient>
  );
}

function Names({ person, focused }: { person: PersonModel; focused: boolean }) {
  const p = useFocusProgress(focused);
  const { ink, ink2, ink3 } = useSkin();
  const shift = useAnimatedStyle(() => ({ transform: [{ translateY: NAME_SHIFT * p.value }] }));
  return (
    <Animated.View style={[styles.names, shift]}>
      <Text style={[styles.name, { color: focused ? ink : ink2 }]} numberOfLines={2}>{person.name}</Text>
      {person.role ? <Text style={[styles.role, { color: ink3 }]} numberOfLines={2}>{person.role}</Text> : null}
    </Animated.View>
  );
}

/** Un portrait : le disque suit le pouce, le nom et le rôle restent droits (`CardShell`). */
const CastCell = memo(function CastCell({
  person,
  index,
  row,
  onOpen,
  onItemFocusChange,
  onFocusChange,
}: {
  person: PersonModel;
  index: number;
  row: SharedValue<number>;
  onOpen?: (person: PersonModel) => void;
  onItemFocusChange: (index: number, focused: boolean) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const focusKey = `cast:${index}`;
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
      width={CELL}
      frameHeight={SIZE}
      centerFrame
      onPress={onOpen ? () => onOpen(person) : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={person.role ? `${person.name}, ${person.role}` : person.name}
      frame={
        <CardFrame width={SIZE} height={SIZE} radius={SIZE / 2} focused={focused} place={place}>
          <Portrait person={person} />
        </CardFrame>
      }
    >
      <Names person={person} focused={focused} />
    </CardShell>
  );
});

export const CastRow = memo(function CastRow({
  people,
  stageRank,
  onOpen,
  onFocusChange,
}: {
  people: PersonModel[];
  /** Sa place dans une page échelonnée (`rowStage`, Android TV) : ses portraits
   *  se montent par parts ; parcourue, sa queue passe devant. */
  stageRank?: number;
  onOpen?: (person: PersonModel) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const forced = useForcedFocusKey();
  const forcedIndex = forced?.startsWith("cast:") ? Number(forced.slice(5)) : null;
  const { row, onItemFocusChange } = useRowFocus(forced !== null, forcedIndex);
  const { shown, demand } = useStagedRow(stageRank, people.length);
  const onItem = useCallback(
    (index: number, focused: boolean) => {
      onItemFocusChange(index, focused);
      if (focused) demand();
    },
    [onItemFocusChange, demand],
  );
  return (
    <FocusSection focusKey="detail:cast">
      <ScrollView horizontal showsHorizontalScrollIndicator={false} style={styles.track} contentContainerStyle={styles.content}>
        {people.slice(0, shown).map((person, index) => (
          <CastCell
            key={`${person.id}-${index}`}
            person={person}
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
  content: { gap: 28, paddingLeft: DETAIL_LEFT - 18, paddingRight: TV_STAGE.safe.x, paddingTop: 24, paddingBottom: 24 },
  center: { alignItems: "center", justifyContent: "center" },
  initials: { ...fonts.displayMid, fontSize: 64, color: white(0.92) },
  names: { marginTop: 22, alignItems: "center", gap: 2 },
  name: { ...fonts.text[650], fontSize: 25, lineHeight: 30, textAlign: "center" },
  role: { ...fonts.text[500], fontSize: 23, lineHeight: 28, textAlign: "center" },
});
