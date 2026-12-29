/**
 * Octave mobile — partager une playlist par un LIEN : le créer, l'envoyer par la feuille du système, le révoquer. Un lien qui ne se
 * joint que du réseau de la maison le dit.
 */
import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { MusicPlaylist, MusicPlaylistShareState } from "@tentacle-tv/shared/music";
import { Button, Panel, Spinner, Txt } from "@/kit";
import { SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { octaveAsk } from "../../gestures/octaveAsk";
import { SheetHead } from "../../pages/ui/SheetHead";
import { shareLink } from "../../share/shareLink";

export function ShareBody({ playlist }: { playlist: MusicPlaylist }) {
  const { t } = useTranslation("musicShare");
  const id = playlist.jellyfinId;
  const asked = useCoreQuery({ domain: "octave", type: "music", call: "playlistShare", id, op: "get" });
  // La réponse d'un geste est le nouvel état du lien : montrée avant la relecture.
  const [said, setSaid] = useState<MusicPlaylistShareState | null>(null);
  const [busy, setBusy] = useState<"create" | "revoke" | null>(null);
  const [failed, setFailed] = useState(false);
  const link = (said ?? (asked.data as MusicPlaylistShareState | undefined))?.share ?? null;

  const run = async (op: "create" | "revoke") => {
    setBusy(op);
    setFailed(false);
    const next = (await octaveAsk({ type: "music", call: "playlistShare", id, op })) as MusicPlaylistShareState | null;
    setBusy(null);
    setFailed(next === null);
    if (next) setSaid(next);
    return next?.share ?? null;
  };
  const create = async () => {
    const made = await run("create");
    if (!made) return;
    haptic("success");
    void shareLink(made.url, playlist.name);
  };
  return (
    <SheetScroll>
      <SheetHead title={t("title", { name: playlist.name })} />
      <Txt tone="ink2">{t("intro")}</Txt>
      <View style={st.body}>
        {asked.status === "loading" ? <Spinner /> : link ? (
          <>
            <Panel loose><Txt kind="meta" selectable lines={3}>{link.url}</Txt></Panel>
            {link.reach === "local" ? <Txt kind="note" tone="warn">{t("localOnly")}</Txt> : null}
            <Button kind="action" size="big" wide icon="paper_plane_tilt-regular" onPress={() => void shareLink(link.url, playlist.name)}>{t("shareSheet")}</Button>
            <Button wide icon="link_break-regular" busy={busy === "revoke"} onPress={() => { haptic("commit"); void run("revoke"); }}>{busy === "revoke" ? t("revoking") : t("revoke")}</Button>
            <Txt kind="note" tone="ink3" center>{t("revokeHint")}</Txt>
          </>
        ) : <Button kind="action" size="big" wide icon="link-regular" busy={busy === "create"} onPress={() => void create()}>{busy === "create" ? t("creating") : t("create")}</Button>}
        {failed ? <Txt kind="note" tone="bad" accessibilityLiveRegion="polite">{t("failed")}</Txt> : null}
      </View>
    </SheetScroll>
  );
}

const st = StyleSheet.create({ body: { marginTop: 18, gap: 12 } });
