import { askSession, backToAccount } from "@/session/engineSession";
import { getAppSession } from "@/session/appSession";
import { askFamily } from "../askFamily";
import { closeWhoGate } from "../who/whoGate";

/**
 * Plus de connexion pendant la séance d'un PROFIL : l'appareil revient au compte qui s'y est connecté — le hors ligne est
 * le sien, et aucun code ne se vérifie sans serveur. Au retour du réseau, rien ne se rouvre. Rend le nom du compte revenu,
 * ou `null` si rien n'a basculé.
 */
export async function returnToAccountOffline(): Promise<string | null> {
  if (getAppSession().mode !== "server" || !(await backToAccount())) return null;
  void askFamily({ domain: "family", type: "whoSettle" });
  closeWhoGate();
  const session = await askSession({ domain: "session", type: "current" });
  return session.ok ? session.data?.userName ?? "" : "";
}
