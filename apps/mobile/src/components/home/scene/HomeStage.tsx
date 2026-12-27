import { memo, useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCorePrefetch } from "@tentacle-tv/api-client";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";
import { Pips, ResumeShelf, ScenePager, useResumeShelf, useSceneHeight, type ResumeItem } from "@/kit";
import { useHeaderFace } from "@/kit/shell/shellStore";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { usePhrases } from "@/components/titles/usePhrases";
import { leftText, whyText } from "@/components/titles/words";
import { titleOfCard } from "@/title/titleAsks";
import { openTitleSheet } from "@/title/titleSheetStore";
import { titleSheetIntent } from "@/title/useTitleGestures";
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

/** Le haut de l'accueil : les titres qu'on glisse, et « Là où vous en étiez », qui ne font qu'un. */
export const HomeStage = memo(function HomeStage({ scene: { model: served, faces }, onDismiss }: HomeStageProps) {
  const { t } = useTranslation();
  const { room } = useResumeShelf();
  const height = useSceneHeight("hero");
  const [page, setPage] = useState(0);
  const place = useSharedValue(0);
  const { model, is, press } = useSceneMarks(served, page);
  const { titles, resume, follows } = model;
  // Une relecture a raccourci la scène (un titre fini) : la page montrée reste une page qui existe.
  const at = Math.min(page, Math.max(0, titles.length - 1));
  useEffect(() => { if (at !== page) setPage(at); }, [at, page]);
  useHeaderFace("index", faces[at]);

  const whys = usePhrases(titles.map(({ reco }) => (reco ? whyText(t, reco.why, reco.reason) : undefined)));
  const shelf = useMemo<ShelfItem[]>(() => resume.map((title) => ({
    key: title.id,
    title: title.name,
    left: leftText(t, title.left) ?? "",
    picture: title.thumbUrl,
    still: title.card.resumeFrame,
    progress: title.card.progressPercent / 100,
    spoken: t("homeMobile:resumeSpoken", { title: title.name }),
    scene: title,
  })), [resume, t]);
  const prefetch = useCorePrefetch();
  // Un appui reprend, un appui long ouvre la feuille : le doigt posé prépare les deux.
  const aim = useCallback((item: ShelfItem) => { aimPlayer(item.key); void prefetch(titleSheetIntent(item.key)); }, [prefetch]);
  const shelved = shelf.length > 0;
  const foot = !follows && titles.length > 1
    ? <View style={st.pips}><Pips count={titles.length} place={place} label={t("homeMobile:sceneTitles", { count: titles.length })} /></View>
    : null;
  const bottom = shelved ? room : undefined;
  return (
    <View>
      <ScenePager
        items={titles} faces={faces} keyOf={keyOf} page={at} onPage={setPage} place={place} height={height}
        render={(title, artStyle, index) => (
          <SceneSlide
            title={title} why={whys[index]} artStyle={artStyle} height={height} bottom={bottom} foot={foot}
            watched={is(title, "watched")} listed={is(title, "watchlist")} liked={is(title, "favorite")}
            onMark={press} onDismiss={onDismiss}
          />
        )}
      />
      {shelved ? (
        <ResumeShelf
          title={t("homeMobile:resumeTitle")} items={shelf} place={place} pages={follows ? titles.length : 0}
          current={shelf.findIndex(({ key }) => key === titles[at]?.id)}
          onPressIn={aim} onPress={play} onLongPress={hold} holdLabel={t("homeMobile:moreGestures")}
        />
      ) : null}
    </View>
  );
});

const keyOf = (title: SceneTitle) => title.id;
const play = (item: ShelfItem) => openPlayer(item.key);
const hold = (item: ShelfItem) => openTitleSheet(titleOfCard(item.scene.card));

const st = StyleSheet.create({ pips: { marginTop: 18 } });
