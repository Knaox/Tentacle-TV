/**
 * Octave mobile — l'HÔTE des pages, monté une fois par la coquille : les feuilles (un titre ; un album, un artiste ou une playlist ;
 * ce qui ne se lit pas ; choisir une playlist ; un doublon), les avis, et l'enregistreur du « déjà écouté » (chaque titre dont le
 * premier son est sorti, la règle du bureau) et des titres lancés depuis des résultats.
 */
import { useEffect } from "react";
import { usePathname } from "expo-router";
import { useTranslation } from "react-i18next";
import { useSearchPickRecorder } from "@tentacle-tv/api-client";
import { recordSearchListensTo } from "@tentacle-tv/shared/octave";
import { CollectionActionSheet } from "../../collections/CollectionActionSheet";
import { closeCollectionSheet } from "../../collections/collectionSheetStore";
import { onUnavailableTrack } from "../../gestures/unavailable";
import { listenedPlayer } from "../env/listenedPlayer";
import { showNotice } from "../env/notices";
import { useDeviceStore } from "../env/pagesEnv";
import { DuplicateSheets } from "./DuplicateSheets";
import { NoticeHost } from "./NoticeHost";
import { PlaylistChooserSheet } from "./PlaylistChooserSheet";
import { TrackActionSheet } from "./TrackActionSheet";
import { closeTrackSheet } from "./trackSheetStore";
import { UnavailableAlbumSheet } from "./UnavailableAlbumSheet";
import { UnplayableTrackSheet } from "./UnplayableTrackSheet";

function SearchListenRecorder() {
  const store = useDeviceStore();
  useEffect(() => recordSearchListensTo(listenedPlayer, store), [store]);
  useSearchPickRecorder(listenedPlayer, store);
  return null;
}

/** Un titre illisible touché SANS le titre en main : l'avis court. Avec lui, sa feuille dit pourquoi. */
function UnavailableTrackNotice() {
  const { t } = useTranslation("music");
  useEffect(() => onUnavailableTrack((track) => (track ? undefined : showNotice("info", t("track.unavailableNotice")))), [t]);
  return null;
}

/** La page change dessous (une notification, un lien) : ses gestes s'en vont avec elle. */
function ActionsLeaveWithPage() {
  const pathname = usePathname();
  useEffect(() => () => { closeTrackSheet(); closeCollectionSheet(); }, [pathname]);
  return null;
}

export function OctavePagesHost() {
  return (
    <>
      <TrackActionSheet />
      <CollectionActionSheet />
      <UnavailableAlbumSheet />
      <PlaylistChooserSheet />
      <DuplicateSheets />
      <UnplayableTrackSheet />
      <NoticeHost />
      <SearchListenRecorder />
      <UnavailableTrackNotice />
      <ActionsLeaveWithPage />
    </>
  );
}
