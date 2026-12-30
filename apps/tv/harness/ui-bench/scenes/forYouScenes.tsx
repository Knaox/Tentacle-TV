import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { i18n, type MediaItem } from "@tentacle-tv/shared";
import {
  timeBudgetEnd, timeBudgetFits, timeBudgetPicks, timeBudgetShare, timeBudgetText, tvRecoNotice, tvRecoScene, tvRecoShelves,
} from "@tentacle-tv/tv-core";
import { ForYouView, type ForYouShelfModel, type ForYouViewProps } from "../../../src/redesign/screens/forYou/ForYouView";
import type { TimeBudgetModel } from "../../../src/redesign/screens/forYou/TimeBudget";
import { recoLeadOf } from "../../../src/redesignWiring/reco/recoLead";
import type { BenchData } from "../data/benchData";
import {
  capturedRecoPage, recoFilterOf, recoPageAs, recoPageExplorationFirst, recoPageFiltered, recoSceneOf, recoShelvesOf, recoShelvesWithAbsentOf,
  type RecoPageModel,
} from "../data/forYouModels";
import { cardOf } from "../data/models";
import { heroOf, navOf } from "../data/screenModels";
import type { BenchScene } from "./types";

/**
 * « Pour vous », sur la VRAIE page de recommandations du compte : la scène et
 * les étagères de `tvRecoScene` / `tvRecoShelves` (tv-core), leurs titres et
 * leurs raisons par l'api-client. Les états que le compte n'a pas —
 * désactivé, à froid, en préparation, vide, filtre de plateformes, rangée
 * « exploration » en tête — sont des copies de cette page, dites « exemple ».
 */

type Variant = "default" | "absent" | "filter" | "discovery" | "disabled" | "cold" | "preparing" | "empty" | "loading" | "error";

/** Netflix et Disney+ : deux familles bien présentes dans la page réelle. */
const EXAMPLE_FILTER = [8, 337];

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;
const tReco = (key: string, options?: Record<string, unknown>) => i18n.t(`reco:${key}`, options) as string;

function pageOf(data: BenchData, variant: Variant): RecoPageModel | null {
  const page = capturedRecoPage(data);
  if (!page) return null;
  switch (variant) {
    case "filter":
      return recoPageFiltered(page, EXAMPLE_FILTER);
    case "discovery":
      return recoPageExplorationFirst(page);
    case "disabled":
    case "cold":
      return recoPageAs(page, variant);
    case "preparing":
      return { state: "warming", generating: true, refining: false, rows: [] };
    case "empty":
      return { state: "ready", generating: false, refining: false, rows: [] };
    default:
      return page;
  }
}

/** « Combien de temps avez-vous ? » sur ces titres, à cette heure (minutes depuis minuit). */
export function timeModelOf(data: BenchData, items: readonly MediaItem[], minutes: number, now: number): TimeBudgetModel {
  const picks = timeBudgetPicks({ reco: items });
  const fits = timeBudgetFits(picks, minutes);
  return {
    title: t("mueDiscover:timeTitle"),
    hint: t("mueDiscover:timeHint"),
    time: timeBudgetText(minutes),
    share: timeBudgetShare(minutes),
    ends: t("mueDiscover:timeEnd", { time: timeBudgetEnd(now, minutes) }),
    count: t("mueDiscover:timeCount", { count: fits }),
    picks: picks.map(({ id, item }) => ({ id, title: item.Name ?? "", posterUri: cardOf(data, item).posterUri })),
    fits,
  };
}

function modelOf(data: BenchData, variant: Variant, index: number): ForYouViewProps {
  const nav = navOf(data, "Recommendations");
  const base = { nav, hero: null, shelves: [] as ForYouShelfModel[] };
  if (variant === "loading") return { ...base, status: { kind: "loading", title: t("common:loading") } };
  if (variant === "error") {
    return {
      ...base,
      status: { kind: "error", title: t("reco:loadError"), message: t("reco:tvErrorHint"), primary: { label: t("common:retry"), icon: "refresh" } },
    };
  }
  const page = pageOf(data, variant);
  const scene = tvRecoScene(page ?? undefined);
  const titles = recoSceneOf(data, scene);
  const external = variant === "absent";
  const shelves = tvRecoShelves(page ?? undefined, { scene, external });
  const notice = tvRecoNotice(page ?? undefined, shelves);
  if (notice === "preparing") {
    return { ...base, status: { kind: "loading", title: t("reco:tvPreparingTitle"), message: t("reco:generatingHint") } };
  }
  if (!page || (shelves.length === 0 && titles.length === 0)) {
    return { ...base, status: { kind: "empty", title: t("reco:tvEmptyTitle"), message: t("reco:tvEmpty") } };
  }
  const shown = titles[Math.min(index, titles.length - 1)];
  return {
    ...base,
    hero: shown ? heroOf(data, shown.item, { items: titles.map((title) => title.item), reason: recoLeadOf(shown.reco, tReco, i18n.language) ?? "", press: "detail" }) : null,
    time: timeModelOf(data, data.list("movies", 60), 100, 20 * 60 + 34),
    shelves: external ? recoShelvesWithAbsentOf(data, shelves) : recoShelvesOf(data, shelves),
    notice: notice === "disabled" ? { kind: "disabled", text: t("reco:tvDisabledHint") } : notice === "cold" ? { kind: "cold", text: t("reco:tvColdHint") } : null,
    filter: variant === "filter" ? recoFilterOf(EXAMPLE_FILTER) : null,
  };
}

const NOTHING = () => undefined;

function ForYouScene({ data, variant }: { data: BenchData; variant: Variant }) {
  // La langue du banc : les textes se retraduisent quand elle change.
  const lang = useTranslation().i18n.language;
  const [index, setIndex] = useState(0);
  // eslint-disable-next-line react-hooks/exhaustive-deps -- `lang` : les textes se relisent dans i18n
  const model = useMemo(() => modelOf(data, variant, index), [data, variant, index, lang]);
  return <ForYouView {...model} onPressHero={setIndex} onLongPressHero={NOTHING} onLongPressCard={useCallback(NOTHING, [])} />;
}

const scene = (id: string, label: string, variant: Variant, focusKeys: string[] = []): BenchScene => ({
  id: `pour-vous/${id}`,
  group: "Pour vous",
  label,
  focusKeys,
  settleMs: 1600,
  render: (data) => <ForYouScene data={data} variant={variant} />,
});

export const FOR_YOU_SCENES: BenchScene[] = [
  scene("defaut", "Scène, temps et étagères (page réelle)", "default", ["hero:primary", "hero:3", "time:slider", "timePick:4", "forYou:0", "forYou:3", "inLibrary:1"]),
  scene("a-demander", "Titres hors bibliothèque, à demander (garde Vigie ouverte)", "absent", ["forYou:0", "forYou:1", "forYou:2"]),
  scene("filtre", "Filtre de plateformes (exemple)", "filter", ["filter:remove", "forYou:0"]),
  scene("decouverte", "Découverte en tête (exemple)", "discovery", ["exploration:0", "exploration:2"]),
  scene("desactive", "Recommandations désactivées (exemple)", "disabled", ["hero:primary", "trending:0"]),
  scene("froid", "Démarrage à froid (exemple)", "cold", ["hero:primary", "trending:1"]),
  scene("preparation", "En préparation (exemple)", "preparing"),
  scene("vide", "Rien à recommander (exemple)", "empty"),
  scene("chargement", "Chargement", "loading"),
  scene("erreur", "Erreur", "error", ["status:primary"]),
];
