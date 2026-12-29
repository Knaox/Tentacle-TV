/** Octave mobile — un MIX du jour, consultable comme un album : ses titres, ses artistes ; il change demain. */
import { useTranslation } from "react-i18next";
import { PlaylistArtwork } from "../ui/PlaylistArtwork";
import { HEAD_RADIUS } from "./CollectionHead";
import { useEntityPage } from "./entityPage";
import { TrackCollectionPage } from "./TrackCollectionPage";

export function OctaveHomeMixScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const query = useEntityPage("homeMix", id);
  const mix = query.view?.mix;
  return (
    <TrackCollectionPage
      query={query} notFound={t("octaveHome.mixNotFound")} title={mix ? (mix.artist ? t("octaveHome.mixArtist", { artist: mix.artist }) : t("octaveHome.mixFavorites")) : undefined}
      art={mix ? (size) => <PlaylistArtwork urls={mix.covers.map(({ url }) => url)} arts={mix.covers.map(({ art }) => art)} size={size} radius={HEAD_RADIUS} /> : undefined}
      extraMeta={mix ? [mix.subtitle, t("octaveHome.mixFresh")].filter(Boolean).join(" · ") : null}
    />
  );
}
