/**
 * LE CŒUR A-T-IL LA SESSION DE L'APP ? Quand l'app écrit elle-même sa session (la TV : jumelage, changement de profil), le
 * cœur la relit juste après. Une question posée entre les deux serait servie au nom du compte d'AVANT : elle attend ici.
 *
 * Une FEUILLE, à part du suivi de session (`coreSession.ts`, qui l'écrit) : les crochets la lisent sans le charger.
 */
let catchingUp: Promise<void> | null = null;

/** La relecture en cours ; `null` : le cœur est au pas. */
export function noteSessionCatchUp(work: Promise<void> | null): void {
  catchingUp = work;
}

export const isCatchingUp = (): boolean => catchingUp !== null;

/** Le cœur tient la session que l'app vient d'écrire. Aussitôt, si elle n'a rien écrit. */
export const coreSessionCaughtUp = (): Promise<void> => catchingUp ?? Promise.resolve();
