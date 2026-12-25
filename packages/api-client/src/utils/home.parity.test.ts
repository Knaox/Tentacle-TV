/**
 * Parité de l'accueil avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/home/`) : la mise en page des
 * rangées et les légendes des « Derniers ajouts ». Chaque cas est une
 * intention `library.*` telle que la porte la reçoit. « Reprendre »,
 * « Prochains épisodes » et le regroupement des « Derniers ajouts » ne vivent
 * plus que dans le cœur (`library/home*`) : leurs cas (`resume-row`,
 * `next-up-*`, `latest-runs`) restent, figés, relus par le Rust.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import {
  latestAdditionsCaption, latestAdditionsDetailQuery, libraryHasNoTitles, type MediaItem, type ServerCapability,
} from "@tentacle-tv/shared";
import type { HomeRowDescriptor } from "../hooks/useHomeLayout";
import {
  firstServedRecoRowKey, isHomeRowAvailable, isHomeRowOffered, mergeHiddenHomeRows, moveRow, reconcileHomeRows,
  servedHomeRecoRow, visibleHomeRows, type LibraryRef,
} from "./homeRows";


const row = (key: string, enabled = true): HomeRowDescriptor => ({ key, enabled });
const LIBS: LibraryRef[] = [{ id: "films", name: "Films" }, { id: "series", name: "Séries" }, { id: "docs", name: "Docs" }];
const CATALOG = [row("resume"), row("nextUp"), row("reco:forYou"), row("watched"), row("watchlist"), row("favorites", false), row("reco:forYouMovies", false)];
const STORED = [row("resume"), row("reco:forYou"), row("library:films"), row("library:partie", false), row("watched"), row("resume", false), row("reco:legacy")];

const RECONCILE: ParityInput<{ stored: HomeRowDescriptor[]; libraries: LibraryRef[]; anchorNewLibraries?: boolean; catalog?: HomeRowDescriptor[] }>[] = [
  { name: "rien de gardé, aucune bibliothèque", input: { stored: [], libraries: [] } },
  { name: "rien de gardé : les bibliothèques entrent", input: { stored: [], libraries: LIBS } },
  { name: "doublon et bibliothèque disparue tombent ; les nouvelles au bout", input: { stored: STORED, libraries: LIBS } },
  { name: "nouvelles bibliothèques ancrées avant « Déjà vu »", input: { stored: STORED, libraries: LIBS, anchorNewLibraries: true } },
  { name: "ancrées après « Pour vous » faute de « Déjà vu »", input: { stored: [row("resume"), row("reco:forYou"), row("nextUp")], libraries: LIBS, anchorNewLibraries: true } },
  { name: "ancrées au bout faute de repère", input: { stored: [row("resume")], libraries: LIBS, anchorNewLibraries: true } },
  { name: "ancrage demandé, rien de nouveau", input: { stored: [row("library:films"), row("library:series"), row("library:docs")], libraries: LIBS, anchorNewLibraries: true } },
  { name: "le catalogue ajoute ses rangées, éteintes", input: { stored: STORED, libraries: LIBS, catalog: CATALOG } },
  { name: "catalogue et ancrage", input: { stored: STORED, libraries: LIBS, anchorNewLibraries: true, catalog: CATALOG } },
  { name: "catalogue vide", input: { stored: STORED, libraries: [], catalog: [] } },
  { name: "une bibliothèque en double dans la liste du compte", input: { stored: [], libraries: [LIBS[0], LIBS[0]] } },
];

const CAPS: ServerCapability[] = ["reco.moviesRow", "jellyfin.health"];
const ROWS = [row("resume"), row("reco:forYouMovies"), row("library:films"), row("reco:legacy", false), row("watched")];
const VISIBLE: ParityInput<{ rows: HomeRowDescriptor[]; catalog?: HomeRowDescriptor[]; capabilities?: ServerCapability[] }>[] = [
  { name: "sans catalogue ni capacités : tout", input: { rows: ROWS } },
  { name: "catalogue seul", input: { rows: ROWS, catalog: CATALOG } },
  { name: "capacités seules, la rangée films déclarée", input: { rows: ROWS, capabilities: CAPS } },
  { name: "capacités seules, rien de déclaré", input: { rows: ROWS, capabilities: [] } },
  { name: "catalogue et capacités", input: { rows: ROWS, catalog: CATALOG, capabilities: ["jellyfin.health"] } },
  { name: "catalogue vide : seules les bibliothèques restent", input: { rows: ROWS, catalog: [] } },
];

const FULL = [row("reco:legacy"), row("resume"), row("reco:old", false), row("reco:older"), row("library:films"), row("watched"), row("reco:last"), row("reco:legacy", false)];
const MERGE: ParityInput<{ full: HomeRowDescriptor[]; visible: HomeRowDescriptor[]; catalog?: HomeRowDescriptor[] }>[] = [
  { name: "sans catalogue : rien de caché", input: { full: FULL, visible: [row("watched"), row("resume")] } },
  { name: "rien de caché avec ce catalogue", input: { full: [row("resume"), row("watched")], visible: [row("watched"), row("resume")], catalog: CATALOG } },
  { name: "les cachées gardent leur ancre après un échange", input: { full: FULL, visible: [row("watched"), row("library:films"), row("resume", false)], catalog: CATALOG } },
  { name: "une visible retirée : ses cachées vont au bout", input: { full: FULL, visible: [row("library:films"), row("watched")], catalog: CATALOG } },
  { name: "plus aucune visible", input: { full: FULL, visible: [], catalog: CATALOG } },
  { name: "tout est caché", input: { full: [row("a"), row("b")], visible: [], catalog: [] } },
];

const RECO_ROWS = [{ key: "forYou", items: [1, 2] }, { key: "trending", items: [] }, { key: "reco:odd", title: "x" }];

const movie = (id: string, extra: Partial<MediaItem> = {}): MediaItem => ({ Id: id, Name: `Film ${id}`, Type: "Movie", ...extra }) as MediaItem;
const additions = (extra: Record<string, unknown>) => ({ EpisodeCount: 0, SeasonNumbers: [], NewSeasonNumbers: [], NewSeries: false, LatestDate: null, LatestSeasonId: null, LatestSeasonNumber: null, ...extra });
const CAPTIONED = [
  movie("c0"), movie("c1", { RecentlyAddedCount: 1 }), movie("c2", { RecentlyAddedCount: 4 }),
  movie("c3", { LatestAdditions: additions({}) as MediaItem["LatestAdditions"] }),
  movie("c4", { RecentlyAddedCount: 9, LatestAdditions: additions({ EpisodeCount: 3, SeasonNumbers: [2], LatestSeasonId: "s 2/é", LatestSeasonNumber: 2 }) as MediaItem["LatestAdditions"] }),
  movie("c5", { LatestAdditions: additions({ EpisodeCount: 8, NewSeasonNumbers: [2, 3], LatestSeasonId: "s3" }) as MediaItem["LatestAdditions"] }),
  movie("c6", { LatestAdditions: additions({ NewSeasonNumbers: [1] }) as MediaItem["LatestAdditions"] }),
  movie("c7", { LatestAdditions: additions({ EpisodeCount: 12, NewSeries: true, NewSeasonNumbers: [1], LatestSeasonId: "" }) as MediaItem["LatestAdditions"] }),
  movie("c8", { LatestAdditions: additions({ NewSeries: true }) as MediaItem["LatestAdditions"] }),
];
const latestSeasonId = (item: MediaItem) => item.LatestAdditions?.LatestSeasonId ?? null;

type Lib = { Id: string; Name: string; CollectionType?: string; ChildCount?: number; RecursiveItemCount?: number };
const lib = (extra: Partial<Lib>): Lib => ({ Id: "l", Name: "L", ...extra });
const EMPTY: ParityInput<{ libraries?: Lib[] }>[] = [
  { name: "bibliothèques inconnues", input: {} },
  { name: "aucune bibliothèque", input: { libraries: [] } },
  { name: "films vides (compte récursif)", input: { libraries: [lib({ CollectionType: "movies", RecursiveItemCount: 0, ChildCount: 3 })] } },
  { name: "films non vides", input: { libraries: [lib({ CollectionType: "movies", RecursiveItemCount: 2 })] } },
  { name: "films sans compte récursif : le compte direct", input: { libraries: [lib({ CollectionType: "tvshows", ChildCount: 0 })] } },
  { name: "sans type : comme une vidéothèque", input: { libraries: [lib({ RecursiveItemCount: 0 })] } },
  { name: "type vide : comme une vidéothèque", input: { libraries: [lib({ CollectionType: "", RecursiveItemCount: 0, ChildCount: 4 })] } },
  { name: "musique : le compte direct seul", input: { libraries: [lib({ CollectionType: "music", RecursiveItemCount: 0, ChildCount: 4 })] } },
  { name: "musique vide et films vides", input: { libraries: [lib({ CollectionType: "music", ChildCount: 0 }), lib({ CollectionType: "boxsets", RecursiveItemCount: 0 })] } },
  { name: "aucun compte connu", input: { libraries: [lib({ CollectionType: "movies" })] } },
];

describe("accueil — parité", () => {

  parityCases("library/home-rows-reconcile.cases.json", RECONCILE, ({ stored, libraries, anchorNewLibraries, catalog }) =>
    reconcileHomeRows(stored, libraries, { anchorNewLibraries, catalog }));
  parityCases("library/home-rows-visible.cases.json", VISIBLE, ({ rows, catalog, capabilities }) =>
    visibleHomeRows(rows, catalog, capabilities ? new Set(capabilities) : undefined));
  parityCases("library/home-rows-merge-hidden.cases.json", MERGE, ({ full, visible, catalog }) => mergeHiddenHomeRows(full, visible, catalog));
  parityCases(
    "library/home-row-state.cases.json",
    ["resume", "reco:forYouMovies", "library:films", "reco:legacy"].flatMap((key) =>
      [{}, { catalog: CATALOG }, { capabilities: CAPS }, { catalog: [] as HomeRowDescriptor[], capabilities: [] as ServerCapability[] }].map((extra, i) => ({
        name: `${key} — contexte ${i}`,
        input: { key, ...extra } as { key: string; catalog?: HomeRowDescriptor[]; capabilities?: ServerCapability[] },
      })),
    ),
    ({ key, catalog, capabilities }) => ({
      available: isHomeRowAvailable(key, catalog),
      offered: isHomeRowOffered(key, capabilities ? new Set(capabilities) : undefined),
    }),
  );
  parityCases(
    "library/home-served-reco-row.cases.json",
    ["reco:forYou", "trending", "reco:absent", "reco:reco:odd", "reco:"].map((layoutKey) => ({ name: `clé ${layoutKey}`, input: { rows: RECO_ROWS as Array<{ key: string }> | undefined, layoutKey } }))
      .concat([{ name: "page reco pas encore servie", input: { rows: undefined, layoutKey: "reco:forYou" } }]),
    ({ rows, layoutKey }) => ({ key: layoutKey.startsWith("reco:") ? layoutKey.slice(5) : layoutKey, row: servedHomeRecoRow(rows, layoutKey) }),
  );
  parityCases(
    "library/home-first-served-reco-row.cases.json",
    [["forYou"], ["trending", "forYouMovies"], [], ["legacy"], ["resume"]].map((servedRowKeys) => ({
      name: `page reco : ${servedRowKeys.join(", ") || "rien"}`,
      input: { rows: [row("resume"), row("reco:legacy", false), row("reco:forYouMovies"), row("reco:forYou")], servedRowKeys },
    })),
    ({ rows, servedRowKeys }) => firstServedRecoRowKey(rows, servedRowKeys),
  );
  parityCases(
    "library/home-row-move.cases.json",
    [[0, 2], [2, 0], [1, 1], [-1, 2], [0, 3], [3, 0], [0, -1], [1, 2], [2, 1]].map(([from, to]) => ({
      name: `de ${from} à ${to}`, input: { rows: [row("a"), row("b", false), row("c")], from, to },
    })),
    ({ rows, from, to }) => moveRow(rows, from, to),
  );

  parityCases("library/latest-captions.cases.json", [{ name: "légendes des cartes regroupées", input: { items: CAPTIONED } }], ({ items }) =>
    items.map((item) => ({ parts: latestAdditionsCaption(item), seasonId: latestSeasonId(item), detailQuery: latestAdditionsDetailQuery(item) })));
  parityCases("library/library-empty.cases.json", EMPTY, ({ libraries }) => libraryHasNoTitles(libraries as Parameters<typeof libraryHasNoTitles>[0]));
});
