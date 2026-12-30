/**
 * L'ouverture du démarrage : quand la jouer, ses tableaux pour l'image, son
 * son. Le pur vit dans `@tentacle-tv/shared/brandIntro` depuis que le mobile
 * la joue aussi (20/10) ; ce point d'entrée reste pour la TV. Le lancement sobre,
 * lui, est propre à la TV (`launchGuard`).
 */
export * from "@tentacle-tv/shared/brandIntro";
export * from "./bootLanguage";
export * from "./launchGuard";
