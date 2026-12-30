/**
 * La scène de la refonte TV — ce que la distance (3 m) et le canevas
 * 1920 × 1080 imposent aux vues d'Apple TV et d'Android TV.
 *
 * Les couleurs, le verre et les boutons restent CEUX DU BUREAU
 * (`DEFAULT_COLOR_TOKENS`) : ce fichier ne porte que ce que le salon change —
 * l'échelle des textes, les gabarits, le focus, et l'accent. Valeurs natives
 * (nombres en points), pas de CSS : webOS les reprendra à part.
 *
 * L'accent EST la marque du bureau, violet → rose (`brand.base` →
 * `brand.accent`), en TOUCHES : le bouton de lecture, les barres de
 * progression, les étoiles, les états posés, les surtitres — et la lumière
 * des halos. Jamais un fond plein cadre : « pas trop violet, mais qu'on
 * remarque l'identité » (retour de l'utilisateur, 2026-09-30).
 */

import { DEFAULT_COLOR_TOKENS } from "./colors";

const BRAND = DEFAULT_COLOR_TOKENS.brand;

export const TV_ACCENT = {
  /** Le rose de marque : les touches pleines (pastilles, étoiles, points). */
  base: BRAND.accent,
  /** Rose clair : textes et pictogrammes posés sur le sombre. */
  light: BRAND.accentLight,
  /** Le violet de marque : départ du dégradé, accent posé sur du blanc. */
  deep: BRAND.base,
  /** Texte posé sur l'accent (et sur le dégradé). */
  onAccent: "#FFFFFF",
  /** Le dégradé de marque, violet → rose : lecture, progression, « Demander ». */
  gradient: [BRAND.base, BRAND.accent] as readonly [string, string],
  /** La lueur d'un élément de marque (rose, comme `--progress-glow`). */
  glow: `rgba(${BRAND.accentRgb}, 0.55)`,
} as const;

/** Échelle des textes, en points 1080p. Plancher : 22. */
export const TV_TYPE = {
  display: 116,
  displayLineHeight: 104,
  title: 62,
  heading: 42,
  rowTitle: 42,
  body: 28,
  bodyLineHeight: 40,
  meta: 28,
  button: 28,
  nav: 28,
  kicker: 24,
  caption: 24,
} as const;

/** Les gabarits de la scène. */
export const TV_STAGE = {
  /** Marge de sécurité : texte et éléments focalisables seulement. */
  safe: { x: 96, y: 54 },
  /** La barre (« Mue TV », `.rail` de l'artefact) : repliée, la colonne des
   *  icônes nues ; ouverte, un panneau haut comme l'écran, à la largeur du texte
   *  le plus long, entre `minExpandedWidth` et `expandedWidth`. */
  nav: {
    left: 24,
    top: 24,
    bottom: 24,
    collapsedWidth: 120,
    minExpandedWidth: 420,
    expandedWidth: 500,
    radius: 40,
    itemHeight: 64,
    itemRadius: 24,
    icon: 32,
  },
  /** Où commence le contenu : après la navigation repliée. */
  contentLeft: 168,
  hero: {
    top: 56,
    height: 640,
    radius: 40,
    haloSpread: 10,
    /** La force du halo du héros : discret, « plus discret, vraiment » —
     *  0,3 est un plafond (retours du 2026-10-01). Une ligne pour le régler. */
    haloOpacity: 0.28,
  },
  row: { gap: 24, titleGap: 22, spacing: 58 },
  card: {
    /** Une vignette 16:9 et une affiche qui ne s'ouvrent pas, en taille Normale : quatre vignettes par
     *  rangée, huit affiches par ligne de grille. La carte qui s'ouvre : tv-core `cards/openCard`. */
    landscape: { width: 414, height: 233, radius: 16 },
    poster: { width: 186, height: 279, radius: 14 },
    person: { size: 176 },
  },
  focus: {
    /** Apple TV seulement (`render/focusScale`) : rien ne grossit sur Android TV. */
    cardScale: 1.07,
    buttonScale: 1.06,
    /** Ce qui n'a pas le focus garde toute sa lumière : le blanc suffit à dire où l'on est. */
    recede: 1,
    durationMs: 220,
  },
  radius: { chip: 999, sheet: 44, panel: 44, button: 999 },
} as const;

/**
 * La lumière de la scène (Apple TV) — retour de l'essai sur l'appareil du
 * 2026-10-01 : « dans une bibliothèque pleine de cartes, la carte focalisée
 * donne l'impression d'un grand noir derrière ». Trois leviers, dosés au banc
 * (`docs/TV-REFONTE.md`, « La lumière des fonds ») :
 * - le fond n'est plus le noir pur du bureau mais une ENCRE à peine teintée
 *   de la marque, plus claire en haut — jamais un fond violet ;
 * - la lumière de l'œuvre focalisée couvre toute la scène, d'en haut et des
 *   deux côtés (`AmbientBackdrop`) ;
 * - la carte focalisée jette SA lumière autour d'elle, au lieu d'une ombre
 *   noire (`CardFrame`).
 *
 * Le texte garde son contraste : sous la lumière la plus forte, le texte
 * tertiaire (blanc 0,55) reste au-dessus de 4,5:1 — `maxLuminance` borne la
 * clarté d'une lumière, quelle que soit l'œuvre (au pire, un jaune vif : 5:1
 * en haut de l'écran, 4,4:1 sans la borne).
 */
export const TV_LIGHT = {
  /** L'encre du fond, de haut en bas ; `topRgb` pour un voile qui s'y fond. */
  ink: { top: "#100D17", bottom: "#09080E", topRgb: "16, 13, 23" },
  /** Les lumières de l'œuvre (opacités) : d'en haut, à gauche, à droite. */
  ambient: { key: 0.32, left: 0.26, right: 0.24, maxLuminance: 0.4 },
  /** La lueur de la carte focalisée — une ombre colorée, une seule couche.
   *  `neutral` : une carte qui doit rester grise (hors bibliothèque) garde
   *  une lueur blanche, douce et basse. */
  cardGlow: { opacity: 0.7, radius: 46, offsetY: 18, neutral: "#FFFFFF", neutralOpacity: 0.18 },
} as const;
