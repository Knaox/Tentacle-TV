import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { WtAffinityState } from "@tentacle-tv/core/generated/WtAffinityState";
import type { WtAffinityView } from "@tentacle-tv/core/generated/WtAffinityView";
import { Bone, Button, Face, Gutter, Message, RoundButton, Segmented, Txt, useGutters, useKitSize, useSkin, type IconName } from "@/kit";
import { NoPull, useSceneEdge, useScreenScroll } from "@/kit/navigation";
import { toast, usePageHeadRoom, useShellInsets } from "@/kit/shell";
import { RefineCard, type RefineCardHandle } from "@/components/refine/RefineCard";
import type { RefineCardData, Verdict } from "@/components/refine/useRefineDeck";
import { askAffinity } from "../session/roomDoor";
import { AFFINITY_KINDS, KIND_KEY, affinityWords } from "./affinityWords";

/** Le temps de lire ce qu'un autre vient de faire. */
const NOTICE_MS = 3_500;
/** La carte de la maquette, deux sur 2,86. */
const RATIO = 2 / 2.86;
/** Sous la carte : les boutons, leurs noms, où en est chacun. */
const CONTROLS = 172;
const HEAD = 58;

/**
 * LA PILE du groupe : la carte et ses gestes sont ceux d'« Affiner », réduits à deux réponses. L'ordre des cartes, les verdicts,
 * l'annulation et le match sont au moteur ; l'app prend les couleurs de la carte du dessus.
 */
export const AffinityDeck = memo(function AffinityDeck({ view, state }: { view: WtAffinityView; state: WtAffinityState }) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const insets = useShellInsets();
  const gutters = useGutters();
  useScreenScroll();
  useSceneEdge();
  const { pad, width, height } = useKitSize();
  const { deck, members, notice } = view;
  const queue = deck.cards as RefineCardData[];
  const [leaving, setLeaving] = useState<{ card: RefineCardData; verdict: Verdict }[]>([]);
  const [back, setBack] = useState<{ key: string; from: Verdict } | null>(null);
  const [openKey, setOpenKey] = useState<string | null>(null);
  const judged = useRef<{ key: string; verdict: Verdict }[]>([]);
  const top = useRef<RefineCardHandle>(null);

  const onJudge = useCallback((card: RefineCardData, verdict: Verdict) => {
    if (verdict !== "like" && verdict !== "dislike") return;
    judged.current.push({ key: card.key, verdict });
    setLeaving((was) => [...was, { card, verdict }]);
    setBack(null);
    setOpenKey(null);
    void askAffinity({ type: "judge", verdict });
  }, []);
  const onGone = useCallback((key: string) => setLeaving((was) => was.filter(({ card }) => card.key !== key)), []);
  const undo = useCallback(() => {
    const last = judged.current.pop();
    if (last) {
      setBack({ key: last.key, from: last.verdict });
      onGone(last.key);
    }
    void askAffinity({ type: "undo" });
  }, [onGone]);

  // La carte jugée est encore en tête le temps que le moteur réponde : elle ne compte plus.
  const gone = useMemo(() => new Set(leaving.map(({ card }) => card.key)), [leaving]);
  const waiting = queue.filter(({ key }) => !gone.has(key));
  const lead = waiting[0];
  const cards = [...waiting.map((card, depth) => ({ card, depth, away: false })), ...leaving.map(({ card }) => ({ card, depth: 0, away: true }))];
  const onTap = useCallback(() => setOpenKey((was) => (was === null && lead ? lead.key : null)), [lead]);

  const { saveFailed } = deck;
  useEffect(() => {
    if (!saveFailed) return;
    toast({ text: t("swipe:saveFailed"), icon: "warning_circle-regular" });
    void askAffinity({ type: "saveFailedDismiss" });
  }, [saveFailed, t]);
  // Ce qu'un autre vient de faire (il change de type, il écarte un match) : dit une fois.
  useEffect(() => { if (notice) toast({ text: affinityWords(notice.said, t), icon: "users_three-regular", duration: NOTICE_MS }); }, [notice?.id]); // eslint-disable-line react-hooks/exhaustive-deps

  const headTop = usePageHeadRoom();
  const room = height - headTop - HEAD - insets.bottom - CONTROLS;
  const wide = Math.min(pad ? 440 : 420, width - gutters.left - gutters.right, Math.max(180, room) * RATIO);
  const size = { width: wide, height: wide / RATIO };
  const others = members.filter((member) => !member.isSelf);
  const tally = others.map(({ name, judged: count }) => (count === null ? `${name}, ${t("affinityNotJoined").toLocaleLowerCase()}` : t("affinityTally", { name, count }))).join(" · ");
  return (
    <Animated.View style={[st.screen, { paddingTop: headTop }, styles.fill.bg]}>
      <Gutter style={st.head}>
        <Segmented
          options={AFFINITY_KINDS.map((kind) => ({ key: kind, label: t(KIND_KEY[kind]) }))} value={state.kind} label={t("affinityChooseKind")}
          // Changer de type relance la pile pour tous : la page du choix le dit, et compte les titres.
          onChange={() => void askAffinity({ type: "show", view: "kinds" })} style={st.kinds}
        />
        <View accessible accessibilityLabel={tally} style={st.faces}>
          {others.slice(0, 4).map((member) => <Face key={member.userId} picture={member.face.photo} name={member.name} size={34} style={[st.face, member.judged === null && st.absent]} />)}
        </View>
      </Gutter>
      {deck.error || (deck.empty && leaving.length === 0) ? (
        <Gutter style={st.message}>
          {deck.error
            ? <Message art="sad" title={t("swipe:errorTitle")}><Button kind="action" onPress={() => void askAffinity({ type: "retry" })}>{t("affinityRetry")}</Button></Message>
            : <Message art="mascot" title={t("affinityEmptyTitle")} text={t("affinityEmptyBody")}><Button kind="action" onPress={() => void askAffinity({ type: "show", view: "kinds" })}>{t("affinityOtherKind")}</Button></Message>}
        </Gutter>
      ) : (
        <View style={{ paddingLeft: gutters.left, paddingRight: gutters.right, alignItems: "center" }}>
          <NoPull style={size}>
            {deck.loading ? <Bone height={size.height} radius={26} /> : cards.map(({ card, depth, away }) => (
              <RefineCard
                key={card.key} ref={depth === 0 && !away ? top : undefined} card={card} depth={depth} leaving={away} binary
                from={back?.key === card.key ? back.from : null} open={openKey === card.key} onJudge={onJudge} onGone={onGone} onTap={onTap}
              />
            ))}
          </NoPull>
          <View style={st.actions}>
            <Act icon="arrow_counter_clockwise-regular" name={t("swipe:undoShort")} label={t("swipe:undo")} disabled={!deck.canUndo} onPress={undo} size={50} />
            <Act icon="x-bold" name={t("swipe:dislike")} disabled={!lead} onPress={() => top.current?.send("dislike")} />
            <Act icon="check-bold" name={t("swipe:like")} disabled={!lead} onPress={() => top.current?.send("like")} />
          </View>
          <Txt kind="note" tone="ink3" num center lines={2} style={st.tally}>{tally}</Txt>
        </View>
      )}
    </Animated.View>
  );
});

/** Un geste de la pile, en bouton, et son nom dessous. */
function Act({ icon, name, label = name, size = 66, disabled, onPress }: { icon: IconName; name: string; label?: string; size?: number; disabled: boolean; onPress: () => void }) {
  return (
    <View style={st.act}>
      <View style={st.button}><RoundButton icon={icon} label={label} size={size} disabled={disabled} onPress={onPress} /></View>
      <Txt kind="cardNote" tone="ink2" center lines={1} maxFontSizeMultiplier={1.15} accessible={false} importantForAccessibility="no" style={st.name}>{name}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  screen: { flex: 1 },
  head: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 14, height: HEAD - 8, marginBottom: 8 },
  kinds: { flexShrink: 1, flexGrow: 0, width: 250 },
  faces: { flexDirection: "row", paddingLeft: 6 },
  face: { marginLeft: -6 },
  absent: { opacity: 0.4 },
  message: { paddingTop: 20 },
  actions: { flexDirection: "row", gap: 18, marginTop: 24 },
  act: { width: 100, alignItems: "center" },
  // Les petits et les grands s'alignent par le bas : leurs noms sont sur une ligne.
  button: { height: 66, justifyContent: "flex-end", marginBottom: 7 },
  name: { fontFamily: "Figtree-W600" },
  tally: { marginTop: 12 },
});
