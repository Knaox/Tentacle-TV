/** Une pile de navigation, telle qu'expo-router la tient. */
interface Stack {
  index?: number;
  routes: readonly { name: string; state?: unknown }[];
}

/**
 * Combien de pages Octave tient dans SA pile. Au-dessus des films (« Voir l'album » d'une fiche, un lien), celle d'en dessous
 * ne compte pas : vider la pile d'Octave quand il n'a qu'une page fermerait Octave, et ramènerait aux films.
 */
export function octaveStackDepth(root: Stack | undefined): number {
  const shown = root?.routes[root.index ?? root.routes.length - 1];
  if (shown?.name !== "octave") return 0;
  return (shown.state as Stack | undefined)?.routes.length ?? 1;
}
