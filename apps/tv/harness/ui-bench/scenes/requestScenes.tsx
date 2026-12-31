import { useEffect, useMemo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { i18n, type MyTitle } from "@tentacle-tv/shared";
import { requestRowKey } from "@tentacle-tv/tv-core";
import { ProgressPie } from "../../../src/redesign/brand/ProgressPie";
import { REQUESTS_DOCK_HEIGHT, REQUESTS_DOCK_KEY, RequestsDock } from "../../../src/redesign/requests/RequestsDock";
import { RequestsView } from "../../../src/redesign/screens/requests/RequestsView";
import { HomeView } from "../../../src/redesign/screens/home/HomeView";
import { colors, fonts } from "../../../src/redesign/theme/tokens";
import type { ArrivalReading } from "../../../src/redesignWiring/vigie/arrivalModels";
import { requestItemModel } from "../../../src/redesignWiring/vigie/requestModels";
import type { BenchData } from "../data/benchData";
import { benchNav } from "../data/navModels";
import { benchAllStates, benchLong, benchOne, benchTwo } from "../data/requestModels";
import { heroOf } from "../data/screenModels";
import { heroItems, rowsOf } from "./homeScenes";
import type { BenchScene } from "./types";
import { ENCRE } from "../data/encre";

/**
 * Les demandes en cours (contrat `titles.mine`), sur des titres FACTICES : l'entrée dans le bloc du profil — une
 * demande, plusieurs, aucune —, repliée et ouverte ; la page avec chaque état, une longue liste, vide, en chargement ;
 * une demande qui sort ; le camembert seul. Les mots passent par les mêmes fonctions que l'app
 * (`redesignWiring/vigie/requestModels`).
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;

/** L'accueil, sa navigation et l'aperçu des demandes (`titles` : `null` = pas encore lus). */
function Home({ data, titles, expanded }: { data: BenchData; titles: MyTitle[] | null; expanded: boolean }) {
  const rows = useMemo(() => rowsOf(data), [data]);
  const hero = useMemo(() => {
    const items = heroItems(data);
    return items[0] ? heroOf(data, items[0], { items }) : null;
  }, [data]);
  const nav = {
    ...benchNav(data, "Home", { expanded, libraries: data.snapshot.libraries.length }),
    accessory: { height: REQUESTS_DOCK_HEIGHT, node: <RequestsDock label={t("requests:dockLabel")} count={titles?.length ?? 0} /> },
  };
  return (
    <HomeView nav={nav} hero={hero} rows={rows} />
  );
}

/** La page « Mes demandes », la barre à gauche (`titles` : `null` = pas encore lus). */
export function RequestsPage({ data, titles, reading }: { data: BenchData; titles: MyTitle[] | null; reading?: ArrivalReading }) {
  const nav = {
    ...benchNav(data, "Requests", { libraries: data.snapshot.libraries.length }),
    accessory: { height: REQUESTS_DOCK_HEIGHT, node: <RequestsDock label={t("requests:dockLabel")} count={titles?.length ?? 0} /> },
  };
  return (
    <RequestsView
      nav={nav}
      title={t("requests:dockLabel")}
      note={t("requests:panelNote")}
      items={titles?.map((title) => requestItemModel(title, t, reading)) ?? null}
      loadingText={t("requests:loading")}
      empty={{ message: t("requests:empty"), actionLabel: t("common:browseLibraries") }}
    />
  );
}

/** Une demande arrive (elle sort de la liste), puis revient (elle entre) — toutes les 2,5 s. */
function ExitScene({ data }: { data: BenchData }) {
  const all = useMemo(() => benchAllStates(data), [data]);
  const [arrived, setArrived] = useState(false);
  useEffect(() => {
    const timer = setInterval(() => setArrived((value) => !value), 2500);
    return () => clearInterval(timer);
  }, []);
  const titles = arrived ? all.filter((title) => title.state !== "importing") : all;
  return <RequestsPage data={data} titles={titles} />;
}

/** Le camembert seul : chaque avancement, deux tailles, sur la scène et sur le blanc d'un focus. */
function PieBrick() {
  const values = [null, 0, 8, 42, 76, 100];
  return (
    <View style={styles.brick}>
      {[34, 56].map((size) => (
        <View key={size} style={styles.pies}>
          {values.map((value) => <ProgressPie key={`${size}-${value}`} percent={value} size={size} />)}
        </View>
      ))}
      <View style={[styles.pies, styles.white]}>
        {values.map((value) => <ProgressPie key={`dark-${value}`} percent={value} size={34} dark />)}
      </View>
      <Text style={styles.caption}>null · 0 · 8 · 42 · 76 · 100</Text>
    </View>
  );
}

/* Les clés des titres factices sont fixes (`requestModels` du banc) : la planche passe ces lignes en revue. */
const ROWS = [requestRowKey("tv:9000"), requestRowKey("movie:9001"), requestRowKey("movie:9002")];
const SETTLE = 1600;
const G = "Demandes en cours";

export const REQUEST_SCENES: BenchScene[] = [
  { id: "demandes/rail-plusieurs", group: G, label: "Rail ouvert — plusieurs demandes (éventail, nombre)", focusKeys: [REQUESTS_DOCK_KEY, "nav:Settings"], settleMs: SETTLE, render: (data) => <Home data={data} titles={benchAllStates(data)} expanded /> },
  { id: "demandes/rail-replie", group: G, label: "Rail replié — plusieurs demandes", settleMs: SETTLE, render: (data) => <Home data={data} titles={benchAllStates(data)} expanded={false} /> },
  { id: "demandes/rail-deux", group: G, label: "Rail ouvert — deux demandes", focusKeys: [REQUESTS_DOCK_KEY], settleMs: SETTLE, render: (data) => <Home data={data} titles={benchTwo(data)} expanded /> },
  { id: "demandes/rail-une", group: G, label: "Rail ouvert — une seule demande", focusKeys: [REQUESTS_DOCK_KEY], settleMs: SETTLE, render: (data) => <Home data={data} titles={benchOne(data)} expanded /> },
  { id: "demandes/rail-une-repliee", group: G, label: "Rail replié — une seule demande", settleMs: SETTLE, render: (data) => <Home data={data} titles={benchOne(data)} expanded={false} /> },
  { id: "demandes/rail-vide", group: G, label: "Rail ouvert — aucune demande (état discret)", focusKeys: [REQUESTS_DOCK_KEY], settleMs: SETTLE, render: (data) => <Home data={data} titles={[]} expanded /> },
  { id: "demandes/rail-vide-replie", group: G, label: "Rail replié — aucune demande", settleMs: SETTLE, render: (data) => <Home data={data} titles={[]} expanded={false} /> },
  { id: "demandes/page", group: G, label: "Page — chaque état", focusKeys: ROWS, settleMs: SETTLE, render: (data) => <RequestsPage data={data} titles={benchAllStates(data)} /> },
  { id: "demandes/page-longue", group: G, label: "Page — longue liste (elle défile)", focusKeys: ROWS, settleMs: SETTLE, render: (data) => <RequestsPage data={data} titles={benchLong(data)} /> },
  { id: "demandes/page-une", group: G, label: "Page — une seule demande", focusKeys: [requestRowKey("movie:9000")], settleMs: SETTLE, render: (data) => <RequestsPage data={data} titles={benchOne(data)} /> },
  { id: "demandes/page-sans-affiche", group: G, label: "Page — une demande sans affiche", focusKeys: [requestRowKey("movie:9000")], settleMs: SETTLE, render: (data) => <RequestsPage data={data} titles={benchOne(data).map((title) => ({ ...title, title: "Pirates des Caraïbes : La Malédiction du Black Pearl", imageUrl: null }))} /> },
  { id: "demandes/page-vide", group: G, label: "Page — rien en file d'attente", focusKeys: ["empty:primary"], settleMs: SETTLE, render: (data) => <RequestsPage data={data} titles={[]} /> },
  { id: "demandes/page-chargement", group: G, label: "Page — pas encore lue", settleMs: SETTLE, render: (data) => <RequestsPage data={data} titles={null} /> },
  { id: "demandes/sortie", group: G, label: "Une demande arrivée sort, puis revient (2,5 s)", settleMs: 600, render: (data) => <ExitScene data={data} /> },
  { id: "demandes/camembert", group: G, label: "Le camembert — chaque avancement", settleMs: 600, render: () => <PieBrick /> },
];


const styles = StyleSheet.create({
  brick: { flex: 1, alignItems: "center", justifyContent: "center", gap: 48, backgroundColor: ENCRE.bg },
  pies: { flexDirection: "row", gap: 56, alignItems: "center", padding: 24, borderRadius: 24 },
  white: { backgroundColor: colors.ctaBg },
  caption: { ...fonts.medium, fontSize: 24, color: ENCRE.ink3 },
});
