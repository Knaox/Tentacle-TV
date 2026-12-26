import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import { Button, Caption, Divider, useKitSize } from "@/kit";
import { MoreButton } from "./MoreButton";
import { ReadyRow } from "./ReadyRow";
import type { Selection } from "./useSelection";

interface Props {
  rows: readonly OfflineReadyRow[];
  selection: Selection;
  /** Rien n'arrive : les gestes de la page se prennent ici. */
  onMore?: () => void;
}

/** Ce qui est prêt : un film, une série entière, sur une ligne. Deux colonnes sur une tablette couchée. */
export const ReadySection = memo(function ReadySection({ rows, selection, onMore }: Props) {
  const { t } = useTranslation("offline");
  const { wide } = useKitSize();
  const choosing = selection.chosen !== null;
  return (
    <View>
      <Caption aside={choosing
        ? <Button size="small" onPress={selection.stop}>{t("selectDone")}</Button>
        : onMore ? <MoreButton size={36} onPress={onMore} /> : undefined}
      >
        {t("readySection")}
      </Caption>
      <View style={wide ? st.columns : null}>
        {rows.map((row, i) => (
          <View key={row.key} style={wide ? st.half : null}>
            {i > (wide ? 1 : 0) ? <Divider /> : null}
            <ReadyRow row={row} selection={selection} />
          </View>
        ))}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  columns: { flexDirection: "row", flexWrap: "wrap", columnGap: 44 },
  half: { width: "47%", flexGrow: 1 },
});
