/**
 * LE FILM de l'ouverture (`BootIntroHost` : le poulpe s'assemble, son écran
 * s'allume, la caméra plonge dans l'app) : ÉTEINT, son code reste en place
 * (30/12/2026). La TV ouvre comme l'artefact « Mue TV » (`OpeningHost`), la même
 * chose sur Apple TV et Android TV. Cette constante, et elle seule, choisit.
 *
 * Sur une vraie Apple TV 4K, le serveur de rendu de tvOS s'effondrait pendant
 * la plongée. Ne pas le rallumer sans un essai sur un vrai appareil : le
 * simulateur ne montre pas la panne.
 */
export const BOOT_FILM: boolean = false;
