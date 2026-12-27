/**
 * Une bibliothèque ouverte d'ailleurs (l'accueil, la colonne d'une tablette, un lien). Son nom vient de l'adresse le temps que
 * la liste arrive. Dans la colonne, c'est une page qu'on quitte et retrouve : elle se rouvre où l'on était.
 */
import { useCoreQuery } from "@tentacle-tv/api-client";
import { useStoredUser } from "@/auth/useStoredUser";
import { rememberFor } from "@/components/library/libraryMemory";
import { LibraryView } from "@/components/library/LibraryView";
import { useKitSize } from "@/kit";

export function LibraryScreen({ libraryId, libraryName }: { libraryId: string; libraryName?: string }) {
  rememberFor(useStoredUser()?.Id ?? null);
  const { pad } = useKitSize();
  const libraries = useCoreQuery({ domain: "library", type: "libraries" });
  const known = libraries.data?.find((one) => one.Id === libraryId);
  return <LibraryView library={{ id: libraryId, name: known?.Name ?? libraryName ?? " ", kind: known?.CollectionType }} remember={pad} />;
}
