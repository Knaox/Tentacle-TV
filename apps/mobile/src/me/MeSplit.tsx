/** « Moi » sur une tablette : à gauche, qui je suis et la liste des réglages, qui ne bougent pas ; à droite, la page choisie. */
import { useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { MyFace } from "@/family/face/ProfileFace";
import { openProfileSwitcher } from "@/family/profiles/profileSwitcherStore";
import { Gutter, GutterProvider, Panel, Press, Row, Title, Txt, useContentWidth, useGutters, useKitSize, useSkin } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { SignOut, VersionLine } from "./head/MeFoot";
import { SectionList } from "./head/SectionList";
import { Tiles } from "./head/Tiles";
import { YearCard } from "./head/YearCard";
import { PageHead, READING } from "./parts/Page";
import { ME_SECTIONS, sectionsHere } from "./plan";
import { chooseSection, useChosenSection } from "./selection";
import { SectionBody } from "./settings/SectionBody";
import { useHere, type Here } from "./useHere";

const LIST = { wide: 300, narrow: 244 } as const;
const GAP = { wide: 36, narrow: 24 } as const;

export function MeSplit() {
  const { t } = useTranslation(["settingsMobile", "profile"]);
  const me = useHere();
  const { wide } = useKitSize();
  const { left, right } = useGutters();
  const insets = useShellInsets();
  const { styles } = useSkin();
  const room = useContentWidth();
  const size = wide ? "wide" : "narrow";
  const list = LIST[size];
  const wanted = useChosenSection();
  // Une page que le hors ligne ou un autre serveur vient de vider : retour à « Moi ».
  const section = useMemo(() => {
    const found = ME_SECTIONS.find((one) => one.id === wanted);
    return found && (!me.here || sectionsHere(me.here.entries).includes(found)) ? found : null;
  }, [wanted, me.here]);
  const home = useCallback(() => chooseSection(null), []);
  const pane = room - list - GAP[size];
  return (
    <View style={st.split}>
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.fill.bg]} />
      <ScrollView
        style={{ width: left + list, flexGrow: 0 }} showsVerticalScrollIndicator={false}
        contentContainerStyle={{ paddingLeft: left, paddingTop: insets.top + 22, paddingBottom: insets.bottom }}
      >
        <Press label={me.here?.name ?? ""} onPress={home} scale={0.98} style={st.who}>
          <MyFace size={58} />
          <View style={st.words}>
            <Title size="section" lines={1}>{me.here?.name ?? " "}</Title>
            <Txt kind="note" tone="ink3" lines={1}>{me.here?.server ?? " "}</Txt>
          </View>
        </Press>
        <SectionList {...me} selected={section?.id ?? null} onOpen={chooseSection} bare />
        <View style={{ height: 14 }} />
        <SignOut />
      </ScrollView>
      <View style={st.pane}>
        <GutterProvider left={GAP[size]} right={right + Math.max(0, pane - READING)} room={pane + GAP[size] + right}>
          {/* Une page à soi pour chaque réglage : elle s'ouvre en haut. */}
          <ScreenScroll key={section?.id ?? "me"} contentContainerStyle={{ paddingTop: insets.top + 22 }}>
            <Gutter>
              {section ? <PageHead title={t(section.label as "sections.account")} /> : <Greeting {...me} />}
              {section && me.here ? <SectionBody id={section.id} here={me.here} has={me.has} /> : null}
            </Gutter>
          </ScreenScroll>
        </GutterProvider>
      </View>
    </View>
  );
}

function Greeting({ here, has }: Here) {
  const { t } = useTranslation(["settingsMobile", "mue"]);
  const router = useRouter();
  const evening = new Date().getHours() >= 18 || new Date().getHours() < 5;
  return (
    <>
      <PageHead title={t(evening ? "me.evening" : "me.morning", { name: here?.name ?? "" })} lead={t("me.lead")} />
      <Tiles />
      <YearCard />
      <Panel style={{ marginTop: 14 }}>
        {has("switchProfile") ? <Row title={t("account.switchProfile")} icon="users_three-regular" onPress={openProfileSwitcher} /> : null}
        <Row title={t("me.news")} icon="sparkle-regular" onPress={() => router.push("/whats-new")} />
      </Panel>
      <VersionLine here={here} />
    </>
  );
}

const st = StyleSheet.create({
  split: { flex: 1, flexDirection: "row" },
  pane: { flex: 1 },
  who: { flexDirection: "row", alignItems: "center", gap: 14, marginBottom: 18 },
  words: { flex: 1, minWidth: 0 },
});
