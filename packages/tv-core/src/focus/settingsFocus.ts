/**
 * Le focus des RÉGLAGES d'un téléviseur — les onglets en colonne, le grand
 * panneau à droite, la liste de choix d'un réglage, et le déplacement d'une
 * entrée dans Réglages › Navigation (la mécanique commune de `nav/arrange`).
 * Module pur : la plateforme pose les guides, verrouille, réclame.
 */
import { rowsSelectWhileArranging, type ArrangeMove } from "../nav/arrange";

/** L'onglet montré quand la route n'en demande aucun. */
export const SETTINGS_DEFAULT_TAB = "account" as const;

/** La colonne des onglets, le panneau (un groupe qui mémorise). */
export const SETTINGS_TABS_GROUP = "settings:tabs";
export const SETTINGS_PANEL_GROUP = "settings:panel";

export const settingsTabKey = (tab: string): string => `settings:tab:${tab}`;

/**
 * L'entrée des réglages (RG-1), et la destination de la colonne des onglets
 * (RG-2) : l'onglet AFFICHÉ — GAUCHE depuis le panneau revient dessus.
 */
export function settingsEntryKey(shownTab: string): string {
  return settingsTabKey(shownTab);
}

/**
 * Passer sur une rubrique la MONTRE (« Mue TV », `ON.tab` de l'artefact) : un
 * seul panneau existe à la fois, celui de la rubrique qui a le focus. Rend la
 * rubrique à montrer, ou `null` : ce n'est pas un onglet, ou il l'est déjà.
 */
export function settingsTabOnFocus<T extends string>(focusKey: string, shown: T, tabs: readonly T[]): T | null {
  const tab = tabs.find((candidate) => settingsTabKey(candidate) === focusKey);
  return tab === undefined || tab === shown ? null : tab;
}

/** Deux rubriques visées à moins que ça : une flèche TENUE, on ne fait que passer. */
export const SETTINGS_TAB_BURST_MS = 200;
/** Ce qu'elle attend alors avant de se montrer. */
export const SETTINGS_TAB_SETTLE_MS = 120;

/**
 * Quand montrer la rubrique visée : tout de suite après un appui, au repos
 * pendant une flèche tenue — traverser huit rubriques n'en monte qu'une, celle
 * où l'on s'arrête. `lastAt` : quand la précédente a été visée.
 */
export function settingsTabDelay(now: number, lastAt: number | null): number {
  return lastAt !== null && now - lastAt < SETTINGS_TAB_BURST_MS ? SETTINGS_TAB_SETTLE_MS : 0;
}

/** Un réglage qui s'ouvre dans le volet : sa ligne (`settings:<réglage>`). */
export const settingsRowKey = (setting: string): string => `settings:${setting}`;

/** Réglages › Apparence : la vignette d'un thème. */
export const settingsThemeKey = (theme: string): string => `settings:theme:${theme}`;

/** La liste de choix d'un réglage : ses lignes. */
export const settingsChoiceKey = (index: number): string => `settings:choice:${index}`;

/** Elle s'ouvre sur la valeur retenue, sinon la première (RG-11). */
export function settingsChoiceEntryIndex(values: readonly string[], selected: string | null | undefined): number {
  return Math.max(0, values.findIndex((value) => value === selected));
}

/** Réglages › Licences : la ligne d'un document (`settings:license:<i>`). */
export const settingsLicenseKey = (index: number): string => `settings:license:${index}`;

/**
 * Le lecteur d'un document : ses blocs de texte, focalisables pour que le
 * défilement suive HAUT / BAS ; il s'ouvre sur le premier.
 */
export const settingsLicenseBlockKey = (index: number): string => `settings:licenseBlock:${index}`;

/** Réglages › Navigation : les lignes `settings:nav:<case>`, dans l'ordre affiché. */
export const NAV_SETTINGS_ROW_PREFIX = "settings:nav:";
export const navSettingsRowKey = (slot: number): string => `${NAV_SETTINGS_ROW_PREFIX}${slot}`;

/** « Appliquer à d'autres profils » (le propriétaire de la famille) : l'étape de la préconfiguration. */
export const NAV_SETTINGS_APPLY_KEY = `${NAV_SETTINGS_ROW_PREFIX}applyProfiles`;

/** « Ordre par défaut » : toujours là, le focus y reste. */
export const NAV_SETTINGS_RESET_KEY = `${NAV_SETTINGS_ROW_PREFIX}resetOrder`;

/** « Tout afficher » : là seulement quand une entrée est masquée — la barre elle-même ne l'offre pas. */
export const NAV_SETTINGS_SHOW_ALL_KEY = `${NAV_SETTINGS_ROW_PREFIX}showAll`;
/** Il disparaît sous le doigt : le focus passe à son voisin, toujours là (RG-10). */
export const NAV_SETTINGS_AFTER_SHOW_ALL = NAV_SETTINGS_RESET_KEY;

/**
 * Ce qui devient infocalisable le temps d'un déplacement (RG-8) : les boutons
 * sous la liste — HAUT / BAS ne quittent pas les lignes, l'entrée soulevée suit
 * le focus.
 */
export const NAV_SETTINGS_LOCKED_KEYS: readonly string[] = [NAV_SETTINGS_APPLY_KEY, NAV_SETTINGS_RESET_KEY, NAV_SETTINGS_SHOW_ALL_KEY];

/**
 * OK sur une ligne : il la montre ou la masque (l'artefact : « OK masque,
 * maintenir OK déplace »). Pendant un déplacement, OK POSE l'entrée soulevée,
 * et ne masque rien.
 */
export function navSettingsPress(moving: ArrangeMove | null, key: string): "toggle" | "drop" | "none" {
  return moving ? rowsSelectWhileArranging(moving, key) : "toggle";
}

/** Réglages › Compte : « Changer la photo » — la galerie des avatars. Il reste là au
 *  retour de la galerie (son libellé seul change) : le focus y revient de lui-même. */
export const SETTINGS_AVATAR_KEY = "settings:avatar";

/**
 * SON code PIN (Réglages › Compte, Famille) : UNE ligne, qui dit s'il en a un.
 * Sans code, OK le crée ; avec, un volet offre de le changer ou de le retirer.
 * Elle est encore là au retour du pavé : le focus y revient.
 */
export const SETTINGS_PIN_KEY = settingsRowKey("pin");
