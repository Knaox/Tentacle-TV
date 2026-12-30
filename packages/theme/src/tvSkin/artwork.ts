import { oklab } from "./oklch";
import { BRAND_SKIN, type Skin } from "./skin";

/**
 * La peau d'un titre, tirée de quelques couleurs prises sur son image : son
 * ambiance pour le fond, sa couleur la plus franche pour la couleur vive.
 * Bornée : ni fond criard, ni couleur vive qui se perdrait sur lui — les
 * clartés de `skinColors` font le reste du contraste. PUR.
 */

/** Le chroma d'un fond : jamais tout à fait gris, jamais criard. */
const GROUND = { min: 0.014, max: 0.074 } as const;
/** En dessous, l'image est en noir et blanc : elle ne choisit pas la couleur vive. */
const GREY = 0.018;
const KEY = { min: 0.115, max: 0.175 } as const;

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));
const degrees = (b: number, a: number) => ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360;
/** L'écart de deux teintes, 0 à 180. */
const apart = (x: number, y: number) => Math.abs(((x - y + 540) % 360) - 180);

export function skinOfSamples(samples: readonly (readonly [number, number, number])[]): Skin {
  if (samples.length === 0) return BRAND_SKIN;
  const labs = samples.map((rgb) => oklab(rgb));
  const mean = (i: 1 | 2) => labs.reduce((sum, lab) => sum + lab[i], 0) / labs.length;
  const [a, b] = [mean(1), mean(2)];
  const ground = Math.hypot(a, b);
  const hue = ground > 0.004 ? degrees(b, a) : BRAND_SKIN.hue;
  let best = { score: 0, chroma: 0, hue };
  for (const [, sa, sb] of labs) {
    const chroma = Math.hypot(sa, sb);
    const own = degrees(sb, sa);
    // À franchise égale, la couleur qui se détache du fond l'emporte.
    const score = chroma * (1 + 0.7 * (apart(own, hue) / 180));
    if (score > best.score) best = { score, chroma, hue: own };
  }
  const grey = best.chroma < GREY;
  const keyHue = grey ? BRAND_SKIN.keyHue : best.hue;
  return {
    hue: Math.round(hue),
    chroma: Number(clamp(grey ? GROUND.min : 0.026 + ground * 0.62, GROUND.min, GROUND.max).toFixed(3)),
    keyHue: Math.round(keyHue),
    keyChroma: Number((grey ? BRAND_SKIN.keyChroma : clamp(best.chroma * 1.35, KEY.min, KEY.max)).toFixed(3)),
    // Un jaune vif est clair, un bleu l'est moins : comme les peaux dessinées à la main de l'artefact.
    keyLight: Number((0.79 + 0.06 * Math.cos(((keyHue - 110) * Math.PI) / 180)).toFixed(3)),
  };
}
