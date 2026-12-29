/**
 * Octave mobile — « Vos playlists favorites » à l'accueil : une rangée COMPACTE juste sous la reprise, la décision du bureau (fv1),
 * dans l'ordre personnel, de la bibliothèque ou d'une extension (le moteur les choisit : `octave.homeView`). Aucune favorite :
 * rien. « Réordonner » (deux favorites ou plus) ouvre la page Playlists sur le tri de ses favorites, l'ordre du compte.
 */
import { memo, useCallback } from "react";
import { useTranslation } from "react-i18next";
import { useRouter } from "expo-router";
import type { OctaveHomeFavorite } from "@tentacle-tv/core/generated/octave/OctaveHomeFavorite";
import type { MusicShelfPlaylist } from "@tentacle-tv/shared/music";
import { requestPlaylistsReorder } from "../../playlists/screens/reorderRequest";
import { octavePaths } from "../../route/octavePaths";
import { ExternalPlaylistCard, PlaylistCard } from "../ui/Cards";
import { Shelf } from "../ui/Shelf";

/** Plus petites que les cartes d'étagère : la rangée appelle, elle ne s'impose pas. */
const COMPACT = 116;

function render({ entry }: OctaveHomeFavorite, width: number) {
  const item = entry as unknown as MusicShelfPlaylist;
  return item.kind === "library" ? <PlaylistCard playlist={item.playlist} width={width} /> : <ExternalPlaylistCard playlist={item.playlist} width={width} />;
}

export const FavoritePlaylistsShelf = memo(function FavoritePlaylistsShelf({ favorites }: { favorites: readonly OctaveHomeFavorite[] }) {
  const { t } = useTranslation("musicFavorites");
  const router = useRouter();
  const reorder = useCallback(() => {
    requestPlaylistsReorder("favorites");
    router.push(octavePaths.playlists as never);
  }, [router]);
  return (
    <Shelf
      title={t("homeTitle")} items={favorites} keyOf={(favorite) => favorite.key} width={COMPACT} render={render}
      onSeeAll={favorites.length > 1 ? reorder : undefined} actionLabel={t("actions.reorder")}
    />
  );
});
