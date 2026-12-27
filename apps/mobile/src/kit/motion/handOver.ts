/**
 * LE PASSAGE DE MAIN d'un appui long : la pièce tenue reste enfoncée jusqu'à ce que la surface qu'elle ouvre (feuille, menu)
 * se mette en mouvement, et se relève à cet instant-là. Relevée plus tôt, elle reviendrait, puis la feuille partirait : deux
 * mouvements pour un geste. Le doigt levé avant la relève aussi : personne ne reste enfoncé.
 */
let waiting: (() => void) | null = null;

/** La pièce tenue se confie à la surface qui vient. */
export function handOver(release: () => void): void {
  waiting = release;
}

/** Une surface part : ce qui l'a ouverte se relève. */
export function surfaceMoves(): void {
  waiting?.();
  waiting = null;
}
