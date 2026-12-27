import { memo, useCallback, useEffect, useState, type ReactNode } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, useDerivedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { askCore, readyCoreDoor, useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { ColdStartCard } from "@tentacle-tv/core/generated/ColdStartCard";
import type { ColdStartTitle } from "@tentacle-tv/core/generated/ColdStartTitle";
import { Bone, Button, GiantTitle, Grid, Gutter, Icon, Message, Picture, Press, SkinFade, SkinProvider, Txt, useGutters, useKitSize, useLook, useSkin } from "@/kit";
import { springTo, timeTo } from "@/kit/motion";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { toast } from "@/kit/shell";
import { RECO_PAGE } from "@/components/reco/recoPage";

const GRID = { domain: "discovery", type: "recoColdStart" } as const;
/** La grille se montre par paquets. */
const STEP = 24;
const COLUMNS = { columns: 3, min: 150, gap: 10, rowGap: 14 } as const;
const THEME = { id: "" };

/**
 * « VOS GOÛTS » : le premier choix. On touche ce qu'on a aimé ; à cinq signaux, les recommandations ont de quoi partir. Rien
 * ne se referme tout seul : c'est le bouton qui y mène. Le moteur écrit chaque goût, un refus le rend.
 */
export function TasteScreen() {
  return <SkinProvider face={useLook(THEME)}><Taste /></SkinProvider>;
}

function Taste() {
  const { t } = useTranslation();
  const safe = useSafeAreaInsets();
  const { pad } = useKitSize();
  const { back } = useScreenBack();
  const cards = useCoreQuery(GRID);
  const signals = useCoreQuery(RECO_PAGE, { select: (page) => page.signalCount }).data ?? 0;
  const target = useCoreQuery({ domain: "discovery", type: "coldStartTarget" }).data ?? 5;
  const [visible, setVisible] = useState(STEP);
  // Vue, la grille ne s'impose plus à ce compte sur cet appareil : « Plus tard » compte aussi.
  useEffect(() => {
    const door = readyCoreDoor();
    if (door) void askCore(door, { domain: "discovery", type: "markColdStartAck" });
  }, []);

  const like = useCoreGesture({
    ask: ({ title, liked }: { title: ColdStartTitle; liked: boolean }) => ({ domain: "discovery", type: "coldStartLike", title, liked }),
    show: ({ title, liked }, cache) => cache.patch(GRID, (list) => list.map((card) => (card.title.jellyfinItemId === title.jellyfinItemId ? { ...card, liked } : card))),
    refused: () => toast({ text: t("homeMobile:refused"), icon: "warning_circle-regular" }),
  });
  const { run } = like;
  const warm = useCoreGesture({ ask: () => ({ domain: "discovery", type: "recoWarmup" }) });
  const finish = useCallback(() => { void warm.run(undefined); back(); }, [warm, back]);

  const list = cards.data ?? [];
  const chosen = signals + list.filter(({ liked }) => liked).length;
  const ready = chosen >= target;
  return (
    <>
      <ScreenScroll contentContainerStyle={{ paddingTop: safe.top + 24, paddingBottom: safe.bottom + 110 }}>
        <Gutter>
          <Txt kind="note" tone="ink3">{t("homeMobile:tasteKicker")}</Txt>
          <GiantTitle size="page" lines={3} style={st.title}>{t("reco:coldTitle")}</GiantTitle>
          <Txt tone="ink2" style={st.text}>{t("homeMobile:tasteText")}</Txt>
          {cards.status === "refused"
            ? <Message art="sad" title={t("reco:loadError")}><Button onPress={() => void cards.reload()}>{t("common:retry")}</Button></Message>
            : cards.data
              ? <Grid {...COLUMNS} items={list.slice(0, visible)} keyOf={keyOf} render={(card) => <Pick card={card} onTurn={run} />} />
              : <Grid {...COLUMNS} items={WAITING} keyOf={String} render={(rank, width) => <Bone width={width} height={width * 1.5} rank={rank % 6} />} />}
          {list.length > visible ? <Button wide style={st.more} onPress={() => setVisible((n) => n + STEP)}>{t("reco:coldMore")}</Button> : null}
        </Gutter>
      </ScreenScroll>
      <Foot>
        <Button onPress={back}>{t("reco:coldLater")}</Button>
        <Button kind="action" wide disabled={!ready} onPress={finish} style={st.go} label={ready ? t(pad ? "reco:coldCta" : "homeMobile:tasteDone") : t("reco:coldProgress", { count: Math.min(chosen, target) })}>
          {ready ? t(pad ? "reco:coldCta" : "homeMobile:tasteDone") : t("reco:coldProgress", { count: Math.min(chosen, target) })}
        </Button>
      </Foot>
    </>
  );
}

const keyOf = (card: ColdStartCard) => card.title.jellyfinItemId;
const WAITING = Array.from({ length: 12 }, (_, rank) => rank);

/** Un titre à aimer : toute l'affiche s'appuie, un cœur s'y pose. */
const Pick = memo(function Pick({ card, onTurn }: { card: ColdStartCard; onTurn: (turn: { title: ColdStartTitle; liked: boolean }) => unknown }) {
  const { styles } = useSkin();
  const { title, liked, posterUrl } = card;
  const heart = useDerivedValue(() => springTo(liked ? 1 : 0, "card"), [liked]);
  const veil = useAnimatedStyle(() => ({ opacity: timeTo(liked ? 1 : 0, 200) }), [liked]);
  const grow = useAnimatedStyle(() => ({ transform: [{ scale: 0.4 + heart.value * 0.6 }] }));
  const press = useCallback(() => void onTurn({ title, liked: !liked }), [onTurn, title, liked]);
  return (
    <Press role="checkbox" state={{ checked: liked }} label={title.year ? `${title.name}, ${title.year}` : title.name} onPress={press}>
      <Picture source={posterUrl} name={title.name}>
        <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, veil]}>
          <Animated.View style={[StyleSheet.absoluteFill, st.veil, styles.fill.stage]} />
          <Animated.View style={[StyleSheet.absoluteFill, st.center, grow]}><Icon name="heart-fill" size={38} color="#ffffff" /></Animated.View>
        </Animated.View>
      </Picture>
    </Press>
  );
});

/** Les deux sorties, au pouce, sur un fond qui s'efface vers la grille. */
function Foot({ children }: { children: ReactNode }) {
  const safe = useSafeAreaInsets();
  const { left, right } = useGutters();
  return (
    <Animated.View pointerEvents="box-none" style={[st.foot, { paddingLeft: left, paddingRight: right, paddingBottom: Math.max(safe.bottom, 16) + 6 }]}>
      <SkinFade role="bg" at={FOOT_AT} alphas={FOOT} style={StyleSheet.absoluteFill} />
      {children}
    </Animated.View>
  );
}

/** Plein dès le haut des boutons : aucune affiche ne passe dessous. */
const FOOT_AT = [0, 0.2, 0.38, 1] as const;
const FOOT = [0, 0.62, 1, 1] as const;

const st = StyleSheet.create({
  title: { marginTop: 6 },
  text: { marginTop: 12, marginBottom: 22 },
  more: { marginTop: 22 },
  veil: { opacity: 0.6 },
  center: { alignItems: "center", justifyContent: "center" },
  foot: { position: "absolute", left: 0, right: 0, bottom: 0, paddingTop: 56, flexDirection: "row", gap: 10 },
  go: { flex: 1, maxWidth: 420 },
});
