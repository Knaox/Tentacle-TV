import { useEffect, useState } from "react";
import type { TextInput } from "react-native";
import { LOGIN_ERROR_RESTORE_MS, PAIRING_ACTIONS_GROUP, PAIRING_GUARDED_KEYS, loginErrorReclaim } from "@tentacle-tv/tv-core";
import { AutoFocusGuide } from "../focus/focusGuides";
import type { FocusStore } from "../focus/focusStore";

/**
 * L'applicateur tvOS du JUMELAGE — les décisions sont celles de tv-core
 * (`focus/pairingFocus.ts`, `session/loginForm.ts`, `nav/screenBack.ts` ;
 * relevé JU-1 à JU-7) ; ce module ne fait que les poser : la garde du clic
 * fantôme, le guide des identifiants, l'entrée réclamée, le mot de passe rendu
 * après un refus, et le geste natif qui ouvre le clavier système d'un champ.
 */

/**
 * Ouvrir le clavier système d'un champ (le `TextInput` invisible de
 * `PairingField`). Il oublie d'abord un focus périmé : un clavier qui n'a pas
 * paru laisse React Native croire le champ focalisé, et `focus()` n'y faisait
 * plus RIEN — OK sur le champ ne rouvrait plus le clavier (mesuré). Toujours
 * sur un appui : demandé pendant qu'un autre clavier se retire, il ne s'ouvre
 * pas (mesuré).
 */
export function openPairingKeyboard(field: TextInput): void {
  if (field.isFocused()) field.blur();
  field.focus();
}

/** Les liaisons naissent avec l'écran, avant son premier rendu : un groupe se lie dès qu'il paraît. */
export function usePairingGroups(store: FocusStore): void {
  useState(() => {
    // BAS depuis le mot de passe : « Se connecter » d'abord. Laissé à la
    // géométrie, tvOS prenait le bouton le plus proche du centre du champ —
    // le recours (un `nextFocusDown` posé sur le champ n'y fait rien, mesuré).
    store.bind(PAIRING_ACTIONS_GROUP, { container: AutoFocusGuide });
    // Une étape paraît sous l'OK qui l'a ouverte : seul un OK commencé sur une cible y vaut.
    for (const key of PAIRING_GUARDED_KEYS) store.bind(key, { phantomPressGuard: true });
  });
}

/** L'entrée, réclamée à chaque changement d'étape ou de refus. */
export function usePairingFocus(store: FocusStore, entryKey: string): void {
  useEffect(() => store.claim(entryKey), [entryKey, store]);
}

/**
 * Un refus de connexion vide le mot de passe et lui donne le focus. Mais le
 * refus arrive souvent pendant que le clavier du mot de passe se retire, et
 * tvOS rend ENSUITE le focus au champ qui l'avait ouvert — l'identifiant —,
 * défaisant la réclamation (mesuré) : la règle dit de le rendre, une fois.
 */
export function useLoginErrorFocus(store: FocusStore, error: object | null): void {
  useEffect(() => {
    if (!error) return undefined;
    let cancelClaim: (() => void) | null = null;
    let watching = true;
    const unsubscribe = store.subscribe((focusKey, focused) => {
      if (!watching || !focused) return;
      const target = loginErrorReclaim(focusKey);
      if (!target) return;
      watching = false;
      cancelClaim = store.claim(target);
    });
    const timer = setTimeout(() => {
      watching = false;
    }, LOGIN_ERROR_RESTORE_MS);
    return () => {
      clearTimeout(timer);
      unsubscribe();
      cancelClaim?.();
    };
  }, [error, store]);
}
