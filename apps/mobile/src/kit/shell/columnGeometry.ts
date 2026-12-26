/** La colonne de verre d'iPad (`css/pad.css`) : dépliée couché, repliée debout ou par choix. */
export const COLUMN = {
  wide: 236,
  thin: 78,
  /** Dépliée par-dessus la page, tablette debout. */
  open: 264,
  margin: 12,
  radius: 24,
  /** Du bord de la colonne au contenu d'une page qui passe dessous. */
  gutter: 32,
  /** La place du mini-lecteur, au-dessus du pied : dite ici, il la remplit. */
  mini: 60,
} as const;

export function columnWidth(thin: boolean, open: boolean): number {
  if (!thin) return COLUMN.wide;
  return open ? COLUMN.open : COLUMN.thin;
}

/** Ce que la colonne prend à gauche de la page ; dépliée PAR-DESSUS, elle ne prend rien de plus. */
export function columnSpan(thin: boolean): number {
  return COLUMN.margin + columnWidth(thin, false);
}
