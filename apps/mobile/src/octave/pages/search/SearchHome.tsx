/** Octave mobile — la recherche avant d'avoir cherché : les ambiances, ce qu'on a cherché, vu et écouté. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { useSearchHomeSnapshot, type OctaveSearchHistory } from "@tentacle-tv/api-client";
import { EmptyLine, Grid, Section, useKitSize } from "@/kit";
import { MoodsGrid } from "../home/MoodsGrid";
import { useDeviceStore, useOctaveOwner } from "../env/pagesEnv";
import { AlbumCard, ArtistCard } from "../ui/Cards";
import { Shelf, albumSelf } from "../ui/Shelf";
import { ListenedCard } from "./ListenedCard";
import { RecentSearchHistory } from "./RecentSearchHistory";

interface SearchHomeProps {
  recents: readonly string[];
  history: OctaveSearchHistory;
  onSearch: (text: string) => void;
}

export const SearchHome = memo(function SearchHome({ recents, history, onSearch }: SearchHomeProps) {
  const { t } = useTranslation("music");
  const { pad } = useKitSize();
  const { cards, shelves } = useSearchHomeSnapshot(recents, useDeviceStore(), useOctaveOwner());
  const nothing = cards.length === 0 && recents.length === 0 && history.history.tracks.length === 0 && shelves.albums.length === 0 && shelves.artists.length === 0;
  return (
    <>
      {nothing ? <EmptyLine title={t("search.emptyTitle")} /> : null}
      <RecentSearchHistory recents={recents} history={history} onSearch={onSearch} />
      <Shelf title={t("octaveHome.viewedAlbums")} items={shelves.albums} keyOf={(album) => album.key} albumOf={albumSelf} render={(album, w) => <AlbumCard album={album} width={w} />} />
      <Shelf title={t("octaveHome.viewedArtists")} items={shelves.artists} keyOf={(artist) => artist.key} render={(artist, w) => <ArtistCard artist={artist} width={w} />} />
      <MoodsGrid title={t("moods.searchTitle")} />
      {cards.length > 0 ? (
        <Section title={t("search.listenedTitle")} note={t("search.listenedHint")}>
          <Grid items={cards} keyOf={(card) => card.id} render={(card) => <ListenedCard card={card} />} columns={pad ? 2 : 1} min={360} gap={14} />
        </Section>
      ) : null}
    </>
  );
});
