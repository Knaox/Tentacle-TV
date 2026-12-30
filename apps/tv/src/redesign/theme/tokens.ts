import { StyleSheet, type TextStyle } from "react-native";
import { alpha, BRAND_SKIN, DEFAULT_COLOR_TOKENS, FOCUS_INK, FOCUS_WHITE, OVERLAY_VEIL, skinColors, TV_ACCENT, TV_STAGE, TV_TYPE } from "@tentacle-tv/theme";

/**
 * Les jetons des vues : les couleurs de la PEAU DE LA MARQUE (`skin/skin.ts`,
 * « Mue TV »), l'échelle de la scène (`TV_STAGE`, `TV_TYPE`) et les polices.
 * `colors` est la peau au repos, pour une feuille de style écrite une fois ;
 * ce qui suit la couleur d'un film lit `useSkin()`. Aucune valeur n'est
 * recopiée ici : on nomme, on ne redéfinit pas.
 */

const C = DEFAULT_COLOR_TOKENS;
const B = skinColors(BRAND_SKIN);

export const colors = {
  bgTop: B.bg,
  bgBottom: B.bg,
  surface1: B.bg1,
  surface2: B.bg2,
  surface3: B.bg3,
  text: B.ink,
  textSecondary: B.ink2,
  textTertiary: B.ink3,
  textQuaternary: alpha(B.ink3, 0.62),
  /** Le focus : blanc, et ce qui s'écrit dessus. */
  ctaBg: FOCUS_WHITE,
  ctaFg: FOCUS_INK,
  ghost: B.fill,
  ghostStrong: B.fill2,
  fillSoft: B.fill,
  fillMedium: alpha(B.fill, 0.12),
  fillStrong: alpha(B.fill, 0.28),
  borderSubtle: B.line,
  borderStrong: alpha(B.line, 0.22),
  glassTint: alpha(B.bg1, 0.94),
  glassTintStrong: B.bg1,
  backdrop: OVERLAY_VEIL,
  onMedia: C.onMedia.primary,
  onMediaSecondary: C.onMedia.secondary,
  scrimRgb: C.onMedia.scrimRgb,
  success: C.status.success.base,
  warning: C.status.warning.base,
  error: C.status.error.base,
  errorFg: C.status.error.fg,
  /** Pour une icône ou un fond d'état sur la scène sombre (message-outil du lecteur). */
  warningFg: C.status.warning.fg,
  warningBg: C.status.warning.bg,
  successFg: C.status.success.fg,
  successBg: C.status.success.bg,
  /** La couleur vive : ce qui est posé, retenu, activé (`useSkin().key`). */
  accent: B.key,
  accentLight: B.key,
  /** La même idée sur le blanc du focus : le violet de la marque. */
  accentDeep: B.play[0],
  /** Ce qui s'écrit sur un aplat de couleur vive : sombre. */
  onAccent: B.onKey,
  /** Ce qui s'écrit sur le dégradé de lecture : blanc. */
  onPlay: "#ffffff",
} as const;

/** Le dégradé qui MESURE, violet → rose : progression, camembert (`BrandGradient`).
 *  Celui de la lecture suit la peau (`PlayGradient`). */
export const brandGradient: string[] = [...TV_ACCENT.gradient];

/** Voile noir à l'alpha voulu — les dégradés de lisibilité sur une image. */
export const scrim = (alpha: number) => `rgba(${C.onMedia.scrimRgb}, ${alpha})`;

/** Le fond de la scène à l'alpha voulu — un voile qui s'y fond (le haut d'une
 *  page qui défile), là où un voile noir ferait une bande. */
export const ink = (a: number) => alpha(B.bg, a);

/** Blanc à l'alpha voulu — reflets, liserés, remplissages du verre. */
export const white = (alpha: number) => `rgba(255, 255, 255, ${alpha})`;

/** Le violet de la marque à l'alpha voulu — une touche à peine teintée (le 4K
 *  des badges de qualité, comme sa puce au bureau). */
export const brandTint = (alpha: number) => `rgba(${C.brand.rgb}, ${alpha})`;

/**
 * Figtree pour ce qui se lit, Bricolage Grotesque condensée pour les titres :
 * les polices du bureau et du mobile, un fichier par graisse, embarqué dans
 * l'app (`UIAppFonts` sur tvOS, `assets/fonts` sur Android). La famille EST la
 * graisse : jamais de `fontWeight` à côté — iOS choisirait un autre fichier de
 * la famille, Android un gras synthétique. `includeFontPadding` (Android
 * seul) : sans lui, la marge de la police descendait les libellés de quelques
 * points par rapport à l'Apple TV.
 */
const face = (fontFamily: string) => ({ fontFamily, includeFontPadding: false }) satisfies TextStyle;

const FIGTREE = {
  400: face("Figtree-W400"),
  500: face("Figtree-W500"),
  600: face("Figtree-W600"),
  650: face("Figtree-W650"),
  700: face("Figtree-W700"),
} as const;

export const fonts = {
  /** Figtree par graisse : `fonts.text[600]`. */
  text: FIGTREE,
  /** Les titres, selon leur corps (l'axe optique de la police) : dès 70 points… */
  display: face("BricolageCondensed-W800"),
  /** …de 38 à 70… */
  displayMid: face("BricolageCondensedMid-W800"),
  /** …la même coupe en 700, pour un titre de rangée ou de carte (42, 46) et les noms du générique… */
  displayHeading: face("BricolageCondensedMid-W700"),
  /** …et les petits, en 700. */
  displayText: face("BricolageCondensedText-W700"),
  /** Maigre : les petits mots du générique (« un film de », « avec »). */
  displayThin: face("BricolageCondensedText-W300"),
  // Les noms d'avant.
  regular: FIGTREE[400],
  medium: FIGTREE[500],
  semibold: FIGTREE[600],
  bold: FIGTREE[650],
  extrabold: FIGTREE[700],
} as const;

export const type = TV_TYPE;
export const stage = TV_STAGE;

/**
 * La coupe moyenne est dessinée pour 48 points ; l'axe optique de l'artefact la
 * resserre au-dessus et l'espace au-dessous (mesuré : 7 points de moins sur
 * « Caminandes » à 62, 5 de plus sur « Dans les mêmes eaux » à 42). L'écart à
 * poser entre deux lettres ; ailleurs, rien d'écrit : un écart de zéro couperait
 * le crénage d'iOS (« Te », « Vo »).
 */
export const midTracking = (fontSize: number) => {
  if (fontSize > 48 && fontSize < 70) return -0.0008 * fontSize * (fontSize - 48);
  return fontSize >= 38 && fontSize < 47 ? 0.001 * fontSize * (48 - fontSize) : undefined;
};

/**
 * Un titre d'UNE ligne. Sa boîte garde la hauteur de la police (1,2 corps :
 * plus basse, iOS coupe l'accent d'un « É » et la jambe d'un « g »), et des
 * marges négatives lui rendent l'interligne serré de l'artefact. Sur
 * plusieurs lignes : `text/DisplayTitle`.
 */
const title = (font: ReturnType<typeof face>, fontSize: number, leading: number) => ({
  ...font,
  fontSize,
  lineHeight: Math.round(fontSize * 1.2),
  letterSpacing: midTracking(fontSize),
  marginVertical: Math.round((fontSize * (leading - 1.2)) / 2),
  color: colors.text,
});

const d0 = title(fonts.display, 200, 0.86);
const d1 = title(fonts.display, TV_TYPE.display, 0.9);
const d2 = title(fonts.displayMid, TV_TYPE.title, 0.98);
const d3 = title(fonts.displayHeading, TV_TYPE.heading, 1.05);

/** Les styles de texte de la scène. */
export const text = StyleSheet.create({
  /** Le titre géant d'une scène (taille calculée : `fitTitle`, `DisplayTitle`). */
  d0,
  /** Le titre d'une page. */
  d1,
  /** Le titre d'un volet, d'un panneau. */
  d2,
  /** Le titre d'une rangée, d'une carte. */
  d3,
  body: { ...FIGTREE[500], fontSize: TV_TYPE.body, lineHeight: TV_TYPE.bodyLineHeight, color: colors.textSecondary },
  meta: { ...FIGTREE[500], fontSize: TV_TYPE.meta, lineHeight: Math.round(TV_TYPE.meta * 1.3), color: colors.textSecondary },
  /** Une précision, en retrait. */
  small: { ...FIGTREE[500], fontSize: TV_TYPE.caption, lineHeight: Math.round(TV_TYPE.caption * 1.35), color: colors.textTertiary },
  button: { ...FIGTREE[650], fontSize: TV_TYPE.button },
  // Les noms d'avant.
  display: d1,
  title: d2,
  heading: d3,
  rowTitle: d3,
  kicker: { ...FIGTREE[650], fontSize: TV_TYPE.kicker, color: colors.accent },
  caption: { ...FIGTREE[500], fontSize: TV_TYPE.caption, lineHeight: Math.round(TV_TYPE.caption * 1.35), color: colors.textTertiary },
});
