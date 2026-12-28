/**
 * « QUI REGARDE ? » EN ENTIER : les visages, le code, le serveur qui ne répond pas. Le même écran à l'ouverture de l'app et
 * pour « Changer de profil » ; avec un serveur comme en direct. Toujours sombre : il n'y a que des images.
 */
import { memo, useCallback, useEffect, useRef, useState } from "react";
import { BackHandler, StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { StatusBar } from "expo-status-bar";
import { NavigationInk } from "@/kit/shell/NavigationInk";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import type { WhoBoard } from "@tentacle-tv/core/generated/WhoBoard";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { SkinProvider, Spinner, Txt, useKitSize, useLook, useSkin } from "@/kit";
import { useWhoPick } from "./useWhoPick";
import { WhoBands } from "./WhoBands";
import { WhoFoot } from "./WhoFoot";
import { whoFootHeight } from "./bands";
import { WhoCorners } from "./WhoCorners";
import { WhoPin } from "./WhoPin";
import { WhoTrouble } from "./WhoTrouble";
import { useWhoWords } from "./whoWords";

export interface WhoPickerProps {
  board: WhoBoard | null;
  /** Les profils n'ont pas pu se lire. */
  failed?: boolean;
  /** `stay` : la case, telle qu'elle est cochée au moment du choix. */
  onOpened: (tile: WhoTile, switched: boolean, managing: boolean) => void;
  onSignIn: (serverUrl: string, name: string) => void;
  /** Relire la liste ; faux : le serveur ne répond toujours pas. */
  onReload: () => Promise<boolean>;
  /** Depuis une session : revenir d'où l'on vient. */
  onCancel?: () => void;
  /** Depuis sa session, la page de la famille s'ouvre tout droit ; à l'ouverture, SON profil d'abord. */
  onManage?: () => void;
  /** « Continuer hors ligne ». */
  onLeave: () => void;
  onBusy?: (busy: boolean) => void;
  /** Un profil désigné d'avance (un visage touché ailleurs) : son code, ou son ouverture. */
  wanted?: string | null;
}

/** Au-delà, l'ouverture se dit. */
const SLOW_MS = 500;

export const WhoPicker = memo(function WhoPicker(props: WhoPickerProps) {
  const [face, setFace] = useState<WhoTile | null>(null);
  const look = useLook(face?.portraitUrl ? { id: `face:${face.portraitUrl}`, place: "own", pictures: [face.portraitUrl] } : { id: "" });
  return (
    <SkinProvider mode="dark" face={look}>
      <StatusBar style="light" animated />
      <NavigationInk ink="light" />
      <Picker {...props} onFace={setFace} />
    </SkinProvider>
  );
});

function Picker({ board, failed = false, onOpened, onSignIn, onReload, onCancel, onManage, onLeave, onBusy, wanted, onFace }: WhoPickerProps & { onFace: (tile: WhoTile | null) => void }) {
  const { styles } = useSkin();
  const { t, message } = useWhoWords();
  const { bottom } = useSafeAreaInsets();
  const [touched, setTouched] = useState<boolean | null>(null);
  const stay = board?.stay === null || board === null ? null : touched ?? board.stay;
  const checked = useRef(stay);
  checked.current = stay;
  const managing = useRef(false);

  const flow = useWhoPick({
    stay: () => checked.current,
    onOpened: (tile, switched) => onOpened(tile, switched, managing.current),
    onSignIn, onStale: () => void onReload(), onBusy,
  });
  const { pin, opening, opened, notice, unreachable, choose, back, reached } = flow;
  // La séance change pendant l'ouverture, et la liste se relit pour elle : les visages restent ceux du choix jusqu'au bout.
  const chosenFrom = useRef(board);
  if (!opening) chosenFrom.current = board;
  const faces = chosenFrom.current ?? board;

  const pick = useCallback((tile: WhoTile) => {
    managing.current = false;
    onFace(tile);
    choose(tile);
  }, [choose, onFace]);
  const manage = useCallback(() => {
    if (onManage) {
      onManage();
      return;
    }
    const own = board?.tiles.find((tile) => tile.id === board.manager);
    if (!own) return;
    pick(own);
    managing.current = true;
  }, [board, onManage, pick]);
  const retry = useCallback(async () => {
    if (await onReload()) reached();
  }, [onReload, reached]);
  const leavePin = useCallback(() => {
    managing.current = false;
    back();
  }, [back]);

  const asked = useRef(wanted ?? null);
  useEffect(() => {
    const tile = asked.current ? board?.tiles.find((one) => one.id === asked.current) : undefined;
    if (!tile) return;
    asked.current = null;
    pick(tile);
  }, [board, pick]);

  // Android, le bouton Retour : du code aux visages, des visages à la page d'avant ; à l'ouverture, il ne fait rien.
  useEffect(() => {
    const held = BackHandler.addEventListener("hardwareBackPress", () => {
      if (pin) leavePin();
      else onCancel?.();
      return true;
    });
    return () => held.remove();
  }, [pin, leavePin, onCancel]);

  const slow = useSlow(opening !== null && !opened);
  const { pad } = useKitSize();
  const manages = !!board?.manager;
  const tall = whoFootHeight({ asks: stay !== null, manages, pad });
  const foot = tall === 0 ? 0 : tall + bottom;
  const troubled = unreachable || (failed && !board);
  return (
    <Animated.View style={[st.fill, styles.fill.stage]}>
      {troubled && !pin && !opening ? (
        <WhoTrouble onRetry={retry} onLeave={onLeave} onCancel={onCancel} />
      ) : faces ? (
        <WhoBands tiles={faces.tiles} chosen={pin ? null : opening} slow={slow} foot={foot} bottom={foot > 0 ? 0 : bottom} cornered={!!onCancel} onPick={pick} />
      ) : (
        <View style={st.waiting}><Spinner size={30} /><Txt tone="ink2">{t("familyMobile:launch.loading")}</Txt></View>
      )}
      {board && !troubled && !opening && !pin ? (
        <>
          <WhoCorners onCancel={onCancel} />
          {foot > 0 ? <WhoFoot checked={stay} onToggle={() => setTouched(!stay)} onManage={manages ? manage : undefined} bottom={bottom} /> : null}
        </>
      ) : null}
      {notice && !pin && !troubled ? (
        <Animated.View entering={FadeIn.duration(180)} exiting={FadeOut.duration(150)} pointerEvents="none" style={st.notice}>
          <Animated.View style={[st.pill, styles.fill.glassSolid]}><Txt kind="buttonSmall" center accessibilityLiveRegion="assertive">{message(notice)}</Txt></Animated.View>
        </Animated.View>
      ) : null}
      {pin ? (
        <Animated.View entering={FadeIn.duration(220)} exiting={FadeOut.duration(170)} accessibilityViewIsModal style={StyleSheet.absoluteFill}>
          <WhoPin pin={pin} busy={opening !== null} onDigit={flow.digit} onErase={flow.erase} onBack={leavePin} />
        </Animated.View>
      ) : null}
    </Animated.View>
  );
}

function useSlow(on: boolean): boolean {
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    if (!on) {
      setSlow(false);
      return undefined;
    }
    const timer = setTimeout(() => setSlow(true), SLOW_MS);
    return () => clearTimeout(timer);
  }, [on]);
  return slow;
}

const st = StyleSheet.create({
  fill: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
  waiting: { flex: 1, alignItems: "center", justifyContent: "center", gap: 14 },
  notice: { position: "absolute", left: 24, right: 24, top: "46%", alignItems: "center" },
  pill: { borderRadius: 22, paddingHorizontal: 20, paddingVertical: 13, maxWidth: 460 },
});
