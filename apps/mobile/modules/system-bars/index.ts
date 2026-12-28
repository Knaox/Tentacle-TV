import { requireOptionalNativeModule } from "expo";

/**
 * Les boutons de navigation du système, sur Android. React Native les règle une fois au lancement, sur le thème du TÉLÉPHONE,
 * et leur laisse la bande opaque du système : une bande blanche sous une app en sombre. L'app dit donc elle-même leur couleur.
 * `null` sans le module (iOS, une app plus ancienne) : rien à dire.
 */
const native = requireOptionalNativeModule<{ setNavigationInk: (dark: boolean) => void }>("SystemBars");

/** `dark` : des boutons foncés, pour un fond clair. */
export const setNavigationInk = (dark: boolean): void => native?.setNavigationInk(dark);
