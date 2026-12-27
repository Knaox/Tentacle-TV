/** Une affiche du mur : ce qui arrive y reprend ses couleurs. Dessous : où elle en est, son nom, une phrase. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, Press, Title, Txt } from "@/kit";
import { haptic } from "@/utils/haptics";
import { saidOf } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import { holdItem } from "../pieces/heldItem";
import { JourneyRibbon } from "../pieces/JourneyRibbon";
import { usePicked } from "../pieces/usePicked";
import { originOf } from "../pieces/ViewCard";
import { ViewPicture } from "../pieces/ViewPicture";
import type { ViewListItem } from "../types";
import { ItemDetail } from "./ItemDetail";

export const seedOfLine = (item: ViewListItem) => ({ title: item.title, image: item.image?.url, note: item.subtitle, badges: item.badges });

/** Un appui l'ouvre (ou la choisit), un appui long dit ses gestes : la même chose sur une affiche et sur une ligne. */
export function useLinePress(item: ViewListItem, at: string) {
  const { act, aim, pane } = useViewScope();
  const picked = usePicked(at, item.id);
  const here = `${at}/${item.id}`;
  const { open, subject } = item;
  const gestures = item.actions.length > 0 || item.primary !== null;
  const press = useCallback(() => {
    if (picked.picking) picked.toggle();
    else if (open) act(open, { at: here, from: { seed: seedOfLine(item), subject } });
  }, [picked, open, act, here, item, subject]);
  const hold = useCallback(() => {
    haptic("longPress");
    holdItem({ pane, title: item.title, note: item.subtitle ?? item.text, image: item.image?.url, badges: item.badges, open, primary: item.primary, actions: item.actions, at: here, from: { seed: seedOfLine(item), subject } });
  }, [item, open, here, subject, pane]);
  return { picked, here, touch: open ? () => aim(open, item.image?.url) : undefined, press: open || picked.picking ? press : undefined, hold: gestures && !picked.picking ? hold : undefined };
}

export const WallItem = memo(function WallItem({ item, at, width }: { item: ViewListItem; at: string; width: number }) {
  const { t } = useTranslation("extensionViews");
  const { pluginId } = useViewScope();
  const { picked, here, touch, press, hold } = useLinePress(item, at);
  const line = item.progress?.label ?? item.journey?.hint ?? item.text ?? item.subtitle;
  return (
    <View style={{ width }}>
      <Press
        label={[item.title, saidOf(item.badges), line].filter(Boolean).join(", ")} state={picked.picking ? { checked: picked.on } : undefined}
        onPressIn={touch} onPress={press} onLongPress={hold} holdLabel={hold ? t("moreActions") : undefined}
      >
        <ViewPicture image={item.image?.url} name={item.title} radius={16} reveal={item.reveal} progress={item.progress} origin={originOf(pluginId, item.open, item.subject)} large />
        {picked.picking ? <View style={st.check}><Icon name={picked.on ? "check_circle-fill" : "circle_dashed-regular"} size={28} color="#ffffff" /></View> : null}
        {item.journey ? <JourneyRibbon journey={item.journey} style={st.journey} /> : null}
        <Title size="item" lines={2} style={st.title}>{item.title}</Title>
        {line ? <Txt kind="note" tone="ink3" lines={3}>{line}</Txt> : null}
      </Press>
      {item.detail.length > 0 ? <ItemDetail item={item} at={here} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  check: { position: "absolute", right: 10, top: 10 },
  journey: { marginTop: 10 },
  title: { marginTop: 9, marginBottom: 3 },
});
