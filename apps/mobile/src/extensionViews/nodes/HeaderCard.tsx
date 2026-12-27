/** Un en-tête posé dans une page : une carte, son image à gauche. Celui d'une page qui s'ouvre sur une image est une scène. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Icon, Meta, Panel, Press, Tag, Title, Txt } from "@/kit";
import { iconOf, markOf, TAG_TONE } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import { JourneyRibbon } from "../pieces/JourneyRibbon";
import { originOf } from "../pieces/ViewCard";
import { ViewPicture } from "../pieces/ViewPicture";
import type { NodeOf } from "../types";
import { ActionButton, ActionRound } from "./ActionButton";

export const HeaderCard = memo(function HeaderCard({ node, at }: { node: NodeOf<"header">; at: string }) {
  const { act, pluginId } = useViewScope();
  const { eyebrow, title, subtitle, image, backdrop, meta, text, badges, subject, open, actions, icon, journey } = node;
  const picture = image ?? backdrop;
  const glyph = iconOf(icon);
  const lead = actions.find(({ tone }) => tone === "primary");
  const inner = (
    <View style={st.head}>
      {picture ? <ViewPicture image={picture.url} name={title} shape={image ? "poster" : "wide"} radius={14} origin={originOf(pluginId, open, subject)} style={{ width: image ? 96 : 132 }} />
        : glyph ? <Icon name={glyph} size={30} tone="key" /> : null}
      <View style={st.words}>
        {eyebrow ? <Txt kind="note" tone="key" lines={2}>{eyebrow}</Txt> : null}
        <Title size="section" lines={3}>{title}</Title>
        {subtitle ? <Txt kind="note" tone="ink2">{subtitle}</Txt> : null}
        {meta.length > 0 ? <Meta items={meta} style={st.meta} /> : null}
        {badges.length > 0 ? <View style={st.badges}>{badges.map((badge) => <Tag key={badge.label} tone={TAG_TONE[badge.tone]} icon={iconOf(badge.icon)}>{badge.label}</Tag>)}</View> : null}
      </View>
    </View>
  );
  return (
    <Panel loose style={st.card}>
      {open ? <Press label={[eyebrow, title, subtitle].filter(Boolean).join(", ")} scale={0.985} onPress={() => act(open, { at, from: { seed: { title, image: image?.url, backdrop: backdrop?.url, note: subtitle, badges }, subject } })}>{inner}</Press> : inner}
      {text ? <Txt tone="ink2" lines={4}>{text}</Txt> : null}
      {journey ? <JourneyRibbon journey={journey} named /> : null}
      {actions.length > 0 ? (
        <View style={st.actions}>
          {actions.map((action) => (markOf(action) ? <ActionRound key={action.id} action={action} at={at} /> : <ActionButton key={action.id} action={action} at={at} lead={action === lead} />))}
        </View>
      ) : null}
    </Panel>
  );
});

const st = StyleSheet.create({
  card: { gap: 16 },
  head: { flexDirection: "row", gap: 16, alignItems: "center" },
  words: { flex: 1, minWidth: 0, gap: 4 },
  meta: { marginTop: 3 },
  badges: { flexDirection: "row", flexWrap: "wrap", gap: 6, marginTop: 6 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 10 },
});
