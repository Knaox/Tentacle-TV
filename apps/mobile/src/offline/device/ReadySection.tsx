import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import { Button, Caption, Divider } from "@/kit";
import { MoreButton } from "./MoreButton";
import { ReadyRow } from "./ReadyRow";
import type { Selection } from "./useSelection";

interface Props {
  rows: readonly OfflineReadyRow[];
  selection: Selection;
  /** Rien n'arrive : les gestes de la page se prennent ici. */
  onMore?: () => void;
}

/** Ce qui est prêt : un film, une série entière, sur une ligne. */
export const ReadySection = memo(function ReadySection({ rows, selection, onMore }: Props) {
  const { t } = useTranslation("offline");
  const choosing = selection.chosen !== null;
  return (
    <View>
      <Caption aside={choosing
        ? <Button size="small" onPress={selection.stop}>{t("selectDone")}</Button>
        : onMore ? <MoreButton size={36} onPress={onMore} /> : undefined}
      >
        {t("readySection")}
      </Caption>
      {rows.map((row, i) => (
        <View key={row.key}>
          {i > 0 ? <Divider /> : null}
          <ReadyRow row={row} selection={selection} />
        </View>
      ))}
    </View>
  );
});
