/**
 * Le RETOUR propre à un écran, quand ce n'est ni un menu ni le rail (la pile
 * des couches de `backLayers`, T4). Module pur : l'écran inscrit sa couche,
 * la plateforme l'applique.
 */

/** Les étapes de l'automate du jumelage ; l'app s'ouvre sur `relayCode`. */
export type PairingFlowStep = "relayCode" | "manualServer" | "manualLogin" | "manualCode" | "success";

export type PairingBackAction = "toCode" | "toServer" | "toLogin" | "toProfiles";

/**
 * Retour sur une étape du jumelage (JU-7) — une couche « page » : le serveur
 * saisi revient au QR code, les identifiants au serveur, le code du serveur aux
 * identifiants. Le QR code, premier écran de l'app, et le succès n'en ont pas :
 * Menu y revient à la plateforme, qui QUITTE l'application (le jumelage n'est
 * jamais une page poussée).
 *
 * `fromProfiles` : un compte de plus, ajouté depuis « Qui regarde ? » (sans
 * serveur Tentacle) — la saisie du serveur, première étape, y ramène.
 */
export function pairingBackAction(step: PairingFlowStep, fromProfiles = false): PairingBackAction | null {
  switch (step) {
    case "manualServer":
      return fromProfiles ? "toProfiles" : "toCode";
    case "manualLogin":
      return "toServer";
    case "manualCode":
      return "toLogin";
    default:
      return null;
  }
}
