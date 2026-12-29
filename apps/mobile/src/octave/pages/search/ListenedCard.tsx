/** Octave mobile — ce qu'on a écouté depuis une recherche : l'album, ses titres lancés, d'un appui. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Panel, Txt } from "@/kit";
import { useOctaveNav } from "../env/nav";
import { usePagesPlayer } from "../env/pagesPlayer";
import { playTrack } from "../env/playFrom";
import { Artwork } from "../ui/Artwork";
import { artOf } from "../ui/rowArt";
import type { SearchHomePage } from "./SearchHome";
import { SearchLine } from "./SearchLine";

export const ListenedCard = memo(function ListenedCard({ card: { album, query, tracks } }: { card: SearchHomePage["cards"][number] }) {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  const player = usePagesPlayer();
  const target = album?.target;
  return (
    <Panel loose style={PANEL}>
      <Txt kind="caption" tone="ink3" lines={1}>{t("search.listenedFrom", { query })}</Txt>
      {album ? <SearchLine art={<Artwork url={album.artworkUrl} art={artOf(album)} size={46} />} title={album.title} note={album.artists} label={t("search.openAlbum", { title: album.title })} onPress={target ? () => nav.albumTarget(target) : undefined} /> : null}
      {tracks.map((track, i) => (
        <SearchLine
          key={track.key} icon={album ? "play-regular" : undefined} art={album ? undefined : <Artwork url={track.artworkUrl} art={artOf(track)} size={46} />} title={track.title} note={track.artists.map((artist) => artist.name).join(", ")}
          label={t("track.play", { title: track.title })} onPress={() => playTrack(player, tracks, i, `search:${query}`)}
        />
      ))}
    </Panel>
  );
});

const PANEL = { paddingVertical: 14, paddingHorizontal: 16 } as const;
