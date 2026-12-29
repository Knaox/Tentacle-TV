import { useExtensionList } from "@/extensionViews/pages/useExtensionList";

/** L'extension qui sait dire et faire quelque chose d'un titre que la bibliothèque n'a pas ; `null` : aucune. */
export function useTitleSource(): string | null {
  return useExtensionList().list.titles;
}
