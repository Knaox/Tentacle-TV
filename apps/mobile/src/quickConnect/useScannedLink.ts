import { useEffect, useRef, useSyncExternalStore } from "react";
import { useIsFocused } from "@react-navigation/native";
import { linkWaits, subscribeLink, takeLink } from "./pendingLink";

/**
 * Le QR code visé par l'appareil photo du système : il a ouvert l'app, ou il arrive pendant qu'on est là. Seul l'écran de
 * DEVANT le lit : une page de la même sorte, recouverte plus bas dans la pile, le lui prendrait.
 */
export function useScannedLink(read: (link: string) => void): void {
  const waits = useSyncExternalStore(subscribeLink, linkWaits, linkWaits);
  const front = useIsFocused();
  const latest = useRef(read);
  latest.current = read;
  useEffect(() => {
    if (!waits || !front) return;
    const link = takeLink();
    if (link) latest.current(link);
  }, [waits, front]);
}
