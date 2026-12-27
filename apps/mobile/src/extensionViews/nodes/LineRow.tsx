/** Une ligne d'une liste : sa vignette, son nom, ce qui la précise, son geste. Ce qu'elle règle s'enregistre aussitôt. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Face, Icon, Press, Progress, Tag, Txt } from "@/kit";
import { iconOf, saidOf, TAG_TONE } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import { JourneyRibbon } from "../pieces/JourneyRibbon";
import { originOf } from "../pieces/ViewCard";
import { ViewPicture } from "../pieces/ViewPicture";
import type { NodeOf, ViewListItem } from "../types";
import { useLiveShare } from "../view/liveShares";
import { ActionButton } from "./ActionButton";
import { ItemDetail } from "./ItemDetail";
import { LineControls } from "./LineControls";
import { useLinePress } from "./WallItem";

type Thumb = NodeOf<"list">["thumb"];
const THUMB: Record<Thumb, number> = { square: 58, poster: 58, round: 54, wide: 128 };

interface LineRowProps {
  item: ViewListItem;
  at: string;
  thumb: Thumb;
  /** D'autres lignes ont une image : celle-ci garde la place de la sienne. */
  framed: boolean;
}

export const LineRow = memo(function LineRow({ item, at, thumb, framed }: LineRowProps) {
  const { t } = useTranslation("extensionViews");
  const { pluginId } = useViewScope();
  const { picked, here, touch, press, hold } = useLinePress(item, at);
  const share = useLiveShare(item.progress);
  const facts = [item.subtitle, ...item.meta].filter(Boolean).join("  ");
  const glyph = iconOf(item.icon);
  const words = (
    <>
      {picked.picking ? <Icon name={picked.on ? "check_circle-fill" : "check_circle-regular"} size={24} tone={picked.on ? "key" : "ink3"} /> : null}
      {framed ? (thumb === "round"
        ? <Face picture={item.image?.url} name={item.title} size={THUMB.round} />
        : <ViewPicture image={item.image?.url} name={item.title} shape={thumb === "square" ? "square" : thumb} radius={10} reveal={item.reveal} origin={originOf(pluginId, item.open, item.subject)} style={{ width: THUMB[thumb] }} />)
        : glyph ? <Icon name={glyph} size={21} tone="ink3" /> : null}
      <View style={st.words}>
        <Txt kind="row" lines={2}>{item.title}</Txt>
        {facts ? <Txt kind="note" tone="ink3" lines={2}>{facts}</Txt> : null}
        {item.text ? <Txt kind="note" tone="ink2" lines={3} style={st.text}>{item.text}</Txt> : null}
        {item.badges.length > 0 ? <View style={st.badges}>{item.badges.map((badge) => <Tag key={badge.label} tone={TAG_TONE[badge.tone]} icon={iconOf(badge.icon)}>{badge.label}</Tag>)}</View> : null}
        {share !== null ? <Progress value={share} label={item.progress?.label ?? undefined} style={st.bar} /> : null}
        {item.progress?.label ? <Txt kind="note" tone="ink3">{item.progress.label}</Txt> : null}
        {item.journey ? <JourneyRibbon journey={item.journey} style={st.bar} /> : null}
      </View>
    </>
  );
  const label = [item.title, facts, saidOf(item.badges), item.text].filter(Boolean).join(", ");
  return (
    <View>
      <View style={st.line}>
        {press || hold
          ? <Press label={label} state={picked.picking ? { checked: picked.on } : undefined} scale={0.985} onPressIn={touch} onPress={press} onLongPress={hold} holdLabel={hold ? t("moreActions") : undefined} style={st.main}>{words}</Press>
          : <View accessible accessibilityLabel={label} style={st.main}>{words}</View>}
        {item.primary && !picked.picking ? <ActionButton action={item.primary} at={here} size="small" /> : hold && !item.open ? (
          <Press label={`${t("moreActions")}, ${item.title}`} onPress={hold} style={st.dots}><Icon name="dots_three-bold" size={20} tone="ink3" /></Press>
        ) : null}
      </View>
      {item.controls.length > 0 ? <LineControls controls={item.controls} at={here} /> : null}
      {item.detail.length > 0 ? <ItemDetail item={item} at={here} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 10 },
  main: { flex: 1, minWidth: 0, flexDirection: "row", alignItems: "center", gap: 14, minHeight: 64, paddingVertical: 9 },
  words: { flex: 1, minWidth: 0, gap: 2 },
  text: { marginTop: 2 },
  badges: { flexDirection: "row", flexWrap: "wrap", gap: 6, marginTop: 5 },
  bar: { marginTop: 8 },
  dots: { width: 44, height: 44, alignItems: "center", justifyContent: "center" },
});
