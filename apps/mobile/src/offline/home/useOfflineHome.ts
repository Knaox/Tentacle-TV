/** L'accueil hors ligne, tel que le moteur le compose : reprendre, à suivre, tout ce que l'appareil garde. */
import { useDeferredValue, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery, type CoreQuery } from "@tentacle-tv/api-client";
import type { OfflineHomeView } from "@tentacle-tv/core/generated/OfflineHomeView";

export interface OfflineHomeState {
  query: CoreQuery<OfflineHomeView>;
  search: string;
  setSearch: (text: string) => void;
  /** `null` : toutes les bibliothèques. */
  library: string | null;
  setLibrary: (id: string | null) => void;
}

export function useOfflineHome(): OfflineHomeState {
  const [search, setSearch] = useState("");
  const [library, setLibrary] = useState<string | null>(null);
  // La frappe ne bégaie pas : la grille suit un temps après.
  const asked = useDeferredValue(search);
  const { i18n } = useTranslation();
  const query = useCoreQuery({ domain: "offline", type: "offlineHome", search: asked, libraryId: library, lang: i18n.language });
  return { query, search, setSearch, library, setLibrary };
}
