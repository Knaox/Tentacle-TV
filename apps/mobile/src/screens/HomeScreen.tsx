import { useCallback, useMemo } from "react";
import { StyleSheet } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useReportScreenToBootIntro } from "@tentacle-tv/brand-intro-native";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";
import { Gutter, PageBelow, SkinProvider, useKitSize, useLook, useSceneHeight } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { PageRefresh } from "@/kit/navigation/PageRefresh";
import { toast } from "@/kit/shell";
import { HomeNotice } from "@/components/home/HomeNotice";
import { HomeRow } from "@/components/home/HomeRow";
import { useNearRows } from "@/components/home/useNearRows";
import type { HomeRowsModel } from "@tentacle-tv/core/generated/HomeRowsModel";
import { HomeStage } from "@/components/home/scene/HomeStage";
import { HomeStageWaiting } from "@/components/home/scene/HomeStageWaiting";
import { useDressedScene } from "@/components/home/scene/useSceneFaces";
import { densityOf } from "@/components/titles/LibraryCard";
import { useViewLanguage } from "@/extensionViews/view/client";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { WtHomeStrip } from "@/watchTogether/entry/WtHomeStrip";

const SCENE = { domain: "library", type: "homeScene" } as const;
/** Les rangées d'une extension comprises, même celles que le compte n'a jamais réglées. */
const rowsIn = (lang: string) => ({ domain: "library", type: "homeRows", extensions: lang }) as const;
const NONE: HomeRowsModel["rows"] = [];

/**
 * L'ACCUEIL. En haut, la scène : les titres qu'on glisse et « Là où vous en étiez » ne font qu'un. Dessous, les rangées du
 * compte, dans son ordre, chacune lue à son approche. Tout vient du moteur ; l'écran dessine.
 */
export function HomeScreen() {
  return <SkinProvider face={useLook(THEME)}><Home /></SkinProvider>;
}

/** Sans image à l'écran, la page porte le thème. */
const THEME = { id: "" };

function Home() {
  const { t } = useTranslation();
  const { pad } = useKitSize();
  const sceneQuery = useCoreQuery(SCENE);
  const rowsQuery = useCoreQuery(rowsIn(useViewLanguage()));
  const served = sceneQuery.data ?? null;
  const scene = useDressedScene(served?.titles.length ? served : null);

  const all = rowsQuery.data?.rows ?? NONE;
  // « Reprendre » est dans la scène ; sans scène (aucune image), elle redevient une rangée.
  const rows = useMemo(() => all.filter(({ source }) => source !== "resume" || served?.holdsResume === false), [all, served]);
  const scrolled = useSharedValue(0);
  const sceneHeight = useSceneHeight("hero");
  // Tant que la scène n'a pas répondu, sa place est tenue ; sans elle, les rangées ont tout l'écran.
  const near = useNearRows(rows, scrolled, served?.titles.length === 0 || sceneQuery.status === "refused" ? 0 : sceneHeight);
  const onScrollY = useCallback((y: number) => {
    "worklet";
    scrolled.value = y;
  }, [scrolled]);

  const dismiss = useCoreGesture({
    ask: ({ reco }: SceneTitle) => ({ domain: "discovery", type: "recoFeedback", itemKey: reco?.key ?? "", action: "dismissed" }),
    show: ({ id }, cache) => cache.patch(SCENE, (view) => ({ ...view, titles: view.titles.filter((title) => title.id !== id) })),
    done: () => toast({ text: t("homeMobile:dismissed"), icon: "check-bold" }),
    refused: () => toast({ text: t("homeMobile:refused"), icon: "warning_circle-regular" }),
  });
  const { run: onDismiss } = dismiss;

  const renew = useCoreGesture({ ask: () => ({ domain: "library", type: "homeSceneRenew" }) });
  const pull = usePullToRefresh(useCallback(async () => {
    await renew.run(undefined);
    await Promise.all([sceneQuery.reload(), rowsQuery.reload()]);
  }, [renew, sceneQuery, rowsQuery]));

  const refused = sceneQuery.status === "refused" && rowsQuery.status === "refused";
  const waiting = !refused && (sceneQuery.status === "loading" || (served !== null && served.titles.length > 0 && scene === null));
  useReportScreenToBootIntro("/", refused ? "failed" : waiting ? "loading" : "ready");

  const notice = refused ? (sceneQuery.code === "no_session" ? "signedOut" : "refused") : served && served.state !== "ready" ? served.state : null;
  const content = (
    <>
      {/* La lecture de groupe, les invitations, l'autre appareil : rien sans elles. */}
      <WtHomeStrip />
      <Gutter style={pad ? st.firstPad : st.first}>
        {near.rows.map((row) => <HomeRow key={row.key} row={row} density={densityOf(rowsQuery.data?.cardDensity)} chip={near.chip === row.key} onEmpty={near.onEmpty} />)}
      </Gutter>
    </>
  );
  return (
    <ScreenScroll
      onScrollY={onScrollY}
      belowHeader={!waiting && !scene}
      refreshControl={<PageRefresh scene={!!scene} refreshing={pull.refreshing} onRefresh={pull.onRefresh} />}
    >
      {notice ? <HomeNotice kind={notice} onRetry={pull.onRefresh} busy={pull.refreshing} guideUrl={served?.guideUrl ?? null} /> : null}
      {scene ? <HomeStage scene={scene} onDismiss={onDismiss} /> : waiting ? <HomeStageWaiting /> : null}
      {refused ? null : scene || waiting ? <PageBelow>{content}</PageBelow> : content}
    </ScreenScroll>
  );
}

// Une section garde ses distances avec la précédente ; la première, quelle qu'elle soit, commence près du bord de la nappe.
const st = StyleSheet.create({ first: { marginTop: -18 }, firstPad: { marginTop: -22 } });
