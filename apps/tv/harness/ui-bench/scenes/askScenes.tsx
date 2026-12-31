import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { View } from "react-native";
import { i18n, titleKey, type MyTitle } from "@tentacle-tv/shared";
import type { CardSize } from "@tentacle-tv/tv-core";
import { CardSizeProvider } from "../../../src/redesign/cards/cardSizeMode";
import type { AbsentModel, CardModel } from "../../../src/redesign/cards/cardTypes";
import { FocusBindingProvider, type FocusBinding } from "../../../src/redesign/focus/focusBinding";
import { ForYouView } from "../../../src/redesign/screens/forYou/ForYouView";
import { NoticeToast, type NoticeModel } from "../../../src/redesign/screens/overlays/NoticeToast";
import { SeasonsSheet } from "../../../src/redesign/screens/requests/SeasonsSheet";
import { ActionSheetView } from "../../../src/redesign/screens/sheet/ActionSheetView";
import { absentCard, tmdbPosterUri } from "../../../src/redesignWiring/cards/absentCards";
import { absentArrived, absentOf } from "../../../src/redesignWiring/vigie/absentStates";
import { seasonsSheet, t } from "../data/absentModels";
import type { BenchData } from "../data/benchData";
import { navOf } from "../data/screenModels";
import type { BenchScene } from "./types";

/**
 * DEMANDER un titre depuis « Pour vous », état par état : la carte d'une
 * recommandation que la bibliothèque n'a pas, visée et ouverte, avant et après
 * OK, et ce qui se pose dessus (l'avis, le volet, les saisons). Les cas pénibles
 * d'abord : un titre très long, sans affiche, sans résumé. Titres réels ou
 * factices, états d'exemple : le banc ne demande jamais rien.
 */

const OVERVIEW = "Un ancien agent reprend du service pour retrouver sa fille, enlevée par ceux qu'il croyait avoir semés. De ville en ville, il remonte la piste d'un réseau dont personne n'ose dire le nom, et découvre que son propre passé en tient les ficelles. Il lui reste une nuit pour choisir son camp.";
const LONG_TITLE = "Pirates des Caraïbes : La Malédiction du Black Pearl et le Secret du coffre maudit";
const POSTER = "/8dAzRcrzSqRd5FjLNJ7Bw92Kod4.jpg";
const REASON = "Parce que vous avez aimé Le Prestige";

const mine = (state: MyTitle["state"], percent: number | null = null): MyTitle => ({
  key: titleKey("movie", 1), mediaType: "movie", tmdbId: 1, title: "", year: null, imageUrl: null, seasons: null, state, percent, etaSeconds: null,
});

interface Ask {
  id: string;
  label: string;
  title?: string;
  /** Sans affiche ; ou une adresse qui ne répond pas. */
  poster?: null | string;
  overview?: null;
  /** L'état du titre ; absent : à demander. */
  absent?: () => AbsentModel;
  /** La phrase au focus : ce que fait OK, ou la raison. */
  note?: "request" | "seasons" | "reason";
}

const other = () => absentOf(t, undefined, { badge: { label: i18n.language.startsWith("fr") ? "Demandé" : "Requested", tone: "info" }, request: null });

const ASKS: Ask[] = [
  { id: "libre", label: "à demander", note: "request" },
  { id: "serie", label: "une série, ses saisons", title: "One-Punch Man", note: "seasons" },
  { id: "raison", label: "rien à demander : sa raison", note: "reason" },
  { id: "titre-long", label: "un titre très long", title: LONG_TITLE, note: "request" },
  { id: "sans-image", label: "sans affiche", poster: null, note: "request" },
  { id: "image-morte", label: "une affiche qui ne se lit pas", poster: "https://127.0.0.1:9/affiche.jpg", note: "request" },
  { id: "sans-resume", label: "sans résumé", overview: null, note: "request" },
  { id: "attente", label: "demandé : en attente", absent: () => absentOf(t, mine("pending"), null) },
  { id: "en-route", label: "demandé : en route", absent: () => absentOf(t, mine("arriving", 42), null) },
  { id: "bloque", label: "demandé : bloqué", absent: () => absentOf(t, mine("blocked"), null) },
  { id: "arrive", label: "arrivé", absent: () => absentArrived(t) },
  { id: "attente-sans-image", label: "demandé, sans affiche", poster: null, absent: () => absentOf(t, mine("pending"), null) },
  { id: "attente-image-morte", label: "demandé, affiche illisible", poster: "https://127.0.0.1:9/affiche.jpg", absent: () => absentOf(t, mine("pending"), null) },
  { id: "autre", label: "demandé par un autre", absent: other },
];

function askCard(ask: Ask, at: number): CardModel {
  const state = ask.absent?.() ?? absentOf(t, undefined, null);
  const note = ask.note === "request" ? t("requests:hintRequest") : ask.note === "seasons" ? t("requests:hintSeasons") : ask.note === "reason" ? REASON : undefined;
  return {
    ...absentCard({
      id: `absent:movie:${at}`,
      title: ask.title ?? "Taken",
      year: 2008,
      posterUri: ask.poster === null ? undefined : ask.poster ?? tmdbPosterUri(POSTER),
      absent: { ...state, inColor: true, overview: ask.overview === null ? undefined : OVERVIEW },
    }),
    focusNote: note,
  };
}

/** La rangée : le titre à demander, puis tous les autres états au repos. */
function AskPage({ data, ask, size = "normal", overlay }: { data: BenchData; ask: Ask; size?: CardSize; overlay?: React.ReactNode }) {
  const nav = useMemo(() => navOf(data, "Recommendations"), [data]);
  const cards = useMemo(() => [ask, ...ASKS.filter((one) => one.id !== ask.id)].map(askCard), [ask]);
  const shelves = useMemo(() => [{ key: "forYou", title: i18n.t("reco:rows.forYou", { defaultValue: "Pour vous" }) as string, variant: "poster" as const, cards }], [cards]);
  return (
    <CardSizeProvider size={size}>
      <ForYouView nav={nav} hero={null} shelves={shelves} onLongPressCard={() => undefined} />
      {overlay}
    </CardSizeProvider>
  );
}

const LIBRE = ASKS[0];
const PENDING = ASKS.find((ask) => ask.id === "attente") as Ask;
const FREE_AFTER = { ...PENDING, id: "libre" };

/** OK sur un film : il est demandé et l'avis paraît, puis tout recommence (2,5 s). À filmer (`--film`). */
function AskedLive({ data }: { data: BenchData }) {
  const [asked, setAsked] = useState(false);
  useEffect(() => {
    const timer = setInterval(() => setAsked((now) => !now), 2500);
    return () => clearInterval(timer);
  }, []);
  return <AskPage data={data} ask={asked ? FREE_AFTER : LIBRE} overlay={<NoticeToast notice={asked ? sent() : null} />} />;
}

type TvNode = View & { requestTVFocus?: () => void };

/**
 * Le titre demandé QUITTE la rangée sous le vrai focus : la carte s'ouvre, part à
 * 1,8 s, et le focus va où l'app le rend — à la carte qui a pris sa place, ou
 * nulle part (`stray`). Rien ne doit rester ouvert dans le vide. Focus natif
 * (`--focus=none`). `at` : la carte qui part ; `focusAt` : celle qui a le focus.
 */
function LeavingLive({ data, at, focusAt = at, stray = false }: { data: BenchData; at: number; focusAt?: number; stray?: boolean }) {
  const [gone, setGone] = useState(false);
  const nodes = useRef(new Map<string, TvNode>()).current;
  const bindings = useRef(new Map<string, FocusBinding>()).current;
  const bind = useCallback((key: string): FocusBinding | undefined => {
    if (!key.startsWith("forYou:") && key !== "nav:Recommendations") return undefined;
    const known = bindings.get(key) ?? { ref: (node: View | null) => { if (node) nodes.set(key, node as TvNode); else nodes.delete(key); } };
    bindings.set(key, known);
    return known;
  }, [bindings, nodes]);
  useEffect(() => {
    const focus = (key: string) => nodes.get(key)?.requestTVFocus?.();
    const timers = [
      setTimeout(() => focus(`forYou:${focusAt}`), 300),
      setTimeout(() => setGone(true), 1800),
      setTimeout(() => focus(stray ? "nav:Recommendations" : `forYou:${focusAt > at ? focusAt - 1 : at}`), 1850),
    ];
    return () => timers.forEach(clearTimeout);
  }, [nodes, at, focusAt, stray]);
  const nav = useMemo(() => navOf(data, "Recommendations"), [data]);
  const shelves = useMemo(() => {
    const cards = ASKS.slice(0, 8).map((ask, i) => ({ ...askCard(ask, i), title: `${i + 1}. ${ask.title ?? "Taken"}` }));
    return [{ key: "forYou", title: "Pour vous", variant: "poster" as const, cards: gone ? cards.filter((_, i) => i !== at) : cards }];
  }, [gone, at]);
  return <FocusBindingProvider bind={bind}><ForYouView nav={nav} hero={null} shelves={shelves} /></FocusBindingProvider>;
}

const sent = (): NoticeModel => ({ id: 2, kind: "success", title: t("cards:requestSent"), text: t("requests:followHere") });
const refused = (): NoticeModel => ({ id: 3, kind: "error", title: t("cards:requestFailed"), text: "Vous avez atteint votre limite de demandes pour cette semaine. Elle se renouvelle lundi." });

const header = (title: string, uri?: string) => ({ title, subtitle: `2008 · ${t("cards:notInLibrary")}`, imageUri: uri });
const ACTIONS = () => [
  { kind: "request" as const, name: "Demander", label: "Demander" },
  { kind: "dismiss" as const, name: t("cards:dismiss"), label: t("cards:dismiss") },
];

const group = "Demander depuis Pour vous";
const scene = (id: string, label: string, focusKeys: string[], render: BenchScene["render"]): BenchScene => ({ id: `demander/${id}`, group, label, focusKeys, settleMs: 2200, render });

export const ASK_SCENES: BenchScene[] = [
  ...ASKS.map((ask) => scene(ask.id, `La carte visée — ${ask.label}`, ["forYou:0"], (data) => <AskPage data={data} ask={ask} />)),
  ...(["small", "large"] as const).flatMap((size) => ["titre-long", "attente"].map((id) => {
    const ask = ASKS.find((one) => one.id === id) as Ask;
    return scene(`${id}-${size}`, `${ask.label} · ${size}`, ["forYou:0"], (data) => <AskPage data={data} ask={ask} size={size} />);
  })),
  scene("envoyee", "Demandé, et l'avis", ["forYou:0"], (data) => <AskPage data={data} ask={FREE_AFTER} overlay={<NoticeToast notice={sent()} />} />),
  scene("refusee", "Refusé, et pourquoi", ["forYou:0"], (data) => <AskPage data={data} ask={LIBRE} overlay={<NoticeToast notice={refused()} />} />),
  scene("volet", "Le volet : demander", ["sheet:action:request"], (data) => (
    <AskPage data={data} ask={LIBRE} overlay={<ActionSheetView header={header("Taken", tmdbPosterUri(POSTER))} actions={ACTIONS()} rating={null} />} />
  )),
  scene("volet-long", "Le volet : titre long, sans affiche", ["sheet:action:request"], (data) => (
    <AskPage data={data} ask={LIBRE} overlay={<ActionSheetView header={header(LONG_TITLE)} actions={ACTIONS()} rating={null} />} />
  )),
  scene("saisons", "Le volet des saisons", ["sheet:season:1", "sheet:apply"], (data) => <AskPage data={data} ask={ASKS[1]} overlay={<SeasonsSheet sheet={seasonsSheet("ready", [1])} />} />),
  { ...scene("depart", "Le titre demandé quitte la rangée sous le focus", [], (data) => <LeavingLive data={data} at={1} />), settleMs: 4000 },
  { ...scene("depart-ailleurs", "Il la quitte, et le focus part à la barre", [], (data) => <LeavingLive data={data} at={1} stray />), settleMs: 4000 },
  { ...scene("depart-voisine", "Il part pendant qu'on regarde sa voisine de droite", [], (data) => <LeavingLive data={data} at={1} focusAt={2} />), settleMs: 4000 },
  scene("en-direct", "OK : à demander, puis demandé (à filmer)", ["forYou:0"], (data) => <AskedLive data={data} />),
];
