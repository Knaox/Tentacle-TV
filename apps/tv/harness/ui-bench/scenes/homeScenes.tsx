import { useMemo, useState } from "react";
import { i18n, type MediaItem } from "@tentacle-tv/shared";
import { tvHomeRowOrder, tvHomeRowShown } from "@tentacle-tv/tv-core";
import { ListRow } from "../../../src/redesign/list/ListRow";
import { SidePanel } from "../../../src/redesign/panel/SidePanel";
import { HomeView, type HomeRowModel, type HomeViewProps } from "../../../src/redesign/screens/home/HomeView";
import { latestTitleOf } from "@tentacle-tv/tv-core";
import { episodeOfSeries, titledByEpisode, watchedSubtitle } from "../../../src/redesignWiring/home/homeSubtitles";
import type { BenchData } from "../data/benchData";
import { cardOf, resumeSubtitle, yearOf } from "../data/models";
import { heroOf, navOf } from "../data/screenModels";
import type { BenchScene } from "./types";

/**
 * L'accueil, sur les vraies données du compte : la scène et la bande des
 * reprises (sinon la mise en avant), puis les rangées dans l'ordre du
 * téléviseur. Comme dans l'app : « Prochains épisodes » et « Déjà vu » en
 * vignettes 16:9, toutes les autres en affiches. Aucune action sur les cartes :
 * l'appui maintenu ouvre le grand panneau.
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;
/** L'appui long ouvre la feuille dans l'app ; au banc, seule son indication compte. */
const HOLD = () => undefined;

export function rowsOf(data: BenchData): HomeRowModel[] {
  const layout = (data.snapshot.extras?.homeLayout as { layout?: { rows?: Array<{ key: string; enabled: boolean }> } } | undefined)
    ?.layout?.rows?.filter((row) => row.enabled).map((row) => row.key) ?? ["resume", "nextUp", "watchlist", "watched"];
  const rows: HomeRowModel[] = [];
  const cards = (items: MediaItem[], subtitle: (item: MediaItem) => string | undefined, scope?: "item") =>
    items.map((item) => cardOf(data, item, subtitle(item), scope));
  const wide = (items: MediaItem[], subtitle: (item: MediaItem) => string | undefined) =>
    items.map((item) => titledByEpisode(item, cardOf(data, item, subtitle(item), "item")));
  for (const key of layout) {
    if (key === "resume") rows.push({ key, title: t("common:resumeWatching"), variant: "landscape", cards: cards(data.list("resume"), resumeSubtitle, "item") });
    if (key === "nextUp") rows.push({ key, title: t("common:nextEpisodes"), variant: "landscape", cards: wide(data.list("nextUp"), (item) => episodeOfSeries(item, i18n.language)) });
    if (key === "watched") rows.push({ key, title: t("cards:status.watched"), variant: "landscape", cards: wide(data.list("watched"), (item) => watchedSubtitle(item, i18n.t, i18n.language)) });
    if (key === "watchlist") rows.push({ key, title: t("common:myList"), variant: "poster", cards: cards(data.list("watchlist"), yearOf) });
    if (key.startsWith("reco:")) {
      const shelf = data.snapshot.shelves.find((s) => s.id === key.slice(5));
      if (shelf) rows.push({ key, title: t(`reco:rows.${shelf.id}`, { defaultValue: t("nav:forYou") }), variant: "poster", cards: cards(data.items(shelf.itemIds), yearOf) });
    }
  }
  for (const lib of data.snapshot.libraries) {
    const list = data.items(data.snapshot.latestByLibrary?.[lib.id], 12);
    if (list.length) rows.push({ key: `library:${lib.id}`, title: latestTitle(lib.name), variant: "poster", cards: cards(list, yearOf) });
  }
  return tvHomeRowOrder(rows, false);
}

function latestTitle(name: string): string {
  const known = latestTitleOf(name);
  return known ? t(known.agreement === "masculine" ? "cards:latestMasculine" : "cards:latestFeminine", { name: known.name }) : t("common:latestAdditions", { name });
}

export function heroItems(data: BenchData): MediaItem[] {
  const resume = data.list("resume");
  return resume.length ? resume : data.list("movies").slice(0, 5);
}

type HomeVariant = "default" | "second" | "nav" | "noHero" | "random" | "one" | "many" | "loading" | "error" | "empty" | "uneven" | "panel";

/** Des rangées de longueurs INÉGALES (deux cartes, puis une) et la pastille
 *  du filtre sur la troisième : la règle de voisinage, au pavé — le bout
 *  d'un carrousel au-dessus d'une rangée plus courte, l'accessoire d'en-tête. */
function unevenRows(rows: HomeRowModel[]): HomeRowModel[] {
  return rows.map((row, index) => (index === 1 ? { ...row, cards: row.cards.slice(0, 2) } : index === 3 ? { ...row, cards: row.cards.slice(0, 1) } : row));
}

/** Une vingtaine de rangées pleines, comme un compte qui a tout activé : les mêmes, redites sous d'autres clés. */
function manyRows(rows: HomeRowModel[]): HomeRowModel[] {
  return Array.from({ length: 22 }, (_, i) => {
    const row = rows[i % rows.length];
    return { ...row, key: i < rows.length ? row.key : `${row.key}-${i}` };
  });
}

/** Les titres de la bande : les reprises, une sélection au hasard, un titre choisi. */
function stripItems(data: BenchData, variant: HomeVariant): MediaItem[] {
  if (variant === "random") return data.list("movies", 40).slice(8, 13);
  return variant === "one" ? data.list("movies", 4).slice(3) : heroItems(data);
}

/** L'accueil vivant : OK sur une vignette la montre dans la scène (dans l'app, le focus suffit). */
function HomeScene({ data, variant }: { data: BenchData; variant: HomeVariant }) {
  const items = useMemo(() => stripItems(data, variant), [data, variant]);
  const [index, setIndex] = useState(variant === "second" ? 1 : 0);
  const press = variant === "random" || variant === "one" ? "detail" : "play";
  const hero = useMemo(() => {
    const item = items[Math.min(index, items.length - 1)];
    return item && variant !== "noHero" ? heroOf(data, item, { items, press }) : null;
  }, [data, items, index, press, variant]);
  const rows = useMemo(() => {
    // Les reprises sont dans la bande : la rangée ne revient que si la scène montre autre chose.
    const all = rowsOf(data).filter((row) => tvHomeRowShown(row.key, press === "play" && hero !== null));
    return variant === "uneven" ? unevenRows(all) : variant === "many" ? manyRows(all) : all;
  }, [data, variant, press, hero]);
  // Mémoïsée comme dans l'app (`useRedesignScreen`).
  const nav = useMemo(() => navOf(data, "Home", variant === "nav"), [data, variant]);
  const base: HomeViewProps = { nav, hero, rows, onPressHero: setIndex, onLongPressHero: HOLD, onLongPressCard: HOLD };
  if (variant === "loading") return <HomeView {...base} status={{ kind: "loading", title: t("common:loading", { defaultValue: "Chargement…" }) }} />;
  if (variant === "error") {
    return (
      <HomeView
        {...base}
        status={{
          kind: "error",
          title: t("common:connectionError"),
          message: t("common:offlineMessage"),
          primary: { label: t("common:retry"), icon: "refresh" },
          secondary: { label: t("common:reconnect"), icon: "logout" },
        }}
      />
    );
  }
  if (variant === "empty") {
    return <HomeView {...base} hero={null} rows={[]} status={{ kind: "empty", title: t("common:emptyLibrary"), message: t("common:emptyHomeHint") }} />;
  }
  if (variant === "uneven") return <HomeView {...base} filter={{ label: "Netflix · Disney+" }} filterRowKey={rows[2]?.key ?? null} />;
  // La page recule sous un volet : ses rangées continuent jusqu'au bord de l'écran.
  if (variant === "panel") return <><HomeView {...base} /><SidePanel title={t("nav:home")}><ListRow title="…" focusKey="volet:ligne" /></SidePanel></>;
  return <HomeView {...base} />;
}

export const HOME_SCENES: BenchScene[] = [
  { id: "accueil/defaut", group: "Accueil", label: "La scène, la bande des reprises et les rangées", focusKeys: ["hero:primary", "hero:3", "hero:5", "hero:11", "watchlist:0", "watchlist:1", "watched:0"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="default" /> },
  { id: "accueil/deuxieme-titre", group: "Accueil", label: "La scène à la deuxième vignette", focusKeys: ["hero:1"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="second" /> },
  { id: "accueil/hasard", group: "Accueil", label: "Bandeau principal au hasard : la bande de cette source, Reprendre en rangée", focusKeys: ["hero:primary"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="random" /> },
  { id: "accueil/un-titre", group: "Accueil", label: "Un titre choisi : une bande d'une vignette", focusKeys: ["hero:primary"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="one" /> },
  { id: "accueil/vingt-rangees", group: "Accueil", label: "Vingt-deux rangées", focusKeys: ["hero:primary", "watchlist:0", "watched:0"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="many" /> },
  { id: "accueil/sous-un-volet", group: "Accueil", label: "Reculé sous un volet", focusKeys: ["volet:ligne"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="panel" /> },
  { id: "accueil/navigation", group: "Accueil", label: "Navigation ouverte", focusKeys: ["nav:Home", "nav:Recommendations", "nav:Settings"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="nav" /> },
  { id: "accueil/sans-heros", group: "Accueil", label: "Sans héros (rangées)", focusKeys: ["nextUp:2", "reco:forYou:1"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="noHero" /> },
  { id: "accueil/rangees-inegales", group: "Accueil", label: "Rangées inégales et pastille du filtre (HAUT / BAS au pavé)", focusKeys: ["nextUp:1", "filter:remove"], settleMs: 1600, render: (data) => <HomeScene data={data} variant="uneven" /> },
  { id: "accueil/chargement", group: "Accueil", label: "Chargement", render: (data) => <HomeScene data={data} variant="loading" /> },
  { id: "accueil/erreur", group: "Accueil", label: "Erreur de connexion", focusKeys: ["status:primary"], render: (data) => <HomeScene data={data} variant="error" /> },
  { id: "accueil/vide", group: "Accueil", label: "Bibliothèque vide", render: (data) => <HomeScene data={data} variant="empty" /> },
];
