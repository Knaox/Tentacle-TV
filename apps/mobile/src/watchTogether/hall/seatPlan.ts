/** LE PLAN DE LA SALLE, pur : combien de fauteuils par rangée, et leur largeur. Personne ne déborde, un nom reste lisible. */
export const SEAT_GAP = 6;
/** La moindre largeur où « Knaoxtest » se lit encore. */
const LEAST = 62;

export function seatPlan(seats: number, room: number, most: number): { perRow: number; width: number } {
  const widthOf = (perRow: number) => Math.min(most, Math.floor((room - SEAT_GAP * (perRow - 1)) / perRow));
  const fits = Math.max(1, Math.floor((room + SEAT_GAP) / (LEAST + SEAT_GAP)));
  if (seats <= fits) return { perRow: seats, width: widthOf(seats) };
  // Plusieurs rangées, presque égales : sept personnes font quatre et trois, jamais cinq et deux.
  const rows = Math.ceil(seats / fits);
  const perRow = Math.ceil(seats / rows);
  return { perRow, width: widthOf(perRow) };
}
