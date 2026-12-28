/**
 * Les ressorts de l'app, nommés une fois. Deux nombres par ressort, comme dans la maquette
 * (`Sp.go`, `js/kit.js`) : `period`, le temps d'une oscillation libre en secondes, et `damping`, la part
 * d'amortissement (1 : aucun rebond). Un rebond ne se met que derrière un geste qui portait de l'élan.
 */

export interface SpringShape {
  period: number;
  damping: number;
}

export const SPRINGS = {
  /** Une image devient l'écran ; un écran monte. */
  open: { period: 0.42, damping: 0.92 },
  slide: { period: 0.34, damping: 1 },
  close: { period: 0.38, damping: 1 },
  slideClose: { period: 0.32, damping: 1 },
  sheet: { period: 0.4, damping: 0.88 },
  sheetClose: { period: 0.3, damping: 1 },
  /** Un menu sort de son bouton, et y rentre. */
  menu: { period: 0.36, damping: 0.9 },
  /** Un geste abandonné : ce qu'on tenait revient à sa place. */
  settle: { period: 0.34, damping: 0.86 },
  /** Ce qui dérivait pendant un écran qu'on referme rejoint son axe. */
  drift: { period: 0.34, damping: 1 },
  /** Ce qui suit un doigt sans lui coller : un rien de retard, aucun rebond. */
  finger: { period: 0.16, damping: 1 },
  row: { period: 0.32, damping: 1 },
  /** Une carte lancée. */
  card: { period: 0.36, damping: 0.72 },
  carry: { period: 0.36, damping: 1 },
} as const satisfies Record<string, SpringShape>;

export type SpringName = keyof typeof SPRINGS;

/** Les trois nombres qu'attend Reanimated, à masse 1. */
export function springPhysics({ period, damping }: SpringShape): { mass: number; stiffness: number; damping: number } {
  "worklet";
  const omega = (2 * Math.PI) / period;
  return { mass: 1, stiffness: omega * omega, damping: 2 * damping * omega };
}

/** Où un geste lâché à cette vitesse s'arrêterait, façon défilement : `reach` secondes d'élan. */
export function projected(position: number, velocity: number, reach: number): number {
  "worklet";
  return position + velocity * reach;
}

/** La résistance d'un bord : plus on tire au-delà, moins ça suit. */
export function rubberBand(overshoot: number, dimension: number, constant = 0.55): number {
  "worklet";
  return (overshoot * dimension * constant) / (dimension + constant * Math.abs(overshoot));
}

export function clamp(x: number, low = 0, high = 1): number {
  "worklet";
  return Math.min(high, Math.max(low, x));
}

export function lerp(from: number, to: number, t: number): number {
  "worklet";
  return from + (to - from) * t;
}

/**
 * D'où part un fondu : presque rien, et pas zéro. Le verre d'Apple né sous une vue tout à fait transparente ne paraît jamais.
 */
export const HARDLY = 0.02;
