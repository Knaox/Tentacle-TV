/**
 * UN ÉLÉMENT D'UNE EXTENSION, ouvert comme une fiche de l'app : son image d'abord, d'où l'on vient, ses gestes sous le
 * pouce, son parcours, puis tout ce qu'elle en dit. Elle s'ouvre avec ce que la carte touchée savait déjà.
 */
import { memo, useCallback, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Bone, Panel, SkinProvider, Txt, useContentWidth, useKitSize, useLook, useSceneHeight } from "@/kit";
import { FicheBar } from "@/components/detail/FicheBar";
import type { Seed } from "../act/seeds";
import { useViewScope } from "../act/ViewScope";
import { ActionButton, ActionRound } from "../nodes/ActionButton";
import { planPage } from "../nodes/plan";
import { holdItem } from "../pieces/heldItem";
import { JourneyRibbon } from "../pieces/JourneyRibbon";
import type { NodeOf, ViewAction, ViewAddress, ViewDocument } from "../types";
import type { OpenView } from "../view/useView";
import { PageBody } from "./PageBody";
import { PictureScene, useDrift, type SceneFace } from "./ViewScene";
import { ViewHost } from "./ViewHost";

interface ExtensionFicheProps {
  /** Pas encore connue (un lien qu'on suit) : la fiche est déjà là, avec ce que la carte savait. */
  address: ViewAddress | null;
  view: OpenView;
  seed: Seed | null;
}

const BLANK: ViewDocument = { title: "", subtitle: null, toolbar: [], body: [], width: null, state: {}, open: null, refresh: null } as unknown as ViewDocument;
const NOWHERE: ViewAddress = { pluginId: "", path: "", state: {} };

/** L'en-tête d'une vue qui s'ouvre comme une fiche. */
export const ficheHeader = (doc: ViewDocument): NodeOf<"header"> | null => (doc.body[0]?.kind === "header" && (doc.body[0].image || doc.body[0].backdrop) ? doc.body[0] : null);

export const ExtensionFiche = memo(function ExtensionFiche({ address, view, seed }: ExtensionFicheProps) {
  const { doc } = view;
  const header = doc ? ficheHeader(doc) : null;
  const pictures = [header?.backdrop?.url ?? seed?.backdrop, header?.image?.url ?? seed?.image].filter((url): url is string => !!url);
  const look = useLook({ id: pictures[pictures.length - 1] ?? "", pictures });
  const title = header?.title ?? doc?.title ?? seed?.title ?? "";
  return (
    <SkinProvider face={look}>
      <ViewHost address={address ?? NOWHERE} view={view} place="page">
        <Body doc={doc} header={header} view={view} seed={seed} />
        <Bar title={title} header={header} face={look} />
      </ViewHost>
    </SkinProvider>
  );
});

function Bar({ title, header, face }: { title: string; header: NodeOf<"header"> | null; face: ReturnType<typeof useLook> }) {
  const { pane } = useViewScope();
  const more = useCallback(() => {
    if (header) holdItem({ pane, title: header.title, note: header.subtitle ?? header.eyebrow, image: header.image?.url, badges: header.badges, open: null, primary: null, actions: header.actions, at: "n.0", from: undefined });
  }, [header, pane]);
  return <FicheBar title={title} face={face} onMore={header && header.actions.length > 0 ? more : undefined} />;
}

/** Les bascules et la note, en rond ; le reste, avec son mot. Un geste qui défait ne se montre que dans « ⋯ ». */
function sortActions(actions: readonly ViewAction[]) {
  const lead = actions.find(({ tone }) => tone === "primary") ?? null;
  const rounds = actions.filter((action) => action !== lead && action.do.kind === "title" && ["watchlist", "like", "rate"].includes(action.do.act));
  const others = actions.filter((action) => action !== lead && !rounds.includes(action) && action.tone !== "danger");
  return { lead, rounds, others };
}

const faceOf = (header: NodeOf<"header"> | null, seed: Seed | null): SceneFace => (header === null ? {
  title: seed?.title ?? "", meta: [], badges: seed?.badges ?? [], backdrop: seed?.backdrop, poster: seed?.image,
} : {
  title: header.title, logo: header.logo?.url, eyebrow: header.eyebrow ?? null, meta: header.subtitle && !header.eyebrow ? [header.subtitle, ...header.meta] : header.meta, badges: header.badges,
  // Le fond ne vient pas toujours avec la vue : celui de la carte tient sa place.
  backdrop: header.backdrop?.url || seed?.backdrop, poster: header.image?.url || seed?.image,
});

const NO_ACTIONS: readonly ViewAction[] = [];

/**
 * Une seule scène, du doigt posé à la vue arrivée : l'image de la carte y reste, ses précisions s'ajoutent. Deux scènes, et
 * l'affiche disparaissait un quart de seconde quand la vue venait remplacer l'attente.
 */
function Body({ doc, header, view, seed }: { doc: ViewDocument | null; header: NodeOf<"header"> | null; view: OpenView; seed: Seed | null }) {
  const { pad } = useKitSize();
  const face = useMemo(() => faceOf(header, seed), [header, seed]);
  const height = useSceneHeight(face.backdrop ? "film" : "poster");
  const room = useContentWidth();
  const drift = useDrift();
  const plan = useMemo(() => planPage(doc?.body ?? [], true), [doc]);
  const { refresh } = view;
  const { lead, rounds, others } = useMemo(() => sortActions(header?.actions ?? NO_ACTIONS), [header]);
  // Le dernier bouton partage sa ligne avec les ronds s'il y garde un mot entier ; sinon ils ont la leur.
  const shared = others.length > 0 && rounds.length > 0 && room - rounds.length * 60 >= 196;
  const at = "n.0";
  const journey = header?.journey ?? null;
  const text = header?.text ?? null;
  const scene = (
    <PictureScene face={face} height={height} artStyle={drift} max={pad ? 116 : 96} waiting={!face.backdrop && !face.poster}>
      {pad ? (
        <>
          {text ? <Txt kind="lead" tone="ink2" lines={3} style={st.story}>{text}</Txt> : null}
          {journey ? <JourneyRibbon journey={journey} named style={st.padJourney} /> : null}
          <View style={st.padActions}>
            {lead ? <ActionButton action={lead} at={at} lead glass hushed /> : null}
            {others.map((action) => <ActionButton key={action.id} action={action} at={at} glass hushed />)}
            {rounds.length > 0 ? <View style={st.padRounds}>{rounds.map((action) => <ActionRound key={action.id} action={action} at={at} glass />)}</View> : null}
          </View>
        </>
      ) : null}
    </PictureScene>
  );
  const under = header === null ? <Waiting /> : pad ? null : (
    <View style={st.under}>
      {lead ? <ActionButton action={lead} at={at} lead wide size="big" hushed /> : null}
      {journey ? <Panel loose style={st.journey}><JourneyRibbon journey={journey} named /></Panel> : null}
      {others.length + rounds.length > 0 ? (
        <View style={st.actions}>
          {others.map((action, rank) => <View key={action.id} style={rank === others.length - 1 && shared ? st.share : st.whole}><ActionButton action={action} at={at} wide hushed /></View>)}
          {rounds.length > 0 ? <View style={shared ? st.rounds : st.roundsAlone}>{rounds.map((action) => <ActionRound key={action.id} action={action} at={at} />)}</View> : null}
        </View>
      ) : null}
      {text ? <Txt kind="lead" tone="ink2">{text}</Txt> : null}
    </View>
  );
  return <PageBody doc={doc ?? BLANK} plan={plan} onRefresh={() => refresh(true)} onFace={noFace} scene={scene} lead={under} />;
}
const noFace = () => undefined;

/** Les places de ce qui va venir, sous l'image. */
function Waiting() {
  const { t } = useTranslation("extensionViews");
  return (
    <View style={st.waiting}>
      <View accessible accessibilityLabel={t("loading")}><Bone height={56} radius={28} /></View>
      <Bone height={14} radius={7} rank={1} /><Bone height={14} radius={7} width="84%" rank={2} /><Bone height={14} radius={7} width="60%" rank={3} />
    </View>
  );
}

const st = StyleSheet.create({
  whole: { width: "100%" },
  share: { flex: 1 },
  rounds: { flexDirection: "row", gap: 10 },
  roundsAlone: { width: "100%", flexDirection: "row", justifyContent: "space-evenly" },
  story: { maxWidth: 600, marginTop: 12 },
  padJourney: { maxWidth: 520, marginTop: 18 },
  padActions: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 20 },
  padRounds: { flexDirection: "row", gap: 8 },
  under: { gap: 14, marginBottom: 26 },
  journey: { paddingVertical: 16 },
  actions: { flexDirection: "row", flexWrap: "wrap", alignItems: "center", gap: 10 },
  waiting: { gap: 14 },
});
