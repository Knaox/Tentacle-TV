/**
 * Le thème de l'écran qui ouvre une feuille ou un menu. Ils se dessinent à la racine, sous le thème de l'app ; un mode peut avoir le
 * sien (Octave en sombre dans une app claire), et ce qu'il ouvre le porte.
 */
import { useCallback, useContext, type ReactNode } from "react";
import { AppThemeContext, ThemePrefsContext } from "@/theme";

export function useOpenerTheme(): (node: ReactNode) => ReactNode {
  const theme = useContext(AppThemeContext);
  const prefs = useContext(ThemePrefsContext);
  return useCallback((node: ReactNode) => (
    <ThemePrefsContext.Provider value={prefs}><AppThemeContext.Provider value={theme}>{node}</AppThemeContext.Provider></ThemePrefsContext.Provider>
  ), [theme, prefs]);
}
