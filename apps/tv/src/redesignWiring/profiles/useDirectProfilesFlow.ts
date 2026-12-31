import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useReducedMotion } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import type { PinEntry } from "@tentacle-tv/core/generated/PinEntry";
import type { WhoBoard } from "@tentacle-tv/core/generated/WhoBoard";
import type { WhoMessage } from "@tentacle-tv/core/generated/WhoMessage";
import type { WhoPicked } from "@tentacle-tv/core/generated/WhoPicked";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { confirmPress, type ProfileIntent } from "@tentacle-tv/tv-core";
import { adoptDirectAccount } from "../../auth/directAccounts";
import { jellyfinToJoin, openDirectDevice, readDirectPicker, type DirectOpening, type JellyfinToJoin } from "../../auth/directLaunch";
import { askEngine } from "../../core/askEngine";
import { TV_DEVICE_NAME } from "../../core/deviceIdentity";
import { useUnpairDevice } from "../../hooks/useUnpairDevice";
import { MOTION_ENABLED } from "../../redesign/motion/motion";
import { useDirectPinPad } from "./useDirectPinPad";

export interface DirectProfilesGo {
  home: () => void;
  /** La connexion : à ce Jellyfin, ou à choisir. `adding` : un compte de plus, Retour ramène ici. */
  signIn: (jellyfin: JellyfinToJoin | null, adding: boolean) => void;
}

const FAILED: WhoMessage = { key: "profilePicker:direct.failed", count: null, untilMs: null };

/**
 * « Qui regarde ? » de la TV SANS serveur Tentacle : les comptes Jellyfin de cette TV, et leur famille. Le jumeau de
 * `useProfilesFlow` (la Famille d'un serveur), rendu par la même vue ; le moteur décide de tout (`family/who*` : quand la
 * question se pose, l'effet de chaque choix ; `family/pin*` : le pavé), et l'app applique.
 */
export function useDirectProfilesFlow(intent: ProfileIntent, go: DirectProfilesGo) {
  const { storage } = useTentacleConfig();
  const queryClient = useQueryClient();
  const jfClient = useJellyfinClient();
  const context = useMemo(() => ({ jfClient, storage, queryClient }), [jfClient, storage, queryClient]);
  const unpair = useUnpairDevice();
  const [board, setBoard] = useState<WhoBoard | null>(null);
  const [failed, setFailed] = useState(false);
  const [stay, setStay] = useState(false);
  const [notice, setNotice] = useState<WhoMessage | null>(null);
  const [entering, setEntering] = useState<string | null>(null);
  const [lastPicked, setLastPicked] = useState<string | null>(null);
  const [unpairArmed, setUnpairArmed] = useState(false);
  const reduced = useReducedMotion();
  const busy = useRef(false);
  const alive = useRef(true);
  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);

  const land = useCallback((opening: DirectOpening) => {
    if (!alive.current) return;
    switch (opening.kind) {
      case "home": return go.home();
      case "signIn": return go.signIn(opening.jellyfin, false);
      case "failed": return setFailed(true);
      case "picker":
        setBoard(opening.board);
        setStay(opening.board.stay === true);
        setFailed(false);
    }
  }, [go]);
  const load = useCallback(async () => {
    setFailed(false);
    land(await (intent === "launch" ? openDirectDevice(context) : readDirectPicker()));
  }, [intent, context, land]);
  useEffect(() => { void load(); }, [load]);

  const pinPad = useDirectPinPad((tile, code, entry) => void open(tile, code, entry));
  const { show, openFor } = pinPad;

  function settle(tile: WhoTile, picked: WhoPicked | null): void {
    if (picked?.kind === "opened") {
      adoptDirectAccount(context);
      return go.home();
    }
    setEntering(null);
    switch (picked?.kind) {
      case "pin": return show({ tile, entry: picked.entry, message: picked.message });
      case "signIn": return go.signIn({ serverUrl: picked.serverUrl, name: null, version: null, username: picked.name }, true);
      case "offline":
        if (picked.entry) return show({ tile, entry: picked.entry, message: picked.message });
        return setNotice(picked.message);
      default:
        show(null);
        setNotice(picked?.kind === "notice" ? picked.message : FAILED);
        void readDirectPicker().then((next) => { if (next.kind === "picker" && alive.current) setBoard(next.board); });
    }
  }

  /** Le compte s'ouvre PENDANT que son portrait s'avance ; derrière un code, le pavé attend la réponse. */
  async function open(tile: WhoTile, code: string | null, entry: PinEntry | null): Promise<void> {
    if (busy.current) return;
    busy.current = true;
    setNotice(null);
    if (code === null) setEntering(tile.id);
    const advanceMs = code !== null || reduced || !MOTION_ENABLED ? 0 : TV_MOTION.profile.advanceMs;
    const [answer] = await Promise.all([
      askEngine({ domain: "family", type: "whoPick", id: tile.id, pin: code, entry, stay: board?.stay === null ? null : stay, deviceName: TV_DEVICE_NAME }),
      new Promise((resolve) => setTimeout(resolve, advanceMs)),
    ]);
    busy.current = false;
    if (alive.current) settle(tile, answer.ok ? answer.data : null);
  }

  const phase: "loading" | "error" | "picker" | "pin" = failed ? "error" : board === null ? "loading" : pinPad.pad ? "pin" : "picker";
  return {
    phase,
    board,
    pad: pinPad.pad,
    stay: board?.stay === null ? null : stay,
    notice,
    entering,
    lastPicked,
    unpairArmed,
    retry: () => void load(),
    pick: (index: number) => {
      const tile = board?.tiles[index];
      if (!tile || busy.current) return;
      setNotice(null);
      setLastPicked(tile.id);
      if (tile.needsPin || tile.locked) void openFor(tile);
      else void open(tile, null, null);
    },
    /** « Ajouter un compte » : au dernier Jellyfin employé ici, qu'on peut changer. */
    addAccount: () => {
      if (!busy.current) void jellyfinToJoin().then((jellyfin) => go.signIn(jellyfin, true));
    },
    toggleStay: () => setStay((current) => !current),
    digit: pinPad.digit,
    erase: pinPad.erase,
    closePin: () => {
      if (busy.current) return;
      show(null);
      // Bloqué en route : la rangée se relit, et dit jusqu'à quand.
      void readDirectPicker().then((next) => { if (next.kind === "picker" && alive.current) setBoard(next.board); });
    },
    /** « Déjumeler cet appareil » sous une erreur : double appui (tv-core `confirmPress`). */
    unpairFromError: () => {
      const step = confirmPress(unpairArmed ? "unpair" : null, "unpair");
      setUnpairArmed(step.armed !== null);
      if (step.run) unpair("settings");
    },
  };
}
