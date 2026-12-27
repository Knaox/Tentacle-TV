/** Ce que la liste, son geste et ses rangées se disent. */
import type { GestureResponderEvent, GestureResponderHandlers } from "react-native";
import type { SharedValue } from "react-native-reanimated";

/** Ce que les rangées lisent (fil d'interface). `from` vaut -1 hors geste. */
export interface ReorderDragValues {
  from: SharedValue<number>;
  over: SharedValue<number>;
  /** La liste affichée au début du geste (`version`) : une autre liste (l'ordre arrivé) l'ignore. */
  version: SharedValue<number>;
  /** Le déplacement de la rangée tenue, défilement compris. */
  lift: SharedValue<number>;
}

export interface ReorderDrag {
  values: ReorderDragValues;
  /** La rangée tenue (sa clé), à garder montée tant que le geste ou son atterrissage dure ; `null` sinon. */
  heldKey: string | null;
  /** Le défilement de la page est coupé pendant le geste. */
  active: boolean;
  handlers: (index: number, key: string) => GestureResponderHandlers | undefined;
  /** Filet du conteneur : un toucher qui finit (dernier doigt levé) finit le geste. */
  onTouchEnd: (e: GestureResponderEvent) => void;
  onTouchCancel: () => void;
}

/** La main sur la liste, dite à qui la remplit : il ne la change pas sous le doigt. */
export interface ListGrip {
  take: (hand: "touch" | "scroll" | "sort") => void;
  leave: (hand: "touch" | "scroll" | "sort", moved?: boolean) => void;
}
