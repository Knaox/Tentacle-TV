import { memo, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryTrailerEntry } from "@tentacle-tv/core/generated/DiscoveryTrailerEntry";
import type { LibraryExtraKind } from "@tentacle-tv/core/generated/LibraryExtraKind";
import type { LibraryFicheExtra } from "@tentacle-tv/core/generated/LibraryFicheExtra";
import { Rail, Section, useKitSize, WideCard } from "@/kit";
import { openPlayer } from "@/player/openPlayer";
import { startOf, type FicheTrailer } from "./useFicheTrailer";

type Words = TFunction<["titleMobile", "common"]>;

const kindText = (kind: LibraryExtraKind, t: Words) => (t as (key: string) => string)(`common:extraKind${kind[0]!.toUpperCase()}${kind.slice(1)}`);

function titleText({ title }: LibraryFicheExtra, t: Words): string {
  if (title.type === "text") return title.text;
  if (title.type === "numbered") return t("common:extraNumbered", { kind: kindText(title.kind, t), number: title.number });
  return kindText(title.kind, t);
}

/** L'image d'une vidéo en ligne, chez celui qui la sert. */
function thumbOf({ playback }: DiscoveryTrailerEntry): string | null {
  if (playback.kind === "youtube") return `https://i.ytimg.com/vi/${playback.ytId}/hqdefault.jpg`;
  if (playback.kind === "dailymotion") return `https://www.dailymotion.com/thumbnail/video/${playback.videoId}`;
  return null;
}

interface Tile {
  key: string;
  title: string;
  note: string;
  picture: string | null;
  open: () => void;
}

/**
 * EXTRAS : une seule rangée. D'abord ce que le serveur possède (bandes-annonces, coulisses, scènes coupées), lu dans le
 * lecteur de l'app ; puis les vidéos en ligne du catalogue, lues dans l'écran des bandes-annonces. Rien : aucune place.
 */
export const Extras = memo(function Extras({ itemId, trailer }: { itemId: string; trailer: FicheTrailer }) {
  const { t } = useTranslation(["titleMobile", "common"]);
  const { pad } = useKitSize();
  const { data } = useCoreQuery({ domain: "library", type: "ficheRow", row: { kind: "itemExtras", itemId } });
  const tiles = useMemo<Tile[]>(() => {
    const own = (data ?? []).map((card) => ({
      key: card.id, title: card.extra ? titleText(card.extra, t) : card.name, note: card.extra ? kindText(card.extra.kind, t) : t("extraLocal"),
      picture: card.imageUrl, open: () => openPlayer(card.id),
    }));
    const online = trailer.entries.filter(({ playback }) => playback.kind !== "jellyfin").map((entry) => ({
      key: startOf(entry) ?? entry.name, title: entry.name || t("trailer"),
      note: entry.scope.kind === "season" ? t("common:trailerScopeSeason", { season: entry.scope.season }) : kindText(entry.type === "teaser" ? "teaser" : "trailer", t),
      picture: thumbOf(entry), open: () => trailer.openEntry(entry),
    }));
    return [...own, ...online];
  }, [data, trailer, t]);
  if (tiles.length === 0) return null;
  return (
    <Section title={t("extras")}>
      <Rail
        items={tiles} keyOf={(tile) => tile.key} itemWidth={pad ? 290 : 236}
        render={(tile) => <WideCard title={tile.title} note={tile.note} picture={tile.picture} onPress={tile.open} />}
      />
    </Section>
  );
});
