import { useEffect, useMemo, useState } from "react";
import { Image, StyleSheet, View } from "react-native";
import { i18n } from "@tentacle-tv/shared";
import {
  HERO_STAGE_KEY, TrailerPreviewProvider, usePreviewZoneState, usePreviewZoneStore, type PreviewZoneRenderer,
} from "../../../src/redesign/cards/trailerPreviewPort";
import { PreviewStage } from "../../../src/redesign/previewZone/PreviewStage";
import { HomeView } from "../../../src/redesign/screens/home/HomeView";
import type { BenchData } from "../data/benchData";
import { heroOf, navOf, stripOf } from "../data/screenModels";
import { heroItems, rowsOf } from "./homeScenes";
import type { BenchScene } from "./types";

/**
 * La bande-annonce de la SCÈNE : la vraie scène de l'app (`PreviewStage`), et
 * pour vidéo l'image d'un AUTRE titre, cernée de blanc. Ce qu'on juge : la
 * vidéo entière, en 16:9, calée à droite, sous le même voile que l'image ; le
 * texte et la bande lisibles ; les raccourcis en haut à droite.
 */
const PLAYING = { paused: false, muted: false };

function stageWith(uri: string | undefined): PreviewZoneRenderer {
  return function HeroStage({ stage }) {
    const store = usePreviewZoneStore();
    return store && stage?.hero ? <HeroVideo store={store} rect={stage.hero} uri={uri} /> : null;
  };
}

function HeroVideo({ store, rect, uri }: {
  store: NonNullable<ReturnType<typeof usePreviewZoneStore>>;
  rect: NonNullable<Parameters<typeof PreviewStage>[0]["rect"]>;
  uri: string | undefined;
}) {
  const { focused } = usePreviewZoneState(store);
  const [live, setLive] = useState<string | null>(null);
  useEffect(() => store.setInfo({ model: null, watching: live }), [store, live]);
  return (
    <PreviewStage
      rect={rect}
      subjectKey={HERO_STAGE_KEY}
      video={<View style={[StyleSheet.absoluteFill, styles.video]}>{uri ? <Image source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" /> : null}</View>}
      videoShown={focused}
      remote={PLAYING}
      onLiveChange={setLive}
    />
  );
}

function HomeTrailer({ data }: { data: BenchData }) {
  const items = useMemo(() => heroItems(data), [data]);
  const rows = useMemo(() => rowsOf(data), [data]);
  const nav = useMemo(() => navOf(data, "Home"), [data]);
  const other = items[2] ? heroOf(data, items[2]).backdropUri : undefined;
  const zone = useMemo(() => stageWith(other), [other]);
  const hero = useMemo(
    () => (items[0] ? { ...heroOf(data, items[0], i18n.t("common:resumeWatching"), { index: 0, count: items.length }), strip: stripOf(data, items) } : null),
    [data, items],
  );
  if (!hero) return null;
  return (
    <TrailerPreviewProvider zone={zone}>
      <HomeView nav={nav} hero={hero} rows={rows} palette={hero.palette} />
    </TrailerPreviewProvider>
  );
}

export const HOME_TRAILER_SCENE: BenchScene = {
  id: "accueil/bande-annonce",
  group: "Accueil",
  label: "La bande-annonce derrière la scène (image d'un autre titre)",
  focusKeys: ["hero:primary"],
  settleMs: 2200,
  render: (data) => <HomeTrailer data={data} />,
};

const styles = StyleSheet.create({
  video: { borderWidth: 6, borderColor: "#ffffff" },
});
