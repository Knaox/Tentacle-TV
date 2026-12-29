/** Octave (mobile) — la carte d'une collection gardée : sa jaquette telle qu'elle est sur l'appareil, son nom. */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { KeptCard } from "@tentacle-tv/core/generated/octave/KeptCard";
import { CoverCard } from "../pages/ui/Cards";
import { PlaylistArtwork } from "../pages/ui/PlaylistArtwork";

export const DeviceCollectionCard = memo(function DeviceCollectionCard({ collection, width, onOpen }: { collection: KeptCard; width: number; onOpen: (card: KeptCard) => void }) {
  const { t } = useTranslation("music");
  return (
    <CoverCard width={width} title={collection.title} note={collection.subtitle ?? t("count.tracks", { count: collection.count })} onPress={() => onOpen(collection)}>
      <PlaylistArtwork urls={collection.covers} size={width} radius={16} />
    </CoverCard>
  );
});
