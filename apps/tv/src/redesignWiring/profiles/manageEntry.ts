import {
  MANAGE_BACK_KEY,
  PIN_ENTRY_DIGIT,
  STATUS_ANCHOR_KEY,
  STATUS_PRIMARY_KEY,
  manageEntryKey,
  manageSheetFocusAfter,
  pinDigitKey,
  type ManageEntryInput,
  type ManageGesture,
} from "@tentacle-tv/tv-core";
import type { ManageViewModel } from "../../redesign/screens/profiles/ManageProfilesView";

/**
 * L'ENTRÉE du focus de « Gérer les profils », selon ce que la page montre :
 * l'ancre pendant un chargement ; « Réessayer » ou « Créer un code PIN » ; le
 * milieu d'un pavé (sa sortie s'il est bloqué) ; sinon la règle de
 * tv-core (`manageEntryKey`) — la fiche entre par la rangée du dernier geste
 * (la même rangée si elle a changé de forme), sinon par son premier geste.
 */
export function manageEntryOf(
  kind: ManageViewModel["kind"],
  state: { unlockLocked: boolean; pinLocked: boolean; input: ManageEntryInput; gestures: readonly ManageGesture[]; lastSheetKey: string | null },
): string {
  switch (kind) {
    case "loading":
      return STATUS_ANCHOR_KEY;
    case "error":
    case "needsPin":
      return STATUS_PRIMARY_KEY;
    case "pin":
      return state.unlockLocked ? MANAGE_BACK_KEY : pinDigitKey(PIN_ENTRY_DIGIT);
    case "guestPin":
      return state.pinLocked ? MANAGE_BACK_KEY : pinDigitKey(PIN_ENTRY_DIGIT);
    case "profile":
      return manageEntryKey({ ...state.input, view: "profile", sheetEntry: manageSheetFocusAfter(state.gestures, state.lastSheetKey) });
    default:
      return manageEntryKey(state.input);
  }
}
