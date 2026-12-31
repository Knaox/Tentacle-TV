import { bootIntroGate } from "@tentacle-tv/brand-intro-native";

/** Ce qu'on attend au plus une décision qui change le premier écran : un serveur muet ne retient pas l'ouverture. */
const HOLD_MAX_MS = 1_500;

const holds = new Set<symbol>();

/**
 * Le premier écran n'est peut-être pas le bon (la TV passe aux profils, une
 * lecture interrompue rouvre sa fiche) : l'ouverture attend qu'on ait tranché,
 * au lieu de montrer un écran aussitôt remplacé. À appeler dès le montage ; rend
 * de quoi la relâcher. Sans ouverture en cours, rien ne le lit.
 */
export function holdOpening(): () => void {
  const hold = Symbol("hold");
  holds.add(hold);
  bootIntroGate.reportPending(true);
  const release = () => {
    clearTimeout(timer);
    if (holds.delete(hold)) bootIntroGate.reportPending(holds.size > 0);
  };
  const timer = setTimeout(release, HOLD_MAX_MS);
  return release;
}
