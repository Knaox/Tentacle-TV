/**
 * La vague d'un titre, dessinée en barres : toujours la même pour le même titre, sans rien demander au serveur. Elle ne
 * prétend pas être le son (Jellyfin ne donne pas de crêtes) : c'est la position, en plus grand. `wave()` de la maquette.
 */

/** Un tirage qui se rejoue : la même graine rend la même suite. */
function drawn(seed: string): () => number {
  let state = 2166136261;
  for (let i = 0; i < seed.length; i++) state = Math.imul(state ^ seed.charCodeAt(i), 16777619);
  return () => {
    state = Math.imul(state ^ (state >>> 15), 2246822507);
    state = Math.imul(state ^ (state >>> 13), 3266489909);
    state ^= state >>> 16;
    return (state >>> 0) / 4294967296;
  };
}

/** La hauteur de chaque barre, en part de la bande (0,08 à 1). */
export function waveShape(key: string, bars: number): number[] {
  const random = drawn(key);
  return Array.from({ length: bars }, (_, i) => {
    const swell = 0.3 + 0.5 * Math.sin((i / bars) * 3.1) + 0.2 * Math.sin(i / 5);
    return Math.min(1, Math.max(0.08, swell * (0.55 + random() * 0.6)));
  });
}

/** Combien de barres sont passées : un entier, rien ne se redessine entre deux. */
export function barsPlayed(positionMs: number, durationMs: number | null, bars: number): number {
  if (durationMs === null || durationMs <= 0) return 0;
  return Math.round(Math.min(1, Math.max(0, positionMs / durationMs)) * bars);
}
