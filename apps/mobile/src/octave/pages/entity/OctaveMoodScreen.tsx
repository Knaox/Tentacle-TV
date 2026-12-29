/** Octave mobile — une AMBIANCE : sa playlist, ce que la bibliothèque en a, et d'autres playlists du même ton. */
import { useTranslation } from "react-i18next";
import { ExternalPlaylistCard } from "../ui/Cards";
import { Shelf } from "../ui/Shelf";
import { useEntityPage } from "./entityPage";
import { TrackCollectionPage } from "./TrackCollectionPage";

export function OctaveMoodScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const query = useEntityPage("mood", id);
  const { view } = query;
  const playlists = view?.item.playlists;
  return (
    <TrackCollectionPage
      query={query} extraMeta={view && view.owned > 0 ? t("moods.inLibrary", { count: view.owned }) : null}
      // Comme le bureau : l'extension momentanément indisponible ne se dit pas « introuvable ».
      notFound={t(query.code === "server_unavailable" ? "moods.unavailable" : "moods.notFound")}
      footer={playlists?.length ? <Shelf title={t("moods.morePlaylists")} items={playlists} keyOf={(p) => p.key} render={(p, w) => <ExternalPlaylistCard playlist={p} width={w} />} /> : null}
    />
  );
}
