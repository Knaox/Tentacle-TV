/** Ce que les extensions trouvent hors de la bibliothèque : pour une saisie, ou pour une personne. */
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { askOrRefuse, useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtLibraryTwin } from "@tentacle-tv/core/generated/ExtLibraryTwin";
import type { ExtSearchKind } from "@tentacle-tv/core/generated/ExtSearchKind";
import type { ExtSearchPass } from "@tentacle-tv/core/generated/ExtSearchPass";
import type { ExtSearchPerson } from "@tentacle-tv/core/generated/ExtSearchPerson";
import type { ExtSearchResult } from "@tentacle-tv/core/generated/ExtSearchResult";

export interface Beyond {
  results: readonly ExtSearchResult[];
  /** Une extension cherche encore, et rien n'est venu : l'écran le dit. */
  pending: boolean;
}

/** Les titres demandés à chaque extension : une saisie, une personne. */
const SEARCH_LIMIT = 18;
const PERSON_LIMIT = 40;
const NOTHING: Beyond = { results: [], pending: false };

interface Asked {
  query: string;
  /** Seulement ce type : une bibliothèque de séries. */
  kind?: ExtSearchKind;
  /** Ce que l'écran montre déjà : jamais proposé une seconde fois. */
  library: readonly ExtLibraryTwin[];
  /** La bibliothèque a répondu. Avant, ses titres paraîtraient deux fois. */
  ready: boolean;
}

export function useBeyond({ query, kind, library, ready }: Asked): Beyond {
  const here = useCoreFeature("extensions.search");
  const { t, i18n } = useTranslation("search");
  const [pass, setPass] = useState<{ of: string; pass: ExtSearchPass } | null>(null);
  const wanted = query.trim();
  const latest = useRef(library);
  useEffect(() => { latest.current = library; }, [library]);
  const of = here && ready && wanted ? `${kind ?? ""}:${wanted}` : null;
  const lang = i18n.language.slice(0, 2);
  const fallbackLabel = t("externalFallback");
  useEffect(() => {
    if (of === null) return undefined;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    // Le moteur dit quand repasser, et jusqu'à quand.
    const ask = async (updates: number) => {
      const found = await askOrRefuse({
        domain: "extensions", type: "externalSearch", query: wanted, lang, limit: SEARCH_LIMIT, fallbackLabel, updates,
        library: [...latest.current], ...(kind ? { kind } : {}),
      }).catch(() => null);
      if (stopped || !found) return;
      setPass({ of, pass: found });
      if (found.retryMs !== null) timer = setTimeout(() => void ask(updates + 1), found.retryMs);
    };
    void ask(0);
    return () => { stopped = true; clearTimeout(timer); };
  }, [of, wanted, kind, lang, fallbackLabel]);
  if (of === null) return NOTHING;
  if (pass?.of !== of) return { results: [], pending: false };
  return { results: pass.pass.results, pending: pass.pass.available && pass.pass.settling };
}

/** La filmographie d'une personne, hors de la bibliothèque : une seule réponse, définitive. */
export function useBeyondPerson(person: ExtSearchPerson | null, library: readonly ExtLibraryTwin[]): Beyond {
  const here = useCoreFeature("extensions.search");
  const { t, i18n } = useTranslation("search");
  const found = useCoreQuery(here && person ? {
    domain: "extensions", type: "externalFilmography", person, lang: i18n.language.slice(0, 2), limit: PERSON_LIMIT,
    fallbackLabel: t("externalFallback"), library: [...library],
  } : null);
  return found.data ? { results: found.data.results, pending: false } : NOTHING;
}
