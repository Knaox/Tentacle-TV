import { memo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreGesture } from "@tentacle-tv/api-client";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { Button, Panel, Txt } from "@/kit";
import { toast } from "@/kit/shell";
import { useIsAdmin } from "@/hooks/useIsAdmin";

/** Un titre que Jellyfin n'a pas trouvé : le dire, sans rien bloquer. Un administrateur peut relancer l'analyse d'ici. */
export const MissingHint = memo(function MissingHint({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation(["metadataHint", "titleMobile"]);
  const admin = useIsAdmin();
  const known = useCoreFeature("library.rescan");
  const rescan = useCoreGesture({
    ask: () => ({ domain: "library", type: "titleRescan", itemId: view.id, seriesId: view.seriesId }) as const,
    // La fiche se relit d'elle-même ensuite : le moteur suit ce titre.
    done: () => toast({ text: t("rescanStarted"), icon: "check-bold", duration: 4000 }),
    refused: () => toast({ text: t("rescanError_failed"), icon: "warning_circle-bold" }),
  });
  if (!view.lacksMetadata) return null;
  return (
    <Panel loose style={st.panel}>
      <Txt kind="strong">{t("title")}</Txt>
      <Txt kind="note" tone="ink2">{t("body")}</Txt>
      {admin && known ? (
        <>
          <Button icon="arrows_clockwise-regular" busy={rescan.pending} onPress={() => void rescan.run(null)} style={st.button}>{rescan.pending ? t("rescanning") : t("rescan")}</Button>
          <Txt kind="note" tone="ink3">{t("adminTip")}</Txt>
        </>
      ) : null}
    </Panel>
  );
});

const st = StyleSheet.create({
  panel: { marginTop: 24, gap: 6 },
  button: { alignSelf: "flex-start", marginTop: 10, marginBottom: 6 },
});
