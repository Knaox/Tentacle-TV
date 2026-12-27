/** Octave (mobile) — la carte d'une collection gardée : sa jaquette telle qu'elle est sur l'appareil, son nom. */
import { memo, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { KeptMusicTrack } from "@tentacle-tv/offline-core";
import { keptCollectionCover, type DeviceCollection } from "@tentacle-tv/offline-core/music";
import { CoverCard } from "../pages/ui/Cards";
import { PlaylistArtwork } from "../pages/ui/PlaylistArtwork";

interface Props {
  collection: DeviceCollection;
  width: number;
  kept: readonly KeptMusicTrack[];
  offline: boolean;
  onOpen: (key: string) => void;
}

export const DeviceCollectionCard = memo(function DeviceCollectionCard({ collection, width, kept, offline, onOpen }: Props) {
  const { t } = useTranslation("music");
  // Le jour se relit avec la collection : la jaquette ne change pas sous les yeux.
  const urls = useMemo(() => keptCollectionCover(collection, kept, { now: Date.now(), remote: !offline }), [collection, kept, offline]);
  return (
    <CoverCard width={width} title={collection.title} note={collection.subtitle ?? t("count.tracks", { count: collection.tracks.length })} onPress={() => onOpen(collection.key)}>
      <PlaylistArtwork urls={urls} size={width} radius={16} />
    </CoverCard>
  );
});
