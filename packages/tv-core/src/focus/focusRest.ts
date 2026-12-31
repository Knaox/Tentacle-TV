/**
 * Un focus POSÉ, et un focus qui passe (Android TV) : sous des appuis rapides ou
 * une flèche tenue, rien de ce qui accompagne le focus n'a le temps d'être vu —
 * la carte qui s'ouvre, l'affiche grise qui reprend ses couleurs, la préparation
 * des bandes-annonces et des fonds d'à côté. Tout attend que le focus tienne.
 *
 * Plus long que l'écart entre deux pas de la plus lente des tenues
 * (`REPEAT_PACING.startIntervalMs`, 160 ms) et que des appuis pressés (sept par
 * seconde) ; assez court pour que l'arrêt soit suivi d'effet.
 */
export const FOCUS_REST_MS = 180;
