import { memo, useEffect, useLayoutEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useRouter } from "expo-router";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { WtAffinityMatch } from "@tentacle-tv/core/generated/WtAffinityMatch";
import type { WtAffinityView } from "@tentacle-tv/core/generated/WtAffinityView";
import { Button, DarkSkin, GiantTitle, Gutter, NO_SCENE, SkinFade, SkinProvider, Txt, useKitSize, useLook, usePageEdge, useSkin } from "@/kit";
import { useSceneEdge, useScreenScroll } from "@/kit/navigation";
import { springTo } from "@/kit/motion";
import { useShellInsets } from "@/kit/shell";
import { titleSheetIntent } from "@/title/useTitleGestures";
import { haptic } from "@/utils/haptics";
import { askAffinity, launchMatch } from "../session/roomDoor";
import { watchTogether } from "../session/roomPaths";

/** « C'EST UN MATCH ! », chez tous à la fois. La première réponse vaut pour tout le groupe, et la page le dit. */
export const MatchPage = memo(function MatchPage({ view, match }: { view: WtAffinityView; match: WtAffinityMatch }) {
  const { data: title } = useCoreQuery(titleSheetIntent(match.itemId));
  const picture = title?.backdropUrl ?? title?.posterUrl ?? view.proposalPoster;
  const face = useLook(picture ? { id: `match:${match.key}`, pictures: [picture] } : { id: "" });
  return <SkinProvider face={face}><DarkSkin><Match view={view} match={match} picture={picture ?? null} /></DarkSkin></SkinProvider>;
});

function Match({ view, match, picture }: { view: WtAffinityView; match: WtAffinityMatch; picture: string | null }) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const insets = useShellInsets();
  const router = useRouter();
  useScreenScroll();
  useSceneEdge();
  // L'image va jusqu'en bas : l'heure du téléphone reste claire.
  const edge = usePageEdge();
  useLayoutEffect(() => {
    edge.value = ALL_IMAGE;
    return () => { edge.value = NO_SCENE; };
  }, [edge]);
  const [launching, setLaunching] = useState(false);
  const busy = view.answering !== null || launching;

  const rise = useSharedValue(0);
  useEffect(() => {
    haptic("success");
    rise.value = springTo(1, "card", { precision: 0.005 });
  }, [rise]);
  const words = useAnimatedStyle(() => ({ opacity: Math.min(1, rise.value * 1.4), transform: [{ translateY: (1 - rise.value) * 40 }, { scale: 0.94 + rise.value * 0.06 }] }));

  const watch = async () => {
    setLaunching(true);
    const target = await launchMatch();
    setLaunching(false);
    if (target?.kind === "watch") watchTogether({ itemId: target.itemId });
    else if (target) router.replace(`/media/${target.itemId}`);
  };
  const values = { names: view.proposalNames, title: match.title };
  return (
    <Animated.View style={[st.page, styles.fill.stage]} accessibilityViewIsModal>
      {picture ? <Image source={picture} style={StyleSheet.absoluteFill} contentFit="cover" transition={260} accessible={false} /> : null}
      <SkinFade role="stage" at={VEIL_AT} alphas={VEIL} style={StyleSheet.absoluteFill} />
      <Gutter style={[st.foot, { paddingBottom: insets.bottom + 18 }]}>
        <Animated.View style={[pad ? st.wordsPad : st.words, words]}>
          <GiantTitle size="film" lines={2} max={pad ? 110 : 88} width={pad ? PAD_WORDS : undefined} center>{t("affinityMatchTitle")}</GiantTitle>
          <Txt center kind="lead" style={st.said}>{t(view.proposalWithYou ? "affinityMatchWithYou" : "affinityMatchOthers", values)}</Txt>
        </Animated.View>
        <View style={pad ? st.actsPad : null}>
          <Button kind="action" size="big" wide icon="play-fill" busy={busy && (launching || view.answering === "watch")} disabled={busy} onPress={() => void watch()} testID="wt-match-watch">{t("affinityWatchTogether")}</Button>
          <Button kind="glass" size="big" wide busy={view.answering === "continue"} disabled={busy} onPress={() => void askAffinity({ type: "dismissMatch" })} style={st.second} testID="wt-match-continue">{t("affinityKeepSwiping")}</Button>
          <Txt kind="note" tone="ink2" center style={st.first}>{t("affinityFirstAnswer", { count: view.members.length })}</Txt>
        </View>
      </Gutter>
    </Animated.View>
  );
}

/** La largeur des mots sur une tablette. */
const PAD_WORDS = 620;
/** Au-delà de tout écran. */
const ALL_IMAGE = 100_000;
const VEIL_AT = [0, 0.3, 0.62, 1] as const;
const VEIL = [0.3, 0.05, 0.7, 0.98] as const;

const st = StyleSheet.create({
  page: { flex: 1, justifyContent: "flex-end" },
  foot: { alignItems: "stretch" },
  words: { alignItems: "center" },
  wordsPad: { alignSelf: "center", width: PAD_WORDS },
  said: { marginTop: 10, marginBottom: 22 },
  actsPad: { alignSelf: "center", width: 440 },
  second: { marginTop: 10 },
  first: { marginTop: 14 },
});
