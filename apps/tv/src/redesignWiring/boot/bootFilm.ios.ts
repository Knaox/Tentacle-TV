/**
 * Apple TV : le film est ÉTEINT, son code reste en place (30/12/2026). Sur une
 * vraie Apple TV 4K, le serveur de rendu de tvOS s'effondrait pendant
 * l'ouverture ; la plongée, qui agrandit l'app et ses découpes à chaque image,
 * en est le premier suspect. Le rallumer demande un essai sur un vrai appareil :
 * le simulateur ne montre pas la panne.
 */
export const BOOT_FILM: boolean = false;
