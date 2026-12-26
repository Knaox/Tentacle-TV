/**
 * Le départ d'une image. Celle qui s'envole est une copie de la carte : tant qu'elle n'est pas peinte, l'écran neuf ne se
 * montre pas et la carte reste à sa place. Android la charge à part, une ou deux images durant : la carte devenait un
 * rectangle noir. Le contenu de la page attend aussi ce départ, il retarderait la réponse. Sans React ni Reanimated.
 */

/** Au-delà, on part quand même : le doigt n'attend pas une image. */
export const DEPARTURE_LIMIT_MS = 110;

export interface Departure {
  /** L'image est peinte. */
  painted: () => void;
  /** L'écran est là : il part dès que l'image est peinte, ou tout de suite s'il n'y en a pas. */
  ask: (hasImage: boolean) => void;
  /** Appelé une fois, au départ ; tout de suite s'il a déjà eu lieu. Rend de quoi y renoncer. */
  then: (run: () => void) => () => void;
}

export function createDeparture(later: (run: () => void, ms: number) => () => void): Departure {
  let gone = false;
  const waiting = new Set<() => void>();
  const go = () => {
    if (gone) return;
    gone = true;
    const runs = [...waiting];
    waiting.clear();
    runs.forEach((run) => run());
  };
  return {
    painted: go,
    ask: (hasImage) => { if (hasImage) later(go, DEPARTURE_LIMIT_MS); else go(); },
    then: (run) => {
      if (gone) { run(); return () => undefined; }
      waiting.add(run);
      return () => { waiting.delete(run); };
    },
  };
}
