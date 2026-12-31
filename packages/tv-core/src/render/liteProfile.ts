import type { RenderTier } from "../device/renderTier";
import { RENDER_PROFILES, type RenderPlatform, type RenderProfile } from "./renderProfile";

/**
 * Le profil de rendu LITE d'Android TV — les box et téléviseurs peu
 * puissants (niveau `lite`, `device/renderTier`). Même disposition, même
 * navigation, mêmes couleurs : seuls les EFFETS changent. Le tableau des coûts
 * de l'artefact « Mue TV » vaut pour toute Android TV : un glissement ou un
 * fondu, un cadre blanc sans grossir, aucune ombre, un aplat pour le verre, un
 * seul voile. Le Lite va un cran plus loin sur ce qui coûte encore :
 *
 * | Effet | Android TV | Lite |
 * |---|---|---|
 * | Mouvement | fondus de l'artefact | fondus de 150 ms au plus (`liteMotion`) |
 * | Couleur de fond d'une page de rangées | celle du film visé | celle du thème, FIXE |
 * | Dégradés | tous les arrêts | deux arrêts |
 * | D'une page à l'autre | un fondu | une coupe nette |
 *
 * L'Apple TV n'a pas de Lite : son niveau vaut toujours `normal`.
 */
export const LITE_PROFILE: Readonly<RenderProfile> = {
  ...RENDER_PROFILES.androidtv,
  motionStyle: "brief",
  // Une teinte qui changeait à chaque carte, à chaque chargement (squelette
  // neutre → œuvre) et à l'arrivée des affiches, en un fondu de 150 ms, se
  // lisait comme un clignotement du fond (retours d'essai, Shield,
  // 2026-10-07) : en Lite, le fond est FIXE — et rien ne se redessine
  // derrière les cartes.
  ambientFollow: "fixed",
  gradients: "twoStop",
  pageTransition: "cut",
};

/** Le profil d'une plateforme à un niveau de rendu : Lite n'existe que sur Android TV. */
export function renderProfileFor(platform: RenderPlatform, tier: RenderTier): Readonly<RenderProfile> {
  if (platform === "androidtv" && tier === "lite") return LITE_PROFILE;
  return RENDER_PROFILES[platform];
}
