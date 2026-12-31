import { useCallback, useEffect, useRef, useState } from "react";
import type { PinEntry } from "@tentacle-tv/core/generated/PinEntry";
import type { WhoMessage } from "@tentacle-tv/core/generated/WhoMessage";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { askEngine } from "../../core/askEngine";

/** Ce que le pavé montre pour un visage. */
export interface DirectPad {
  tile: WhoTile;
  entry: PinEntry;
  message: WhoMessage | null;
}

/** Un blocage échu se relit un peu après son heure, pas à la milliseconde. */
const LOCK_MARGIN_MS = 250;

/**
 * Le pavé du code d'un compte SANS serveur Tentacle : chaque touche est jugée par le moteur (`family/pin*`), l'une après
 * l'autre, aussi vite qu'on tape. Le quatrième chiffre part par `submit`. Un blocage échu rouvre le pavé de lui-même.
 */
export function useDirectPinPad(submit: (tile: WhoTile, code: string, entry: PinEntry) => void) {
  const [pad, setPad] = useState<DirectPad | null>(null);
  // Ce que le pavé vaut MAINTENANT, entre deux rendus ; et la file des touches.
  const now = useRef<DirectPad | null>(null);
  const line = useRef<Promise<void>>(Promise.resolve());
  const latest = useRef(submit);
  latest.current = submit;

  const show = useCallback((next: DirectPad | null) => {
    now.current = next;
    setPad(next);
  }, []);

  const openFor = useCallback(async (tile: WhoTile) => {
    const answer = await askEngine({ domain: "family", type: "pinEntryFor", lockedUntil: tile.lockedUntil });
    if (!answer.ok) return;
    show({ tile, entry: answer.data, message: tile.locked ? { key: "profilePicker:pin.locked", count: null, untilMs: tile.lockedUntilMs } : null });
  }, [show]);

  const press = useCallback((act: (pad: DirectPad) => Promise<void>) => {
    line.current = line.current.then(() => (now.current && now.current.entry.phase !== "checking" ? act(now.current) : undefined));
  }, []);
  const digit = useCallback((value: string) => press(async (at) => {
    const answer = await askEngine({ domain: "family", type: "pinPress", entry: at.entry, digit: value });
    if (!answer.ok || now.current?.tile.id !== at.tile.id) return;
    show({ ...at, entry: answer.data.entry, message: null });
    if (answer.data.submit !== null) latest.current(at.tile, answer.data.submit, answer.data.entry);
  }), [press, show]);
  const erase = useCallback(() => press(async (at) => {
    const answer = await askEngine({ domain: "family", type: "pinErase", entry: at.entry });
    if (answer.ok && now.current?.tile.id === at.tile.id) show({ ...at, entry: answer.data, message: null });
  }), [press, show]);

  const locked = pad?.entry.phase === "locked" ? pad.entry : null;
  useEffect(() => {
    if (!locked) return undefined;
    let here = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const look = async () => {
      const answer = await askEngine({ domain: "family", type: "pinLock", entry: locked });
      if (!here || !answer.ok) return;
      const { lapsed, remainingMs } = answer.data;
      if (lapsed && now.current) show({ ...now.current, entry: lapsed, message: null });
      else if (remainingMs !== null) timer = setTimeout(() => void look(), remainingMs + LOCK_MARGIN_MS);
    };
    void look();
    return () => {
      here = false;
      clearTimeout(timer);
    };
  }, [locked, show]);

  return { pad, show, openFor, digit, erase };
}
