/** Une bibliothèque ouverte d'ailleurs (l'accueil, la colonne d'une tablette, un lien). Son nom vient de l'adresse le temps que la liste arrive. */
import { useCoreQuery } from "@tentacle-tv/api-client";
import { LibraryView } from "@/components/library/LibraryView";

export function LibraryScreen({ libraryId, libraryName }: { libraryId: string; libraryName?: string }) {
  const libraries = useCoreQuery({ domain: "library", type: "libraries" });
  const known = libraries.data?.find((one) => one.Id === libraryId);
  return <LibraryView library={{ id: libraryId, name: known?.Name ?? libraryName ?? " ", kind: known?.CollectionType }} />;
}
