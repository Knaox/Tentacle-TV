/**
 * Les RANGÉES de l'Accueil du téléviseur, sous la scène (« Mue TV », 30/12).
 *
 * - Leur ordre est celui que le compte a choisi (le web l'édite, le serveur le
 *   garde). Tant qu'il n'a rien choisi, c'est celui de l'artefact : les derniers
 *   ajouts de chaque bibliothèque, Ma liste, les suggestions, puis les épisodes
 *   à suivre et « Déjà vu ».
 * - « Reprendre » n'est plus une rangée : la bande de la scène la remplace. Elle
 *   ne revient que si la scène montre AUTRE CHOSE (« Bandeau principal » au
 *   hasard, un titre choisi, « Pour vous ») — sinon rien, à l'écran, ne
 *   permettrait de reprendre.
 *
 * Module pur.
 */
const rankOf = (key: string): number => {
  if (key === "resume") return 0;
  if (key.startsWith("library:")) return 1;
  if (key === "watchlist") return 2;
  if (key === "favorites") return 3;
  if (key.startsWith("reco:")) return 4;
  if (key === "nextUp") return 5;
  return key === "watched" ? 7 : 6;
};

/** `arranged` : le compte a rangé son accueil lui-même. Un tri stable : deux bibliothèques gardent leur ordre. */
export function tvHomeRowOrder<T extends { key: string }>(rows: readonly T[], arranged: boolean): T[] {
  return arranged ? [...rows] : [...rows].sort((a, b) => rankOf(a.key) - rankOf(b.key));
}

/** Cette rangée se montre-t-elle sous la scène ? `sceneResumes` : la bande montre les reprises. */
export function tvHomeRowShown(key: string, sceneResumes: boolean): boolean {
  return key !== "resume" || !sceneResumes;
}
