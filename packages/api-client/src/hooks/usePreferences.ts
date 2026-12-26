import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { reportAccountAccessBody } from "../accountAccess/accountAccessSignal";
import { clientFetchAnnounceHeaders } from "../pluginMusic/clientFetchAnnounce";
import { NoTentacleServerError, refuseWithoutTentacleServer, TentacleApiError } from "../net/tentacleApiError";
import { useFunctionHere } from "../core/functionHere";

export { NoTentacleServerError, TentacleApiError };

let _backendRoot = "";
let _tokenOverride: string | null = null;

export function setPreferencesBackendUrl(url: string) {
  _backendRoot = url.replace(/\/$/, "");
}

/** Set auth token for non-web platforms (React Native) where localStorage is unavailable. */
export function setPreferencesToken(token: string | null) {
  _tokenOverride = token;
}

function getAuthHeader(): Record<string, string> {
  const token = _tokenOverride
    ?? (typeof localStorage !== "undefined" ? localStorage.getItem("tentacle_token") : null);
  return token ? { Authorization: `Bearer ${token}` } : {};
}

/** Le serveur et l'authentification des appels backend : ce qu'un pont natif rejoue pour parler au même serveur. */
export interface TentacleApiSession {
  serverOrigin: string;
  headers: Record<string, string>;
}

export function tentacleApiSession(): TentacleApiSession {
  const root = _backendRoot || (typeof location !== "undefined" ? location.origin : "");
  return { serverOrigin: root ? new URL(root, typeof location !== "undefined" ? location.href : undefined).origin : "", headers: getAuthHeader() };
}

/**
 * Un appel authentifié vers le backend Tentacle (chemin absolu `/api/...`),
 * avec la même base et le même jeton que les préférences — réutilisé par les
 * segments de lecture et les réglages, qui vivent sous d'autres préfixes.
 */
export async function tentacleApiFetch<T>(apiPath: string, init?: RequestInit): Promise<T> {
  refuseWithoutTentacleServer(apiPath);
  const headers: Record<string, string> = {
    ...getAuthHeader(),
    ...clientFetchAnnounceHeaders(apiPath),
    ...(init?.headers as Record<string, string>),
  };
  // Un corps BRUT (morceau d'un fichier) dit son propre type ; tout autre corps est du JSON.
  if (init?.body && !headers["Content-Type"]) headers["Content-Type"] = "application/json";
  const hasToken = !!(_tokenOverride || (typeof localStorage !== "undefined" && localStorage.getItem("tentacle_token")));
  const res = await fetch(`${_backendRoot}${apiPath}`, { ...init, headers, credentials: hasToken ? undefined : "include" });
  if (!res.ok) {
    const msg = await res.text().catch(() => `${res.status}`);
    // Un compte bloqué (403 `account_access`) : la page de l'accès bascule tout de suite.
    reportAccountAccessBody(res.status, msg);
    throw new TentacleApiError(msg, res.status, res.headers);
  }
  return res.json();
}

async function prefFetch<T>(path: string, init?: RequestInit): Promise<T> {
  return tentacleApiFetch<T>(`/api/preferences${path}`, init);
}

// ---------- Types ----------

export interface LibraryPreference {
  id: string;
  jellyfinUserId: string;
  libraryId: string;
  audioLang: string | null;
  subtitleLang: string | null;
  subtitleMode: "none" | "always" | "forced" | "signs";
}

/**
 * Langues retenues pour UN contenu — un film, un épisode.
 *
 * Sa propre table côté serveur, et sa propre clé de cache : elle bat la
 * préférence de saison, de série et de bibliothèque au moment de résoudre les
 * pistes, mais elle ne doit surtout pas se mêler à la liste des préférences de
 * bibliothèque, que la page Préférences et le cache hors ligne lisent en entier.
 */
export interface ItemTrackPreference {
  id: string;
  jellyfinUserId: string;
  itemId: string;
  audioLang: string | null;
  subtitleLang: string | null;
  subtitleMode: "none" | "always" | "forced" | "signs";
}

export interface TrackResolution {
  audioIndex: number | null;
  subtitleIndex: number | null;
}

// ---------- Hooks ----------

export function useLibraryPreferences(options?: { enabled?: boolean }) {
  // TRANSITION — session directe : pas de serveur Tentacle à qui le demander (`functionHere`).
  const here = useFunctionHere("account.serverPreferences");
  const hasToken = !!_tokenOverride
    || (typeof localStorage !== "undefined" && !!(localStorage.getItem("tentacle_token") || localStorage.getItem("tentacle_user")));

  return useQuery({
    queryKey: ["library-preferences"],
    queryFn: () => prefFetch<LibraryPreference[]>("/"),
    enabled: here && hasToken && (options?.enabled ?? true),
    staleTime: 5 * 60_000,
  });
}

export function useLibraryPreference(libraryId: string | undefined) {
  // TRANSITION — session directe : pas de serveur Tentacle à qui le demander (`functionHere`).
  const here = useFunctionHere("account.serverPreferences");
  return useQuery({
    queryKey: ["library-preferences", libraryId],
    queryFn: () => prefFetch<LibraryPreference | null>(`/${libraryId}`),
    enabled: here && !!libraryId,
    staleTime: 5 * 60_000,
    // Voir `useItemTrackPreference` : l'absence répond 200 + `null` désormais.
    retry: false,
  });
}

export function useSetLibraryPreference() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (data: {
      libraryId: string;
      audioLang?: string | null;
      subtitleLang?: string | null;
      subtitleMode?: "none" | "always" | "forced" | "signs";
    }) => prefFetch<LibraryPreference>("/", {
      method: "PUT",
      body: JSON.stringify(data),
    }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["library-preferences"] });
    },
  });
}

export function useDeleteLibraryPreference() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (libraryId: string) =>
      prefFetch(`/${libraryId}`, { method: "DELETE" }),
    onSuccess: (_data, libraryId) => {
      // Écraser le cache de la query unitaire : son refetch post-suppression
      // renvoie 404 et TanStack v5 CONSERVE l'ancien data sur une erreur —
      // sans ça, `checked = !!data` (case « Appliquer à cette série ») reste
      // vrai à jamais et la case ne peut plus être décochée.
      qc.setQueryData(["library-preferences", libraryId], null);
      qc.invalidateQueries({ queryKey: ["library-preferences"], exact: true });
    },
  });
}

export function useResolveMediaTracks() {
  return useMutation({
    mutationFn: async (data: {
      libraryId: string;
      libraryIds?: string[];
      /** Contenu en cours : sa préférence propre bat toutes les autres. */
      itemId?: string;
      audioTracks: Array<{ index: number; language?: string; isDefault?: boolean; title?: string; isOriginal?: boolean }>;
      subtitleTracks: Array<{ index: number; language?: string; isForced?: boolean; title?: string }>;
      /** Langue originale du titre (Jellyfin 12+) : ce que vise la préférence « VO ». */
      originalLanguage?: string | null;
    }) => prefFetch<TrackResolution>("/resolve", {
      method: "POST",
      body: JSON.stringify(data),
    }),
  });
}

// ---------- Langues retenues par contenu ----------

export function useItemTrackPreference(itemId: string | undefined) {
  // TRANSITION — session directe : pas de serveur Tentacle à qui le demander (`functionHere`).
  const here = useFunctionHere("account.serverPreferences");
  return useQuery({
    queryKey: ["item-track-preference", itemId],
    queryFn: () => prefFetch<ItemTrackPreference | null>(`/item/${itemId}`),
    enabled: here && !!itemId,
    staleTime: 5 * 60_000,
    // Aucune préférence pour ce contenu est un état NORMAL : le serveur rend
    // désormais 200 + `null` (un 404 noircissait la console du navigateur, et
    // ce journal-là vient du moteur — aucun code ne peut le faire taire). Le
    // `retry: false` reste pour les serveurs d'avant, qui répondent 404.
    retry: false,
  });
}

export function useSetItemTrackPreference() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (data: {
      itemId: string;
      audioLang?: string | null;
      subtitleLang?: string | null;
      subtitleMode?: "none" | "always" | "forced" | "signs";
    }) => prefFetch<ItemTrackPreference>("/item", {
      method: "PUT",
      body: JSON.stringify(data),
    }),
    // Le cache de CE contenu est écrit directement, sans invalidation : la
    // sauvegarde est silencieuse et se produit en pleine lecture — un refetch
    // n'apprendrait rien de plus que ce qu'on vient d'écrire.
    onSuccess: (pref) => {
      qc.setQueryData(["item-track-preference", pref.itemId], pref);
    },
  });
}

export function useDeleteItemTrackPreference() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (itemId: string) => prefFetch(`/item/${itemId}`, { method: "DELETE" }),
    // Même parade que pour les préférences de bibliothèque : TanStack v5
    // CONSERVE l'ancien `data` quand le refetch échoue, et ici il échoue par
    // construction (404 après suppression).
    onSuccess: (_data, itemId) => {
      qc.setQueryData(["item-track-preference", itemId], null);
    },
  });
}

// ---------- Interface language (synced across devices) ----------

/** Fetch the user's stored interface language from backend */
export function useInterfaceLanguage() {
  // TRANSITION — session directe : pas de serveur Tentacle à qui le demander (`functionHere`).
  const here = useFunctionHere("account.serverPreferences");
  const hasToken = !!_tokenOverride
    || (typeof localStorage !== "undefined" && !!(localStorage.getItem("tentacle_token") || localStorage.getItem("tentacle_user")));
  return useQuery({
    queryKey: ["interface-language"],
    queryFn: () => prefFetch<{ language: string | null }>("/language"),
    enabled: here && hasToken,
    staleTime: 60_000,
  });
}

/** Save the user's interface language to backend */
export function useSetInterfaceLanguage() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (language: string) =>
      prefFetch<{ language: string }>("/language", {
        method: "PUT",
        body: JSON.stringify({ language }),
      }),
    onSuccess: (data) => {
      qc.setQueryData(["interface-language"], data);
    },
  });
}

/** Direct fetch for interface language (for non-hook contexts like TV App.tsx) */
export async function fetchInterfaceLanguage(token: string): Promise<string | null> {
  try {
    const headers: Record<string, string> = {};
    if (token !== "__cookie__") {
      headers.Authorization = `Bearer ${token}`;
    }
    const res = await fetch(`${_backendRoot}/api/preferences/language`, {
      headers,
      credentials: token === "__cookie__" ? "include" : undefined,
    });
    if (!res.ok) return null;
    const data = await res.json();
    return data.language ?? null;
  } catch {
    return null;
  }
}
