/**
 * « Lu depuis Route de nuit » : d'où joue la file. Un appui y retourne. Le moteur sait la page et son nom ; une playlist
 * d'extension garde le sien dans sa page, déjà lue. Rien où aller : la ligne le dit, sans bouton.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { coreKey } from "@tentacle-tv/api-client";
import type { OctaveEntityView } from "@tentacle-tv/core/generated/octave/OctaveEntityView";
import type { OctavePlayingFrom } from "@tentacle-tv/core/generated/octave/OctavePlayingFrom";
import { Press, Txt } from "@/kit";
import { entityIntent } from "../../pages/entity/entityPage";
import { goToMusicPage } from "../goToMusicPage";
import { useMusic } from "../useMusic";

function useName(from: OctavePlayingFrom | null): string | null {
  const { t, i18n } = useTranslation("music");
  const cached = useQueryClient();
  if (!from) return null;
  if (from.name) return from.name;
  if (from.kind === "liked") return t("nowPlayingSource.likedName");
  if (from.kind === "externalPlaylist" && from.id) return cached.getQueryData<OctaveEntityView | null>(coreKey(entityIntent("playlist", from.id, i18n.language)))?.title || null;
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
