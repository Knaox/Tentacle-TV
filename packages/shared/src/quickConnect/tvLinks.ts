/**
 * LES LIENS DU QR CODE D'UNE TV — ce que lit l'appareil photo du téléphone. Les deux portent le schéma de l'app
 * mobile (`tentacle://`) : l'app s'ouvre sur la page qui autorise la TV, jamais le navigateur.
 *
 * - `tentacle://pair-tv?code=K7M4` : le code de JUMELAGE (quatre signes), celui d'une TV qui ne connaît pas encore son
 *   serveur, ou dont le serveur ne sait pas la connexion rapide. Il ouvre « Jumeler votre TV ». Le code voyage en
 *   paramètre et non derrière un `#` : les apps mobiles déjà publiées ouvrent la bonne page, elles ignorent juste le code ;
 * - `tentacle://quick-connect#v=1&c=…&s=…` : le code de la CONNEXION RAPIDE (`quickConnectContract.ts`). Même contenu que
 *   `buildQuickConnectLink`, qui, lui, mène au site : `https://tentacletv.app/c` n'est pas un lien d'app déclaré.
 *
 * Rien de secret dans ces liens : un code désigne une demande, et rien ne part sans un appui sur le téléphone.
 *
 * ⚠️ Les deux adresses traversent la chaîne (routes du mobile, `app/pair-tv.tsx`, `quickConnectIntent.ts`) : elles ne se
 * renomment jamais.
 */

import { QUICK_CONNECT_LINK_BASE, buildQuickConnectLink, type QuickConnectLink } from "./quickConnectContract";

export const PAIR_TV_LINK_BASE = "tentacle://pair-tv";
export const QUICK_CONNECT_APP_LINK_BASE = "tentacle://quick-connect";

/** Un code de jumelage : quatre signes, capitales et chiffres. */
const PAIR_TV_CODE = /^[A-Z0-9]{4}$/;

/** Le code de jumelage tel qu'on l'emploie (casse et espaces pardonnés), ou `null` s'il n'en a pas la forme. */
export function pairTvCodeOf(input: string | null | undefined): string | null {
  const code = (input ?? "").replace(/[\s-]/g, "").toUpperCase();
  return PAIR_TV_CODE.test(code) ? code : null;
}

export function buildPairTvLink(code: string): string {
  return `${PAIR_TV_LINK_BASE}?code=${encodeURIComponent(code)}`;
}

/** Le code que porte un lien de jumelage ; `null` : ce n'en est pas un. */
export function readPairTvLink(url: string): string | null {
  const [base, query] = url.trim().split("?", 2);
  if (base.replace(/\/$/, "") !== PAIR_TV_LINK_BASE || !query) return null;
  for (const pair of query.split("#", 1)[0].split("&")) {
    if (!pair.startsWith("code=")) continue;
    try {
      return pairTvCodeOf(decodeURIComponent(pair.slice("code=".length)));
    } catch {
      return null;
    }
  }
  return null;
}

/** Le lien de la connexion rapide qui ouvre l'APP mobile, et non le site. */
export function buildQuickConnectAppLink(link: QuickConnectLink): string {
  return QUICK_CONNECT_APP_LINK_BASE + buildQuickConnectLink(link).slice(QUICK_CONNECT_LINK_BASE.length);
}
