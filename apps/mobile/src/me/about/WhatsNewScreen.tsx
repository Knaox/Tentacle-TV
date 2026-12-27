/** DU NEUF : ce que la refonte change, montré avec les affiches de la bibliothèque, et chaque carte mène là où cela se voit. */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { LinearGradient } from "expo-linear-gradient";
import { useRouter, type Href } from "expo-router";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { AppearanceReadyTheme } from "@tentacle-tv/core/generated/AppearanceReadyTheme";
import type { WhatsNewScenePoster } from "@tentacle-tv/core/generated/WhatsNewScenePoster";
import { Picture, Press, Title, Txt, useKitSize, useSkin } from "@/kit";
import { useGoToRoot } from "@/kit/shell";
import { MePage } from "../parts/Page";

const NONE: WhatsNewScenePoster[] = [];

export function WhatsNewScreen() {
  const { t } = useTranslation("settingsMobile");
  const router = useRouter();
  const goToRoot = useGoToRoot();
  const { pad } = useKitSize();
  const { data: media } = useCoreQuery({ domain: "library", type: "whatsNewMedia" } as const);
  const { data: themes } = useCoreQuery({ domain: "appearance", type: "themes" } as const);
  const posters = media?.posters ?? NONE;
  const first = posters[0];
  const stories: { key: "film" | "touch" | "color"; art: ReactNode; go: () => void }[] = [
    { key: "film", art: <Themes ready={themes?.ready ?? []} />, go: () => router.push("/profile/colors") },
    { key: "touch", art: <Posters posters={posters} />, go: () => { if (first) router.push(`/media/${first.id}` as Href); else goToRoot("/"); } },
    { key: "color", art: <Strips posters={posters} />, go: () => goToRoot("/libraries") },
  ];
  return (
    <MePage title={t("me.newsTitle")} lead={t("me.newsLead")} from={t("sections.help")} wide>
      <View style={pad ? st.pair : st.column}>
        {stories.map(({ key, art, go }) => (
          <View key={key} style={pad ? st.half : null}><Story title={t(`me.new_${key}`)} text={t(`me.new_${key}Text`)} art={art} onPress={go} /></View>
        ))}
      </View>
    </MePage>
  );
}

const Story = memo(function Story({ title, text, art, onPress }: { title: string; text: string; art: ReactNode; onPress: () => void }) {
  return (
    <Press label={`${title}, ${text}`} scale={0.98} onPress={onPress} style={st.story}>
      <View style={st.art}>{art}</View>
      <Title size="card">{title}</Title>
      <Txt tone="ink2">{text}</Txt>
    </Press>
  );
});

/** Les thèmes prêts, côte à côte : chacun sa page et son bouton. */
function Themes({ ready }: { ready: readonly AppearanceReadyTheme[] }) {
  const { mode } = useSkin();
  return (
    <View style={st.fill}>
      {ready.slice(0, 5).map((theme) => (
        <LinearGradient key={theme.code} colors={[theme[mode].surface3, theme[mode].surface0]} style={st.theme}><View style={[st.key, { backgroundColor: theme[mode].accent }]} /></LinearGradient>
      ))}
    </View>
  );
}

/** Trois affiches entières, celle du milieu devant : une image recadrée au hasard montre parfois un grand aplat blanc. */
function Posters({ posters }: { posters: readonly WhatsNewScenePoster[] }) {
  const { styles } = useSkin();
  const [front, left, right] = posters;
  return (
    <Animated.View style={[st.fill, st.table, styles.fill.bg1]}>
      {left ? <Picture source={left.url} name={left.title} radius={10} style={[st.side, { marginRight: -14 }]} /> : null}
      {front ? <Picture source={front.url} name={front.title} radius={12} style={st.front} /> : null}
      {right ? <Picture source={right.url} name={right.title} radius={10} style={[st.side, { marginLeft: -14 }]} /> : null}
    </Animated.View>
  );
}

const Strips = ({ posters }: { posters: readonly WhatsNewScenePoster[] }) => (
  <View style={st.fill}>{posters.map((one) => <Image key={one.id} source={one.url} style={st.strip} contentFit="cover" accessible={false} />)}</View>
);

const st = StyleSheet.create({
  column: { gap: 32 },
  pair: { flexDirection: "row", flexWrap: "wrap", columnGap: 28, rowGap: 34 },
  half: { flexBasis: "45%", flexGrow: 1, maxWidth: "50%" },
  story: { gap: 8 },
  art: { height: 190, borderRadius: 24, overflow: "hidden", marginBottom: 6 },
  fill: { flex: 1, flexDirection: "row" },
  theme: { flex: 1, paddingHorizontal: 8, paddingTop: 12 },
  key: { height: 24, borderRadius: 12 },
  strip: { flex: 1 },
  table: { alignItems: "center", justifyContent: "center" },
  front: { width: 108, zIndex: 1 },
  side: { width: 88 },
});
