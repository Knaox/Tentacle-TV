/**
 * Les temps de l'OUVERTURE (artefact « Mue TV », page 01 : `.boot`, `@keyframes
 * bt` et `fd`), en ms depuis sa première image, et ses deux courbes. Sur Apple
 * TV le natif la joue avant que ce fichier ne soit lu : `TentacleOpening.m` porte
 * les mêmes temps, à changer avec eux.
 */
export const OPENING = {
  /** La mascotte arrive : elle paraît et prend sa taille. */
  mascotMs: 900,
  mascotFrom: 0.86,
  /** Le nom paraît ensuite. */
  nameAt: 500,
  nameMs: 500,
  /** Tout est posé : au plus tôt, la page suivante paraît. */
  posedAt: 1000,
  /** Le fondu vers la page suivante. */
  leaveMs: 320,
  /** La page prête, ce qu'on attend au plus celles de ses images à l'écran qui sont encore vides : au premier lancement, aucune n'est en cache. */
  imagesMs: 1_500,
  /** Le départ se demande au natif d'autant plus tôt. */
  askBeforeMs: 100,
  /** Au-delà, l'attente se dit (un indicateur sous le nom). */
  waitingAt: 2600,
} as const;

/** `--ease` de l'artefact. */
export const OPENING_EASE = [0.23, 1, 0.32, 1] as const;
/** La courbe `ease` de CSS : celle d'une animation qui n'en nomme pas. */
export const CSS_EASE = [0.25, 0.1, 0.25, 1] as const;
