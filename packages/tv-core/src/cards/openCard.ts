import type { CardSize } from "./cardSize";

/**
 * La carte qui S'OUVRE (Apple TV, Android TV) : dans une rangée, la carte
 * focalisée passe de l'affiche (2:3) au 16:9 À LA MÊME HAUTEUR, posée au bord
 * gauche du contenu ; les cartes déjà passées s'effacent ; l'affiche reste à
 * gauche, ses détails (raison, année, durée, genre, résumé, état) s'écrivent à
 * sa droite, DANS la carte, et la bande-annonce s'y joue.
 *
 * Une seule taille de carte pour TOUTES les pages (Accueil, Pour vous, Ma
 * liste, Mes favoris, bibliothèques) : le réglage « Taille des cartes » (ses
 * trois préréglages, `cardSize.ts`) la change partout à la fois. Normale (le
 * défaut) = les cotes de « Mue TV » : 280 × 420, ouverte 747 × 420.
 *
 * La hauteur d'une rangée est FIXE : son en-tête, ses cartes, l'écart. Changer
 * de focus ne remet rien en page — seulement des transformations et des
 * opacités.
 *
 * Module pur : les vues reçoivent les mesures, la scène fait 1920 × 1080.
 */

/** La hauteur d'une carte (affiche comme carte ouverte), par préréglage. */
export const OPEN_CARD_HEIGHT: Readonly<Record<CardSize, number>> = { small: 360, normal: 420, large: 500 };

/** Les mesures d'une rangée, hors cartes. */
export const OPEN_ROW = {
  /** Le titre de la rangée (50) et son écart (22). */
  titleHeight: 72,
  /** L'écart avant la rangée suivante. */
  rowGap: 58,
  /** L'écart entre deux cartes : la place du cadre blanc. */
  cardGap: 24,
  /** L'arrondi, le même pour l'affiche et la carte ouverte. */
  radius: 20,
} as const;

/**
 * Le mouvement de la carte (« Mue TV », `js/focus.js`, `css/tv.css`). Elle ne
 * s'ouvre qu'une fois le focus POSÉ (`delayMs`) : une flèche tenue parcourt des
 * affiches, elle n'ouvre rien. L'ouverture et le glissement des suivantes vont
 * ensemble (`openMs`, là où aucun ressort ne les joue) ; le rabat paraît juste
 * après ; une carte passée s'efface ; la bande-annonce paraît en fondu.
 */
export const OPEN_CARD_MOTION = { delayMs: 260, openMs: 280, flapDelayMs: 80, flapMs: 200, pastMs: 180, trailerMs: 400 } as const;

/** Ce qu'une carte focalisée grossit sur Apple TV, depuis son centre — sa bande-annonce, posée derrière elle, avec. */
export const OPEN_CARD_LIFT = 1.03;

/** Une section passée, au-dessus de celle qui a le focus : elle s'efface, puis sort de l'écran. */
export const OPEN_PASSED = {
  fadeMs: 200,
  /** Ce qui en reste en haut de l'écran, l'ancrage moins l'écart des rangées (34), et un peu plus. */
  shift: 48,
} as const;

/**
 * Une carte passée (à gauche de la carte ouverte) : effacée comme au banc, mais
 * toujours focalisable — tvOS ne focalise plus une vue d'opacité 0,01 ou moins
 * (GAUCHE ne la trouverait pas) ; 0,02 ne se voit plus (mesuré au simulateur
 * le 19/10 : 0,06 laissait un fantôme sous le rail).
 */
export const OPEN_CARD_PAST_OPACITY = 0.02;

export interface OpenCardMetrics {
  size: CardSize;
  height: number;
  posterWidth: number;
  openWidth: number;
  posterRadius: number;
  openRadius: number;
  gap: number;
  /** Le pas d'une affiche dans la rangée (largeur + écart). */
  step: number;
  /** La hauteur FIXE d'une rangée, titre et écart compris. */
  rowHeight: number;
}

export function openCardMetricsOf(size: CardSize): OpenCardMetrics {
  const height = OPEN_CARD_HEIGHT[size];
  const posterWidth = Math.round((height * 2) / 3);
  const openWidth = Math.round((height * 16) / 9);
  return {
    size,
    height,
    posterWidth,
    openWidth,
    posterRadius: OPEN_ROW.radius,
    openRadius: OPEN_ROW.radius,
    gap: OPEN_ROW.cardGap,
    step: posterWidth + OPEN_ROW.cardGap,
    rowHeight: OPEN_ROW.titleHeight + height + OPEN_ROW.rowGap,
  };
}

/** Le décalage de la piste d'une rangée : la carte d'indice `index` se pose au bord gauche. */
export function openRowShift(index: number, m: OpenCardMetrics): number {
  return Math.max(0, index) * m.step;
}

/** Une carte de la rangée est-elle passée (à gauche de la carte ouverte) ? */
export function openCardIsPast(index: number, focusedIndex: number): boolean {
  return index < focusedIndex;
}

/** La place d'une carte dans sa piste : les affiches qui la précèdent, toutes fermées. */
export function openCardLeft(index: number, m: OpenCardMetrics): number {
  return index * m.step;
}

/**
 * La PAGE à cartes qui s'ouvrent (scène 1920 × 1080) : la rangée focalisée se
 * pose TOUJOURS à `anchorTop` (la page défile seule, en un mouvement) ; la
 * scène, en haut de la page, la page au début.
 */
export const OPEN_PAGE = {
  /** L'Accueil, « Pour vous » (`body(…, 92)`, `js/pages-regarder.js`). */
  anchorTop: 92,
  /** Une page qui commence par son nom — bibliothèque, Ma liste, Mes favoris (`pg`, `js/kit.js`). */
  listAnchorTop: 84,
  /** Une rangée qui commence plus haut que ça laisse la page tout en haut : le nom de la page reste (`scroll`, `js/focus.js`). */
  stayAbove: 420,
  /** La SCÈNE du titre mis en avant (« Mue TV ») : plein cadre, en haut de la page. */
  heroTop: 0,
  heroHeight: 930,
  /** L'écart avant la première rangée, celui des rangées entre elles : son titre se lit entier sous la scène. */
  heroGap: 58,
  /** La marge sûre de droite. */
  safeRight: 96,
  width: 1920,
  height: 1080,
} as const;

/** Où la page pose une rangée qui prend le focus (`FocusSection reveal`). */
export function openRowReveal(anchorTop: number): { mode: "anchor"; top: number } {
  return anchorTop === OPEN_PAGE.anchorTop ? PAGE_REVEAL : anchorTop === OPEN_PAGE.listAnchorTop ? LIST_REVEAL : { mode: "anchor", top: anchorTop };
}

/** Une rangée, d'après son haut dans la page (`top` ; inconnu : pas encore posée) : laisse-t-elle la page en haut ? */
export function openRowStays(top: number | null): boolean {
  return top !== null && top < OPEN_PAGE.stayAbove;
}

/** Où la page pose la PREMIÈRE rangée : nulle part, si elle tient sous le nom de la page. */
export function openFirstRowReveal(top: number | null, anchorTop: number): { mode: "anchor"; top: number } | { mode: "start" } {
  return openRowStays(top) ? PAGE_STAYS : openRowReveal(anchorTop);
}

/** Des objets figés : une rangée mémoïsée ne se redessine pas pour eux. */
const PAGE_STAYS = { mode: "start" } as const;
const PAGE_REVEAL = { mode: "anchor", top: OPEN_PAGE.anchorTop } as const;
const LIST_REVEAL = { mode: "anchor", top: OPEN_PAGE.listAnchorTop } as const;

export interface OpenStageRect {
  x: number;
  y: number;
  width: number;
  height: number;
  radius: number;
}

/**
 * Le rectangle du lecteur unique, posé DERRIÈRE la page : celui de la carte
 * ouverte — toujours au même endroit, sa rangée à l'ancrage, elle au bord
 * gauche. `lift` : ce que la carte focalisée a grossi, depuis son centre.
 */
export function openStageRect(m: OpenCardMetrics, inset: number, anchorTop: number, lift = 1): OpenStageRect {
  const width = m.openWidth * lift;
  const height = m.height * lift;
  return {
    x: inset - (width - m.openWidth) / 2,
    y: anchorTop + OPEN_ROW.titleHeight - (height - m.height) / 2,
    width,
    height,
    radius: m.openRadius * lift,
  };
}

/** La marge du bas de la page : de quoi poser sa DERNIÈRE rangée à l'ancrage, comme les autres. */
export function openPageBottomRoom(m: OpenCardMetrics, anchorTop: number = OPEN_PAGE.anchorTop): number {
  return Math.max(0, OPEN_PAGE.height - anchorTop - m.rowHeight);
}

/**
 * L'ENTRÉE d'une rangée qui s'ouvre, depuis une section voisine (HAUT / BAS) :
 * la carte posée au RETRAIT de la rangée — celle qu'elle montre ouverte au
 * bord gauche, la dernière focalisée —, jamais celle qui se trouve sous
 * l'élément quitté. `lefts` : le bord gauche de chaque
 * élément de la rangée, à l'écran ; `retrait` : celui de la rangée. -1 : vide.
 * Appliquée par les sections natives (`TentacleFocusNeighbors.m`,
 * `FocusNeighbors.kt`), à défaut d'entrée déclarée.
 */
export function openRowEntry(lefts: readonly number[], retrait: number): number {
  let best = -1;
  for (let i = 0; i < lefts.length; i++) {
    if (best < 0 || Math.abs(lefts[i] - retrait) < Math.abs(lefts[best] - retrait)) best = i;
  }
  return best;
}

/**
 * Ce qu'une rangée qui s'ouvre MONTE de ses cartes : sa tête (ce qui tient à
 * l'écran depuis le retrait, `head`), puis, quand le focus avance, jusqu'à
 * `aheadCards` au-delà de lui — par paquets de `chunk`, pour ne pas redessiner
 * la rangée à chaque pas. Une bibliothèque a une vingtaine de rangées de 24
 * cartes : toutes montées, BAS ×6 créait 3 200 vues et le fil JS tombait à
 * 14 i/s (banc de fluidité, 19/10).
 */
export const OPEN_ROW_MOUNT = { aheadCards: 4, chunk: 8 } as const;

/** Les cartes à monter, le focus sur `focusedIndex` (-1 : aucun) ; jamais moins que déjà monté. */
export function openRowMounted(mounted: number, head: number, focusedIndex: number, total: number): number {
  const need = Math.max(head, focusedIndex + 1 + OPEN_ROW_MOUNT.aheadCards);
  if (need <= mounted) return Math.min(mounted, total);
  // Sous la tête (l'arrivée), la tête ; au-delà, un paquet au moins.
  return Math.min(total, mounted < head ? need : Math.max(need, mounted + OPEN_ROW_MOUNT.chunk));
}

/** La tête d'une rangée qui s'ouvre : les affiches qui tiennent à l'écran depuis son retrait, et la suivante. */
export function openRowHead(m: OpenCardMetrics, inset: number): number {
  return Math.ceil((OPEN_PAGE.width - inset) / m.step) + 1;
}
