/**
 * CHOISIR un profil : le pavé, l'ouverture, l'effet de chaque refus. Tout est décidé au moteur (`whoPick`, et les règles du
 * pavé) ; ce crochet tient ce que l'écran montre à cet instant. Les touches se suivent dans l'ordre, aussi vite qu'on tape.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import type { PinEntry } from "@tentacle-tv/core/generated/PinEntry";
import type { WhoMessage } from "@tentacle-tv/core/generated/WhoMessage";
import type { WhoPicked } from "@tentacle-tv/core/generated/WhoPicked";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { MOBILE_DEVICE_NAME } from "@/core/deviceIdentity";
import { askFamily } from "../askFamily";

export interface PinState {
  tile: WhoTile;
  entry: PinEntry;
  message: WhoMessage | null;
  /** Avance à chaque refus : les points tremblent une fois. */
  refusals: number;
}

export interface WhoPickOptions {
  /** La case « Ne plus proposer », telle qu'elle est cochée au moment du choix ; `null` : pas de case. */
  stay: () => boolean | null;
  onOpened: (tile: WhoTile, switched: boolean) => void;
  /** Ce compte n'a plus de jeton ici : sa connexion. */
  onSignIn: (serverUrl: string, name: string) => void;
  /** La liste a changé sous nos pieds. */
  onStale: () => void;
  /** Un profil s'ouvre, ou son code se tape. */
  onBusy?: (busy: boolean) => void;
}

export interface WhoPick {
  pin: PinState | null;
  opening: WhoTile | null;
  /** Son profil est ouvert : il ne reste que le mouvement. */
  opened: boolean;
  notice: WhoMessage | null;
  unreachable: boolean;
  choose: (tile: WhoTile) => void;
  digit: (digit: string) => void;
  erase: () => void;
  back: () => void;
  /** Le serveur répond de nouveau : les visages reviennent. */
  reached: () => void;
}

export function useWhoPick(options: WhoPickOptions): WhoPick {
  const latest = useRef(options);
  latest.current = options;
  const [pin, setPin] = useState<PinState | null>(null);
  const [opening, setOpening] = useState<WhoTile | null>(null);
  const [opened, setOpened] = useState(false);
  const [notice, setNotice] = useState<WhoMessage | null>(null);
  const [unreachable, setUnreachable] = useState(false);
  // Ce que le pavé vaut MAINTENANT, entre deux rendus ; et la file des touches.
  const pad = useRef<PinState | null>(null);
  const line = useRef<Promise<void>>(Promise.resolve());
  const busy = useRef(false);

  const show = useCallback((next: PinState | null) => {
    pad.current = next;
    setPin(next);
  }, []);
  useEffect(() => { latest.current.onBusy?.(pin !== null || opening !== null || opened); }, [pin, opening, opened]);

  const settle = useCallback((tile: WhoTile, picked: WhoPicked | null) => {
    const again = (entry: PinEntry, message: WhoMessage | null) => show({ tile, entry, message, refusals: (pad.current?.refusals ?? 0) + (message ? 1 : 0) });
    if (picked?.kind !== "opened") setOpening(null);
    switch (picked?.kind) {
      case "opened": {
        setOpened(true);
        latest.current.onOpened(tile, picked.switched);
        return;
      }
      case "pin":
        again(picked.entry, picked.message);
        if (picked.reload) latest.current.onStale();
        return;
      case "notice":
        show(null);
        setNotice(picked.message);
        if (picked.reload) latest.current.onStale();
        return;
      case "offline":
        setUnreachable(true);
        if (picked.entry) again(picked.entry, picked.message);
        else setNotice(picked.message);
        return;
      case "signIn":
        show(null);
        latest.current.onSignIn(picked.serverUrl, picked.name);
        return;
      default:
        // La session est finie, ou le moteur n'a pas répondu : l'écran de connexion viendra de la session elle-même.
        show(null);
        setNotice({ key: "profilePicker:refusal.failed", count: null, untilMs: null });
    }
  }, [show]);

  const open = useCallback(async (tile: WhoTile, code: string | null, entry: PinEntry | null) => {
    if (busy.current) return;
    busy.current = true;
    setNotice(null);
    setUnreachable(false);
    setOpening(tile);
    const answer = await askFamily({
      domain: "family", type: "whoPick", id: tile.id, pin: code, entry, stay: latest.current.stay(), deviceName: MOBILE_DEVICE_NAME,
    });
    busy.current = false;
    settle(tile, answer.ok ? answer.data : null);
  }, [settle]);

  const choose = useCallback((tile: WhoTile) => {
    if (busy.current) return;
    setNotice(null);
    if (!tile.needsPin && !tile.locked) {
      void open(tile, null, null);
      return;
    }
    void askFamily({ domain: "family", type: "pinEntryFor", lockedUntil: tile.lockedUntil }).then((answer) => {
      if (!answer.ok) return;
      const message = tile.locked ? { key: "profilePicker:pin.locked", count: null, untilMs: tile.lockedUntilMs } : null;
      show({ tile, entry: answer.data, message, refusals: 0 });
    });
  }, [open, show]);

  /** Une touche après l'autre : la suivante part de ce que la précédente a donné. */
  const press = useCallback((act: (now: PinState) => Promise<void>) => {
    line.current = line.current.then(async () => {
      if (pad.current && !busy.current) await act(pad.current);
    });
  }, []);

  const digit = useCallback((value: string) => press(async (now) => {
    const answer = await askFamily({ domain: "family", type: "pinPress", entry: now.entry, digit: value });
    if (!answer.ok || pad.current?.tile.id !== now.tile.id) return;
    const { entry, submit } = answer.data;
    show({ ...now, entry, message: null });
    if (submit !== null) void open(now.tile, submit, entry);
  }), [press, open, show]);

  const erase = useCallback(() => press(async (now) => {
    const answer = await askFamily({ domain: "family", type: "pinErase", entry: now.entry });
    if (answer.ok && pad.current?.tile.id === now.tile.id) show({ ...now, entry: answer.data, message: now.entry.phase === "locked" ? now.message : null });
  }), [press, show]);

  const back = useCallback(() => {
    if (!busy.current) show(null);
  }, [show]);

  const reached = useCallback(() => {
    setUnreachable(false);
    setNotice(null);
  }, []);

  // Un blocage échu rouvre le pavé de lui-même.
  const locked = pin?.entry.phase === "locked" ? pin.entry : null;
  useEffect(() => {
    if (!locked) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let gone = false;
    const look = async () => {
      const answer = await askFamily({ domain: "family", type: "pinLock", entry: locked });
      if (gone || !answer.ok) return;
      const { lapsed, remainingMs } = answer.data;
      if (lapsed && pad.current) show({ ...pad.current, entry: lapsed, message: null });
      else if (remainingMs !== null) timer = setTimeout(() => void look(), remainingMs + 250);
    };
    void look();
    return () => {
      gone = true;
      clearTimeout(timer);
    };
  }, [locked, show]);

  return { pin, opening, opened, notice, unreachable, choose, digit, erase, back, reached };
}
