/**
 * Octave mobile — ce qu'on a cherché, et les titres lancés depuis des résultats : les relancer d'un appui, en oublier un, ou tout (demandé
 * avant). L'historique est celui du compte quand le serveur le garde.
 */
import { memo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { OctaveSearchHistory } from "@tentacle-tv/api-client";
import { recentTracksOf } from "@tentacle-tv/shared/octave";
import { Section } from "@/kit";
import { Sheet } from "@/kit/shell";
import { ConfirmBody } from "../../playlists/sheets/ConfirmSheet";
import { usePagesPlayer } from "../env/pagesPlayer";
import { playFrom } from "../env/playFrom";
import { Artwork } from "../ui/Artwork";
import { SearchLine } from "./SearchLine";

interface Props {
  recents: readonly string[];
  history: OctaveSearchHistory;
  onSearch: (text: string) => void;
}

export const RecentSearchHistory = memo(function RecentSearchHistory({ recents, history, onSearch }: Props) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const [asking, setAsking] = useState(false);
  const tracks = recentTracksOf(history.history);
  const all = { more: t("searchHistory.clearAll"), onMore: () => setAsking(true) };
  return (
    <>
      {recents.length > 0 ? (
        <Section title={t("search.recentTitle")} {...all}>
          {recents.map((query) => (
            <SearchLine key={query} icon="clock_counter_clockwise-regular" title={query} onPress={() => onSearch(query)} side={{ icon: "x-bold", label: t("search.forget", { query }), onPress: () => history.forgetQuery(query) }} />
          ))}
        </Section>
      ) : null}
      {tracks.length > 0 ? (
        <Section title={t("searchHistory.tracksTitle")} {...(recents.length === 0 ? all : null)}>
          {tracks.map(({ track }) => (
            <SearchLine
              key={track.key} art={<Artwork url={track.artworkUrl} size={46} />} title={track.title} note={track.artists.map((artist) => artist.name).join(", ")}
              label={t("track.play", { title: track.title })} onPress={() => playFrom(player, [track], 0, null)}
              side={{ icon: "x-bold", label: t("searchHistory.forgetTrack", { title: track.title }), onPress: () => history.forgetTrack(track.key) }}
            />
          ))}
        </Section>
      ) : null}
      <Sheet visible={asking} onClose={() => setAsking(false)}>
        <ConfirmBody
          icon="trash-regular" title={t("searchHistory.clearTitle")} text={t(history.scope === "account" ? "searchHistory.clearMessage" : "searchHistory.clearMessageDevice")} confirm={t("searchHistory.clearAll")}
          onCancel={() => setAsking(false)} onConfirm={() => { setAsking(false); history.clearAll(); }}
        />
      </Sheet>
    </>
  );
});
