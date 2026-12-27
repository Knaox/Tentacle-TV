import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Panel, Title, Txt, useKitSize } from "@/kit";
import { setForYou } from "./forYouStore";

/** L'entrée d'« Affiner », entre deux rangées, là où le moteur la veut. */
export const RefineTeaser = memo(function RefineTeaser() {
  const { t } = useTranslation();
  const { pad } = useKitSize();
  return (
    <Panel loose style={[st.teaser, pad && st.pad]}>
      <View style={st.words}>
        <Title size="item">{t("swipe:teaserTitle")}</Title>
        <Txt kind="note" tone="ink2">{t("swipe:teaserBody")}</Txt>
      </View>
      <Button icon="sparkle-fill" style={st.go} onPress={() => setForYou({ section: "refine" })}>{t("swipe:teaserCta")}</Button>
    </Panel>
  );
});

const st = StyleSheet.create({
  teaser: { marginTop: 36, padding: 18, gap: 14, alignItems: "flex-start" },
  pad: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", padding: 24 },
  words: { gap: 5, flexShrink: 1 },
  go: { flexShrink: 0 },
});
