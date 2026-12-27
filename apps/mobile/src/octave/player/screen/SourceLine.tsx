/**
 * « Lu depuis Route de nuit » : d'où joue la file. Un appui y retourne. Le moteur sait la page et souvent le nom ; une
 * playlist se nomme par la liste des playlists, déjà en mémoire. Rien où aller : la ligne le dit, sans bouton.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { externalEntityKey, useMusicPlaylists } from "@tentacle-tv/api-client";
import type { ExternalMusicPlaylist } from "@tentacle-tv/shared/music";
import type { OctavePlayingFrom } from "@tentacle-tv/core/generated/octave/OctavePlayingFrom";
import { Press, Txt } from "@/kit";
import { goToMusicPage } from "../goToMusicPage";
import { useMusic } from "../useMusic";

function useName(from: OctavePlayingFrom | null): string | null {
  const { t } = useTranslation("music");
  const cached = useQueryClient();
  const playlists = useMusicPlaylists({ enabled: from?.kind === "playlist" });
  if (!from) return null;
  if (from.name) return from.name;
  if (from.kind === "liked") return t("nowPlayingSource.likedName");
  if (from.kind === "playlist") return playlists.data?.find((list) => list.jellyfinId === from.id)?.name ?? null;
  if (from.kind === "externalPlaylist" && from.id) return cached.getQueryData<ExternalMusicPlaylist>(externalEntityKey("playlist", from.id))?.title ?? null;
  return null;
}

export const SourceLine = memo(function SourceLine() {
  const { t } = useTranslation("music");
  const from = useMusic((view) => view.from);
  const name = useName(from);
  const text = !from ? t("track.nowPlaying") : name ? t("listening.from", { name }) : t(from.kickerKey);
  const line = <Txt kind="note" tone="ink2" lines={1} center>{text}</Txt>;
  if (!from) return <View style={st.line}>{line}</View>;
  return <Press label={text} hint={t("nowPlayingSource.openHint")} onPress={() => goToMusicPage(from.path)} style={st.line}>{line}</Press>;
});

const st = StyleSheet.create({ line: { flex: 1, minHeight: 44, justifyContent: "center", paddingHorizontal: 8 } });
