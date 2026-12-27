/** Les blocs simples d'une vue : un texte, des faits, des chiffres, un avis, une image, un code, un vide. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, Icon, Panel, Picture, Progress, Row, Title, Txt, useKitSize, useSkin, type IconName } from "@/kit";
import { Overview } from "@/components/detail/Overview";
import { toast } from "@/kit/shell";
import { copyToClipboard } from "@/utils/clipboard";
import { iconOf, TEXT_TONE } from "../act/looks";
import type { NodeOf, ViewEmpty, ViewTone } from "../types";
import { useLiveShare } from "../view/liveShares";
import { ActionButton, ActionButtons } from "./ActionButton";

export const TextNode = memo(function TextNode({ node: { text, style, tone, clamp } }: { node: NodeOf<"text"> }) {
  if (style === "heading") return <Title size="card" lines={3} tone={TEXT_TONE[tone]}>{text}</Title>;
  if (style === "title") return <Title size="section" lines={3} tone={TEXT_TONE[tone]}>{text}</Title>;
  if (style === "caption") return <Txt kind="note" tone={tone === "neutral" ? "ink3" : TEXT_TONE[tone]}>{text}</Txt>;
  if (clamp && tone === "neutral") return <Overview text={text} lines={clamp} />;
  return <Txt tone={tone === "neutral" ? "ink2" : TEXT_TONE[tone]}>{text}</Txt>;
});

export const FactsNode = memo(function FactsNode({ node: { rows } }: { node: NodeOf<"facts"> }) {
  return (
    <Panel>
      {rows.map((row, rank) => (
        <View key={rank} accessible accessibilityLabel={`${row.label}, ${row.value}`} style={st.fact}>
          <Txt kind="note" tone="ink3" style={st.factName}>{row.label}</Txt>
          <Txt kind="row" tone={TEXT_TONE[row.tone]} style={st.factValue}>{row.value}</Txt>
        </View>
      ))}
    </Panel>
  );
});

export const StatsNode = memo(function StatsNode({ node: { items } }: { node: NodeOf<"stats"> }) {
  const { styles } = useSkin();
  const { pad } = useKitSize();
  return (
    <View style={st.stats}>
      {items.map((stat, rank) => (
        <Animated.View key={rank} accessible accessibilityLabel={[stat.label, stat.value, stat.hint].filter(Boolean).join(", ")} style={[st.stat, { minWidth: pad ? 180 : 140 }, styles.fill.bg1]}>
          <Title size="card" lines={1} tone={TEXT_TONE[stat.tone]}>{stat.value}</Title>
          <Txt kind="strong" lines={2}>{stat.label}</Txt>
          {stat.hint ? <Txt kind="note" tone="ink3" lines={2}>{stat.hint}</Txt> : null}
        </Animated.View>
      ))}
    </View>
  );
});

const NOTICE: Record<ViewTone, IconName> = {
  neutral: "info-regular", info: "info-regular", success: "check_circle-regular", warning: "warning-regular", danger: "warning_circle-regular", brand: "sparkle-regular",
};

export const NoticeNode = memo(function NoticeNode({ node: { tone, title, text, actions }, at }: { node: NodeOf<"notice">; at: string }) {
  return (
    <Panel loose style={st.notice}>
      <View style={st.noticeLine} accessible accessibilityRole={tone === "danger" ? "alert" : undefined} accessibilityLabel={[title, text].filter(Boolean).join(", ")}>
        <Icon name={NOTICE[tone]} size={21} tone={tone === "neutral" ? "ink3" : TEXT_TONE[tone]} />
        <View style={st.grow}>
          {title ? <Txt kind="strong">{title}</Txt> : null}
          <Txt kind="note" tone="ink2">{text}</Txt>
        </View>
      </View>
      <ActionButtons actions={actions} at={at} style={st.noticeActions} />
    </Panel>
  );
});

export const ProgressNode = memo(function ProgressNode({ node: { progress } }: { node: NodeOf<"progress"> }) {
  const { t } = useTranslation("extensionViews");
  const share = useLiveShare(progress);
  return (
    <View style={st.progress}>
      <View style={st.progressLine}>
        <Txt kind="note" tone="ink2" style={st.grow}>{progress.label ?? ""}</Txt>
        {share !== null ? <Txt kind="metaStrong" num>{t("percent", { value: Math.floor(share * 100) })}</Txt> : null}
      </View>
      <Progress value={share ?? 0} height={6} label={progress.label ?? t("loading")} />
    </View>
  );
});

export const CodeNode = memo(function CodeNode({ node: { text, copy } }: { node: NodeOf<"code"> }) {
  const { t } = useTranslation("extensionViews");
  const send = () => { if (copyToClipboard(text)) toast({ text: t("copied"), icon: "copy-regular" }); };
  return (
    <Panel loose style={st.code}>
      <Txt kind="note" selectable style={st.mono}>{text}</Txt>
      {copy ? <Button size="small" icon="copy-regular" onPress={send} style={st.copy}>{t("copy")}</Button> : null}
    </Panel>
  );
});

export const ImageNode = memo(function ImageNode({ node: { image, caption } }: { node: NodeOf<"image"> }) {
  return (
    <View style={st.figure}>
      <View accessible accessibilityRole="image" accessibilityLabel={image.alt ?? caption ?? undefined}><Picture source={image.url || null} shape="wide" radius={18} name={image.alt ?? undefined} /></View>
      {caption ? <Txt kind="note" tone="ink3">{caption}</Txt> : null}
    </View>
  );
});

/** Rien à montrer : ce que la vue en dit, et une sortie. */
export const EmptyBlock = memo(function EmptyBlock({ empty, at }: { empty: ViewEmpty; at: string }) {
  const icon = iconOf(empty.icon);
  return (
    <View style={st.empty}>
      {icon ? <Icon name={icon} size={34} tone="ink3" /> : null}
      <Title size="card" center lines={4}>{empty.title}</Title>
      {empty.text ? <Txt tone="ink2" center style={st.emptyText}>{empty.text}</Txt> : null}
      {empty.action ? <View style={st.emptyAction}><ActionButton action={empty.action} at={at} lead /></View> : null}
    </View>
  );
});

/** Une ligne de réglage qu'on ouvre : l'habit `settings` d'une section. */
export const SettingLine = memo(function SettingLine({ title, note, icon, value, onPress }: { title: string; note?: string; icon?: IconName; value?: string; onPress?: () => void }) {
  return <Row title={title} note={note} icon={icon} value={value} onPress={onPress} />;
});

const st = StyleSheet.create({
  grow: { flex: 1, minWidth: 0 },
  fact: { flexDirection: "row", gap: 16, alignItems: "baseline", paddingVertical: 12 },
  factName: { width: "36%" },
  factValue: { flex: 1, textAlign: "right" },
  stats: { flexDirection: "row", flexWrap: "wrap", gap: 10 },
  stat: { flex: 1, padding: 18, borderRadius: 20, gap: 3 },
  notice: { gap: 14 },
  noticeLine: { flexDirection: "row", gap: 14 },
  noticeActions: { marginLeft: 35 },
  progress: { gap: 8 },
  progressLine: { flexDirection: "row", alignItems: "baseline", gap: 12 },
  code: { gap: 14 },
  mono: { fontFamily: "Menlo" },
  copy: { alignSelf: "flex-start" },
  figure: { gap: 8 },
  empty: { alignItems: "center", paddingVertical: 48, paddingHorizontal: 12 },
  emptyText: { marginTop: 8, maxWidth: 420 },
  emptyAction: { marginTop: 22 },
});
