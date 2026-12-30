import { memo } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFrame } from "../../cards/CardFrame";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { RENDER } from "../../render/renderProfile";
import { RowHeader } from "../../rows/RowHeader";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { PersonPortrait } from "./PersonPortrait";
import type { SearchPersonModel } from "./searchViewModel";

/**
 * La rangée « Personnes » : des portraits ronds, le nom dessous et ce que la
 * personne représente ici (« Interprétation — 4 titres »). Au focus, le cadre
 * blanc de toutes les images (`CardFrame`), et le nom passe au premier plan ;
 * un pas du focus ne redessine que les deux portraits qu'il quitte et atteint.
 * Clés : `people:0`…
 */

const SIZE = TV_STAGE.card.person.size;
/** Plus large que le portrait : le nom et « Interprétation — 4 titres » y tiennent. */
const CELL = SIZE + 110;

/** Une personne : le portrait suit le pouce, le nom reste droit (`CardShell`). */
const Person = memo(function Person({
  person,
  index,
  onOpen,
}: {
  person: SearchPersonModel;
  index: number;
  onOpen?: (person: SearchPersonModel) => void;
}) {
  const { ink, ink2, ink3 } = useSkin();
  const focusKey = `people:${index}`;
  const { focused, onTargetFocusChange } = useCardFocused(focusKey);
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
        <CardFrame width={SIZE} height={SIZE} radius={SIZE / 2} focused={focused}>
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
  if (people.length === 0) return null;
  return (
    <View style={styles.row}>
      <RowHeader title={title} inset={inset} />
      <ScrollView
        horizontal
        showsHorizontalScrollIndicator={false}
        style={styles.track}
        // Le premier portrait s'aligne sur le titre ; son nom, centré dessous, déborde à gauche.
        contentContainerStyle={[styles.content, { paddingLeft: inset - (CELL - SIZE) / 2, paddingRight: TV_STAGE.safe.x }]}
      >
        {people.map((person, index) => (
          // Android TV : clés par place, une frappe redessine les portraits au lieu de les remonter (`recycleResultCards`).
          <Person key={RENDER.recycleResultCards ? index : person.id} person={person} index={index} onOpen={onOpen} />
        ))}
      </ScrollView>
    </View>
  );
});

const styles = StyleSheet.create({
  row: { marginBottom: TV_STAGE.row.spacing - 24 },
  track: { overflow: "visible" },
  content: { paddingBottom: 24 },
  // Sous le cadre du focus, qui déborde de l'image.
  name: { ...fonts.text[650], fontSize: 25, marginTop: 32, textAlign: "center", alignSelf: "stretch" },
  detail: { ...fonts.text[500], fontSize: 23, marginTop: 2, textAlign: "center", alignSelf: "stretch" },
});
