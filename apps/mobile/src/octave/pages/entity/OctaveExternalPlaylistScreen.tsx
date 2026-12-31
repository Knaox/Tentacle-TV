/** Octave mobile — la playlist d'une extension de musique : lue, aimée, gardée ; jamais modifiée d'ici. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { ToggleButton } from "@/kit";
import { useFavoriteGesture } from "../../collections/useFavoriteGesture";
import { KeepCollectionButton } from "../../offline/KeepCollectionButton";
import { externalSubject } from "../ui/Cards";
import { useEntityPage } from "./entityPage";
import { TrackCollectionPage } from "./TrackCollectionPage";

export function OctaveExternalPlaylistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const query = useEntityPage("playlist", id);
  const data = query.view?.item;
  const like = useFavoriteGesture(useMemo(() => (data ? externalSubject(data) : null), [data]));
  return (
    <TrackCollectionPage
      query={query} extraMeta={data?.owner} notFound={t("playlist.notFound")} keptKeys={[`playlist:${id}`]}
      buttons={(tracks) => (data ? (
        <>
          <KeepCollectionButton kind="playlist" collectionKey={id} title={data.title} subtitle={data.owner ?? null} tracks={tracks} />
          {like ? <ToggleButton icon="heart" on={like.on} label={like.label} onChange={like.toggle} /> : null}
        </>
      ) : null)}
    />
  );
}
