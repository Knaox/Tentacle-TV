/**
 * Le RETOUR propre à un écran, quand ce n'est ni un menu ni le rail (la pile
 * des couches de `backLayers`, T4). Module pur : l'écran inscrit sa couche,
 * la plateforme l'applique.
 */

/** Les étapes de l'automate du jumelage ; l'app s'ouvre sur `relayCode`. */
export type PairingFlowStep = "relayCode" | "manualServer" | "manualLogin" | "manualCode" | "success";

export type PairingBackAction = "toCode" | "toServer" | "toLogin";

/**
 * Retour sur une étape du jumelage (JU-7) — une couche « page » : le serveur
 * saisi revient au QR code, les identifiants au serveur, le code du serveur aux
 * identifiants. Le QR code, premier écran de l'app, et le succès n'en ont pas :
 * Menu y revient à la plateforme, qui QUITTE l'application (le jumelage n'est
 * jamais une page poussée).
 */
export function pairingBackAction(step: PairingFlowStep): PairingBackAction | null {
  switch (step) {
    case "manualServer":
      return "toCode";
    case "manualLogin":
      return "toServer";
    case "manualCode":
      return "toLogin";
    default:
      return null;
  }
}
