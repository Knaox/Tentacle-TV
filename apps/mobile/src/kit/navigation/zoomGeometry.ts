/**
 * La géométrie des écrans en mouvement, sans React ni Reanimated : ce que `apply()` calcule dans la
 * maquette (`js/kit.js`), une fonction par rôle. Tout est transformation, opacité et arrondi : jamais
 * une mise en page. `p` va de 0 (fermé) à 1 (ouvert) et peut dépasser d'un rien au bout du ressort.
 */
import { clamp, lerp } from "../motion/springConfig";

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Stage {
  width: number;
  height: number;
  /** L'arrondi de l'écran de l'appareil : celui qu'a la page juste avant de se poser. */
  corner: number;
}

export type MotionMode = "zoom" | "rise" | "slide" | "fade" | "none";

export interface ZoomFrame {
  x: number;
  y: number;
  scale: number;
  radius: number;
  /** De combien le bord bas est remonté, dans le repère de la page (avant l'échelle). */
  cut: number;
  /** Ce qui manque en largeur, moitié de chaque côté : une affiche debout sur une tablette couchée. */
  trim: number;
  /** L'image d'origine, posée sur la page : opaque au départ, partie avant la moitié. */
  lens: number;
}

/** L'image d'où part l'écran (à défaut, une affiche qui monterait du bas). */
export function restingRect(stage: Stage): Rect {
  "worklet";
  return { x: stage.width * 0.2, y: stage.height, w: stage.width * 0.6, h: stage.width * 0.9 };
}

/** Encore à l'écran ? Sinon l'image ne peut pas y retourner : la page redescend. */
/** Une affiche finit à peu près où finit la scène ; une vignette large s'arrête bien au-dessus. `aspect` : hauteur sur largeur. */
export function fillsScene(aspect: number, stage: Stage): boolean {
  return stage.width * aspect > stage.height * 0.55;
}

export function isReachable(rect: Rect | null, stage: Stage): rect is Rect {
  "worklet";
  if (rect === null || rect.w < 8 || rect.h < 8) return false;
  const vertically = rect.y > -rect.h * 0.7 && rect.y < stage.height - 40;
  const horizontally = rect.x > -rect.w * 0.6 && rect.x + rect.w * 0.4 < stage.width;
  return vertically && horizontally;
}

export function zoomFrame(p: number, rect: Rect, radius: number, driftX: number, driftY: number, stage: Stage): ZoomFrame {
  "worklet";
  const q = clamp(p);
  // L'image tient toujours ENTIÈRE dans la page au départ : on part de son plus grand côté, l'autre se découpe.
  const seed = Math.max(rect.w / stage.width, Math.min(rect.h, stage.height) / stage.height);
  const shown = lerp(rect.h / seed, stage.height, q);
  const wide = lerp(rect.w / seed, stage.width, q);
  return {
    x: lerp(rect.x, 0, p) + driftX,
    y: lerp(rect.y, 0, p) + driftY,
    scale: lerp(seed, 1, p),
    radius: lerp(radius / seed, stage.corner, q),
    cut: Math.max(0, stage.height - shown),
    trim: Math.max(0, stage.width - wide),
    lens: clamp(1 - q * 2.1),
  };
}

/** L'arrondi d'une page qui monte ou qu'on tire. */
export const RISE_RADIUS = 34;

export function riseOffset(p: number, stage: Stage): number {
  "worklet";
  return (1 - p) * stage.height;
}

export interface UnderFrame {
  x: number;
  scale: number;
  shade: number;
}

/** L'écran du dessous pendant que celui du dessus arrive : il recule et s'assombrit. */
export function underFrame(p: number, mode: MotionMode, stage: Stage): UnderFrame {
  "worklet";
  const q = clamp(p);
  if (mode === "zoom") return { x: 0, scale: 1 - q * 0.05, shade: q * 0.55 };
  if (mode === "rise") return { x: 0, scale: 1 - q * 0.06, shade: q * 0.55 };
  if (mode === "slide") return { x: -q * stage.width * 0.28, scale: 1, shade: q * 0.4 };
  return { x: 0, scale: 1, shade: 0 };
}

export interface PullStart {
  /** Où en était l'écran quand le doigt l'a pris : il repart de là, même en pleine ouverture. */
  p: number;
  driftX: number;
  driftY: number;
}

/** Tirer un écran : `sideways` depuis le bord gauche, sinon vers le bas. */
export function pullFrame(mode: MotionMode, sideways: boolean, dx: number, dy: number, start: PullStart, stage: Stage): PullStart {
  "worklet";
  if (mode === "slide") return { p: clamp(start.p - dx / stage.width), driftX: 0, driftY: 0 };
  if (mode === "rise") {
    const along = sideways ? dx : dy;
    return { p: clamp(start.p - Math.max(0, along) / (sideways ? stage.width : stage.height)), driftX: 0, driftY: 0 };
  }
  const along = Math.max(0, sideways ? dx : dy) / (sideways ? stage.width : stage.height);
  return {
    p: clamp(start.p - along * 0.62),
    driftX: start.driftX + dx * (sideways ? 0.34 : 0.8),
    driftY: start.driftY + dy * (sideways ? 0.8 : 0.34),
  };
}

/** Lâché : on referme si l'élan le dit, ou si on est allé assez loin sans revenir. */
export function pullCloses(p: number, velocity: number): boolean {
  "worklet";
  return velocity > 420 || (1 - p > 0.2 && velocity > -120);
}
