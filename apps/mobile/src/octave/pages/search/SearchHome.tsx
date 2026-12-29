/** Octave mobile — la recherche avant d'avoir cherché (`octave.searchHome`) : les ambiances, ce qu'on a cherché, vu et écouté. */
import { memo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { OctaveListenedCard } from "@tentacle-tv/core/generated/octave/OctaveListenedCard";
import type { OctaveSearchHomeView } from "@tentacle-tv/core/generated/octave/OctaveSearchHomeView";
import type { MusicAlbum, MusicArtist, MusicTrack } from "@tentacle-tv/shared/music";
import { EmptyLine, Grid, Section, useKitSize } from "@/kit";
import { MoodsGrid } from "../home/MoodsGrid";
import { AlbumCard, ArtistCard } from "../ui/Cards";
import { Shelf, albumSelf } from "../ui/Shelf";
import { ListenedCard } from "./ListenedCard";
import { RecentSearchHistory } from "./RecentSearchHistory";
import type { SearchHistoryGestures } from "./searchHistory";

/** La vue du moteur, ses rangées dans la forme du contrat de musique. */
export interface SearchHomePage extends Omit<OctaveSearchHomeView, "tracks" | "albums" | "artists" | "cards"> {
  tracks: MusicTrack[];
  albums: MusicAlbum[];
  artists: MusicArtist[];
  cards: (Omit<OctaveListenedCard, "tracks"> & { tracks: MusicTrack[] })[];
}

/** Une ouverture, un nombre : ce qu'elle montre ne bouge pas sous les yeux. */
let arrivals = 0;
/** La page de la dernière ouverture : elle tient la place le temps que celle-ci réponde. */
let before: SearchHomePage | null = null;

export function useSearchHome(): SearchHomePage | null {
  const [arrival] = useState(() => ++arrivals);
  const page = useCoreQuery({ domain: "octave", type: "searchHome", arrival }).data as SearchHomePage | undefined;
  const first = useRef(before);
  if (page) before = page;
  return page ?? first.current;
}

interface SearchHomeProps {
  history: SearchHistoryGestures;
  onSearch: (text: string) => void;
}

export const SearchHome = memo(function SearchHome({ history, onSearch }: SearchHomeProps) {
  const { t } = useTranslation("music");
  const { pad } = useKitSize();
  const page = useSearchHome();
  return (
    <>
      {page?.empty ? <EmptyLine title={t("search.emptyTitle")} /> : null}
      {page ? (
        <>
          <RecentSearchHistory page={page} history={history} onSearch={onSearch} />
          <Shelf title={t("octaveHome.viewedAlbums")} items={page.albums} keyOf={(album) => album.key} albumOf={albumSelf} render={(album, w) => <AlbumCard album={album} width={w} />} />
          <Shelf title={t("octaveHome.viewedArtists")} items={page.artists} keyOf={(artist) => artist.key} render={(artist, w) => <ArtistCard artist={artist} width={w} />} />
        </>
      ) : null}
      <MoodsGrid title={t("moods.searchTitle")} />
      {page && page.cards.length > 0 ? (
        <Section title={t("search.listenedTitle")} note={t("search.listenedHint")}>
          <Grid items={page.cards} keyOf={(card) => card.id} render={(card) => <ListenedCard card={card} />} columns={pad ? 2 : 1} min={360} gap={14} />
        </Section>
      ) : null}
    </>
  );
});
