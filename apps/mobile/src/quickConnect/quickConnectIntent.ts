/**
 * Un lien de QR code remis par le système (l'appareil photo d'iOS ouvre `tentacle://quick-connect#…`) : l'app le garde
 * en mémoire (`pendingLink`) et n'en dit que la page. Ce qu'il est — une invitation, un appareil à valider, autre
 * chose —, c'est le moteur qui le lit (`rapid/scan`), pas la route. Module PUR.
 */
import { keepLink } from "./pendingLink";

/** ⚠️ Le schéma de l'app et le nom de la page traversent la chaîne (QR codes du serveur et du bureau) : jamais renommés. */
const SCHEME_LINK = "tentacle://quick-connect";
export const QUICK_CONNECT_ROUTE = "/quick-connect";

/** La page à ouvrir, ou `null` si ce lien n'est pas pour elle. */
export function quickConnectIntentPath(path: string, initial: boolean): string | null {
  if (!path.startsWith(SCHEME_LINK)) return null;
  const rest = path.slice(SCHEME_LINK.length);
  if (rest !== "" && !/^\/?[#?]/.test(rest) && rest !== "/") return null;
  if (rest.includes("#")) keepLink(path, initial);
  return QUICK_CONNECT_ROUTE;
}
