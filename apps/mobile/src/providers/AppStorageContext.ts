/**
 * Le stockage de l'app, pour ce qu'un écran y range lui-même (une vue choisie, un avis fermé) et ce qu'il relit du compte. Qui est
 * connecté, chez qui, avec quel jeton : jamais d'ici, `useAppSession` le dit tel que le moteur l'a écrit.
 */
import { createContext, useContext } from "react";
import type { StorageAdapter } from "@tentacle-tv/api-client";

export const AppStorageContext = createContext<StorageAdapter | null>(null);

export function useAppStorage(): StorageAdapter {
  const storage = useContext(AppStorageContext);
  if (!storage) throw new Error("useAppStorage : hors d'AppProviders");
  return storage;
}
