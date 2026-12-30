/**
 * L'INTERRUPTEUR du moteur Rust sur la TV — éteint. La connexion directe à un Jellyfin (sans serveur Tentacle) passe par
 * lui ; tant que parcourir et lire en direct ne sont pas prouvés sur une vraie TV, rien ne démarre, rien ne s'affiche,
 * et l'app est celle d'avant. S'allume en même temps que le binaire embarque `TentacleCore.xcframework`.
 */
export const ENGINE_ON_TV = false;
