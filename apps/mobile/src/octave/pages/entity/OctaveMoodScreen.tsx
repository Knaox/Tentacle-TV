/** Octave mobile — une AMBIANCE : sa playlist, ce que la bibliothèque en a, et d'autres playlists du même ton. */
import { useTranslation } from "react-i18next";
import { moodContextId, useMusicMoodMix } from "@tentacle-tv/api-client";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { ExternalPlaylistCard } from "../ui/Cards";
import { Shelf } from "../ui/Shelf";
import { TrackCollectionPage } from "./TrackCollectionPage";

export function OctaveMoodScreen({ id }: { id: string }) {
  const { t, i18n } = useTranslation("music");
  const mix = useMusicMoodMix(useOctavePagesProvider(), id, i18n.language);
  const { data } = mix;
  return (
    <TrackCollectionPage
      info={data ? { title: data.mood.name, artworkUrl: data.artworkUrl ?? data.mood.artworkUrl, extraMeta: (owned) => (owned > 0 ? t("moods.inLibrary", { count: owned }) : null) } : null}
      tracks={data?.tracks} contextId={moodContextId(id)} pending={mix.isPending} failed={mix.isError} onRetry={() => void mix.refetch()}
      // Comme le bureau : l'extension momentanément indisponible (503) ne se dit pas « introuvable ».
      notFound={t((mix.error as { status?: number } | null)?.status === 503 ? "moods.unavailable" : "moods.notFound")}
      footer={data?.playlists?.length ? <Shelf title={t("moods.morePlaylists")} items={data.playlists} keyOf={(p) => p.key} render={(p, w) => <ExternalPlaylistCard playlist={p} width={w} />} /> : null}
    />
  );
}
