/**
 * La ligne d'infos de la carte OUVERTE, sous son titre (`openCard.ts`) : la
 * légende de la carte dès l'ouverture (« 1958 », « S2 · É3 — Le Prince »), que
 * les détails complètent quand le focus a tenu (« 1958 · 2 h 08 · Thriller »).
 * La légende n'est jamais remplacée : rien ne saute.
 *
 * Les détails d'un épisode commencent par le même repère que sa légende, écrit
 * avec un point au lieu d'un tiret (« S2 · É3 · Le Prince ») : il ne se dit
 * qu'une fois. Module pur.
 */

/** Ce qui sépare deux informations. */
const DOT = " · ";
/** Ce qui sépare, dans une légende, le repère du reste (« S2 · É3 — Le Prince »). */
const DASH = " — ";

/** Le même texte, quel que soit son séparateur. */
const plain = (text: string): string => text.split(DASH).join(DOT);

/** Un seul genre (« Drame, Romance » → « Drame ») ; un repère d'épisode garde son nom entier, virgules comprises. */
const brief = (fact: string): string => (fact.includes(DOT) ? fact : fact.split(", ")[0]);

/**
 * `started` : une lecture est en cours. Sa légende dit ce qu'il en reste après
 * le tiret, et la carte ouverte le dit à son pied : la ligne ne garde que le
 * repère — auquel les détails rendent le nom de l'épisode.
 */
export function openCardLine(caption: string | undefined, started: boolean, facts: readonly string[]): string {
  const said = (started ? caption?.split(DASH)[0] : caption) ?? "";
  const [first, ...others] = facts;
  if (!first) return said;
  const known = plain(said);
  const told = plain(first);
  const rest = others.map(brief);
  const line = (start: string, facts: string[]) => [start, ...facts.filter((fact) => fact !== start)].filter(Boolean).join(DOT);
  // La légende dit déjà le premier détail, et peut-être plus.
  if (known === told || known.startsWith(told + DOT)) return line(said, rest);
  // Le premier détail prolonge la légende : le nom de l'épisode, à la suite de son repère.
  if (said && told.startsWith(known + DOT)) return line(said + DASH + told.slice(known.length + DOT.length), rest);
  return line(said, [brief(first), ...rest]);
}
