/** Octave mobile — la playlist d'une extension de musique : lue, aimée, gardée ; jamais modifiée d'ici. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useMusicExternalPlaylist } from "@tentacle-tv/api-client";
import { ToggleButton } from "@/kit";
import { useFavoriteGesture } from "../../collections/useFavoriteGesture";
import { KeepCollectionButton } from "../../offline/KeepCollectionButton";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { externalSubject } from "../ui/Cards";
import { TrackCollectionPage } from "./TrackCollectionPage";

export function OctaveExternalPlaylistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const playlist = useMusicExternalPlaylist(useOctavePagesProvider(), id);
  const { data } = playlist;
  const like = useFavoriteGesture(useMemo(() => (data ? externalSubject(data) : null), [data]));
  return (
    <TrackCollectionPage
      info={data ? { title: data.title, artworkUrl: data.artworkUrl, extraMeta: () => data.owner } : null} tracks={data?.tracks} contextId={`playlist:${id}`}
      pending={playlist.isPending} failed={playlist.isError} notFound={t("playlist.notFound")} keptKeys={[`playlist:${id}`]} onRetry={() => void playlist.refetch()}
      buttons={(tracks) => (data ? (
        <>
          <KeepCollectionButton kind="playlist" collectionKey={id} title={data.title} subtitle={data.owner ?? null} tracks={tracks} />
          {like ? <ToggleButton icon="heart" on={like.on} label={like.label} onChange={like.toggle} /> : null}
        </>
      ) : null)}
    />
  );
}
