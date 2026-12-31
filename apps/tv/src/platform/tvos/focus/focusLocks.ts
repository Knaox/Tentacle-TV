import type { FocusExtras, FocusStore } from "./focusStore";

/**
 * Rendre une cible non focalisable pour un temps, puis la libérer. Sur tvOS,
 * c'est `isTVSelectable` qui en décide (`RCTTVView.canBecomeFocused`) —
 * `focusable: false` n'y fait rien.
 *
 * Le verrou passe par les deux voies : la liaison de la clé, lue au prochain
 * rendu de la cible, ET son nœud déjà monté — une cible mémoïsée (un bouton
 * aux props stables) ne se redessine pas, et garderait sinon son état.
 * Libérer retire toute la liaison ajoutée à la clé.
 */

/** Les props d'une cible verrouillée (tvOS : `isTVSelectable`). */
export const FOCUS_LOCKED: FocusExtras = { native: { isTVSelectable: false } };

/** Un guide peut viser une cible verrouillée sans dommage sur tvOS ; Android TV a sa variante (`androidtv/focus/focusLocks`). */
export const isFocusLocked = (_focus: FocusStore, _focusKey: string): boolean => false;
export const onFocusLock = (_focus: FocusStore, _listener: (focusKey: string, locked: boolean) => void): (() => void) => () => undefined;

type Settable = { setNativeProps?: (props: object) => void };

export function setFocusLocked(focus: FocusStore, key: string, locked: boolean): void {
  focus.bind(key, locked ? FOCUS_LOCKED : null);
  (focus.node(key) as Settable | null)?.setNativeProps?.({ isTVSelectable: !locked });
}
