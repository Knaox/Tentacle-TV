import type { TvSpring } from "@tentacle-tv/theme";

/**
 * Un ressort d'Apple (réponse, amortissement) en COURBE : sa valeur, 0 → 1,
 * après `ms` millisecondes. C'est celle de l'artefact « Mue TV »
 * (`js/mouvement.js`, `spring`), au millième : une seule horloge partagée fait
 * alors partir dix éléments l'un après l'autre (`motion/rise`), là où dix
 * ressorts Reanimated demanderaient dix animations.
 */
export function springAt(ms: number, response: number, dampingFraction: number): number {
  "worklet";
  if (ms <= 0) return 0;
  const t = ms / 1000;
  const w = (2 * Math.PI) / response;
  if (t >= Math.min(1.2, 6.2 / (dampingFraction * w))) return 1;
  const wd = w * Math.sqrt(Math.max(1e-4, 1 - dampingFraction * dampingFraction));
  return 1 - Math.exp(-dampingFraction * w * t) * (Math.cos(wd * t) + ((dampingFraction * w) / wd) * Math.sin(wd * t));
}

/** Combien de temps il met à se poser, en millisecondes. */
export function springMs({ response, dampingFraction }: TvSpring): number {
  return Math.round(Math.min(1.2, (6.2 * response) / (dampingFraction * 2 * Math.PI)) * 1000);
}
