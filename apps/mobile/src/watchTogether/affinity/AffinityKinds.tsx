import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtAffinityKind } from "@tentacle-tv/core/generated/WtAffinityKind";
import type { WtAffinityView } from "@tentacle-tv/core/generated/WtAffinityView";
import { Button, GiantTitle, Gutter, Icon, Press, Spinner, Tag, Title, Txt, useSkin, type IconName } from "@/kit";
import Animated from "react-native-reanimated";
import { ScreenScroll } from "@/kit/navigation";
import { usePageHeadRoom } from "@/kit/shell";
import { askAffinity } from "../session/roomDoor";
import { AFFINITY_KINDS, KIND_KEY, affinityWords } from "./affinityWords";

const ICON: Record<WtAffinityKind, IconName> = { movie: "film_slate-fill", series: "television-fill", anime: "sparkle-fill" };

/** Films, séries ou animés : chacun avec ce que TOUT le groupe peut lire. Choisir la lance chez tout le monde. */
export const AffinityKinds = memo(function AffinityKinds({ view }: { view: WtAffinityView | null }) {
  const { t } = useTranslation("watchTogether");
  const running = view?.state ?? null;
  const kinds = view?.kinds;
  return (
    <ScreenScroll contentContainerStyle={{ paddingTop: usePageHeadRoom() }}>
      <Gutter style={st.page}>
        <GiantTitle size="page" lines={3}>{t(running ? "affinityChooseKind" : "affinityFind")}</GiantTitle>
        <Txt tone="ink2" style={st.words}>{t(running ? "affinitySwitchWarning" : "affinityFindHint")}</Txt>
        {kinds?.failed ? (
          <View style={st.failed}>
            <Txt tone="ink2">{kinds.problem ? affinityWords(kinds.problem, t) : t("affinityKindsError")}</Txt>
            <Button onPress={() => void askAffinity({ type: "retry" })}>{t("affinityRetry")}</Button>
          </View>
        ) : (
          <View style={st.kinds}>
            {AFFINITY_KINDS.map((kind) => (
              <Kind
                key={kind} kind={kind} count={kinds?.counts?.[kind] ?? null} busy={kinds?.busy === kind} held={kinds?.busy != null}
                tag={running?.kind === kind ? "affinityCurrent" : kinds?.counts?.resume.includes(kind) ? "affinityResume" : null}
              />
            ))}
          </View>
        )}
        {kinds?.problem && !kinds.failed ? <Txt tone="bad" accessibilityRole="alert" style={st.problem}>{affinityWords(kinds.problem, t)}</Txt> : null}
        {running ? <Button wide onPress={() => void askAffinity({ type: "show", view: "deck" })} style={st.back}>{t("back")}</Button> : null}
        <Txt kind="note" tone="ink3" style={st.small}>{t("affinityScope")} {t("affinityPrivate")}</Txt>
      </Gutter>
    </ScreenScroll>
  );
});

function Kind({ kind, count, busy, held, tag }: { kind: WtAffinityKind; count: number | null; busy: boolean; held: boolean; tag: string | null }) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const note = busy ? t("affinityPreparing") : count === null ? t("affinityCounting") : count === 0 ? t("affinityKindNone") : t("affinityKindCount", { count });
  const name = t(KIND_KEY[kind]);
  return (
    <Press label={`${name}, ${note}`} disabled={!count || (held && !busy)} busy={busy} scale={0.98} onPress={() => void askAffinity({ type: "start", kind })} style={st.kind} testID={`wt-affinity-kind-${kind}`}>
      <Animated.View style={[StyleSheet.absoluteFill, st.plate, styles.fill.bg1]} />
      <Icon name={ICON[kind]} size={30} tone="key" />
      <View style={st.grow}><Title size="section">{name}</Title><Txt kind="note" tone="ink2" num>{note}</Txt></View>
      {busy ? <Spinner size={20} tone="ink3" /> : tag ? <View><Tag tone="key">{t(tag)}</Tag></View> : null}
    </Press>
  );
}

const st = StyleSheet.create({
  page: { paddingTop: 12, paddingBottom: 30 },
  words: { marginTop: 10, marginBottom: 22, maxWidth: 560 },
  kinds: { gap: 10, maxWidth: 620 },
  kind: { flexDirection: "row", alignItems: "center", gap: 18, minHeight: 88, paddingHorizontal: 20, paddingVertical: 14 },
  plate: { borderRadius: 24, borderCurve: "continuous" },
  grow: { flex: 1, gap: 4 },
  failed: { gap: 14, alignItems: "flex-start" },
  problem: { marginTop: 14 },
  back: { marginTop: 14, maxWidth: 620 },
  small: { marginTop: 22, maxWidth: 560 },
});
