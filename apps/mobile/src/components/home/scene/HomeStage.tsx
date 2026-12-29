import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import { useCorePrefetch } from "@tentacle-tv/api-client";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";
import { Pips, ResumeShelf, ScenePager, useResumeShelf, useSceneHeight, type ResumeItem } from "@/kit";
import { useHeaderFace } from "@/kit/shell/shellStore";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { usePhrases } from "@/components/titles/usePhrases";
import { whyText } from "@/components/titles/words";
import { titleOfCard } from "@/title/titleAsks";
import { openTitleSheet } from "@/title/titleSheetStore";
import { titleSheetIntent } from "@/title/useTitleGestures";
import { haptic } from "@/utils/haptics";
import { pageOf, sameBanner, scenePages } from "./scenePages";
import { SceneSlide } from "./SceneSlide";
import type { DressedScene } from "./useSceneFaces";
import { useSceneMarks } from "./useSceneMarks";

interface ShelfItem extends ResumeItem {
  scene: SceneTitle;
}

interface HomeStageProps {
  scene: DressedScene;
  onDismiss: (title: SceneTitle) => void;
}

/** Au-delà, les points ne disent plus rien : la fiche choisie, dans la rangée, dit où l'on est. */
const PIPS_MAX = 7;

/**
 * Le haut de l'accueil : les titres qu'on glisse, et « Là où vous en étiez », qui ne font qu'un. Toucher une fiche de la rangée la CHOISIT,
 * la scène passe à elle ; la toucher encore, ou « Reprendre », la lance. Comme au bureau (`home/scene/strip.rs`).
 */
export const HomeStage = memo(function HomeStage({ scene: { model: served, faces }, onDismiss }: HomeStageProps) {
  const { t } = useTranslation();
  const { room } = useResumeShelf();
  const height = useSceneHeight("hero");
  const [chosen, setChosen] = useState<{ id: string | null; page: number }>({ id: null, page: 0 });
  const place = useSharedValue(0);
  const [banner, setBanner] = useState(served);
  if (banner !== served) {
    setBanner(served);
    if (!sameBanner(banner, served)) setChosen({ id: null, page: 0 });
  }
  const { model, is, press } = useSceneMarks(served, chosen.id);
  const { titles, resume, follows } = model;
  const pages = useMemo(() => scenePages(model), [model]);
  const at = pageOf(pages, chosen);
  const setPage = useCallback((page: number) => setChosen({ id: pages[page]?.id ?? null, page }), [pages]);
  useHeaderFace("index", faces[at]);

  const whys = usePhrases(pages.map(({ reco }) => (reco ? whyText(t, reco.why, reco.reason) : undefined)));
  const shelf = useMemo<ShelfItem[]>(() => resume.map((title) => ({
    key: title.id,
    title: title.name,
    left: title.left ? t("homeMobile:left", { time: title.left }) : "",
    picture: title.thumbUrl,
    still: title.card.resumeFrame,
    progress: title.card.progressPercent / 100,
    spoken: t("homeMobile:resumeSpoken", { title: title.name }),
    scene: title,
  })), [resume, t]);
  const prefetch = useCorePrefetch();
  const onId = pages[at]?.id;
  // Le doigt posé prépare ce que l'appui fera : lancer la fiche choisie, montrer le décor d'une autre ; et la feuille de l'appui long.
  const aim = useCallback((item: ShelfItem) => {
    if (item.key === onId) aimPlayer(item.key);
    else if (item.scene.backdropUrl) void Image.prefetch(item.scene.backdropUrl);
    void prefetch(titleSheetIntent(item.key));
  }, [prefetch, onId]);
  const choose = useCallback((item: ShelfItem) => {
    haptic("select");
    setPage(pages.findIndex(({ id }) => id === item.key));
  }, [pages, setPage]);
  const shelved = shelf.length > 0;
  const foot = !follows && titles.length > 1
    ? <View style={st.pips}><Pips count={titles.length} place={place} label={t("homeMobile:sceneTitles", { count: titles.length })} /></View>
    : null;
  const bottom = shelved ? room : undefined;
  return (
    <View>
      <ScenePager
        items={pages} faces={faces} keyOf={keyOf} page={at} onPage={setPage} place={place} height={height}
        render={(title, artStyle, index) => (
          <SceneSlide
            title={title} why={whys[index]} artStyle={artStyle} height={height} bottom={bottom} foot={index < titles.length ? foot : null}
            watched={is(title, "watched")} listed={is(title, "watchlist")} liked={is(title, "favorite")}
            onMark={press} onDismiss={onDismiss}
          />
        )}
      />
      {shelved ? (
        <ResumeShelf
          title={t("homeMobile:resumeTitle")} items={shelf} place={place} pages={follows && pages.length <= PIPS_MAX ? pages.length : 0}
          current={shelf.findIndex(({ key }) => key === onId)}
          onPressIn={aim} onPress={choose} onPlay={play} onLongPress={hold} holdLabel={t("homeMobile:moreGestures")}
        />
      ) : null}
    </View>
  );
});

const keyOf = (title: SceneTitle) => title.id;
const play = (item: ShelfItem) => openPlayer(item.key);
const hold = (item: ShelfItem) => openTitleSheet(titleOfCard(item.scene.card));

const st = StyleSheet.create({ pips: { marginTop: 18 } });
