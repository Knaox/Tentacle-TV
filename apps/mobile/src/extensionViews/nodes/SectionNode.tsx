/** Une section : son titre, sa phrase, ce qu'elle ouvre, ses enfants. Repliable, en carte, ou en lignes de réglages si elle le dit. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Caption, Icon, Panel, Press, Section, Tag, Title, Txt, useSkin } from "@/kit";
import { iconOf, TAG_TONE } from "../act/looks";
import { useFold, useViewScope } from "../act/ViewScope";
import type { NodeOf, ViewListItem } from "../types";
import { ActionButton } from "./ActionButton";
import { SettingLine } from "./blocks";
import { LineControls } from "./LineControls";
import { Nodes } from "./Nodes";
import { seeAllOf } from "./plan";

const COUNT = /^\d[\d\s\u00a0\u202f]*$/;

interface SectionNodeProps { node: NodeOf<"section">; at: string; first: boolean }

export const SectionNode = memo(function SectionNode({ node, at, first }: SectionNodeProps) {
  if (node.look === "settings") return <SettingsSection node={node} at={at} />;
  if (node.look === "card") return <CardSection node={node} at={at} />;
  if (node.collapsed !== null) return <FoldSection node={node} at={at} />;
  return <OpenSection node={node} at={at} first={first} />;
});

function OpenSection({ node, at, first: leads }: SectionNodeProps) {
  const { act, place } = useViewScope();
  // Posée dans un lieu de l'app, elle suit une autre rangée : l'écart d'une section, même la première.
  const first = leads && place !== "slot";
  const { title, subtitle, actions, children } = node;
  const all = seeAllOf(node);
  // Une phrase qui n'est qu'un nombre compte ce que la section porte : il se lit à côté du titre, pas sur une ligne à lui.
  const count = subtitle && COUNT.test(subtitle) ? subtitle : null;
  const others = actions.filter((action) => action !== all?.action);
  const body = (
    <>
      <Nodes nodes={children} at={at} />
      {others.length > 0 ? <View style={st.actions}>{others.map((action) => <ActionButton key={action.id} action={action} at={at} />)}</View> : null}
    </>
  );
  if (!title) return <View style={first ? null : st.untitled}>{subtitle ? <Txt kind="note" tone="ink3" style={st.note}>{subtitle}</Txt> : null}{body}</View>;
  return (
    <Section title={title} note={count ? undefined : subtitle ?? undefined} aside={count && !all ? <Txt kind="strong" tone="ink3" num>{count}</Txt> : undefined} more={all?.action.label} onMore={all ? () => act(all.action, { at }) : undefined} style={first ? st.first : undefined}>
      {body}
    </Section>
  );
}

/** Un groupe qu'on déplie : sa ligne de titre s'appuie tout entière. */
function FoldSection({ node, at }: Omit<SectionNodeProps, "first">) {
  const { styles } = useSkin();
  const { title, subtitle, icon, collapsed, children } = node;
  const [open, toggle] = useFold(at, collapsed === false);
  const glyph = iconOf(icon);
  return (
    <Animated.View style={[st.fold, styles.fill.bg1]}>
      <Press label={[title, subtitle].filter(Boolean).join(", ")} state={{ expanded: open }} scale={0.99} onPress={toggle} style={st.foldHead}>
        {glyph ? <Icon name={glyph} size={20} tone="ink3" /> : null}
        <View style={st.grow}><Txt kind="row">{title ?? ""}</Txt>{subtitle ? <Txt kind="note" tone="ink3">{subtitle}</Txt> : null}</View>
        <Icon name={open ? "caret_up-regular" : "caret_down-regular"} size={16} tone="ink3" />
      </Press>
      {open ? <View style={st.foldBody}><Nodes nodes={children} at={at} dense /></View> : null}
    </Animated.View>
  );
}

/** Une carte : son titre, sa phrase, son contenu dans un panneau. Un panneau qu'elle contient n'en refait pas un second. */
function CardSection({ node, at }: Omit<SectionNodeProps, "first">) {
  const { title, subtitle, actions, children } = node;
  const own = children.length === 1 && (children[0].kind === "facts" || children[0].kind === "table");
  const body = <Nodes nodes={children} at={at} dense />;
  return (
    <View style={st.card}>
      {title ? <Title size="item" style={st.cardTitle}>{title}</Title> : null}
      {subtitle ? <Txt kind="note" tone="ink3" style={st.note}>{subtitle}</Txt> : null}
      {own ? body : <Panel loose>{body}</Panel>}
      {actions.length > 0 ? <View style={st.actions}>{actions.map((action) => <ActionButton key={action.id} action={action} at={at} />)}</View> : null}
    </View>
  );
}

/** Les lignes groupées des Réglages : ses listes en un seul panneau, ses autres enfants à la suite. */
function SettingsSection({ node, at }: Omit<SectionNodeProps, "first">) {
  const { title, subtitle, children } = node;
  const lines = children.flatMap((child, rank) => (child.kind === "list" ? child.items.map((item) => ({ item, at: `${at}.${rank}/${item.id}` })) : []));
  const rest = children.filter(({ kind }) => kind !== "list");
  return (
    <View>
      {title ? <Caption>{title}</Caption> : null}
      {lines.length > 0 ? <Panel>{lines.map((line) => <SettingsLine key={line.at} {...line} />)}</Panel> : null}
      {rest.length > 0 ? <View style={st.after}><Nodes nodes={rest} at={`${at}.r`} /></View> : null}
      {subtitle ? <Txt kind="note" tone="ink3" style={st.under}>{subtitle}</Txt> : null}
    </View>
  );
}

function SettingsLine({ item, at }: { item: ViewListItem; at: string }) {
  const { act } = useViewScope();
  const { open, badges } = item;
  const [badge] = badges;
  return (
    <View>
      <SettingLine title={item.title} note={item.subtitle ?? item.text ?? undefined} icon={iconOf(item.icon)} value={item.meta[0]} onPress={open ? () => act(open, { at }) : undefined} />
      {badge ? <View style={st.badge}><Tag tone={TAG_TONE[badge.tone]} icon={iconOf(badge.icon)}>{badge.label}</Tag></View> : null}
      {item.controls.length > 0 ? <LineControls controls={item.controls} at={at} /> : null}
    </View>
  );
}

const st = StyleSheet.create({
  grow: { flex: 1, minWidth: 0 },
  first: { marginTop: 0 },
  untitled: { marginTop: 24 },
  note: { marginBottom: 12 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 10, marginTop: 16 },
  fold: { borderRadius: 22, paddingHorizontal: 18, marginTop: 12 },
  foldHead: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 60, paddingVertical: 11 },
  foldBody: { paddingBottom: 18 },
  card: { marginTop: 30 },
  cardTitle: { marginBottom: 10 },
  after: { marginTop: 12 },
  under: { marginTop: 10, marginHorizontal: 2 },
  badge: { marginTop: -6, marginBottom: 12 },
});
