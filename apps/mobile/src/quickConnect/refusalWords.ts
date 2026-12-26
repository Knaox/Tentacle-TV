/** Un refus de la connexion rapide, en mots : jamais un code à l'écran. */
import { i18n } from "@tentacle-tv/shared";
import type { RapidApproval } from "@tentacle-tv/core/generated/RapidApproval";

type Translate = (key: string, values?: Record<string, string | number>) => string;

export function refusalText(code: string, t: Translate): string {
  const key = `quickConnect:refusals.${code}`;
  // Le réseau du téléphone (`network`, `timeout`…) n'a pas de phrase à lui : le serveur n'a pas répondu.
  return i18n.exists(key) ? t(key) : t("quickConnect:refusals.server_error");
}

/** Ce qui a empêché de valider : le refus du serveur, ou celui de Jellyfin pour ce compte. */
export function approvalText(answer: Exclude<RapidApproval, { outcome: "done" }>, t: Translate): string {
  if (answer.outcome === "refused") return refusalText(answer.code, t);
  return t(`accountAccess:refusals.${answer.code}`, { count: answer.maxSessions ?? 1 });
}
