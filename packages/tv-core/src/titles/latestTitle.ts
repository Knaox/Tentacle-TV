/**
 * Le titre d'une rangée « Derniers … » (« Mue TV » : « Derniers films »,
 * « Derniers courts métrages ») : le nom de la bibliothèque, mis dans la phrase.
 *
 * Une bibliothèque porte le nom qu'on a voulu (« Films », « Chez Mamie », « 4K ») :
 * seuls les genres de contenu connus s'accordent ; pour les autres, `null`, et la
 * rangée garde sa phrase neutre (« Derniers ajouts — Chez Mamie »).
 *
 * Module pur.
 */
export type LatestAgreement = "masculine" | "feminine";

const KNOWN: Readonly<Record<string, LatestAgreement>> = {
  films: "masculine", movies: "masculine", courts: "masculine", documentaires: "masculine", documentaries: "masculine", dessins: "masculine",
  animes: "masculine", anime: "masculine", cartoons: "masculine", concerts: "masculine", spectacles: "masculine", episodes: "masculine", mangas: "masculine",
  telefilms: "masculine", shorts: "masculine", shows: "masculine",
  series: "feminine", emissions: "feminine", videos: "feminine", sagas: "feminine",
};

const plain = (word: string): string => word.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

export function latestTitleOf(library: string): { agreement: LatestAgreement; name: string } | null {
  const name = library.trim();
  const first = name.split(/[\s'’-]+/)[0] ?? "";
  const agreement = KNOWN[plain(first)];
  if (!agreement) return null;
  // « TV Shows » n'est pas connu, « FILMS » non plus tel quel : un nom crié se remet en minuscules.
  const said = name === name.toUpperCase() ? name.toLowerCase() : name.charAt(0).toLowerCase() + name.slice(1);
  return { agreement, name: said };
}
