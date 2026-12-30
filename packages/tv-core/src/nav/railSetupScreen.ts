import { libraryIdOf } from "./railKeys";

/**
 * La PRÉCONFIGURATION de la barre (« Quelles bibliothèques dans votre
 * barre ? ») — l'écran qu'un profil voit une fois par appareil, avant
 * l'accueil. Module pur : ce que l'écran décide (clés de focus, Retour,
 * arrivée) ; l'adaptateur l'applique.
 *
 * - La liste ne montre que les BIBLIOTHÈQUES, dans l'ordre de la barre. Pour
 *   vous, Ma liste et Favoris gardent leur état et leur case ; leur ordre et
 *   celui des bibliothèques se règlent dans Réglages › Navigation.
 * - OK sur une ligne l'épingle ou la retire : la barre, dessinée à côté, la
 *   montre ou l'ôte aussitôt.
 * - Rien n'est enregistré avant « Continuer » ; « Passer » et Retour gardent la
 *   disposition d'avant. La disposition enregistrée, la porte (montrer, passer,
 *   attendre — bornée) et la diffusion aux autres profils sont la règle du
 *   socle (`railSetup.ts`, `railProfileStore.ts`).
 */

export const RAIL_SETUP_ROW_PREFIX = "railSetup:row:";

/** La ligne d'une case : OK épingle ou retire. */
export const railSetupRowKey = (slot: number): string => `${RAIL_SETUP_ROW_PREFIX}${slot}`;

export const RAIL_SETUP_CONTINUE_KEY = "railSetup:continue";
export const RAIL_SETUP_SKIP_KEY = "railSetup:skip";
/** La liste (elle défile avec beaucoup de bibliothèques) et le pied. */
export const RAIL_SETUP_LIST_GROUP = "railSetup:list";
export const RAIL_SETUP_ACTIONS_GROUP = "railSetup:actions";

/** Les bibliothèques d'un ordre complet de la barre, dans cet ordre. */
export function railSetupLibraryKeys(order: readonly string[]): string[] {
  return order.filter((key) => libraryIdOf(key) !== null);
}

/**
 * Le pied s'entre TOUJOURS par « Continuer », l'action principale : laissé à
 * la géométrie, BAS depuis une ligne visait « Passer », plus proche de son
 * centre (relevé au banc nav-golden).
 */
export const RAIL_SETUP_ACTIONS_ENTRY = RAIL_SETUP_CONTINUE_KEY;

/** Une cible du pied (« Continuer », « Passer »). */
export function isRailSetupActionKey(focusKey: string): boolean {
  return focusKey === RAIL_SETUP_CONTINUE_KEY || focusKey === RAIL_SETUP_SKIP_KEY;
}

/** Le focus d'entrée : la première bibliothèque — jamais une croix ni « Passer ». */
export function railSetupEntryKey(rowCount: number): string {
  return rowCount > 0 ? railSetupRowKey(0) : RAIL_SETUP_CONTINUE_KEY;
}

export type RailSetupStep = "libraries" | "apply";

/**
 * Retour : sur la liste, il PASSE (jamais une impasse) ; sur l'étape
 * propriétaire, il vaut « Non merci ».
 */
export type RailSetupBackAction = "skip" | "decline";

export function railSetupBackAction(step: RailSetupStep): RailSetupBackAction {
  return step === "apply" ? "decline" : "skip";
}
