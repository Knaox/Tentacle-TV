/** La place des périodes sur la bande qu'on glisse : elles se suivent, et l'extension seule dit laquelle vient après. PUR. */

export interface Places {
  value: string;
  index: number;
  /** La période connue à chaque place. */
  at: Readonly<Record<number, string>>;
}

/** Où se pose `value`, d'après ce qu'on savait ; ses voisines, dès qu'elles sont dites, prennent leur place à côté d'elle. */
export function placeOf(known: Places, value: string, prev: string | null, next: string | null): Places {
  const near = known.at[known.index + 1] === value ? 1 : known.at[known.index - 1] === value ? -1 : 0;
  // « Aujourd'hui », de loin : du bon côté, à un pas.
  const way = value === known.value ? 0 : near !== 0 ? near : value > known.value ? 1 : -1;
  const index = known.index + way;
  // Un saut : la voisine d'avant n'est pas la sienne.
  const kept = way === 0 || near !== 0 ? known.at : { [known.index]: known.value };
  const at = { ...kept, [index]: value, ...(prev ? { [index - 1]: prev } : {}), ...(next ? { [index + 1]: next } : {}) };
  if (way === 0 && Object.keys(at).every((place) => at[Number(place)] === known.at[Number(place)]) && value === known.value) return known;
  return { value, index, at };
}
