/** Une case d'une rangée ou d'une grille : son image, son nom, ce qui la précise. Un appui l'ouvre, un appui long dit ses gestes. */
import { memo, useCallback, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, PersonCard, Press, Txt } from "@/kit";
import { haptic } from "@/utils/haptics";
import { originOfView, leadsToPage } from "../act/address";
import { saidOf } from "../act/looks";
import type { Seed } from "../act/seeds";
import { useViewScope } from "../act/ViewScope";
import type { ViewAction, ViewGridItem } from "../types";
import { holdItem } from "./heldItem";
import { usePicked } from "./usePicked";
import { ViewPicture } from "./ViewPicture";

/** L'image d'où part la fiche de cet élément, quand il en ouvre une. */
export function originOf(pluginId: string, open: ViewAction | null, subject: string | null): string | undefined {
  return open && leadsToPage(open, subject) ? originOfView({ pluginId, path: open.do.path, state: open.do.params as Record<string, string> }) : undefined;
}

/** Ce qu'une case sait de ce qu'elle ouvre. */
export const seedOfItem = (item: Pick<ViewGridItem, "title" | "subtitle" | "image" | "badges"> & { backdrop?: ViewGridItem["backdrop"] }): Seed => ({
  title: item.title, image: item.image?.url, backdrop: item.backdrop?.url, note: item.subtitle, badges: item.badges,
});

interface ViewCardProps {
  item: ViewGridItem;
  /** La place de la collection dans la vue. */
  at: string;
  layout: "poster" | "landscape" | "square" | "round";
  width: number;
}

export const ViewCard = memo(function ViewCard({ item, at, layout, width }: ViewCardProps) {
  const { t } = useTranslation("extensionViews");
  const { act, aim, pluginId, pane } = useViewScope();
  const picture = useRef<View>(null);
  const picked = usePicked(at, item.id);
  const here = `${at}/${item.id}`;
  const { open, subject } = item;
  const gestures = item.actions.length > 0 || item.primary !== null;
  const press = useCallback(() => {
    if (picked.picking) picked.toggle();
    else if (open) act(open, { at: here, from: { seed: seedOfItem(item), subject } });
  }, [picked, open, act, here, item, subject]);
  const hold = useCallback(() => {
    haptic("longPress");
    holdItem({ pane, title: item.title, note: item.subtitle, image: item.image?.url, badges: item.badges, open, primary: item.primary, actions: item.actions, at: here, from: { seed: seedOfItem(item), subject } });
  }, [item, open, here, subject, pane]);
  const origin = originOf(pluginId, open, subject);
  if (layout === "round") return <PersonCard name={item.title} note={item.subtitle ?? undefined} picture={item.image?.url} origin={origin} onPress={open ? press : undefined} />;
  const note = item.lines[0] ?? item.progress?.label ?? item.subtitle;
  const badge = item.badges[0];
  return (
    <Press
      label={[item.title, item.band?.label, saidOf(item.badges), note].filter(Boolean).join(", ")} state={picked.picking ? { checked: picked.on } : undefined}
      onPressIn={open ? () => aim(open, item.image?.url) : undefined} onPress={open || picked.picking ? press : undefined} onLongPress={gestures && !picked.picking ? hold : undefined} holdLabel={gestures ? t("moreActions") : undefined}
      style={{ width }}
    >
      <ViewPicture
        ref={picture} image={item.image?.url} name={item.title} shape={layout === "landscape" ? "wide" : layout === "square" ? "square" : "poster"}
        reveal={item.reveal} progress={item.progress} band={item.band} badge={badge} rating={item.rating} origin={origin}
      />
      {picked.picking ? <View style={st.check}><Icon name={picked.on ? "check_circle-fill" : "circle_dashed-regular"} size={26} color="#ffffff" /></View> : null}
      <Txt kind="card" lines={1} style={st.name}>{item.title}</Txt>
      {note ? <Txt kind="cardNote" tone="ink3" lines={2}>{note}</Txt> : null}
    </Press>
  );
});

const st = StyleSheet.create({
  name: { marginTop: 8 },
  check: { position: "absolute", right: 8, top: 8 },
});
