/** Ce qu'un nom du contrat devient avec les pièces du kit : une icône, un ton. Le contrat nomme, l'app habille. */
import type { IconName, TagTone, TextRole } from "@/kit";
import type { ViewAction, ViewBadge, ViewTone } from "../types";

const ICONS: Record<string, IconName> = {
  alert: "warning-regular", bell: "bell-regular", calendar: "calendar_blank-regular", check: "check-bold", "chevron-right": "caret_right-bold",
  clock: "clock-regular", copy: "copy-regular", edit: "pencil_simple-regular", external: "arrow_square_out-regular", eye: "eye-regular",
  "eye-off": "eye_slash-regular", film: "film_strip-regular", filter: "funnel-regular", folder: "folder_simple-regular", heart: "heart-regular",
  info: "info-regular", key: "key-regular", link: "link-regular", list: "list_dashes-regular", lock: "lock-regular", music: "music_notes-regular",
  pause: "pause-regular", play: "play-fill", plus: "plus-bold", refresh: "arrows_clockwise-regular", search: "magnifying_glass-regular",
  server: "hard_drives-regular", settings: "gear-regular", star: "star-regular", trash: "trash-regular", tv: "television-regular",
  user: "user-regular", users: "users-regular", x: "x-regular", compass: "compass-regular", layers: "stack-regular", inbox: "package-regular",
  sparkle: "sparkle-regular", sliders: "sliders_horizontal-regular", grid: "squares_four-regular", plug: "plugs-regular",
};

/** L'icône d'un nom du contrat ; un nom inconnu n'en a pas. */
export const iconOf = (name: string | null | undefined): IconName | undefined => (name && Object.hasOwn(ICONS, name) ? ICONS[name] : undefined);
/** Les noms du contrat, pour l'essai qui les compare au moteur. */
export const CONTRACT_ICONS = Object.keys(ICONS);

const TITLE_ICONS: Record<string, IconName> = {
  watchlist: "bookmark_simple-regular", like: "heart-regular", rate: "star-regular", play: "play-fill", trailer: "monitor_play-regular", open: "info-regular",
};

/** Celle que la vue nomme ; sinon, pour un geste de l'APP sur un titre, celle que l'app lui donne partout. */
export function actionIcon(action: ViewAction): IconName | undefined {
  return iconOf(action.icon) ?? (action.do.kind === "title" ? TITLE_ICONS[action.do.act] : undefined);
}

/** Une bascule du compte (Ma liste, j'aime) : elle se dessine en rond, allumée ou éteinte. */
export const markOf = (action: ViewAction): "bookmark_simple" | "heart" | null =>
  action.do.kind !== "title" ? null : action.do.act === "watchlist" ? "bookmark_simple" : action.do.act === "like" ? "heart" : null;

export const TAG_TONE: Record<ViewTone, TagTone> = { neutral: "plain", info: "key", success: "ok", warning: "warn", danger: "bad", brand: "key" };
export const TEXT_TONE: Record<ViewTone, TextRole> = { neutral: "ink", info: "key", success: "ok", warning: "warn", danger: "bad", brand: "key" };

/** Ce que VoiceOver dit d'une pastille. */
export const saidOf = (badges: readonly ViewBadge[]): string => badges.map(({ label }) => label).join(", ");
