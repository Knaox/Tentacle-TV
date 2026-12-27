/** Octave mobile — sous le nom d'une playlist partagée : qui l'a, et ce qu'on y peut. Toucher ouvre ses personnes. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { usePlaylistSharingRules } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { Press, Txt } from "@/kit";
import { openPlaylistSheet } from "../sheets/playlistSheetStore";
import { PeopleStack } from "./SharedMark";

export function SharedLine({ playlist }: { playlist: MusicPlaylist }) {
  const { t } = useTranslation("musicPlaylistMembers");
  const { sharing, isShared, people } = usePlaylistSharingRules(playlist);
  if (!isShared || !sharing) return null;
  const text = sharing.role === "member"
    ? `${t("sharedBy", { name: sharing.owner.name })} · ${t(`yourRight.${sharing.right === "owner" ? "remove" : sharing.right}`)}`
    : t("sharedWith", { names: people.map((one) => one.name).join(", ") });
  return (
    <Press label={text} onPress={() => openPlaylistSheet({ kind: "members", playlist })} hitSlop={8}>
      <View style={st.line}>
        <PeopleStack people={people} size={24} max={4} />
        <Txt kind="note" tone="ink2" lines={1} style={st.text}>{text}</Txt>
      </View>
    </Press>
  );
}

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 10, minHeight: 32 },
  text: { flexShrink: 1 },
});
