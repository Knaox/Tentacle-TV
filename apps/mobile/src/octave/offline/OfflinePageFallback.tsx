/**
 * Octave (mobile) — une page du serveur HORS LIGNE et sans donnée (`offlinePageRule.ts`) :
 * la collection gardée sur cet appareil quand elle existe (la vue « Sur cet
 * appareil » ouverte sur elle, à la place), sinon « Pas disponible hors ligne »
 * et le chemin vers ce qui l'est. Jamais une page vide, jamais « Réessayer ».
 */

import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/kit";
import { PageHead } from "@/kit/shell";
import { useOctavePageScroll } from "../layout/useOctavePageScroll";
import { useOctaveNav } from "../pages/env/nav";
import { MusicPage, MusicScroll } from "../pages/ui/MusicPage";
import { EmptyState } from "../pages/ui/ViewStates";
import { useOfflineSurface } from "./musicOfflineContext";
import { OctaveDeviceScreen } from "./OctaveDeviceScreen";

export const OfflinePageFallback = memo(function OfflinePageFallback({ keptKey }: { keptKey: string | null }) {
  if (keptKey) return <OctaveDeviceScreen params={{ c: keptKey }} />;
  return <OfflineMissing />;
});

function OfflineMissing() {
  const page = useOctavePageScroll();
  return (
    <MusicPage>
      <MusicScroll page={page}><OfflineMissingState /></MusicScroll>
      <PageHead title="" scrollY={page.scrollY} />
    </MusicPage>
  );
}

/** « Pas disponible hors ligne », seul : l'état vide d'une liste (bibliothèque, playlists) sans donnée gardée. */
export function OfflineMissingState() {
  const { t } = useTranslation("musicOffline");
  const nav = useOctaveNav();
  const surface = useOfflineSurface();
  return (
    <EmptyState
      icon="wifi_slash-regular" title={t("page.missingTitle")} hint={t("page.missingHint")}
      action={surface.visible ? <Button kind="action" icon="device_mobile-regular" onPress={nav.device}>{t("page.openDevice")}</Button> : undefined}
    />
  );
}
