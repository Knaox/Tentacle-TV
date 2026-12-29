/**
 * LA SOIRÉE, HORS DU FILM : on range son accueil ou on lit une fiche, et le groupe parle. Un message reçu paraît en haut, dans du
 * verre — le visage, les mots, l'emoji ou le GIF —, un appui ouvre la conversation prête à écrire. Une pastille reste au-dessus de
 * la barre tant que la soirée dure. Rien dans Octave (on les retrouve en sortant), rien par-dessus une saisie. L'app dit où elle
 * est (`awayPlaces`) ; ce qui paraît, combien de temps, et ce qui se range dessous, le moteur en décide (`watch_together/around`).
 */
import { memo, useEffect, useSyncExternalStore } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut, ZoomIn, ZoomOut, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { usePathname } from "expo-router";
import { useTranslation } from "react-i18next";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useCoreFeature } from "@tentacle-tv/api-client";
import { useBootIntroLanded } from "@tentacle-tv/brand-intro-native";
import { CountBadge, Glass, Icon, Press, SkinProvider, useKitSize } from "@/kit";
import { TIME, timeTo, useCalm } from "@/kit/motion";
import { BAR, barFootprint } from "@/kit/shell/barGeometry";
import { useKeyboardUp } from "@/kit/shell/keyboard";
import { useSheetOpen } from "@/kit/shell/sheet/sheetStore";
import { useShell } from "@/kit/shell/shellStore";
import { readWhoGate, subscribeWhoGate } from "@/family/who/whoGate";
import { useScreenReaderEnabled } from "@/hooks/useScreenReaderEnabled";
import { setRoomSheet } from "../session/roomSheets";
import { askRoom } from "../session/roomDoor";
import { listenToRoom } from "../session/roomEvents";
import { isHomePath, isWatching } from "../session/roomPaths";
import { useRoomAround, useRoomChat, useRoomSession } from "../session/roomStore";
import { AwayNoteCard } from "./AwayNoteCard";
import { awayPlace } from "./awayPlaces";
import { useDoorCarried } from "./doorStore";

const openChat = () => setRoomSheet("chat");
const dismiss = () => void askRoom({ type: "aroundNoteDismiss" });

export const AwayRoom = memo(function AwayRoom() {
  const inRoom = useRoomSession()?.isInGroup === true;
  const hasChat = useCoreFeature("watchTogether.chat");
  // Sans soirée, rien n'est monté : ni écoute du clavier, ni mesure. Le moteur, lui, sait toujours où est l'app.
  usePlaceTold(inRoom && hasChat);
  return inRoom && hasChat ? <SkinProvider place="frame"><Away /></SkinProvider> : null;
});

function Away() {
  const chat = useRoomChat();
  const landed = useBootIntroLanded();
  const home = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase === "closed";
  const path = usePathname();
  const { door } = awayPlace(path, landed && home);
  const carried = useDoorCarried() && isHomePath(path);
  // On écrit quelque part : rien ne passe par-dessus.
  const typing = useKeyboardUp();
  const sheet = useSheetOpen();
  const around = useRoomAround();
  const note = around?.note ?? null;
  return (
    <>
      {door && !typing && !sheet && !carried ? <Door unread={chat?.unread ?? 0} /> : null}
      {note ? <AwayNoteCard note={note} under={around?.under ?? 0} onOpen={() => { dismiss(); openChat(); }} onDismiss={dismiss} /> : null}
    </>
  );
}

/** Où en est l'app, dit au moteur à chaque changement. `talks` : il y a un groupe et un chat. */
function usePlaceTold(talks: boolean): void {
  const landed = useBootIntroLanded();
  const home = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate).phase === "closed";
  const typing = useKeyboardUp();
  const reader = useScreenReaderEnabled();
  const path = usePathname();
  const notes = talks && awayPlace(path, landed && home).notes && !typing;
  const watching = isWatching();
  // À l'écoute d'abord : ce qu'il répond ne se redit pas.
  useEffect(() => { void listenToRoom().then(() => askRoom({ type: "aroundPlace", place: { notes, watching, reader } })); }, [notes, watching, reader]);
}

const DOOR = 44;

/** La pastille du chat, dans le vide que chaque page laisse au-dessus de la barre et du mini-lecteur. */
function Door({ unread }: { unread: number }) {
  const { t } = useTranslation("watchTogether");
  const safe = useSafeAreaInsets();
  const { pad } = useKitSize();
  // Repliée, la barre a pris le mini-lecteur chez elle : la pastille redescend avec lui.
  const mini = useShell((s) => s.miniShown && !s.folded);
  const calm = useCalm();
  const bottom = pad ? Math.max(safe.bottom, 20) : barFootprint(safe.bottom, false) + 8;
  const lift = useSharedValue(mini && !pad ? BAR.miniRise : 0);
  useEffect(() => { lift.value = timeTo(mini && !pad ? BAR.miniRise : 0, TIME.fold); }, [lift, mini, pad]);
  const rise = useAnimatedStyle(() => ({ transform: [{ translateY: -lift.value }] }));
  return (
    <Animated.View pointerEvents="box-none" style={[st.door, { bottom, right: pad ? 24 : 16 }, rise]}>
    <Animated.View entering={calm ? FadeIn.duration(TIME.fade) : ZoomIn.duration(TIME.fold)} exiting={calm ? FadeOut.duration(TIME.fade) : ZoomOut.duration(TIME.exit)}>
      <Press label={unread > 0 ? t("chatUnreadAria", { count: unread }) : t("chatOpenAria")} onPress={openChat} scale={0.92} hitSlop={6} style={st.round} testID="wt-away-door">
        <Glass radius={DOOR / 2} interactive />
        <Icon name={unread > 0 ? "chat_circle_text-fill" : "chat_circle_text-regular"} size={21} tone={unread > 0 ? "key" : "ink"} />
      </Press>
      {unread > 0 ? <View pointerEvents="none" style={st.count}><CountBadge count={unread} /></View> : null}
    </Animated.View>
    </Animated.View>
  );
}

const st = StyleSheet.create({
  door: { position: "absolute", width: DOOR, height: DOOR },
  round: { width: DOOR, height: DOOR, borderRadius: DOOR / 2, alignItems: "center", justifyContent: "center" },
  count: { position: "absolute", top: -5, right: -5 },
});
