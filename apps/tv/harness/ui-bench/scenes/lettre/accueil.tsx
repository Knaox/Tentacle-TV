import type { MediaItem } from "@tentacle-tv/shared";
import { HomeView, type HomeRowModel } from "../../../../src/redesign/screens/home/HomeView";
import { DEMO, DEMO_LISTS, demoItem } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { cardOf } from "../../data/models";
import { heroOf, stripOf } from "../../data/screenModels";
import type { BenchScene } from "../types";
import { lettre } from "./lettreScene";

/** Les pages 14, 15, 18, 19 : l'Accueil et « Pour vous ». L'exemple à suivre pour les autres axes. */

/** Une rangée d'affiches de l'artefact (`posters(…)`). */
const row = (key: string, title: string, ids: readonly string[]): HomeRowModel => ({
  key,
  title,
  variant: "poster",
  cards: ids.map((id) => cardOf(DEMO, demoItem(id))),
});

export const ROWS: HomeRowModel[] = [
  row("library:films", "Derniers films", DEMO_LISTS.latestFilms),
  row("library:courts", "Derniers courts métrages", DEMO_LISTS.latestShorts),
  row("watchlist", "Ma liste", DEMO_LISTS.homeList),
  row("reco:because", "Parce que vous avez aimé Metropolis", DEMO_LISTS.becauseMetropolis),
];

const RESUME: MediaItem[] = DEMO.list("resume");
export const HERO = { ...heroOf(DEMO, RESUME[0], undefined, { index: 0, count: RESUME.length }), strip: stripOf(DEMO, RESUME) };

function Home() {
  return <HomeView nav={demoNav("Home")} hero={HERO} rows={ROWS} palette={HERO.palette} onLongPressCard={() => undefined} />;
}

export const ACCUEIL: BenchScene[] = [
  lettre("accueil", "Accueil", { focus: "hero:primary", titles: DEMO_LISTS.resume, render: () => <Home /> }),
];
