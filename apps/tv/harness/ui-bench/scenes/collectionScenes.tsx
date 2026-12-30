import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { MediaItem } from "@tentacle-tv/shared";
import { DEFAULT_COLLECTION_FILTERS, DEFAULT_LIST_GROUP, moviesMinutes, tvDuration } from "@tentacle-tv/tv-core";
import { CollectionView } from "../../../src/redesign/screens/collection/CollectionView";
import { collectionChoiceOf, collectionGroupLabel } from "../../../src/redesignWiring/collection/collectionFilterModel";
import type { BenchData } from "../data/benchData";
import { collectionTexts, exampleCollection, type CollectionKind } from "../data/collectionModels";
import { paletteOf } from "../data/models";
import { navOf } from "../data/screenModels";
import { GroupedRows } from "./groupedRows";
import type { BenchScene } from "./types";

/**
 * Ma liste et Favoris : la vraie collection du compte (un titre chacune), un
 * exemple rempli de vrais titres du catalogue, puis les états — vide,
 * chargement, erreur. Les pages de l'artefact sont dans `lettre/bibliotheques`.
 */
type Variant = "real" | "example" | "empty" | "loading" | "error" | "group";

function CollectionScene({ data, kind, variant }: { data: BenchData; kind: CollectionKind; variant: Variant }) {
  const { t } = useTranslation();
  const texts = collectionTexts(t, kind);
  const items: MediaItem[] = useMemo(() => {
    if (variant === "real") return data.list(kind);
    return variant === "example" || variant === "group" ? exampleCollection(data, kind) : [];
  }, [data, kind, variant]);
  const watchlist = kind === "watchlist";
  const minutes = moviesMinutes(items.map((item) => ({ movie: item.Type === "Movie", minutes: (item.RunTimeTicks ?? 0) / 600_000_000 })));
  const titles = t("library:titles", { count: items.length });
  const loading = variant === "loading";
  return (
    <CollectionView
      nav={navOf(data, texts.navKey)}
      title={texts.title}
      note={loading ? " " : watchlist ? t("library:eveningHint", { count: items.length, facts: minutes ? `${titles}, ${tvDuration(minutes)}` : titles }) : titles}
      palette={watchlist && items[0] ? paletteOf(data, items[0]) : null}
      tools={watchlist && !loading ? { evening: t("mue:library.evening"), group: t("library:groupBy"), groupValue: collectionGroupLabel(t, DEFAULT_COLLECTION_FILTERS) } : null}
      rows={<GroupedRows data={data} items={items} mode={DEFAULT_LIST_GROUP} />}
      loading={loading}
      empty={!loading && variant !== "error" && items.length === 0 ? texts.empty : null}
      sheet={variant === "group" ? { menu: null, choice: collectionChoiceOf(t, DEFAULT_COLLECTION_FILTERS) } : null}
      onSheetOption={() => undefined}
      status={
        variant === "error"
          ? {
              kind: "error",
              title: t("common:contentErrorTitle"),
              message: t("common:contentErrorMessage"),
              primary: { label: t("common:retry"), icon: "refresh" },
              secondary: { label: t("common:backHome"), icon: "home" },
            }
          : null
      }
    />
  );
}

function posters(kind: CollectionKind, variant: Variant) {
  return (data: BenchData) =>
    (variant === "real" ? data.list(kind) : exampleCollection(data, kind))
      .slice(0, 18)
      .map((item) => data.image(item.Id, "Primary"))
      .filter((uri): uri is string => !!uri);
}

const G = "Ma liste et Favoris";
const scene = (id: string, label: string, kind: CollectionKind, variant: Variant, focusKeys: string[]): BenchScene => ({
  id: `collection/${id}`,
  group: G,
  label,
  focusKeys,
  settleMs: 1300,
  images: variant === "real" || variant === "example" ? posters(kind, variant) : undefined,
  render: (data) => <CollectionScene data={data} kind={kind} variant={variant} />,
});

export const COLLECTION_SCENES: BenchScene[] = [
  scene("ma-liste", "Ma liste (compte réel : 1 titre)", "watchlist", "real", ["pill:evening", "group:0:0"]),
  scene("ma-liste-remplie", "Ma liste remplie (exemple)", "watchlist", "example", ["pill:evening", "group:0:0"]),
  scene("ma-liste-ranger", "Ma liste, « Ranger par »", "watchlist", "group", ["sheet:option:0", "sheet:option:3"]),
  scene("ma-liste-vide", "Ma liste vide", "watchlist", "empty", ["empty:primary"]),
  scene("favoris", "Favoris (compte réel : 1 titre)", "favorites", "real", ["group:0:0"]),
  scene("favoris-remplis", "Favoris remplis (exemple)", "favorites", "example", ["group:0:1"]),
  scene("favoris-vide", "Favoris vides", "favorites", "empty", ["empty:primary"]),
  scene("chargement", "Chargement (Ma liste)", "watchlist", "loading", []),
  scene("erreur", "Erreur (Favoris)", "favorites", "error", ["status:primary", "status:secondary"]),
];
