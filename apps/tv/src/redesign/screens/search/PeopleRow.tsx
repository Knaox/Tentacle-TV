import { memo, useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import type { SharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFrame } from "../../cards/CardFrame";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { useRowFocus } from "../../motion/useRowRecede";
import { RENDER } from "../../render/renderProfile";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { PersonPortrait } from "./PersonPortrait";
import type { SearchPersonModel } from "./searchViewModel";

/**
 * La rangée « Personnes » : des portraits ronds, le nom dessous et ce que la
 * personne représente ici (« Interprétation — 4 titres »). Au focus, le cadre
 * blanc de toutes les images (`CardFrame`), et le nom passe au premier plan ;
 * un pas du focus ne redessine pas la rangée (`useRowFocus`). Clés :
 * `people:0`…
 */

const SIZE = TV_STAGE.card.person.size;
/** Plus large que le portrait : le nom et « Interprétation — 4 titres » y tiennent. */
const CELL = SIZE + 110;

/** Une personne : le portrait suit le pouce, le nom reste droit (`CardShell`). */
const Person = memo(function Person({
  person,
  index,
  row,
  onOpen,
  onItemFocusChange,
}: {
  person: SearchPersonModel;
  index: number;
  row: SharedValue<number>;
  onOpen?: (person: SearchPersonModel) => void;
  onItemFocusChange: (index: number, focused: boolean) => void;
}) {
  const { ink, ink2, ink3 } = useSkin();
  const focusKey = `people:${index}`;
  const report = useCallback((focused: boolean) => onItemFocusChange(index, focused), [index, onItemFocusChange]);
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
      accessibilityLabel={person.name}
      frame={
        <CardFrame width={SIZE} height={SIZE} radius={SIZE / 2} focused={focused} place={place}>
          <PersonPortrait uri={person.imageUri} initials={person.initials} size={SIZE} />
        </CardFrame>
      }
    >
      <Text style={[styles.name, { color: focused ? ink : ink2 }]} numberOfLines={1}>{person.name}</Text>
      {person.detail ? <Text style={[styles.detail, { color: ink3 }]} numberOfLines={1}>{person.detail}</Text> : null}
    </CardShell>
  );
});

export const PeopleRow = memo(function PeopleRow({ title, people, inset, onOpen }: {
  title: string;
  people: SearchPersonModel[];
  inset: number;
  onOpen?: (person: SearchPersonModel) => void;
}) {
  const forced = useForcedFocusKey();
  const forcedIndex = forced?.startsWith("people:") ? Number(forced.slice(7)) : null;
  const { row, onItemFocusChange } = useRowFocus(forced !== null, forcedIndex);
  if (people.length === 0) return null;
  return (
    <View style={styles.row}>
      <Text style={[text.rowTitle, { paddingLeft: inset }]} numberOfLines={1}>{title}</Text>
      <ScrollView
        horizontal
        showsHorizontalScrollIndicator={false}
        style={styles.track}
        // Le premier portrait s'aligne sur le titre ; son nom, centré dessous, déborde à gauche.
        contentContainerStyle={[styles.content, { paddingLeft: inset - (CELL - SIZE) / 2, paddingRight: TV_STAGE.safe.x }]}
      >
        {people.map((person, index) => (
          // Android TV : clés par place, une frappe redessine les portraits au lieu de les remonter (`recycleResultCards`).
          <Person key={RENDER.recycleResultCards ? index : person.id} person={person} index={index} row={row} onOpen={onOpen} onItemFocusChange={onItemFocusChange} />
        ))}
      </ScrollView>
    </View>
  );
});

const styles = StyleSheet.create({
  row: { marginBottom: TV_STAGE.row.spacing - 24 },
  track: { overflow: "visible", marginTop: TV_STAGE.row.titleGap - 8 },
  content: { gap: 0, paddingTop: 18, paddingBottom: 24 },
  name: { ...fonts.text[650], fontSize: 25, marginTop: 24, textAlign: "center", alignSelf: "stretch" },
  detail: { ...fonts.text[500], fontSize: 23, marginTop: 2, textAlign: "center", alignSelf: "stretch" },
});
