/** Le corps des statistiques, dans l'ordre du bureau : le temps en couleurs, quand, quoi, comment, qui, les records, et ce qu'on aime. Une section sans rien à dire n'existe pas. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { StatsSheet } from "@tentacle-tv/core/generated/StatsSheet";
import { Button, EmptyLine, useKitSize } from "@/kit";
import { AfterOpen } from "@/kit/navigation";
import { useSay } from "@/utils/said";
import { AboutFigures } from "./AboutFigures";
import { Frieze } from "./Frieze";
import { Shares } from "./Habits";
import { Block } from "./parts";
import { Persona } from "./Persona";
import { Records } from "./Records";
import { Rhythm } from "./Rhythm";
import { Taste } from "./Taste";
import { People, Titles } from "./Titles";

export const StatsBody = memo(function StatsBody({ sheet, onShowAll }: { sheet: StatsSheet; onShowAll: () => void }) {
  const { t } = useTranslation("stats");
  const { say } = useSay();
  const { wide } = useKitSize();
  const { frieze } = sheet;
  if (sheet.empty) {
    return (
      <View style={st.empty}>
        <EmptyLine title={t("periodEmptyTitle")} text={t("periodEmptyBody")} />
        <Button onPress={onShowAll} style={st.all}>{t("periodEmptyCta")}</Button>
        <Taste taste={sheet.taste} waiting={sheet.waiting} />
        <AboutFigures lines={sheet.about} />
      </View>
    );
  }
  return (
    <>
      {frieze ? <Block title={say(frieze.title)} note={say(frieze.note)}><Frieze key={say(frieze.title) + frieze.steps[0]?.key} frieze={frieze} /></Block> : null}
      <Rhythm rhythm={sheet.rhythm} />
      <AfterOpen height={600}>
        <Persona traits={sheet.traits} />
        <View style={wide ? st.pairs : null}>{sheet.shares.map((section) => <View key={section.key} style={wide ? st.half : null}><Shares section={section} /></View>)}</View>
        {sheet.titles.map((section) => <Titles key={section.key} section={section} />)}
        <People actors={sheet.actors} directors={sheet.directors} />
        <Records records={sheet.records} />
        <Taste taste={sheet.taste} waiting={sheet.waiting} />
        <AboutFigures lines={sheet.about} />
      </AfterOpen>
    </>
  );
});

const st = StyleSheet.create({
  empty: { marginTop: 24 },
  all: { alignSelf: "flex-start", marginTop: 12 },
  pairs: { flexDirection: "row", flexWrap: "wrap", columnGap: 44 },
  half: { flexBasis: "44%", flexGrow: 1 },
});
