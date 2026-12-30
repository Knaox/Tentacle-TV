import type { CardModel } from "../../../../src/redesign/cards/cardTypes";
import type { HeroModel } from "../../../../src/redesign/hero/heroTypes";
import { ForYouView, type ForYouShelfModel } from "../../../../src/redesign/screens/forYou/ForYouView";
import { HomeView, type HomeRowModel } from "../../../../src/redesign/screens/home/HomeView";
import { DEMO, DEMO_HERE, DEMO_LISTS, DEMO_REASONS, demoImage, demoItem, demoTitle } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { cardOf } from "../../data/models";
import { heroOf } from "../../data/screenModels";
import { timeModelOf } from "../forYouScenes";
import type { BenchScene } from "../types";
import { lettre } from "./lettreScene";

/** Les pages 14, 15, 18, 19 : l'Accueil et « Pour vous ». L'exemple à suivre pour les autres axes. */

const HOLD = () => undefined;
const card = (id: string): CardModel => cardOf(DEMO, demoItem(id));

/** Une rangée d'affiches de l'artefact (`posters(…)`). */
const row = (key: string, title: string, ids: readonly string[]): HomeRowModel => ({ key, title, variant: "poster", cards: ids.map(card) });

/** Une vignette 16:9 (`wide(…)`) : son image, son titre, sa ligne. */
const wide = (id: string, title: string, subtitle: string): CardModel => ({ ...card(id), title, subtitle, landscapeUri: demoImage(id), progress: undefined });

const homeRows = (): HomeRowModel[] => [
  row("library:films", "Derniers films", DEMO_LISTS.latestFilms),
  row("library:courts", "Derniers courts métrages", DEMO_LISTS.latestShorts),
  row("watchlist", "Ma liste", DEMO_LISTS.homeList),
  row("reco:because", "Parce que vous avez aimé Metropolis", DEMO_LISTS.becauseMetropolis),
  {
    key: "watched",
    title: "Déjà vu",
    variant: "landscape",
    cards: [
      wide("bbb", "Big Buck Bunny", "Vu hier"),
      wide("cam2", "Gran Dillama", "Caminandes, S1 · É2"),
      wide("sintel", "Sintel", "Vu dimanche"),
      wide("cam1", "Llama Drama", "Caminandes, S1 · É1"),
    ],
  },
];

function Home({ index = 0 }: { index?: number }) {
  const items = DEMO.list("resume");
  const hero = heroOf(DEMO, items[index], { items });
  return <HomeView nav={demoNav("Home")} hero={hero} rows={homeRows()} onPressHero={HOLD} onLongPressHero={HOLD} onLongPressCard={HOLD} />;
}

/** Les raisons de l'artefact, sur trois titres de la rangée. */
const HERE_WHY: Readonly<Record<string, string>> = {
  metropolis: "Vous aimez la science-fiction",
  nbnw: "Du réalisateur de Sueurs froides",
  forbidden: "Parce que vous avez aimé Metropolis",
};

/** Un titre hors de la bibliothèque : son affiche, et ce que fait OK. */
const away = (id: string): CardModel => {
  const { requested = 0 } = demoTitle(id);
  const { markers, posterUri, title, facts, synopsis, palette } = card(id);
  return {
    id, title, facts, posterUri, palette,
    markers: { ...markers, communityRating: null, userScore: null, statuses: [] },
    absent: { label: requested > 0 ? `En cours, ${requested} %` : "OK : demander", tone: requested > 0 ? "active" : "neutral", overview: synopsis },
  };
};

const shelves = (): ForYouShelfModel[] => [
  { key: "inLibrary", title: "Disponible dans votre bibliothèque", cards: DEMO_LISTS.forYouHere.map((id) => ({ ...card(id), focusNote: HERE_WHY[id] })) },
  { key: "discover", title: "À découvrir hors de la bibliothèque", note: "À demander", cards: DEMO_LISTS.forYouElsewhere.map(away) },
];

/** L'heure des photos de référence : 20 h 34. */
const NOW = 20 * 60 + 34;

function ForYou({ index = 0 }: { index?: number }) {
  const items = DEMO_LISTS.forYou.map(demoItem);
  const hero: HeroModel = heroOf(DEMO, items[index], { items, reason: DEMO_REASONS[items[index].Id], press: "detail" });
  const films = DEMO_HERE.filter((title) => title.kind === "film").map((title) => ({ ...demoItem(title.id), UserData: undefined }));
  return (
    <ForYouView nav={demoNav("Recommendations")} hero={hero} time={timeModelOf(DEMO, films, 100, NOW)} shelves={shelves()} onPressHero={HOLD} onLongPressHero={HOLD} onLongPressCard={HOLD} />
  );
}

const SHELVES = [...DEMO_LISTS.forYouHere, ...DEMO_LISTS.forYouElsewhere];

export const ACCUEIL: BenchScene[] = [
  lettre("accueil", "Accueil", { focus: ["hero:primary", "hero:1"], titles: [...DEMO_LISTS.resume, ...DEMO_LISTS.latestFilms], render: () => <Home /> }),
  lettre("accueil-rangees", "Accueil, une carte ouverte", {
    focus: ["library:films:0", "library:courts:1", "watched:0"],
    titles: [...DEMO_LISTS.latestFilms, ...DEMO_LISTS.latestShorts],
    render: () => <Home />,
  }),
  lettre("pour-vous", "Pour vous", { focus: ["hero:primary"], titles: DEMO_LISTS.forYou, render: () => <ForYou /> }),
  lettre("temps", "Combien de temps avez-vous ?", {
    focus: ["time:slider", "timePick:2", "inLibrary:0", "discover:1"],
    titles: [...DEMO_HERE.map((title) => title.id), ...SHELVES],
    render: () => <ForYou />,
  }),
];
