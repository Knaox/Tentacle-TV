/**
 * Octave mobile — partager une playlist par un LIEN : le créer, l'envoyer par la feuille du système, le révoquer. Un lien qui ne se
 * joint que du réseau de la maison le dit.
 */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useMusicPlaylistShare } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { Button, Panel, Spinner, Txt } from "@/kit";
import { SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { SheetHead } from "../../pages/ui/SheetHead";
import { shareLink } from "../../share/shareLink";

export function ShareBody({ playlist }: { playlist: MusicPlaylist }) {
  const { t } = useTranslation("musicShare");
  const share = useMusicPlaylistShare(playlist.jellyfinId);
  const { share: link, busy } = share;
  const create = async () => {
    const made = await share.create();
    if (!made) return;
    haptic("success");
    void shareLink(made.url, playlist.name);
  };
  return (
    <SheetScroll>
      <SheetHead title={t("title", { name: playlist.name })} />
      <Txt tone="ink2">{t("intro")}</Txt>
      <View style={st.body}>
        {share.loading ? <Spinner /> : link ? (
          <>
            <Panel loose><Txt kind="meta" selectable lines={3}>{link.url}</Txt></Panel>
            {link.reach === "local" ? <Txt kind="note" tone="warn">{t("localOnly")}</Txt> : null}
            <Button kind="action" size="big" wide icon="paper_plane_tilt-regular" onPress={() => void shareLink(link.url, playlist.name)}>{t("shareSheet")}</Button>
            <Button wide icon="link_break-regular" busy={busy === "revoke"} onPress={() => { haptic("commit"); void share.revoke(); }}>{busy === "revoke" ? t("revoking") : t("revoke")}</Button>
            <Txt kind="note" tone="ink3" center>{t("revokeHint")}</Txt>
          </>
        ) : <Button kind="action" size="big" wide icon="link-regular" busy={busy === "create"} onPress={() => void create()}>{busy === "create" ? t("creating") : t("create")}</Button>}
        {share.failed ? <Txt kind="note" tone="bad" accessibilityLiveRegion="polite">{t("failed")}</Txt> : null}
      </View>
    </SheetScroll>
  );
}

const st = StyleSheet.create({ body: { marginTop: 18, gap: 12 } });
