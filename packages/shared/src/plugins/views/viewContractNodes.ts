/**
 * Le contrat des vues (v1), suite : les éléments des collections, les NŒUDS
 * (liste fermée de `kind`) et le document. Voir `viewContract.ts`.
 */

import type {
  ViewAction, ViewBadge, ViewField, ViewIcon, ViewImage, ViewLogo, ViewMore, ViewOpen, ViewProgress, ViewTitleKey,
  ViewTone, VIEW_CONTRACT,
} from "./viewContract";

export interface ViewEmpty {
  icon: ViewIcon | null;
  title: string;
  text: string | null;
  action: ViewAction | null;
}

/** Le mode sélection d'une collection : ses gestes groupés reçoivent `ids` (les éléments choisis) dans leur corps. */
export interface ViewSelect {
  actions: ViewAction[];
}

/**
 * Additif (24/12) : un PARCOURS en ruban d'étapes — où en est l'élément, et la phrase de la suite (« Arrive vers
 * 21 h 40 »). Deux à six étapes.
 */
export interface ViewJourney {
  steps: Array<{ label: string; state: ViewStepState }>;
  hint: string | null;
}

export interface ViewListItem {
  id: string;
  title: string;
  subtitle: string | null;
  /** Une phrase sous la ligne (où en est la demande, ce qui l'attend), en paragraphes. */
  text: string | null;
  image: ViewImage | null;
  icon: ViewIcon | null;
  badges: ViewBadge[];
  meta: string[];
  logos: ViewLogo[];
  progress: ViewProgress | null;
  /** Le titre TMDB que montre la ligne : l'app y pose SES marques (note, Ma liste, j'aime). */
  subject: ViewTitleKey | null;
  open: ViewAction | null;
  /** L'action principale, en tête ; les autres (`actions`) dans le menu « ⋯ ». */
  primary: ViewAction | null;
  actions: ViewAction[];
  controls: ViewField[];
  /** Le détail DÉPLIABLE de la ligne (saisons d'une demande…). */
  detail: ViewNode[];
  /** Additif (24/12) : la part de SES COULEURS que l'image a déjà (0 grise, 1 entière) ; absent, l'app en juge. */
  reveal?: number;
  /** Additif (24/12) : son parcours, en ruban d'étapes. */
  journey?: ViewJourney;
}

export type ViewGridLayout = "poster" | "landscape" | "square" | "round";
/** La forme de la vignette des lignes d'une liste : carrée (une pochette), affiche 2:3, ronde (une personne). */
/** `wide` : une vignette 16:9 (l'image d'un épisode) — additif du 05/12/2026, lu `square` par un client d'avant. */
export type ViewThumb = "square" | "poster" | "round" | "wide";
/** Additif (24/12) : l'habit d'une liste — `wall`, un MUR de ses images (une affiche par élément) ; absent, l'app en juge. */
export type ViewListLook = "rows" | "wall";
/** Additif (24/12) : l'habit de filtres titrés — `chips`, une PUCE par section, qui s'ouvre sur ses champs. */
export type ViewFiltersLook = "panel" | "chips";
/** L'habit d'un bloc de gestes : des boutons, ou des TUILES pleine largeur (les entrées d'un hub). */
export type ViewActionsStyle = "buttons" | "tiles";

/**
 * Le style d'une barre d'onglets : `tabs` (soulignés), `segmented` (un contrôle segmenté),
 * `pills` (des PASTILLES séparées — les états d'une liste, chacun avec son compte).
 */
export type ViewTabsStyle = "tabs" | "segmented" | "pills";

/** La place d'un outil dans sa rangée : au début (défaut) ou poussé au BOUT (à droite). */
export type ViewAlign = "start" | "end";

/** La largeur d'une vue : en feuille, 448 / 768 / 1 024 ; en page, une colonne centrée (étroite, moyenne) ou toute la largeur. */
export type ViewWidth = "narrow" | "medium" | "wide";

/** Le bandeau d'état d'une affiche : un mot, son ton, et l'avancement s'il y en a un. */
export interface ViewBand {
  label: string;
  tone: ViewTone;
  value: number | null;
  /** L'icône devant le libellé (« ⏱ Demandé »), sinon rien. */
  icon: ViewIcon | null;
}

/**
 * Une case de grille. Avec `subject`, l'app joue l'aperçu de la bande-annonce de
 * CE titre (sa machine, au survol ou au focus) et y pose ses marques.
 */
export interface ViewGridItem {
  id: string;
  title: string;
  subtitle: string | null;
  image: ViewImage | null;
  /** L'image de FOND du titre (16:9) : la mini-carte de son aperçu s'y pose ; sinon l'affiche. */
  backdrop?: ViewImage | null;
  badges: ViewBadge[];
  band: ViewBand | null;
  /** Des lignes sous la légende (« Au cinéma », « Il manque 2 saisons »). */
  lines: string[];
  logos: ViewLogo[];
  progress: ViewProgress | null;
  /** Une note sur 10, ou rien. */
  rating: number | null;
  subject: ViewTitleKey | null;
  open: ViewAction | null;
  primary: ViewAction | null;
  actions: ViewAction[];
  /** Additif (24/12) : la part de SES COULEURS que l'image a déjà (0 grise, 1 entière) ; absent, l'app en juge. */
  reveal?: number;
}

export interface ViewCalendarEvent {
  id: string;
  /** « AAAA-MM-JJ », le jour LOCAL (l'extension le calcule d'après `tz`). */
  date: string;
  /** « HH:MM » local, ou rien. */
  time: string | null;
  title: string;
  subtitle: string | null;
  image: ViewImage | null;
  tone: ViewTone;
  badges: ViewBadge[];
  logos: ViewLogo[];
  subject: ViewTitleKey | null;
  open: ViewAction | null;
  /** Additif (24/12) : l'image de FOND (16:9), là où une colonne la montre ; sinon l'affiche. */
  backdrop?: ViewImage;
}

export type ViewCalendarMode = "month" | "week" | "agenda";

export interface ViewTab {
  value: string;
  label: string;
  badge: ViewBadge | null;
  /** L'icône posée devant le libellé (liste fermée des icônes), sinon rien. */
  icon: ViewIcon | null;
}

export type ViewStepState = "done" | "current" | "todo" | "error";

export interface ViewStep {
  title: string;
  state: ViewStepState;
  text: string | null;
  children: ViewNode[];
}

export interface ViewStat {
  label: string;
  value: string;
  hint: string | null;
  tone: ViewTone;
}

export interface ViewFact {
  label: string;
  value: string;
  tone: ViewTone;
}

export interface ViewSlide {
  id: string;
  /** Le surtitre au-dessus du titre (« Tendance cette semaine », 60), sinon rien. */
  eyebrow: string | null;
  title: string;
  subtitle: string | null;
  text: string | null;
  backdrop: ViewImage | null;
  poster: ViewImage | null;
  badges: ViewBadge[];
  subject: ViewTitleKey | null;
  open: ViewAction | null;
  actions: ViewAction[];
  /** Additif (24/12) : le LOGO du titre (fond transparent), montré à la place du titre écrit. */
  logo?: ViewImage;
}

export interface ViewFilterSection {
  title: string | null;
  /** Le résumé replié (« 3 genres »). */
  summary: string | null;
  collapsed: boolean;
  fields: ViewField[];
}

export interface ViewColumn {
  key: string;
  label: string;
  align: "start" | "end";
}

/** Une cellule : un texte, une pastille, ou un champ qui enregistre aussitôt. */
export interface ViewCell {
  text: string | null;
  badge: ViewBadge | null;
  control: ViewField | null;
}

export interface ViewRow {
  id: string;
  cells: ViewCell[];
  open: ViewAction | null;
  actions: ViewAction[];
}

/** L'habit d'une section (additif, 29/11). */
export type ViewSectionLook = "settings" | "card";

export type ViewTextStyle = "body" | "caption" | "title" | "heading";

/** Les nœuds d'une vue — liste FERMÉE (`kind`). */
export type ViewNode =
  | { kind: "text"; text: string; style: ViewTextStyle; tone: ViewTone; clamp: number | null }
  /** `icon` : l'icône devant le titre de la section, sinon rien. */
  /** `look` : `settings`, les LIGNES GROUPÉES des Réglages (ses listes en un panneau à séparateurs, tuile d'icône, état à droite, chevron ; la phrase sous le groupe), `card` une carte bordée (titre, phrase, enfants), sinon le rendu d'avant. */
  | { kind: "section"; title: string | null; subtitle: string | null; collapsed: boolean | null; actions: ViewAction[]; children: ViewNode[]; icon: ViewIcon | null; look?: ViewSectionLook | null }
  /** `aside` : la DERNIÈRE colonne est une colonne de côté (plus étroite, ses sections en panneaux — la fiche d'un titre). */
  | { kind: "columns"; children: ViewNode[]; aside?: boolean }
  /** `icon` : la tuile d'un en-tête d'ADMINISTRATION (sans image ni fond), qui se dessine alors en carte. */
  | { kind: "header"; eyebrow?: string | null; title: string; subtitle: string | null; image: ViewImage | null; backdrop: ViewImage | null; meta: string[]; text: string | null; badges: ViewBadge[]; logos: ViewLogo[]; subject: ViewTitleKey | null; open: ViewAction | null; actions: ViewAction[]; icon?: ViewIcon | null; logo?: ViewImage; journey?: ViewJourney }
  /** `sticky` : la barre reste accrochée en haut de la page au défilement (faux par défaut). */
  | { kind: "tabs"; param: string; style: ViewTabsStyle; selected: string | null; tabs: ViewTab[]; sticky: boolean; align?: ViewAlign }
  | { kind: "list"; total: number | null; items: ViewListItem[]; empty: ViewEmpty | null; more: ViewMore | null; select: ViewSelect | null; thumb: ViewThumb; look?: ViewListLook }
  | { kind: "grid"; layout: ViewGridLayout; row: boolean; total: number | null; items: ViewGridItem[]; empty: ViewEmpty | null; more: ViewMore | null; select: ViewSelect | null; seeAll: ViewAction | null }
  | { kind: "carousel"; slides: ViewSlide[] }
  | { kind: "calendar"; mode: ViewCalendarMode; param: string; value: string; title: string; prev: string | null; next: string | null; today: string | null; events: ViewCalendarEvent[] }
  | { kind: "rating"; label: string | null; value: number | null; min: number; max: number; step: number; submit: ViewAction; clear: ViewAction | null }
  | { kind: "form"; id: string; fields: ViewField[]; submit: ViewAction; secondary: ViewAction[] }
  | { kind: "filters"; sections: ViewFilterSection[]; resultCount: number | null; live: boolean; align?: ViewAlign; look?: ViewFiltersLook }
  | { kind: "table"; columns: ViewColumn[]; rows: ViewRow[]; empty: ViewEmpty | null }
  | { kind: "notice"; tone: ViewTone; title: string | null; text: string; actions: ViewAction[] }
  | { kind: "stats"; items: ViewStat[] }
  | { kind: "facts"; rows: ViewFact[] }
  | { kind: "progress"; progress: ViewProgress }
  | { kind: "steps"; items: ViewStep[] }
  | { kind: "code"; text: string; copy: boolean }
  | { kind: "image"; image: ViewImage; caption: string | null }
  | { kind: "actions"; items: ViewAction[]; style: ViewActionsStyle }
  | { kind: "empty"; empty: ViewEmpty }
  | { kind: "divider" };

export type ViewNodeKind = ViewNode["kind"];

/** Une vue servie par une extension, LUE (tout ce qui ne se lisait pas en est retiré). */
export interface ViewDocument {
  contract: typeof VIEW_CONTRACT;
  title: string;
  subtitle: string | null;
  /** L'état de la vue (filtres, onglet, période…) : renvoyé en paramètres à chaque relecture. */
  state: Record<string, string>;
  /** Relire la vue après N ms tant qu'elle est À L'ÉCRAN (2 000 à 3 600 000), ou jamais. */
  refreshMs: number | null;
  toolbar: ViewAction[];
  body: ViewNode[];
  /** La largeur voulue (`null` : celle de l'app — une feuille de 1 024, une page pleine). */
  width?: ViewWidth | null;
  /**
   * Une vue à ouvrir À L'ARRIVÉE de la page, une fois (un lien profond : la fiche
   * d'un titre par-dessus le hub) — en feuille par défaut. Jamais rejouée par une
   * relecture, un `refreshMs` ni un changement d'état.
   */
  open: ViewOpen | null;
}

/** La page suivante d'une liste ou d'une grille. */
export interface ViewMorePage<T> {
  items: T[];
  more: ViewMore | null;
}
