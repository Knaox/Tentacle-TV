import { useEffect, useRef, useState } from "react";
import {
  RAIL_SETUP_ACTIONS_ENTRY,
  RAIL_SETUP_ACTIONS_GROUP,
  RAIL_SETUP_APPLY_ACTIONS_GROUP,
  isRailSetupActionKey,
  isRailSetupApplyActionKey,
  railSetupApplyActionsEntry,
  railSetupGuardedKeys,
} from "@tentacle-tv/tv-core";
import { createEntryGuide } from "../focus/entryGuide";
import type { FocusStore } from "../focus/focusStore";

/**
 * L'applicateur de la PRÉCONFIGURATION de la barre (Apple TV ; Android TV
 * par les variantes `.android` du focus) — les décisions sont celles de
 * tv-core (`nav/railSetupScreen.ts`, `nav/railSetupApply.ts`) ; ce module ne
 * fait que les poser : la garde du clic fantôme, l'entrée réclamée, le pied qui
 * s'entre par « Continuer ».
 */

/**
 * Les liaisons naissent avec l'écran, avant son premier rendu. `applyEnabled` :
 * « Appliquer » est permis (un profil coché) — relu par le guide du pied de
 * l'étape du propriétaire à chaque visée.
 */
export function useRailSetupGroups(store: FocusStore, applyEnabled: boolean): void {
  const enabled = useRef(applyEnabled);
  enabled.current = applyEnabled;
  useState(() => {
    // La page paraît sous l'OK qui l'a ouverte : seul un OK commencé sur une de ses cibles y vaut.
    for (const key of railSetupGuardedKeys()) store.bind(key, { phantomPressGuard: true });
    // BAS depuis la liste : « Continuer », jamais le plus proche du centre de la ligne (« Passer »).
    store.bind(RAIL_SETUP_ACTIONS_GROUP, {
      container: createEntryGuide(store, { owns: isRailSetupActionKey, fallback: () => RAIL_SETUP_ACTIONS_ENTRY, remember: false }),
    });
    // L'étape du propriétaire : BAS depuis les profils, « Appliquer » dès qu'il est permis.
    store.bind(RAIL_SETUP_APPLY_ACTIONS_GROUP, {
      container: createEntryGuide(store, {
        owns: isRailSetupApplyActionKey,
        fallback: () => railSetupApplyActionsEntry(enabled.current),
        remember: false,
      }),
    });
  });
}

/** L'entrée de l'étape affichée, réclamée à chaque changement. */
export function useRailSetupEntry(store: FocusStore, entryKey: string | null): void {
  useEffect(() => (entryKey ? store.claim(entryKey) : undefined), [entryKey, store]);
}
