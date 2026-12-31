import { useCallback, useEffect, useRef, useState } from "react";
import { searchRemembers } from "@tentacle-tv/tv-core";
import { createQuerySource } from "../../redesign/screens/search/querySource";
import { pushRecentSearch, readRecentSearches } from "../../storage/recentSearches";

/** Le moteur répond en quelques millisecondes : on n'attend que la frappe. */
const DEBOUNCE_MS = 150;

/**
 * La saisie de la recherche : ce qui est tapé (clavier à l'écran, clavier
 * système et sa dictée, recherche récente choisie), tenue hors du rendu de
 * l'écran (`source`) ; sa version débattue, qui interroge le moteur ; et les
 * recherches récentes de l'appareil.
 * Mêmes règles que l'écran d'Android TV.
 */
export function useSearchInput() {
  const [source] = useState(createQuerySource);
  // La frappe n'est pas encore cherchée : change deux fois par salve, pas à chaque lettre.
  const [, setTyping] = useState(false);
  const [debounced, setDebounced] = useState("");
  const [recents, setRecents] = useState<string[]>(() => readRecentSearches());

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stop = source.subscribe(() => {
      clearTimeout(timer);
      setTyping(true);
      timer = setTimeout(() => {
        setTyping(false);
        setDebounced(source.get().trim());
      }, DEBOUNCE_MS);
    });
    return () => {
      stop();
      clearTimeout(timer);
    };
  }, [source]);
  const setQuery = source.set;

  const onKey = useCallback((char: string) => setQuery((q) => q + char), [setQuery]);
  const onSpace = useCallback(() => setQuery((q) => q + " "), [setQuery]);
  const onDelete = useCallback(() => setQuery((q) => q.slice(0, -1)), [setQuery]);
  const onClear = useCallback(() => setQuery(""), [setQuery]);

  // Mémorisée à la SÉLECTION d'un résultat, pas à la frappe (parité LG) : une
  // requête abandonnée en route n'a rien donné, la ressortir serait un mauvais conseil.
  // Stable d'une frappe à l'autre (la requête est lue au moment du choix) :
  // les gestionnaires des cartes qui l'appellent ne changent pas à chaque
  // lettre, et les cartes mémoïsées ne se redessinent pas.
  const latest = useRef(debounced);
  latest.current = debounced;
  const remember = useCallback(() => {
    const chosen = latest.current;
    if (searchRemembers("result", chosen)) setRecents(pushRecentSearch(chosen));
  }, []);

  return { source, setQuery, debounced, recents, remember, onKey, onSpace, onDelete, onClear };
}

export type SearchInput = ReturnType<typeof useSearchInput>;
