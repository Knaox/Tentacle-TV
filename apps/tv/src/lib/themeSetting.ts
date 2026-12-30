import { useSyncExternalStore } from "react";
import {
  DEFAULT_THEME_CHOICE,
  readThemeChoice,
  skinColors,
  THEME_FILM_KEY,
  THEME_SKIN_KEY,
  themeCode,
  themeKey,
  type FilmMode,
  type Skin,
  type ThemeChoice,
} from "@tentacle-tv/theme";
import { onSessionChanged } from "../auth/sessionEvents";
import { tvStorage } from "../storage/RNStorageAdapter";

/**
 * Le thème et « Quand un film est à l'écran » : le choix d'un PROFIL, gardé sur
 * ce téléviseur — les mêmes clés et les mêmes valeurs que le bureau et le
 * mobile (`tentacle_theme_skin:<id>`, `tentacle_theme_film:<id>`), rien au
 * serveur. Sans profil ouvert (« Qui regarde ? », jumelage) : « Encre », et
 * rien ne s'écrit.
 *
 * Les vues ne lisent pas le stockage : `App.tsx` pose `ThemeChoiceProvider` sur
 * ce magasin, l'onglet Apparence l'écrit, tout l'écran change aussitôt.
 */
function activeProfile(): string | null {
  try {
    const id = (JSON.parse(tvStorage.getItem("tentacle_user") ?? "null") as { Id?: unknown } | null)?.Id;
    return typeof id === "string" && id ? id : null;
  } catch {
    return null;
  }
}

function read(): ThemeChoice {
  const profile = activeProfile();
  if (!profile) return DEFAULT_THEME_CHOICE;
  return readThemeChoice(tvStorage.getItem(themeKey(THEME_SKIN_KEY, profile)), tvStorage.getItem(themeKey(THEME_FILM_KEY, profile)));
}

const listeners = new Set<() => void>();
let snapshot = read();

function show(next: ThemeChoice): void {
  if (themeCode(next.theme) === themeCode(snapshot.theme) && next.filmMode === snapshot.filmMode) return;
  snapshot = next;
  listeners.forEach((listener) => listener());
}

function write(base: string, value: string, next: ThemeChoice): void {
  const profile = activeProfile();
  if (profile) tvStorage.setItem(themeKey(base, profile), value);
  show(next);
}

export const themeStore = {
  subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
    };
  },
  readSnapshot: (): ThemeChoice => snapshot,
  setTheme: (theme: Skin): void => write(THEME_SKIN_KEY, themeCode(theme), { ...snapshot, theme }),
  setFilmMode: (filmMode: FilmMode): void => write(THEME_FILM_KEY, filmMode, { ...snapshot, filmMode }),
  /** Le profil a changé, ou le stockage vient d'être relu (`lib/stores.ts`). */
  sync: (): void => show(read()),
};

/** Un profil a quitté la famille : ce téléviseur oublie son thème. */
export function forgetThemeOf(profileId: string): void {
  for (const base of [THEME_SKIN_KEY, THEME_FILM_KEY]) tvStorage.removeItem(themeKey(base, profileId));
}

// Profil ouvert ou quitté, jumelage, déjumelage : son thème aussitôt.
onSessionChanged(themeStore.sync);

export function useThemeChoiceSetting(): ThemeChoice {
  return useSyncExternalStore(themeStore.subscribe, themeStore.readSnapshot, themeStore.readSnapshot);
}

/** Le fond de l'app, pour ce qui se dessine au-dessus de tout fournisseur (l'ouverture du démarrage). */
export function useThemeGround(): string {
  const { theme } = useThemeChoiceSetting();
  return skinColors(theme, theme).bg;
}
