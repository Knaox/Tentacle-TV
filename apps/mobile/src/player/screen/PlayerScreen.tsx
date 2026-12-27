import { useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { SkinProvider, GRAPHITE } from "@/kit";
import { useScreenBack, useStillScreen } from "@/kit/navigation";
import { RoomFrame, RoomLayers, useFilmPlace, useRoomChrome } from "@/watchTogether/player";
import { PlayerStatusBar } from "../chrome/PlayerStatusBar";
import { PlayerSurface } from "../engine/PlayerSurface";
import type { PlayTarget } from "../openPlayer";
import { useStillWatchingBackgroundNotice } from "../stillWatching/useStillWatchingBackgroundNotice";
import { PlayerLayers } from "./PlayerLayers";
import { usePlayerLayout } from "./screenTokens";
import { useDevHandle } from "./useDevHandle";
import { useTurn } from "./useTurn";
import { usePlayer } from "./usePlayer";

/** Une présence par seconde suffit au moteur. */
const PRESENCE_EVERY_MS = 1000;

/**
 * LE LECTEUR. Il exécute les ordres du moteur et raconte ce qu'il fait ; ce qui se voit vient de la séance (`SessionView`).
 * Du graphite, jamais une couleur : seul le film en a.
 */
export function PlayerScreen(target: PlayTarget) {
  return (
    <SkinProvider face={GRAPHITE} mode="dark">
      <Player {...target} />
    </SkinProvider>
  );
}

function Player(target: PlayTarget) {
  const { back } = useScreenBack();
  const turn = useTurn();
  const { straighten } = turn;
  const player = usePlayer(target, back, straighten);
  const { session, view, pip, cast, airPlay, picture, setPicture } = player;
  const chrome = useRoomChrome(target.itemId);
  const layout = usePlayerLayout(useFilmPlace(chrome.open));
  useStillScreen();
  useDevHandle(player);

  const presence = view.presence;
  const countdown = useRef(0);
  if (presence.kind === "asking") countdown.current = presence.countdownMs;
  useStillWatchingBackgroundNotice(presence.kind === "quiet" ? "none" : presence.kind, countdown.current);

  const touched = useRef(0);
  const onTouch = useCallback(() => {
    // « Vous regardez encore ? » a ses propres gestes : un doigt posé sur « Mettre en pause » y répondrait avant lui.
    if (session.read().presence.kind !== "quiet") return;
    const now = Date.now();
    if (now - touched.current < PRESENCE_EVERY_MS) return;
    touched.current = now;
    session.gesture({ kind: "presence" });
  }, [session]);

  const [controls, setControls] = useState(true);
  const { active: small } = pip;
  // La petite fenêtre s'ouvre : rien ne reste posé sur l'image.
  const { close: closeGroup } = chrome;
  useEffect(() => { if (small) closeGroup(); }, [small, closeGroup]);
  return (
    <RoomFrame chrome={chrome}>
      <View style={st.stage} onTouchStart={onTouch}>
        <PlayerStatusBar controlsVisible={controls || cast.active} pipActive={small} />
        <PlayerSurface
          session={session} view={view} picture={picture} subtitleFloor={controls && !small ? layout.subtitleFloor : 0}
          onPictureInPicture={pip.heard} onAirPlay={airPlay.heard} onPicture={setPicture}
        />
        {small ? null : <PlayerLayers player={player} layout={layout} group={chrome.tool} groupLayers={(shown) => <RoomLayers chrome={chrome} layout={layout} controls={shown} />} turn={turn} onControls={setControls} />}
      </View>
    </RoomFrame>
  );
}

const st = StyleSheet.create({ stage: { flex: 1, backgroundColor: "#000", overflow: "hidden" } });
