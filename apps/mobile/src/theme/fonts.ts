/**
 * Chargement de la police Inter via `expo-font` + `@expo-google-fonts/inter`.
 *
 * Inter est la police signature du nouveau langage cinématographique (alignée
 * avec apps/web qui l'importe depuis Google Fonts). Mobile la charge en local
 * via le package `@expo-google-fonts/inter` qui expose les .ttf bundlés.
 *
 * Le `useAppFonts` hook est consommé par `app/_layout.tsx` qui gate le splash
 * tant que `fontsLoaded === false && !fontError`.
 */

import {
  useFonts,
  Inter_300Light,
  Inter_400Regular,
  Inter_500Medium,
  Inter_600SemiBold,
  Inter_700Bold,
  Inter_800ExtraBold,
} from "@expo-google-fonts/inter";

/**
 * Les polices du kit (« Mue ») n'ont rien à charger : Figtree, les Bricolage condensées et les icônes sont DANS l'app
 * (`UIAppFonts` et projet Xcode sur iOS, `assets/fonts/` de l'APK par `build.gradle`), donc là au premier dessin.
 * Chargées d'ici, elles arrivaient après lui et les titres du premier écran restaient en police système. Une police de
 * plus s'ajoute aux deux projets natifs ; `fonts.test.ts` le vérifie.
 */

/** Map de toutes les fontFamilies Inter requises par les `TYPE_PRESETS`. */
export const INTER_FONTS = {
  Inter_300Light,
  Inter_400Regular,
  Inter_500Medium,
  Inter_600SemiBold,
  Inter_700Bold,
  Inter_800ExtraBold,
} as const;

/**
 * Hook qui charge Inter au boot de l'app (les écrans d'avant ; celles du kit sont embarquées).
 * Retourne `[fontsLoaded, fontError]`. À utiliser dans `_layout.tsx` :
 *
 * ```tsx
 * const [fontsLoaded, fontError] = useAppFonts();
 * if (!fontsLoaded && !fontError) return null; // splash reste affiché
 * ```
 */
export function useAppFonts(): readonly [boolean, Error | null] {
  return useFonts(INTER_FONTS);
}
