/** Octave mobile — une playlist partagée entre comptes : les visages de ceux qui l'ont. À soi seul : rien. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { usePlaylistSharingRules } from "@tentacle-tv/api-client";
import type { MusicPlaylist, MusicPlaylistPerson } from "@tentacle-tv/shared/music";
import { Txt, useSkin } from "@/kit";
import { PersonFace } from "./PersonFace";

export const PeopleStack = memo(function PeopleStack({ people, size = 24, max = 3 }: { people: readonly MusicPlaylistPerson[]; size?: number; max?: number }) {
  const { styles } = useSkin();
  const more = people.length - max;
  const ring = { padding: 2, borderRadius: size / 2 + 2 };
  const over = -Math.round(size / 3);
  return (
    <View style={st.stack} importantForAccessibility="no-hide-descendants" accessibilityElementsHidden>
      {people.slice(0, max).map((person, i) => (
        <Animated.View key={person.userId} style={[ring, { marginLeft: i === 0 ? -2 : over, zIndex: max - i }, styles.fill.bg]}><PersonFace person={person} size={size} /></Animated.View>
      ))}
      {more > 0 ? <Txt kind="tag" tone="ink3" style={st.more}>+{more}</Txt> : null}
    </View>
  );
});

export const SharedMark = memo(function SharedMark({ playlist }: { playlist: MusicPlaylist }) {
  const { t } = useTranslation("musicPlaylistMembers");
  const { sharing, isShared, people } = usePlaylistSharingRules(playlist);
  if (!isShared || !sharing) return null;
  const label = sharing.role === "member" ? t("sharedBy", { name: sharing.owner.name }) : t("sharedWith", { names: people.map((person) => person.name).join(", ") });
  return <View accessible accessibilityRole="image" accessibilityLabel={label}><PeopleStack people={people} size={22} /></View>;
});

const st = StyleSheet.create({ stack: { flexDirection: "row", alignItems: "center" }, more: { marginLeft: 4 } });
