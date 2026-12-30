/** Tentacle TV — Premium Cinematic Design System */

import { BRAND, SURFACE, TEXT, STATUS, BORDER } from "@tentacle-tv/shared";
import { BRAND_SKIN, skinColors, TV_BANNER_CARD, TV_RADIUS, withAlpha } from "@tentacle-tv/theme";

// ─── Color Palette ───────────────────────────────────────────────────────────
// Brand + surface + text now come from packages/shared so web/TV/mobile
// share a single source of truth. TV-specific tokens (focus, glassmorphism,
// progress orange) stay local because they don't apply to other platforms.

/**
 * Les couleurs de la TV : des accesseurs sur les jetons de `@tentacle-tv/shared`
 * (`BRAND`, `SURFACE`, `TEXT`, `STATUS`, `BORDER`), lus au rendu — la marque n'a
 * qu'une source, et la TV ne reçoit plus aucune surcharge du serveur (les
 * presets de l'administrateur sont retirés). Les valeurs propres à la TV (fond
 * des pages `bgDeep`, `bgCard`, teintes du verre) restent écrites ici.
 */
interface TvColors {
  readonly bgDeep: string;
  readonly bgSurface: string;
  readonly bgElevated: string;
  readonly bgCard: string;
  readonly accentPurple: string;
  readonly accentPurpleLight: string;
  readonly accentPink: string;
  readonly textPrimary: string;
  readonly textSecondary: string;
  readonly textTertiary: string;
  readonly textMuted: string;
  readonly success: string;
  readonly progressOrange: string;
  readonly error: string;
  readonly ratingGold: string;
  readonly glassBg: string;
  readonly glassBorder: string;
  readonly glassBgHeavy: string;
  readonly overlayDim: string;
  readonly overlayHeavy: string;
  readonly overlayGradientStart: string;
  readonly overlayGradientEnd: string;
  readonly focusGlow: string;
  readonly focusBorder: string;
  readonly divider: string;
  readonly border: string;
  readonly ctaPrimaryBg: string;
  readonly ctaPrimaryFg: string;
  readonly ctaPrimaryBgPressed: string;
  readonly ctaSecondaryBg: string;
  readonly ctaGhostBg: string;
  readonly ctaGhostBorder: string;
}

export const Colors: TvColors = {
  // Backgrounds — alignés sur tokens.css web : surface-1 pour les cartes.
  // `bgDeep` : le fond des pages de la refonte (la peau de la marque) — ce qu'on
  // voit entre deux écrans de la pile. Le lecteur garde son noir, écrit chez lui.
  bgDeep: skinColors(BRAND_SKIN).bg,
  get bgSurface() { return SURFACE.s1; },
  get bgElevated() { return SURFACE.s3; },
  bgCard: "#0a0a0a",

  // Accents (live from shared)
  get accentPurple() { return BRAND.violet; },
  get accentPurpleLight() { return BRAND.light; },
  accentPink: "#ec4899",

  // Text (live)
  get textPrimary() { return TEXT.primary; },
  get textSecondary() { return TEXT.secondary; },
  get textTertiary() { return TEXT.tertiary; },
  get textMuted() { return TEXT.quaternary; },

  // Status (live)
  get success() { return STATUS.success; },
  get progressOrange() { return STATUS.warning; },
  get error() { return STATUS.error; },
  get ratingGold() { return STATUS.rating; },

  // Glassmorphism — teinte alignée sur --surface-modal web rgba(15,15,21,…)
  glassBg: "rgba(15, 15, 21, 0.80)",
  get glassBorder() { return BORDER.subtle; },
  glassBgHeavy: "rgba(15, 15, 21, 0.92)",

  // Overlays
  overlayDim: "rgba(0, 0, 0, 0.20)",
  overlayHeavy: "rgba(0, 0, 0, 0.60)",
  overlayGradientStart: "transparent",
  overlayGradientEnd: "#000000",

  // Focus (live brand glow)
  get focusGlow() { return BRAND.glow; },
  get focusBorder() { return BRAND.violet; },

  // Dividers — --border-subtle web
  divider: "rgba(255, 255, 255, 0.06)",
  border: "rgba(255, 255, 255, 0.08)",

  // CTA façon web/Netflix (--cta-* de tokens.css)
  ctaPrimaryBg: "#FFFFFF",
  ctaPrimaryFg: "#000000",
  ctaPrimaryBgPressed: "rgba(255, 255, 255, 0.85)",
  ctaSecondaryBg: "rgba(109, 109, 110, 0.55)",
  ctaGhostBg: "rgba(255, 255, 255, 0.08)",
  ctaGhostBorder: "rgba(255, 255, 255, 0.25)",
};

// Re-export shared tokens for convenience inside TV components.
export { BRAND, SURFACE, TEXT, STATUS, BORDER };

// ─── Spacing ─────────────────────────────────────────────────────────────────

/**
 * Teinte de marque à l'alpha donné, lue sur le jeton partagé : un littéral
 * `rgba(139, 92, 246, …)` recopierait la couleur de marque, qui n'a qu'une
 * source.
 */
export function brandAlpha(alpha: number): string {
  return withAlpha(BRAND.violet, alpha, `rgba(139, 92, 246, ${alpha})`);
}

const ROW_GAP = 40;

export const Spacing = {
  /** Padding from screen edges (TV overscan-safe). */
  screenPadding: 32,
  /** Gouttière des rangées et des cartes bannière (`--row-gutter-desktop`). */
  rowGutter: TV_BANNER_CARD.gutter,
  /** Espace SOUS chaque rangée (web `mb-10`) et sous la carte bannière
   *  (hero web `pb-10`) — les rangées ne portent pas de marge haute. */
  rowGap: ROW_GAP,
  /** Où se cale le haut d'une rangée qui prend le focus, sous le bord de la
   *  zone qui défile : exactement l'écart qui la sépare de la précédente, qui
   *  sort alors ENTIÈRE du cadre. Calée à 80, la rangée précédente laissait
   *  dépasser sa dernière ligne de légendes, coupée en haut de l'écran. */
  rowScrollTop: ROW_GAP,
  /** Gap between content sections/rows. */
  sectionGap: 28,
  /** Gap between cards in a carousel. */
  cardGap: 16,
  /** Gap between buttons. */
  buttonGap: 10,
  /** Space between synopsis and buttons. */
  synopsisToButtons: 16,
  /** Space between hero title and metadata. */
  titleToMeta: 6,
  /** Space between metadata and synopsis. */
  metaToSynopsis: 10,
  /** Internal padding of glassmorphism panels. */
  glassPadding: 16,
  /** Sidebar width when open. */
  sidebarWidth: 220,
} as const;

// ─── Typography ──────────────────────────────────────────────────────────────

/**
 * Familles Inter par graisse (Android résout chaque fichier TTF comme une
 * famille distincte — `fontWeight` seul ne suffit pas pour 500/600/800).
 * Même police que le web (`tailwind.config.ts` → Inter).
 */
export const Fonts = {
  regular: "Inter-Regular",
  medium: "Inter-Medium",
  semibold: "Inter-SemiBold",
  bold: "Inter-Bold",
  extrabold: "Inter-ExtraBold",
} as const;

export const Typography = {
  heroTitle: { fontSize: 34, fontWeight: "800" as const, fontFamily: Fonts.extrabold },
  sectionTitle: { fontSize: 20, fontWeight: "600" as const, fontFamily: Fonts.semibold },
  pageTitle: { fontSize: 22, fontWeight: "800" as const, fontFamily: Fonts.extrabold },
  detailTitle: { fontSize: 30, fontWeight: "800" as const, fontFamily: Fonts.extrabold },
  cardTitle: { fontSize: 16, fontWeight: "500" as const, fontFamily: Fonts.medium },
  meta: { fontSize: 16, fontWeight: "400" as const, fontFamily: Fonts.regular },
  synopsis: { fontSize: 16, fontWeight: "400" as const, fontFamily: Fonts.regular },
  buttonLarge: { fontSize: 16, fontWeight: "700" as const, fontFamily: Fonts.bold },
  buttonMedium: { fontSize: 16, fontWeight: "600" as const, fontFamily: Fonts.semibold },
  body: { fontSize: 16, fontWeight: "400" as const, fontFamily: Fonts.regular },
  caption: { fontSize: 14, fontWeight: "400" as const, fontFamily: Fonts.regular },
  /** Tagline above hero title — italic, dimmed. */
  tagline: { fontSize: 15, fontWeight: "400" as const, fontStyle: "italic" as const, fontFamily: Fonts.regular },
} as const;

// ─── Border Radius ───────────────────────────────────────────────────────────

/**
 * Les rayons du téléviseur, DÉRIVÉS de l'échelle partagée.
 *
 * Ils étaient figés en dur — `card: 8, button: 8, buttonLarge: 10, modal: 12` —
 * sur l'échelle du WEB (4/6/8/12/16), alors que le téléviseur en a une qui lui
 * est propre et bien plus ronde : `6 / 10 / 14 / 20 / 26`
 * (`packages/theme` → `TV_TOKENS.radius`, que la LG écrit tel quel dans
 * `tokens-tv.css`). Un bouton à huit contre quatorze, c'est la différence entre
 * un angle droit et un coin arrondi — exactement ce qu'on voyait entre l'Apple
 * TV et le téléviseur LG.
 *
 * Chaque entrée est reliée à la surface que la LG rend, pas choisie au jugé :
 *
 *   `small`       → xs   les petits aplats (badges, jauges)
 *   `card`        → md   `.ligne-episode-tv` vaut `--radius-md`
 *   `button`      → md   `.bouton-reglage-tv` vaut 14, `.saison-tv` vaut md
 *   `buttonLarge` → lg   les grands appels à l'action, d'un cran au-dessus
 *   `modal`       → lg   `.panneau-*` et la recherche valent `--radius-lg`
 *   `pill`        → pill une pilule est ronde ; à quatorze ce n'en était pas une
 *   `full`        → pill le même, sous son autre nom
 */
export const Radius = {
  card: TV_RADIUS.md,
  button: TV_RADIUS.md,
  buttonLarge: TV_RADIUS.lg,
  pill: TV_RADIUS.pill,
  modal: TV_RADIUS.lg,
  small: TV_RADIUS.xs,
  full: TV_RADIUS.pill,
} as const;

// ─── Hero Banner ─────────────────────────────────────────────────────────────

export const HeroConfig = {
  /** Auto-rotate interval in ms (aligné HeroBillboard web : 8 s). */
  rotateInterval: 8_000,
  // Hauteur, fondu et forme de carte : `TV_BANNER_CARD` (@tentacle-tv/theme),
  // recroisé contre les feuilles de la LG par tvOnly.banner.test.ts.
  // Le Ken Burns a été retiré : la référence webOS n'en a pas.
} as const;

// ─── Focus Animation (legacy — see ./focus.ts for full token set) ───────────

export const FocusConfig = {
  scaleUp: 1.05,
  scaleNormal: 1.0,
  borderWidth: 0,
  glowRadius: 20,
  springDamping: 18,
  springStiffness: 200,
  shadowColor: BRAND.violet,
  shadowOpacity: 0.5,
  shadowRadius: 12,
  elevation: 8,
} as const;

// ─── Card Dimensions ─────────────────────────────────────────────────────────

export const CardConfig = {
  portrait: {
    width: 180,           // bumped from 160 for better readability at 3m
    aspectRatio: 2 / 3,
  },
  landscape: {
    width: 320,           // bumped from 260 for Continue Watching emphasis
    aspectRatio: 16 / 9,
  },
  progressBarHeight: 3,
} as const;

// ─── Ambient Backdrop ────────────────────────────────────────────────────────

export const AmbientConfig = {
  /** Crossfade duration when focused item changes — court pour que le fond
   *  suive la sélection sans traîner. */
  crossfadeDuration: 350,
  /** Image opacity over the page background. */
  imageOpacity: 0.32,
  /** Subtle vertical scrim to keep content legible. */
  scrimOpacity: 0.55,
  /** Largeur de la source. L'image est à 0,32 d'opacité sous un scrim — la
   *  servir en 1280 revenait à décoder un détail que personne ne voit. */
  sourceWidth: 854,
} as const;
