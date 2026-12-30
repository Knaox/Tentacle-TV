import { BRAND_SKIN, GRAPHITE_SKIN, NEUTRAL_SKIN, type Skin } from "./skin";

/**
 * LES THÈMES : ceux du bureau et du mobile (`core/crates/tentacle-core/src/appearance`),
 * à l'identique — les huit prêts, leur CODE (`mue-298-68-330-150-77`), ce qui se
 * passe quand un film est à l'écran, et les clés où l'appareil les garde. La TV
 * n'a pas le moteur : ses règles sont recopiées ici, et leurs essais avec
 * (`themes.test.ts` relit le fichier Rust). PUR.
 */

export type ThemeId = "ink" | "lagoon" | "abyss" | "moss" | "gold" | "ember" | "cherry" | "silver";

export interface ReadyTheme {
  id: ThemeId;
  skin: Skin;
}

const ready = (id: ThemeId, hue: number, chroma: number, keyHue: number, keyChroma: number, keyLight: number): ReadyTheme => ({
  id,
  skin: { hue, chroma, keyHue, keyChroma, keyLight },
});

/** Les huit, dans l'ordre où ils se présentent ; le premier est celui d'office. Le nom : `mue:theme.<id>`. */
export const READY_THEMES: readonly ReadyTheme[] = [
  { id: "ink", skin: BRAND_SKIN },
  ready("lagoon", 214, 0.066, 188, 0.125, 0.84),
  ready("abyss", 264, 0.09, 236, 0.13, 0.79),
  ready("moss", 152, 0.05, 126, 0.18, 0.86),
  ready("gold", 76, 0.022, 86, 0.15, 0.86),
  ready("ember", 34, 0.062, 50, 0.18, 0.77),
  ready("cherry", 8, 0.075, 12, 0.175, 0.73),
  ready("silver", 270, 0.006, 270, 0.004, 0.93),
];

/**
 * Quand un film est à l'écran. `keep` : garder mon thème ; `blend` : la barre
 * reste au thème, la page prend les couleurs du film ; `take` : tout au film.
 * ⚠️ Les valeurs sont stockées : elles ne changent pas.
 */
export type FilmMode = "keep" | "blend" | "take";
export const FILM_MODES: readonly FilmMode[] = ["keep", "blend", "take"];
export const DEFAULT_FILM_MODE: FilmMode = "blend";

/** Ce qu'un profil a choisi. */
export interface ThemeChoice {
  theme: Skin;
  filmMode: FilmMode;
}
export const DEFAULT_THEME_CHOICE: ThemeChoice = { theme: BRAND_SKIN, filmMode: DEFAULT_FILM_MODE };

/** Les clés, PAR PROFIL, sur l'appareil (rien au serveur) — celles du bureau et du mobile : ne jamais les renommer. */
export const THEME_SKIN_KEY = "tentacle_theme_skin";
export const THEME_FILM_KEY = "tentacle_theme_film";

/** Un identifiant de Jellyfin s'écrit avec ou sans tirets : une seule forme. */
export const themeKey = (base: string, userId: string): string => `${base}:${userId.replace(/-/g, "").toLowerCase()}`;

const PREFIX = "mue-";
/** Les bornes d'un code : teinte et intensité du fond, puis teinte, intensité et clarté de la couleur vive. */
const BOUNDS: readonly (readonly [number, number])[] = [[0, 359], [0, 100], [0, 359], [0, 200], [67, 93]];

/** Le code d'une peau, à garder ou à partager. */
export function themeCode({ hue, chroma, keyHue, keyChroma, keyLight }: Skin): string {
  const turn = (v: number) => Math.round(v) % 360;
  return `${PREFIX}${[turn(hue), Math.round(chroma * 1000), turn(keyHue), Math.round(keyChroma * 1000), Math.round(keyLight * 100)].join("-")}`;
}

/** Lit un code ; faux (un nombre qui manque, hors de ses bornes, une lettre), il est REFUSÉ. */
export function parseThemeCode(text: string | null | undefined): Skin | null {
  const clean = text?.trim().toLowerCase();
  if (!clean?.startsWith(PREFIX)) return null;
  const parts = clean.slice(PREFIX.length).split("-");
  if (parts.length !== BOUNDS.length) return null;
  const values = parts.map((part, i) => {
    const value = /^\d{1,3}$/.test(part) ? Number(part) : -1;
    return value >= BOUNDS[i][0] && value <= BOUNDS[i][1] ? value : null;
  });
  const [hue, chroma, keyHue, keyChroma, keyLight] = values;
  if (hue === null || chroma === null || keyHue === null || keyChroma === null || keyLight === null) return null;
  const skin: Skin = { hue, chroma: chroma / 1000, keyHue, keyChroma: keyChroma / 1000, keyLight: keyLight / 100 };
  return readyThemeOf(skin)?.skin ?? skin;
}

/** Le thème prêt qui porte exactement cette peau (celui qui se coche) ; aucun : un thème venu d'un code. */
export function readyThemeOf(skin: Skin): ReadyTheme | undefined {
  const wanted = themeCode(skin);
  return READY_THEMES.find((theme) => themeCode(theme.skin) === wanted);
}

export const parseFilmMode = (value: string | null | undefined): FilmMode | null => FILM_MODES.find((mode) => mode === value) ?? null;

/** D'après ce que l'appareil garde ; une valeur abîmée vaut « jamais réglée ». */
export function readThemeChoice(skin: string | null, film: string | null): ThemeChoice {
  const theme = parseThemeCode(skin) ?? BRAND_SKIN;
  const filmMode = parseFilmMode(film) ?? DEFAULT_FILM_MODE;
  return theme === BRAND_SKIN && filmMode === DEFAULT_FILM_MODE ? DEFAULT_THEME_CHOICE : { theme, filmMode };
}

/** Le thème à DEMI-VOIX : une panne, une attente, une page qui se tait. */
export const quietSkin = (skin: Skin): Skin => ({
  ...skin,
  chroma: skin.chroma * 0.55,
  keyChroma: skin.keyChroma * 0.88,
  keyLight: Math.min(0.93, skin.keyLight + 0.02),
});

/** Ce qu'un lieu porte : sa peau, et le thème d'où part son dégradé de lecture. */
export interface WornSkin {
  skin: Skin;
  lead: Skin;
}

/**
 * CE QUE PORTE UN LIEU. `BRAND_SKIN` et `NEUTRAL_SKIN` y sont des REPÈRES — « le
 * thème », « le thème à demi-voix » —, comparés par identité ; le graphite d'une
 * vidéo le reste ; toute autre peau est celle d'un film, habillée selon ce que
 * l'utilisateur en veut. `film` : celui de la page autour, dont le cadre (la
 * barre, un volet au thème) prend les couleurs si le film prend tout.
 */
export function wornSkin(asked: Skin, { theme, filmMode }: ThemeChoice, film?: Skin | null): WornSkin {
  if (asked === NEUTRAL_SKIN) return { skin: theme === BRAND_SKIN ? NEUTRAL_SKIN : quietSkin(theme), lead: theme };
  if (asked === BRAND_SKIN) return film && filmMode === "take" ? { skin: film, lead: film } : { skin: theme, lead: theme };
  if (asked === GRAPHITE_SKIN) return { skin: asked, lead: theme };
  if (filmMode === "keep") return { skin: theme, lead: theme };
  return { skin: asked, lead: filmMode === "take" ? asked : theme };
}
