/**
 * Octave mobile — un cœur changé ailleurs se pose sur ce qui est MONTRÉ : dans une réponse gardée du moteur, chaque titre, album,
 * artiste ou playlist nommé par l'évènement. Rien ne se relit, et ce qui ne change pas garde son objet : sa rangée ne se redessine
 * pas. PUR.
 */
interface Bearer {
  jellyfinId?: unknown;
  favorite?: unknown;
}

/** Au-delà, ce n'est plus une page de musique. */
const DEEPEST = 8;

export function withHearts<T>(shown: T, hearts: ReadonlyMap<string, boolean>, depth = 0): T {
  if (shown === null || typeof shown !== "object" || depth > DEEPEST || hearts.size === 0) return shown;
  if (Array.isArray(shown)) {
    const next = shown.map((item: unknown) => withHearts(item, hearts, depth + 1));
    return (next.some((item, at) => item !== shown[at]) ? next : shown) as T;
  }
  const { jellyfinId, favorite } = shown as Bearer;
  // Un simple renvoi (l'artiste d'un titre) ne porte pas de cœur : jamais touché.
  const told = typeof jellyfinId === "string" && typeof favorite === "boolean" ? hearts.get(jellyfinId) : undefined;
  let changed = told !== undefined && told !== favorite;
  const next: Record<string, unknown> = {};
  for (const [name, value] of Object.entries(shown)) {
    next[name] = withHearts(value, hearts, depth + 1);
    changed ||= next[name] !== value;
  }
  if (told !== undefined) next.favorite = told;
  return (changed ? next : shown) as T;
}
