import { createContext, useCallback, useContext, useEffect, useState } from "react";
import type { FocusDestination } from "react-native";
import {
  TRAILER_TIMELINE_KEY,
  trailerNeighbor,
  type Direction,
  type TrailerFocusView,
} from "@tentacle-tv/tv-core";
import type { FocusGroupContainerProps } from "../../../redesign/focus/focusBinding";
import type { FocusStore } from "../focus/focusStore";
import { ArmedBridge } from "../player/playerFocusContainers";

/**
 * Le PONT de la bande-annonce, sous la barre : elle court d'un bord à
 * l'autre, et la géométrie de tvOS n'y suit pas le voisin de tv-core
 * (`trailerNeighbor`) ; `nextFocus*` n'y est pas honoré. Le guide a un SENS lu
 * sur le focus, comme celui du grand lecteur : armé seulement quand la barre a
 * le focus, il renvoie BAS au dernier bouton visité, sinon à Lecture/Pause ;
 * désarmé, il n'est PLUS UN GUIDE (`ArmedBridge`).
 */

export const TRAILER_BAR_BRIDGE = "trailer:bar-bridge";

/** Ce que les ponts lisent de l'écran, et le signal de ses changements. */
export interface TrailerBridgeScope {
  store: FocusStore;
  readView: () => TrailerFocusView;
  readLastButton: () => string | null;
  /** L'écran a changé (chrome, boutons, panneau, dernier bouton) ; rend le désabonnement. */
  subscribe: (listener: () => void) => () => void;
}

const BridgeContext = createContext<TrailerBridgeScope | null>(null);
export const TrailerBridgeProvider = BridgeContext.Provider;

/** La destination du pont : le voisin de la cible focalisée vers `direction`, tant que c'est l'une de `from`. */
function useArmedDestination(from: readonly string[], direction: Direction): FocusDestination[] {
  const scope = useContext(BridgeContext);
  const [destinations, setDestinations] = useState<FocusDestination[]>([]);
  const aim = useCallback(() => {
    if (!scope) return;
    const focused = scope.store.focusedKey();
    const target = focused !== null && from.includes(focused)
      ? trailerNeighbor(focused, direction, scope.readView(), scope.readLastButton())
      : "stay";
    const node = target === "stay" ? null : (scope.store.node(target) as FocusDestination | null);
    setDestinations((prev) => (node ? (prev[0] === node ? prev : [node]) : prev.length ? [] : prev));
  }, [scope, from, direction]);
  useEffect(() => {
    if (!scope) return undefined;
    const offs = [scope.subscribe(aim), scope.store.subscribe(() => aim()), scope.store.subscribeNodes(() => aim())];
    aim();
    return () => offs.forEach((off) => off());
  }, [scope, aim]);
  return destinations;
}

const FROM_TIMELINE = [TRAILER_TIMELINE_KEY];

function BarBridge(props: FocusGroupContainerProps) {
  return <ArmedBridge {...props} destinations={useArmedDestination(FROM_TIMELINE, "bas")} />;
}

/** Les groupes que l'écran lie, et leur guide. */
export const TRAILER_BRIDGES = { [TRAILER_BAR_BRIDGE]: BarBridge } as const;
