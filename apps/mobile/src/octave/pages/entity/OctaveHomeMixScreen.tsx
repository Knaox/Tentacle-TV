/** Octave mobile — un MIX du jour, consultable comme un album : ses titres, ses artistes ; il change demain. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useMusicHome } from "@tentacle-tv/api-client";
import { findHomeMix, mixContextId, mixMosaic, mixSubtitle, mixTitle } from "@tentacle-tv/shared/octave";
import { PlaylistArtwork } from "../ui/PlaylistArtwork";
import { HEAD_RADIUS } from "./CollectionHead";
import { TrackCollectionPage, type CollectionInfo } from "./TrackCollectionPage";

export function OctaveHomeMixScreen({ id }: { id: string }) {
  const { t, i18n } = useTranslation("music");
  const home = useMusicHome();
  const mix = findHomeMix(home.data, id);
  const info = useMemo<CollectionInfo | null>(() => {
    if (!mix) return null;
    const name = mixTitle(mix);
    const urls = mixMosaic(mix.tracks);
    return {
      title: name.key === "octaveHome.mixArtist" ? t(name.key, { artist: name.artist }) : t(name.key),
      artworkUrl: urls[0] ?? null,
      renderArt: (size) => <PlaylistArtwork urls={urls} size={size} radius={HEAD_RADIUS} />,
      extraMeta: () => [mixSubtitle(mix, i18n.language), t("octaveHome.mixFresh")].filter(Boolean).join(" · "),
    };
  }, [mix, t, i18n.language]);
  return (
    <TrackCollectionPage
      info={info} tracks={mix?.tracks} contextId={mix ? mixContextId(mix) : `home:mix:${id}`} pending={!mix && home.isPending && home.fetchStatus !== "idle"}
      failed={!mix && !home.isPending} notFound={t("octaveHome.mixNotFound")} onRetry={() => void home.refetch()}
    />
  );
}
