/** Choisir plusieurs éléments : l'entrée du mode, ce qui est choisi, et les gestes qui portent sur tous. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, TextLink, Txt } from "@/kit";
import { useViewScope } from "../act/ViewScope";
import { actionIcon } from "../act/looks";
import type { ViewSelect } from "../types";
import { usePane } from "../view/paneStore";

interface SelectionHeadProps { select: ViewSelect | null; at: string; items: readonly { id: string }[] }

export const SelectionHead = memo(function SelectionHead({ select, at, items }: SelectionHeadProps) {
  const { t } = useTranslation("extensionViews");
  const { act, pane } = useViewScope();
  const ids = usePane(pane, ({ picking }) => (picking?.list === at ? picking.ids : null));
  if (!select || select.actions.length === 0) return null;
  if (!ids) return <View style={st.entry}><TextLink onPress={() => pane.set({ picking: { list: at, ids: new Set() } })}>{t("select")}</TextLink></View>;
  const chosen = items.filter(({ id }) => ids.has(id)).map(({ id }) => id);
  return (
    <View style={st.bar}>
      <View style={st.line}>
        <Txt kind="strong" style={st.grow}>{t("selected", { count: chosen.length })}</Txt>
        <TextLink tone="key" onPress={() => pane.set({ picking: null })}>{t("done")}</TextLink>
      </View>
      <View style={st.actions}>
        {select.actions.map((action) => (
          <Button key={action.id} size="small" icon={actionIcon(action)} disabled={chosen.length === 0 || action.disabled} onPress={() => act(action, { at, ids: chosen })}>
            {action.label.replace("{count}", String(chosen.length))}
          </Button>
        ))}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  entry: { alignItems: "flex-end", marginTop: -6, marginBottom: 8 },
  bar: { gap: 10, marginBottom: 16 },
  line: { flexDirection: "row", alignItems: "center" },
  grow: { flex: 1 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
});
