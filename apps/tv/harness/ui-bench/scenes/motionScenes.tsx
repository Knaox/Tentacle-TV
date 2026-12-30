import { useEffect, useMemo, useState } from "react";
import { i18n } from "@tentacle-tv/shared";
import { HomeView } from "../../../src/redesign/screens/home/HomeView";
import type { BenchData } from "../data/benchData";
import { heroOf, navOf, stripOf } from "../data/screenModels";
import { heroItems, rowsOf } from "./homeScenes";
import { MOTION_DETAIL_SCENE } from "./motionDetail";
import { MOTION_PLAYER_SCENE } from "./motionPlayer";
import type { BenchScene } from "./types";

/**
 * Le MOUVEMENT, à regarder et à mesurer (`bench.mjs fps`) : ce qui ne bouge
 * pas tout seul dans les autres scènes.
 * - `mouvement/heros` : la scène de l'accueil qui tourne toutes les 3,5 s sur
 *   les vraies reprises (8 s dans l'app) — l'image, le voile et la couleur de
 *   la page en un seul fondu, le texte échangé, la bande qui suit ;
 * - `mouvement/navigation` : la navigation de l'accueil qui se déplie et se
 *   replie toutes les 1,2 s, sur le vrai contenu (le verre floute ce qui
 *   passe dessous) ;
 * - `mouvement/lecteur` : l'habillage du lecteur, ses sorties et ses panneaux
 *   (`motionPlayer.tsx`) ;
 * - `mouvement/fiche` : la fiche qui arrive, montée et démontée en boucle
 *   (`motionDetail.tsx`).
 * Le focus figé du banc n'y joue pas : rien n'y est focalisé par défaut.
 */

const t = (key: string) => i18n.t(key) as string;
const ROTATE_MS = 3_500;

function RotatingHero({ data }: { data: BenchData }) {
  const items = useMemo(() => heroItems(data), [data]);
  const [index, setIndex] = useState(0);
  useEffect(() => {
    if (items.length < 2) return undefined;
    const timer = setInterval(() => setIndex((i) => (i + 1) % items.length), ROTATE_MS);
    return () => clearInterval(timer);
  }, [items.length]);
  const nav = useMemo(() => navOf(data, "Home"), [data]);
  const rows = useMemo(() => rowsOf(data), [data]);
  const strip = useMemo(() => stripOf(data, items), [data, items]);
  const hero = useMemo(
    () => (items[index] ? { ...heroOf(data, items[index], t("common:resumeWatching"), { index, count: items.length }), strip } : null),
    [data, items, index, strip],
  );
  if (!hero) return null;
  return <HomeView nav={nav} hero={hero} rows={rows} palette={hero.palette} />;
}

const TOGGLE_MS = 1_200;

function UnfoldingNav({ data }: { data: BenchData }) {
  const [expanded, setExpanded] = useState(false);
  useEffect(() => {
    const timer = setInterval(() => setExpanded((open) => !open), TOGGLE_MS);
    return () => clearInterval(timer);
  }, []);
  const nav = useMemo(() => navOf(data, "Home", expanded), [data, expanded]);
  const rows = useMemo(() => rowsOf(data), [data]);
  const hero = useMemo(() => {
    const items = heroItems(data);
    return items[0] ? heroOf(data, items[0], t("common:resumeWatching"), { index: 0, count: items.length }) : null;
  }, [data]);
  return <HomeView nav={nav} hero={hero} rows={rows} palette={hero?.palette ?? { glows: ["#3a3f5c", "#5c4a2e", "#6b4a3a"], deep: "#0d0b0f" }} />;
}

export const MOTION_SCENES: BenchScene[] = [
  {
    id: "mouvement/heros",
    group: "Mouvement",
    label: "La scène qui tourne (toutes les 3,5 s)",
    // Après un premier tour : la photo montre le titre SUIVANT, posé.
    settleMs: 5000,
    images: (data) =>
      data
        .list("resume")
        .slice(0, 5)
        .map((item) => heroOf(data, item).backdropUri)
        .filter((uri): uri is string => Boolean(uri)),
    render: (data) => <RotatingHero data={data} />,
  },
  {
    id: "mouvement/navigation",
    group: "Mouvement",
    label: "La navigation qui se déplie (toutes les 1,2 s)",
    settleMs: 1500,
    render: (data) => <UnfoldingNav data={data} />,
  },
  MOTION_PLAYER_SCENE,
  MOTION_DETAIL_SCENE,
];
