/**
 * Connexion rapide (mobile, S1205) — un lien de QR remis par le système (l'appareil photo d'iOS ouvre
 * `tentacle://quick-connect#v=1&c=…`) devient l'écran « Connecter un appareil », le lien en paramètre : expo-router
 * ne garde pas le fragment. Rien ne quitte le téléphone (une route de l'app, pas une adresse réseau). Pur.
 */

import { readQuickConnectLink } from "@tentacle-tv/shared";

const SCHEME_LINK = "tentacle://quick-connect";

export function quickConnectIntentPath(path: string): string | null {
  if (!path.startsWith(SCHEME_LINK) || !readQuickConnectLink(path)) return null;
  return `/quick-connect?link=${encodeURIComponent(path)}`;
}
