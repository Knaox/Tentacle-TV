/** Octave mobile — nommer une playlist : une neuve, qui s'ouvre aussitôt, ou une qu'on renomme. */
import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCreateMusicPlaylist } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { Button, Field } from "@/kit";
import { SheetBody } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../../pages/env/notices";
import { SheetHead } from "../../pages/ui/SheetHead";
import { closePlaylistSheet } from "./playlistSheetStore";
import { useMobilePlaylistManage } from "./useMobilePlaylistManage";

const NAME_MAX = 200;

export function NameBody({ playlist }: { playlist?: MusicPlaylist }) {
  const { t } = useTranslation("musicLists");
  const { t: tm } = useTranslation("music");
  const router = useRouter();
  const manage = useMobilePlaylistManage();
  const { mutateAsync: create } = useCreateMusicPlaylist();
  const [name, setName] = useState(playlist?.name ?? "");
  const [busy, setBusy] = useState(false);
  const wanted = name.trim();
  const ready = wanted.length > 0 && wanted !== playlist?.name;
  const submit = async () => {
    if (!ready || busy) return;
    setBusy(true);
    try {
      if (playlist) {
        if (await manage.saveDetails(playlist, { name: wanted })) closePlaylistSheet();
        return;
      }
      const created = await create({ name: wanted });
      haptic("success");
      closePlaylistSheet();
      router.push(octavePaths.playlist(created.jellyfinId) as never);
    } catch {
      showNotice("error", tm("refusal.failed"), { title: tm("refusal.title") });
    } finally {
      setBusy(false);
    }
  };
  return (
    <SheetBody>
      <SheetHead title={playlist ? t("renameTitle") : t("newTitle")} note={playlist ? undefined : t("newHint")} />
      <Field autoFocus label={tm("playlistManage.nameLabel")} value={name} onChange={setName} onSubmitEditing={() => void submit()} maxLength={NAME_MAX} returnKeyType="done" placeholder={tm("playlist.namePlaceholder")} />
      <View style={st.go}><Button kind="action" size="big" wide disabled={!ready} busy={busy} onPress={() => void submit()}>{playlist ? tm("playlistManage.save") : tm("playlist.create")}</Button></View>
    </SheetBody>
  );
}

const st = StyleSheet.create({ go: { marginTop: 18 } });
