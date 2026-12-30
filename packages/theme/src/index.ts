/**
 * Public API of `@tentacle-tv/theme`.
 *
 * - Types: `Theme`, `ThemeTokens`, plus per-category interfaces.
 * - Defaults: `DEFAULT_THEME`, `DEFAULT_THEME_TOKENS`.
 * - Runtime: `mergeThemeTokens` (fusion d'arbres de jetons — la couche TV).
 * - CSS bridge: `themeToCssVariables`, `themeToCssVarEntries`, `CSS_VAR_NAMES`,
 *   `cssVar`.
 * - Tailwind: preset re-exported via the `./tailwind` subpath.
 */

export type {
  BlurTokens,
  BorderColorTokens,
  BrandColorTokens,
  ColorTokens,
  ComponentSizeTokens,
  CssVarNameMap,
  CtaColorTokens,
  DeepPartial,
  LayoutTokens,
  MotionDurationTokens,
  MotionEasingTokens,
  MotionTokens,
  PartialTheme,
  PartialThemeTokens,
  RadiusTokens,
  ShadowTokens,
  SpacingTokens,
  StatusColorTokens,
  StatusToneTokens,
  SurfaceColorTokens,
  TextColorTokens,
  Theme,
  ThemeTokens,
  TypographyFontFamily,
  TypographyFontSize,
  TypographyTokens,
} from "./types";

export {
  DEFAULT_THEME,
  DEFAULT_THEME_ID,
  DEFAULT_THEME_NAME,
  DEFAULT_THEME_TOKENS,
} from "./defaults";

export {
  DEFAULT_BLUR_TOKENS,
  DEFAULT_COLOR_TOKENS,
  DEFAULT_COMPONENT_TOKENS,
  DEFAULT_LAYOUT_TOKENS,
  DEFAULT_MOTION_TOKENS,
  DEFAULT_RADIUS_TOKENS,
  DEFAULT_SHADOW_TOKENS,
  DEFAULT_SPACING_TOKENS,
  DEFAULT_TYPOGRAPHY_TOKENS,
} from "./tokens";

export { mergeThemeTokens } from "./merge";

export {
  CSS_VAR_NAMES,
  cssVar,
} from "./css/varNames";

export type { CssEmittedTokens } from "./css/varNames";

export { REDUCED_MOTION_OVERRIDES } from "./css/reducedMotion";

export {
  themeToCssVariables,
  themeToCssVarEntries,
  partialThemeToCssVarEntries,
  type ToCssVariablesOptions,
} from "./css/toCssVariables";

export { tentacleTailwindPreset } from "./tailwind/preset";

export type {
  ResolvedScheme,
  ShadowStyle,
  ThemeMode,
  ThemePalette,
} from "./schemes/types";

export {
  buildDarkPalette,
  buildLightPalette,
  buildPalette,
  resolveScheme,
  sanitizeThemeMode,
} from "./schemes";

export { darken, hexToRgb, mixHex, withAlpha, type Rgb } from "./utils/color";
export { contrastRatio, minContrastOnGradient, relativeLuminance } from "./utils/contrast";

// ─── Couche téléviseur ──────────────────────────────────────────────────────
//
// Source unique des valeurs du salon, partagée par la LG (en variables CSS) et
// par Apple TV / Android TV (en nombres). Voir `tokens/tv.ts`.

export {
  TV_THEME_TOKEN_OVERRIDES,
  TV_THEME_TOKEN_OVERRIDES_LIGHT,
} from "./tokens/tv";

export {
  TV_BANNER_CARD,
  TV_CARD_FOCUS,
  TV_DETAIL_BANNER,
  TV_DETAIL_POSTER,
  TV_FOCUS_RING,
  TV_HERO_AMBILIGHT,
  TV_HERO_SCRIM_DIAGONAL,
  TV_OSD,
  TV_OVERSCAN,
  TV_PLAYER_LAYERS,
  TV_PLAYER_LAYER_VAR_NAMES,
  TV_PLAYER_NEXT_CARD,
  TV_PLAYER_PANEL,
  TV_PLAYER_SKIP,
  TV_RAIL_SCRIM,
  tvOnlyCssVarEntries,
  tvRailScrimCss,
} from "./tokens/tvOnly";

export {
  parseMs,
  parsePx,
  parseScale,
  parseShadow,
  type NativeShadow,
} from "./native/units";

export {
  TV_AMBILIGHT,
  TV_COLORS,
  TV_LAYERS,
  TV_OVERSCAN_PT,
  TV_RADIUS,
  TV_RAIL_SCRIM_NATIVE,
  TV_SHADOW,
} from "./native/tvTokens";

// La scène de la refonte TV (échelle, gabarits, focus, accent).
export { TV_ACCENT, TV_LIGHT, TV_STAGE, TV_TYPE } from "./tokens/tvStage";
// Sa peau (refonte « Mue TV ») : cinq nombres, toutes les couleurs.
export {
  alpha,
  BRAND_SKIN,
  DANGER_INK,
  FOCUS_INK,
  FOCUS_INK_SOFT,
  FOCUS_WHITE,
  GRAPHITE_SKIN,
  NEUTRAL_SKIN,
  OVERLAY_VEIL,
  skinColors,
  type Skin,
  type SkinColors,
} from "./tvSkin/skin";
// Ses thèmes, ceux du bureau et du mobile, et ce qu'un film en fait.
export {
  DEFAULT_THEME_CHOICE,
  FILM_MODES,
  READY_THEMES,
  readThemeChoice,
  readyThemeOf,
  THEME_FILM_KEY,
  THEME_SKIN_KEY,
  themeCode,
  themeKey,
  wornSkin,
  type FilmMode,
  type ReadyTheme,
  type ThemeChoice,
  type ThemeId,
} from "./tvSkin/themes";
export { skinOfSamples } from "./tvSkin/artwork";
export { oklab, oklch, toOklch, type Oklch } from "./tvSkin/oklch";
// Son mouvement — Apple TV seulement (courbes, ressorts, durées).
export { TV_MOTION, type TvSpring } from "./tokens/tvMotion";
