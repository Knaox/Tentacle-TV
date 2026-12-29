import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { SheetRecord } from "@tentacle-tv/core/generated/SheetRecord";
import { Panel, Title, Txt, useKitSize } from "@/kit";
import { useSay } from "@/utils/said";
import { Block } from "./parts";

export function Records({ records }: { records: readonly SheetRecord[] }) {
  const { t } = useTranslation("stats");
  const { say } = useSay();
  const { pad } = useKitSize();
  if (records.length === 0) return null;
  return (
    <Block title={t("recordsTitle")}>
      <View style={st.grid}>
        {records.map(({ key, title, value, detail }) => (
          <Panel key={key} loose style={pad ? st.half : st.whole}>
            <Txt kind="note" tone="ink3">{say(title)}</Txt>
            <Title size="section">{say(value)}</Title>
            <Txt kind="note" tone="ink2" style={st.detail}>{say(detail)}</Txt>
          </Panel>
        ))}
      </View>
    </Block>
  );
}

const st = StyleSheet.create({ grid: { flexDirection: "row", flexWrap: "wrap", gap: 12 }, whole: { width: "100%" }, half: { flexBasis: "44%", flexGrow: 1 }, detail: { marginTop: 4 } });
