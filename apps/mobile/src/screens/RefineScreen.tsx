import { useCallback, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Bone, Button, Gutter, Message, RoundButton, SkinProvider, Txt, useGutters, useKitSize, useLook, useSkin, type RoundButtonProps } from "@/kit";
import { NoPull, useSceneEdge, useScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { RefineCard, type RefineCardHandle } from "@/components/refine/RefineCard";
import { useRefineDeck, type RefineCardData, type Verdict } from "@/components/refine/useRefineDeck";
import { setForYou } from "@/components/reco/page/forYouStore";
import { useOpenReco } from "@/components/reco/useOpenReco";

/** Les cartes qu'on voit : celle qu'on juge, et deux derrière. */
const SHOWN = 3;
/** La carte de la maquette, deux sur 2,86. */
const RATIO = 2 / 2.86;
/** Sous la carte : les boutons, leurs noms, le compte. */
const CONTROLS = 146;

interface Leaving {
  card: RefineCardData;
}

/**
 * « AFFINER » : une pile de titres à juger d'un geste, à droite, à gauche, vers le haut, vers le bas ; les mêmes gestes en
 * boutons. L'app prend les couleurs de la carte du dessus.
 */
export function RefineScreen() {
  const deck = useRefineDeck();
  const lead = deck.queue[0];
  const look = useLook(lead ? { id: lead.key, pictures: lead.posterUrl ? [lead.posterUrl] : [] } : { id: "" });
  return <SkinProvider face={look}><Refine deck={deck} /></SkinProvider>;
}

function Refine({ deck }: { deck: ReturnType<typeof useRefineDeck> }) {
  const { t } = useTranslation();
  const { styles } = useSkin();
  const insets = useShellInsets();
  const gutters = useGutters();
  // Rien ne défile et aucune image n'est sous l'en-tête : la coquille doit l'apprendre, sinon il garde l'encre de la scène.
  useScreenScroll();
  useSceneEdge();
  const { pad, width, height } = useKitSize();
  const { queue, counts, canUndo, loaded, failed, libraryOnly, judge, undo, retry } = deck;
  const [leaving, setLeaving] = useState<Leaving[]>([]);
  const [back, setBack] = useState<{ key: string; from: Verdict } | null>(null);
  const [openKey, setOpenKey] = useState<string | null>(null);
  const top = useRef<RefineCardHandle>(null);
  const { open: openPage, canOpen } = useOpenReco();

  const onJudge = useCallback((card: RefineCardData, verdict: Verdict) => {
    setLeaving((was) => [...was, { card }]);
    setBack(null);
    setOpenKey(null);
    judge(card, verdict);
  }, [judge]);
  const onGone = useCallback((key: string) => setLeaving((was) => was.filter(({ card }) => card.key !== key)), []);
  const onUndo = useCallback(() => {
    const last = undo();
    if (last) setBack({ key: last.card.key, from: last.verdict });
  }, [undo]);

  // La carte jugée est encore en tête de file le temps que le moteur réponde : elle ne compte plus.
  const gone = useMemo(() => new Set(leaving.map(({ card }) => card.key)), [leaving]);
  const waiting = queue.filter(({ key }) => !gone.has(key));
  const lead = waiting[0];
  const cards = [...waiting.slice(0, SHOWN).map((card, depth) => ({ card, depth, away: false })), ...leaving.map(({ card }) => ({ card, depth: 0, away: true }))];
  const onTap = useCallback(() => setOpenKey((was) => (was === null && lead ? lead.key : null)), [lead]);

  // La plus grande carte qui tient entre l'en-tête et la barre.
  const headTop = insets.top + (pad ? 56 : 10);
  const room = height - headTop - insets.bottom - CONTROLS;
  const wide = Math.min(pad ? 440 : 420, width - gutters.left - gutters.right, Math.max(200, room) * RATIO);
  const size = { width: wide, height: wide / RATIO };
  const done = loaded && !lead && leaving.length === 0;
  return (
    <Animated.View style={[st.screen, { paddingTop: headTop }, styles.fill.bg]}>
      {failed || done ? (
        <Gutter style={st.message}>
          {failed
            ? <Message art="sad" title={t("swipe:errorTitle")}><Button kind="action" onPress={() => void retry()}>{t("swipe:retry")}</Button></Message>
            : <Message art="mascot" title={t("swipe:emptyTitle")} text={t("swipe:emptyBody")}><Button kind="action" onPress={toForYou}>{t("swipe:emptyCta")}</Button></Message>}
        </Gutter>
      ) : (
        <View style={{ paddingLeft: gutters.left, paddingRight: gutters.right, alignItems: "center" }}>
          <NoPull style={size}>
            {loaded ? cards.map(({ card, depth, away }) => (
              <RefineCard
                key={card.key} ref={depth === 0 && !away ? top : undefined} card={card} depth={depth} leaving={away}
                from={back?.key === card.key ? back.from : null} open={openKey === card.key} onJudge={onJudge} onGone={onGone} onTap={onTap}
              />
            )) : <Bone height={size.height} radius={26} />}
          </NoPull>
          <View style={[st.actions, { width: Math.min(420, width - gutters.left - gutters.right) }]}>
            <Act icon="arrow_counter_clockwise-regular" name={t("swipe:undoShort")} label={t("swipe:undo")} disabled={!canUndo} onPress={onUndo} size={46} />
            <Act icon="x-bold" name={t("swipe:dislike")} disabled={!lead} onPress={() => top.current?.send("dislike")} />
            <Act apart kind="action" icon="heart-fill" name={t("swipe:superlike")} disabled={!lead} onPress={() => top.current?.send("superlike")} />
            <Act icon="check-bold" name={t("swipe:like")} disabled={!lead} onPress={() => top.current?.send("like")} />
            <Act icon="arrow_down-regular" name={t("swipe:skip")} disabled={!lead} onPress={() => top.current?.send("skip")} size={46} />
          </View>
          <Txt kind="note" tone="ink3" num center style={st.counts}>
            {libraryOnly ? t("swipe:libraryOnlyShort") : [
              t("swipe:countLike", { count: counts.like }), t("swipe:countSuper", { count: counts.superlike }), t("swipe:countDislike", { count: counts.dislike }),
            ].join(", ")}
          </Txt>
          {/* Retournée, une carte hors de la bibliothèque mène à sa page chez l'extension qui la sert. */}
          {lead && openKey === lead.key && !lead.jellyfinItemId && canOpen(lead)
            ? <Button size="small" style={st.page} onPress={() => openPage(lead)}>{t("reco:heroOpenVigie")}</Button> : null}
        </View>
      )}
    </Animated.View>
  );
}

/** Un geste de la pile, en bouton, et son nom dessous. */
function Act({ name, label = name, size = 62, apart, ...button }: Omit<RoundButtonProps, "label"> & { name: string; label?: string; apart?: boolean }) {
  const { pad } = useKitSize();
  return (
    <View style={[{ width: size }, apart && st.apart]}>
      <View style={st.act}><RoundButton {...button} label={label} size={size} /></View>
      {/* Le nom déborde de son bouton, de part et d'autre : « Coup de cœur » tient sur une ligne. */}
      <Txt kind="cardNote" tone="ink2" center lines={2} accessible={false} importantForAccessibility="no" style={[st.name, { width: pad ? 100 : 92, marginLeft: (size - (pad ? 100 : 92)) / 2 }]}>{name}</Txt>
    </View>
  );
}

const toForYou = () => setForYou({ section: "forYou" });

const st = StyleSheet.create({
  screen: { flex: 1 },
  page: { marginTop: 8 },
  message: { paddingTop: 20 },
  actions: { flexDirection: "row", justifyContent: "space-between", marginTop: 26 },
  // Les petits et les grands s'alignent par le bas : leurs noms sont sur une ligne.
  act: { height: 62, marginBottom: 7, justifyContent: "center" },
  // Les deux noms les plus longs se suivent : le bouton du milieu leur laisse un blanc.
  apart: { marginHorizontal: 7 },
  name: { fontFamily: "Figtree-W600" },
  counts: { marginTop: 12 },
});
