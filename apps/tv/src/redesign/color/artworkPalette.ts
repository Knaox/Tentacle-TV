/**
 * Les couleurs d'une œuvre, tirées de son BlurHash — l'empreinte floue que
 * Jellyfin joint à chaque image (`ImageBlurHashes`). Aucun module natif,
 * aucune image à décoder : quelques dizaines de caractères suffisent pour
 * teinter les halos et le fond de la couleur de ce qu'on regarde.
 *
 * Pur calcul, sans React : l'app le branchera telle quelle, le banc aussi.
 */

const DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz#$%*+,-.:;=?@[]^_{|}~";

function decode83(str: string): number {
  let value = 0;
  for (const char of str) value = value * 83 + DIGITS.indexOf(char);
  return value;
}

const srgbToLinear = (v: number) => {
  const x = v / 255;
  return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
};

const linearToSrgb = (v: number) => {
  const x = Math.max(0, Math.min(1, v));
  return Math.round((x <= 0.0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - 0.055) * 255);
};

const signPow = (v: number, e: number) => Math.sign(v) * Math.abs(v) ** e;

type Rgb = [number, number, number];

/** Les composantes cosinus d'un BlurHash, ou null s'il est illisible. */
function components(hash: string): { nx: number; ny: number; colors: Rgb[] } | null {
  if (!hash || hash.length < 6) return null;
  const size = decode83(hash[0]);
  const ny = Math.floor(size / 9) + 1;
  const nx = (size % 9) + 1;
  if (hash.length !== 4 + 2 * nx * ny) return null;
  const maxAc = (decode83(hash[1]) + 1) / 166;
  const dc = decode83(hash.slice(2, 6));
  const colors: Rgb[] = [[srgbToLinear(dc >> 16), srgbToLinear((dc >> 8) & 255), srgbToLinear(dc & 255)]];
  for (let i = 1; i < nx * ny; i++) {
    const v = decode83(hash.slice(4 + i * 2, 6 + i * 2));
    const q = [Math.floor(v / (19 * 19)), Math.floor(v / 19) % 19, v % 19];
    colors.push(q.map((c) => signPow((c - 9) / 9, 2) * maxAc) as Rgb);
  }
  return { nx, ny, colors };
}

/** La couleur de l'image au point (u, v), dans [0, 1]². */
function sample(c: { nx: number; ny: number; colors: Rgb[] }, u: number, v: number): Rgb {
  const out: Rgb = [0, 0, 0];
  for (let j = 0; j < c.ny; j++) {
    for (let i = 0; i < c.nx; i++) {
      const basis = Math.cos(Math.PI * u * i) * Math.cos(Math.PI * v * j);
      const color = c.colors[i + j * c.nx];
      out[0] += color[0] * basis;
      out[1] += color[1] * basis;
      out[2] += color[2] * basis;
    }
  }
  return [linearToSrgb(out[0]), linearToSrgb(out[1]), linearToSrgb(out[2])];
}

function toHsl([r, g, b]: Rgb): [number, number, number] {
  const [rr, gg, bb] = [r / 255, g / 255, b / 255];
  const max = Math.max(rr, gg, bb);
  const min = Math.min(rr, gg, bb);
  const l = (max + min) / 2;
  if (max === min) return [0, 0, l];
  const d = max - min;
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  const h = max === rr ? (gg - bb) / d + (gg < bb ? 6 : 0) : max === gg ? (bb - rr) / d + 2 : (rr - gg) / d + 4;
  return [h / 6, s, l];
}

function toHex([h, s, l]: [number, number, number]): string {
  const f = (n: number) => {
    const k = (n + h * 12) % 12;
    const a = s * Math.min(l, 1 - l);
    const c = l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return Math.round(c * 255).toString(16).padStart(2, "0");
  };
  return `#${f(0)}${f(8)}${f(4)}`;
}

/** Violets et magentas (≈ 250° à 335°) : la lumière d'une œuvre qui y tombe
 *  est ramenée vers le neutre. Le fond vivant est la lumière de l'ŒUVRE ; le
 *  violet appartient à la marque, posée en touches — un fond violet (« moche »,
 *  retour de l'utilisateur du 2026-10-01) la noierait. */
const isVioletHue = (h: number) => h > 0.69 && h < 0.93;

/** Une couleur de lumière : assez saturée pour teinter, jamais criarde, jamais
 *  assez claire pour lutter avec le texte blanc. */
function glow(rgb: Rgb): string {
  const [h, s, l] = toHsl(rgb);
  const sat = s < 0.08 ? s : Math.min(0.82, Math.max(0.38, s * 1.3));
  return toHex([h, isVioletHue(h) ? Math.min(sat, 0.16) : sat, Math.min(0.5, Math.max(0.28, l))]);
}

export interface ArtworkPalette {
  /** Trois lumières, de gauche à droite de l'image. */
  glows: [string, string, string];
  /** La teinte moyenne, assombrie : le fond d'une page consacrée à l'œuvre. */
  deep: string;
  /** L'empreinte dont elle vient : la peau du titre s'en tire (`skin/artworkSkin`). */
  hash?: string;
}

/** Les vingt points d'une image où l'on relève sa couleur : cinq colonnes, quatre lignes. */
const SAMPLED = [0.1, 0.3, 0.5, 0.7, 0.9].flatMap((u) => [0.12, 0.38, 0.62, 0.88].map((v) => [u, v] as const));

/** Le poids de chaque composante à chacun de ces points, par forme d'empreinte : calculé une fois. */
const weights = new Map<string, Float64Array>();
function weightsOf(nx: number, ny: number): Float64Array {
  const key = `${nx}x${ny}`;
  let table = weights.get(key);
  if (!table) {
    table = Float64Array.from(SAMPLED.flatMap(([u, v]) => Array.from({ length: nx * ny }, (_, k) => Math.cos(Math.PI * u * (k % nx)) * Math.cos(Math.PI * v * Math.floor(k / nx)))));
    weights.set(key, table);
  }
  return table;
}

/** Les couleurs de l'image sur une grille de 5 × 4 ; vide si l'empreinte manque ou est illisible.
 *  Une bibliothèque rangée par couleur en lit mille d'un coup : aucun cosinus ne s'y recalcule. */
export function sampleBlurHash(hash: string | null | undefined): [number, number, number][] {
  const c = hash ? components(hash) : null;
  if (!c) return [];
  const { nx, ny, colors } = c;
  const table = weightsOf(nx, ny);
  return SAMPLED.map((_, point) => {
    let [r, g, b] = [0, 0, 0];
    for (let k = 0; k < colors.length; k++) {
      const weight = table[point * colors.length + k];
      r += colors[k][0] * weight;
      g += colors[k][1] * weight;
      b += colors[k][2] * weight;
    }
    return [linearToSrgb(r), linearToSrgb(g), linearToSrgb(b)];
  });
}

/** Une empreinte se lit-elle ? Sa première lettre dit combien de composantes la suivent. */
function isReadable(hash: string): boolean {
  if (hash.length < 6) return false;
  const size = decode83(hash[0]);
  return hash.length === 4 + 2 * (Math.floor(size / 9) + 1) * ((size % 9) + 1);
}

/**
 * La palette d'une œuvre depuis son BlurHash ; null s'il manque ou est illisible.
 *
 * Ses lumières ne se calculent que si on les lit : une liste fait la palette de
 * CHAQUE titre qu'elle reçoit, et la plupart n'en demandent que l'empreinte (la
 * peau d'une page ou d'une carte, `skin/artworkSkin`).
 */
export function paletteFromBlurHash(hash: string | null | undefined): ArtworkPalette | null {
  if (!hash || !isReadable(hash)) return null;
  let lights: Pick<ArtworkPalette, "glows" | "deep"> | null = null;
  const read = () => (lights ??= lightsOf(hash));
  return {
    get glows() {
      return read().glows;
    },
    get deep() {
      return read().deep;
    },
    hash,
  };
}

function lightsOf(hash: string): Pick<ArtworkPalette, "glows" | "deep"> {
  const c = components(hash)!;
  const left = sample(c, 0.12, 0.45);
  const middle = sample(c, 0.5, 0.35);
  const right = sample(c, 0.88, 0.55);
  const [h, s] = toHsl(sample(c, 0.5, 0.5));
  return {
    glows: [glow(left), glow(middle), glow(right)],
    deep: toHex([h, Math.min(isVioletHue(h) ? 0.16 : 0.5, s), 0.07]),
  };
}

/** Les lumières de la MARQUE, de gauche à droite — le violet (`brand.base`,
 *  258°), l'entre-deux (294°), le rose (`brand.accent`, 330°) — et, en degrés,
 *  la part de l'arc où l'œuvre peut tirer chacune : le violet reste violet et
 *  le rose reste rose, quelle que soit l'œuvre (sur une œuvre bleue, un arc
 *  commun laissait tout le halo virer au violet). */
const BRAND_LIGHTS: ReadonlyArray<{ hue: number; min: number; max: number }> = [
  { hue: 258, min: 250, max: 276 },
  { hue: 294, min: 282, max: 306 },
  { hue: 330, min: 322, max: 336 },
];
/** Ce qu'une œuvre franche peut déplacer une teinte de la marque, au plus. */
const DRIFT = 16;

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

function parseHex(hex: string): Rgb {
  const v = parseInt(hex.slice(1, 7), 16);
  return [v >> 16, (v >> 8) & 255, v & 255];
}

/**
 * La lumière d'un HALO aux couleurs de la MARQUE — violet à gauche, rose à
 * droite —, nuancée par l'œuvre (retour de l'utilisateur, 2026-09-30 : un halo
 * souvent orange ne dit pas l'app ; la marque doit se voir, sans que tout vire
 * au violet). Le halo est la seule lumière qui porte la marque : le fond
 * vivant garde celle de l'œuvre (`AmbientBackdrop`).
 *
 * Chaque teinte reste TOUJOURS dans sa part de l'arc de la marque : l'œuvre
 * ne fait que la tirer de quelques degrés vers la sienne (une œuvre chaude
 * penche vers le rose, une froide vers l'indigo), régler sa saturation (une
 * œuvre grise donne une lumière sourde) et sa clarté (une œuvre sombre, une
 * lumière plus basse).
 * Un mélange en RVB vers la marque, essayé d'abord, rendait brique ou saumon
 * sur une œuvre orange : deux teintes opposées se mêlent en gris coloré.
 */
export function brandLight(palette: ArtworkPalette): ArtworkPalette {
  const light = (hex: string, i: number) => {
    const [h, s, l] = toHsl(parseHex(hex));
    const brand = BRAND_LIGHTS[i];
    // L'écart le plus court entre la teinte de l'œuvre et celle de la marque.
    const delta = ((h * 360 - brand.hue + 540) % 360) - 180;
    // Une œuvre grise ne tire rien ; une œuvre franche tire jusqu'à DRIFT.
    const chroma = Math.min(1, s / 0.35);
    const hue = clamp(brand.hue + clamp(delta * 0.3, -DRIFT, DRIFT) * chroma, brand.min, brand.max);
    return toHex([hue / 360, 0.4 + 0.12 * chroma, clamp(0.42 + (l - 0.4) * 0.4, 0.36, 0.5)]);
  };
  const [a, b, c] = palette.glows;
  return { glows: [light(a, 0), light(b, 1), light(c, 2)], deep: palette.deep };
}

/**
 * Un logo se lit-il sur la scène sombre ? Son BlurHash ne le dit sûrement que
 * dans un cas : NOIR de part en part — un logo noir sur une transparence
 * noire, aucune lumière nulle part (« Comme des frères »). Tout autre logo
 * passe : la couleur d'une transparence varie d'un fichier à l'autre, et un
 * logo rouge sombre reste lisible. Illisible, le titre s'écrit en texte.
 */
export function isLogoLegibleOnDark(hash: string | null | undefined): boolean {
  const c = hash ? components(hash) : null;
  if (!c) return true;
  // Le premier point clair suffit : presque tous les logos se décident au premier, au lieu de quinze.
  for (const u of [0.1, 0.3, 0.5, 0.7, 0.9]) {
    for (const v of [0.2, 0.5, 0.8]) {
      const [r, g, b] = sample(c, u, v);
      if ((0.2126 * r + 0.7152 * g + 0.0722 * b) / 255 >= 0.04) return true;
    }
  }
  return false;
}

/** La luminance relative d'une couleur (WCAG). */
function luminance([r, g, b]: Rgb): number {
  return 0.2126 * srgbToLinear(r) + 0.7152 * srgbToLinear(g) + 0.0722 * srgbToLinear(b);
}

const bounded = new Map<string, string>();
const BOUNDED_MAX = 256;

/**
 * Une couleur de LUMIÈRE posée sur l'encre de la scène : la teinte et la
 * saturation de l'œuvre, la clarté abaissée jusqu'à ce que sa luminance
 * relative ne dépasse plus `maxLuminance` (`TV_LIGHT.ambient`). À clarté
 * égale, un jaune vif est bien plus lumineux qu'un bleu : borné, il n'éblouit
 * plus et le texte posé sur sa lumière garde son contraste ; un bleu passe tel
 * quel. Mémoïsée : le focus revient souvent sur les mêmes œuvres.
 */
export function boundedLight(hex: string, maxLuminance: number): string {
  const key = `${hex}|${maxLuminance}`;
  const known = bounded.get(key);
  if (known) return known;
  let light = hex;
  const rgb = parseHex(hex);
  if (luminance(rgb) > maxLuminance) {
    const [h, s, l] = toHsl(rgb);
    let low = 0;
    let high = l;
    for (let i = 0; i < 16; i++) {
      const mid = (low + high) / 2;
      if (luminance(parseHex(toHex([h, s, mid]))) > maxLuminance) high = mid;
      else low = mid;
    }
    light = toHex([h, s, low]);
  }
  if (bounded.size >= BOUNDED_MAX) bounded.delete(bounded.keys().next().value as string);
  bounded.set(key, light);
  return light;
}

/** Quand l'œuvre n'a pas d'empreinte : une lumière neutre et chaude. */
export const NEUTRAL_PALETTE: ArtworkPalette = {
  glows: ["#6b4a3a", "#3a3f5c", "#5c4a2e"],
  deep: "#0d0b0f",
};
