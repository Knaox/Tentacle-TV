/** Octave mobile — chercher sans réseau : dans la musique gardée sur cet appareil. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Section } from "@/kit";
import { useKeptSearch } from "../../offline/useOfflineMusic";
import { TrackList } from "../ui/TrackList";
import { EmptyState } from "../ui/ViewStates";

export const OfflineSearchResults = memo(function OfflineSearchResults({ query }: { query: string }) {
  const { t } = useTranslation("music");
  const { tracks, pending } = useKeptSearch(query);
  if (pending) return null;
  if (tracks.length === 0) return <EmptyState icon="cloud_slash-regular" title={t("search.nothingFound", { query })} />;
  return <Section title={t("search.tracks")}><TrackList tracks={tracks} contextId={`search:${query}`} /></Section>;
});
