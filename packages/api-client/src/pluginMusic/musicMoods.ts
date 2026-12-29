/**
 * Les AMBIANCES de l'extension de musique (points `moods` et `mood` du contrat `music`, shared › musicMoods.ts) :
 * la liste, puis la playlist d'une ambiance. Sans les deux points : aucune requête, rien (`hasMoods`). Une réponse qui
 * n'a pas la forme vaut « rien » — jamais une erreur pour l'interface.
 */

import { hasMoods, readMusicMood, readMusicMoods, type ExternalMusicMood, type ExternalMusicMoodMix } from "@tentacle-tv/shared/music";
import { tentacleApiFetch } from "../hooks/usePreferences";
import { musicRowsPort } from "../music/rowsPort";
import { musicRouteUrl, type MusicProvider } from "./musicProvider";

/** La clé de cache des ambiances : par extension et par langue (les noms sont dans la langue du compte). */
export const musicMoodsKey = (pluginId: string, lang: string) => ["music", "moods", pluginId, lang] as const;
export const musicMoodKey = (pluginId: string, id: string, lang: string) => ["music", "mood", pluginId, id, lang] as const;

/** `lang` : la langue de l'INTERFACE (les noms la suivent ; l'en-tête du navigateur peut en dire une autre). */
export async function fetchMusicMoods(provider: MusicProvider, lang: string, signal?: AbortSignal): Promise<ExternalMusicMood[]> {
  if (!hasMoods(provider.music)) return [];
  const engine = musicRowsPort();
  if (engine) return (await engine.extension<ExternalMusicMood[]>({ call: "moods", lang })) ?? [];
  return readMusicMoods(await tentacleApiFetch<unknown>(musicRouteUrl(provider, provider.music.moods, { lang }), { signal }));
}

/** La playlist d'une ambiance ; `null` : l'extension n'en sert pas, ou la réponse n'a pas la forme. */
export async function fetchMusicMood(provider: MusicProvider, moodId: string, lang: string, signal?: AbortSignal): Promise<ExternalMusicMoodMix | null> {
  if (!hasMoods(provider.music)) return null;
  const engine = musicRowsPort();
  if (engine) return engine.extension<ExternalMusicMoodMix>({ call: "mood", id: moodId, lang });
  const raw = await tentacleApiFetch<unknown>(`${musicRouteUrl(provider, provider.music.mood)}/${encodeURIComponent(moodId)}?lang=${encodeURIComponent(lang)}`, { signal });
  const mix = raw as Partial<ExternalMusicMoodMix> | null;
  const mood = readMusicMood(mix?.mood);
  if (!mix || !mood || !Array.isArray(mix.tracks) || typeof mix.key !== "string" || typeof mix.title !== "string") return null;
  return { ...(mix as ExternalMusicMoodMix), mood, playlists: Array.isArray(mix.playlists) ? mix.playlists : [] };
}
