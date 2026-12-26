/**
 * Quand lever l'affiche de départ. Elle grandit, couvre la page, et ne se lève que sur un décor AFFICHÉ : ni une page
 * sans image, ni un fond nu, qui serait un éclair en thème clair. Un décor lent ne retient pas le titre et les gestes :
 * passé un instant, l'affiche se floute à sa place et le décor s'y fondra quand il viendra. Sans React ni Reanimated.
 */

/**
 * Ce qu'on accorde au décor avant de montrer la page sur l'affiche floutée. Rien si l'image ne remplit pas la scène (une
 * vignette large) : nette, elle laisserait un grand vide sous elle ; floutée, elle couvre tout.
 */
export const PATIENCE_MS = 480;
/** Au-delà, la page paraît quoi qu'il arrive : une image qui ne dit rien ne bloque jamais un écran. */
export const LIMIT_MS = 1400;

export interface SceneGate {
  /** Le décor est à l'écran, ou l'on sait qu'il n'y en aura pas et l'affiche floutée tient sa place. */
  shown: () => void;
  /** L'affiche floutée est à l'écran, sous le décor attendu. */
  standsIn: () => void;
  /** La page a son contenu : le compte part. `reveal` n'est appelé qu'une fois. Rend de quoi arrêter. */
  wait: (reveal: () => void, patience?: number) => () => void;
}

export function createSceneGate(later: (run: () => void, ms: number) => () => void): SceneGate {
  let decor = false;
  let standIn = false;
  let patient = true;
  let reveal: (() => void) | null = null;

  const look = (late = false) => {
    if (!reveal || !(late || decor || (standIn && !patient))) return;
    const now = reveal;
    reveal = null;
    now();
  };

  return {
    shown: () => { decor = true; look(); },
    standsIn: () => { standIn = true; look(); },
    wait: (run, patience = PATIENCE_MS) => {
      reveal = run;
      patient = patience > 0;
      const stops = [
        later(() => { patient = false; look(); }, patience),
        later(() => look(true), LIMIT_MS),
      ];
      look();
      return () => { reveal = null; stops.forEach((stop) => stop()); };
    },
  };
}
