import { useCallback, useEffect, useRef, useState } from "react";
import { NativeModules, Platform } from "react-native";
import { isAirPlayRouteActive } from "../../../modules/mpv-player";
import type { PlayerSession } from "../session/playerSession";
import { pickerOf, type AirPlayPicker } from "./airPlayPicker";

const IOS = Platform.OS === "ios";
/** La liste des récepteurs, celle du système : iOS n'en laisse pas dessiner une autre. */
const pick = IOS ? pickerOf(NativeModules.AirPlayModule as AirPlayPicker | undefined) : null;

/**
 * AirPlay (iOS) : le son sort-il sur un récepteur ? L'app le dit au moteur, qui change de lecteur s'il le faut — celui du
 * système est le seul à y diffuser. Rend l'état et de quoi le changer.
 */
export function useAirPlay(session: PlayerSession): { active: boolean; heard: (active: boolean) => void; pick: (() => void) | null } {
  const [active, setActive] = useState(() => IOS && isAirPlayRouteActive());
  const told = useRef(active);
  const heard = useCallback((next: boolean) => {
    setActive(next);
    if (told.current === next) return;
    told.current = next;
    session.gesture({ kind: "airPlay", active: next });
  }, [session]);
  // AirPlay s'éteint parfois sans qu'AVPlayer le dise : la route du son se relit tant qu'il diffuse.
  useEffect(() => {
    if (!active) return;
    const timer = setInterval(() => { if (!isAirPlayRouteActive()) heard(false); }, 1000);
    return () => clearInterval(timer);
  }, [active, heard]);
  return { active, heard, pick };
}
