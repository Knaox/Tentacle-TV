import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { StatsSheet } from "@tentacle-tv/core/generated/StatsSheet";
import { Title, Txt, useKitSize } from "@/kit";
import { useSay } from "@/utils/said";

/** Les quatre comptes, ce qu'ils représentent, et d'où vient la mesure. */
export function Figures({ sheet: { figures, figuresNote, little } }: { sheet: StatsSheet }) {
  const { t } = useTranslation("stats");
  const { say, sayAll } = useSay();
  const { wide } = useKitSize();
  return (
    <View style={st.block}>
      {figures.length === 0 ? null : (
        <View style={st.grid}>
          {figures.map(({ key, value, label }) => (
            <View key={key} accessible accessibilityLabel={`${value} ${say(label)}`} style={{ width: wide ? "25%" : "50%" }}>
              <Title size="card">{value}</Title>
              <Txt kind="note" tone="ink3">{say(label)}</Txt>
            </View>
          ))}
        </View>
      )}
      <Txt kind="note" tone="ink3">{sayAll(figuresNote, ". ")}</Txt>
      {little ? <Txt kind="note" tone="ink3">{t("littleHistory")}</Txt> : null}
    </View>
  );
}

const st = StyleSheet.create({ block: { marginTop: 22, gap: 6 }, grid: { flexDirection: "row", flexWrap: "wrap", rowGap: 18, marginBottom: 10 } });
