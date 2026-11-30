/**
 * LA BORNE des vues : toute requête qu'une vue fait partir reste sous
 * `/api/plugins/<id>/`. C'est le trou du pont `postMessage` d'aujourd'hui (le
 * chemin de l'extension rejoué avec le jeton du compte, sans contrôle du
 * préfixe), fermé par construction :
 *
 * - un chemin est RELATIF à la racine de l'extension, et sûr : `/` puis des
 *   segments `[A-Za-z0-9_-]` (ni `.`, ni `%`, ni `?`, ni `//`) ;
 * - un gabarit (`/music/pending/{operationId}`) ne se remplit que par segments
 *   ENTIERS, chaque valeur encodée (`encodeURIComponent`), jamais vide, `.`
 *   ni `..` — un segment de point ferait remonter l'adresse une fois résolue ;
 * - le reste des paramètres part en requête (`?clé=valeur`, clés triées).
 *
 * Le serveur le vérifie une seconde fois (`X-Tentacle-View`). Pendant Rust :
 * `extensions/views/path.rs`, à l'identique (parité).
 */

import { readKey } from "./viewText";

/** Un chemin de route de l'extension : `^\/[A-Za-z0-9_\-/]{1,100}$`, sans `//`. */
export function readViewPath(value: unknown): string | null {
  if (typeof value !== "string" || !/^\/[A-Za-z0-9_\-/]{1,100}$/.test(value) || value.includes("//")) return null;
  return value;
}

const LITERAL = /^[A-Za-z0-9_-]{1,100}$/;
const PLACEHOLDER = /^\{([A-Za-z][A-Za-z0-9_]{0,39})\}$/;

/** Un gabarit de chemin : des segments littéraux ou `{clé}`, 200 unités au plus. */
export function readPathTemplate(value: unknown): string | null {
  if (typeof value !== "string" || !value.startsWith("/") || value.length > 200) return null;
  const segments = value.slice(1).split("/");
  const ok = segments.every((segment) => LITERAL.test(segment) || PLACEHOLDER.test(segment));
  return ok ? value : null;
}

/** Les clés que réclame un gabarit, dans l'ordre. */
export function templateKeys(template: string): string[] {
  return template
    .slice(1)
    .split("/")
    .map((segment) => PLACEHOLDER.exec(segment)?.[1] ?? null)
    .filter((key): key is string => key !== null);
}

/**
 * Une valeur de segment : un identifiant (`[A-Za-z0-9_.:-]`, 200 au plus),
 * jamais `.` ni `..` — ni barre, ni pourcentage, ni point de remontée.
 */
const fillable = (value: string | undefined): value is string =>
  typeof value === "string" && /^[A-Za-z0-9_.:-]{1,200}$/.test(value) && value !== "." && value !== "..";

/**
 * Le gabarit rempli, ou `null` s'il manque une valeur ou qu'une valeur ne
 * remplit pas un segment sûr.
 */
export function fillPathTemplate(template: string, params: Record<string, string>): string | null {
  const segments: string[] = [];
  for (const segment of template.slice(1).split("/")) {
    const key = PLACEHOLDER.exec(segment)?.[1];
    if (key === undefined) {
      segments.push(segment);
      continue;
    }
    const value = Object.prototype.hasOwnProperty.call(params, key) ? params[key] : undefined;
    if (!fillable(value)) return null;
    segments.push(encodeURIComponent(value));
  }
  return `/${segments.join("/")}`;
}

/** `new URLSearchParams(paires triées).toString()` ; vide → "". */
export function viewQuery(params: Record<string, string>): string {
  const keys = Object.keys(params).filter((key) => readKey(key) !== null).sort();
  return new URLSearchParams(keys.map((key) => [key, params[key]])).toString();
}

/** La racine d'une extension : `/api/plugins/<id>`. */
export const pluginRoot = (pluginId: string): string => `/api/plugins/${encodeURIComponent(pluginId)}`;

/**
 * L'adresse (relative au serveur) d'une requête de vue : la racine de
 * l'extension, le chemin (gabarit rempli), puis les paramètres qui ne
 * remplissent pas le chemin. `null` : la requête sortirait de sa borne.
 */
export function viewRequestUrl(pluginId: string, template: string, params: Record<string, string>): string | null {
  if (readPathTemplate(template) === null) return null;
  const path = fillPathTemplate(template, params);
  if (path === null) return null;
  const used = new Set(templateKeys(template));
  const rest: Record<string, string> = {};
  for (const [key, value] of Object.entries(params)) if (!used.has(key)) rest[key] = value;
  const query = viewQuery(rest);
  return `${pluginRoot(pluginId)}${path}${query ? `?${query}` : ""}`;
}

/** Une requête de vue reste-t-elle sous la racine de SON extension ? (La garde du serveur.) */
export function isUnderPluginRoot(pluginId: string, url: string): boolean {
  const root = `${pluginRoot(pluginId)}/`;
  const path = url.split("?")[0] ?? "";
  if (!path.startsWith(root)) return false;
  return path
    .slice(root.length)
    .split("/")
    .every((segment) => segment !== "" && segment !== "." && segment !== ".." && !/%2e|%2f|%5c|\\/i.test(segment));
}

const IMAGE_PATH = /^\/[A-Za-z0-9_\-/.%~!'()*]{1,300}(\?[A-Za-z0-9_\-.=&%~!'()*+]{1,200})?$/;
const HTTPS_IMAGE = /^https:\/\/([A-Za-z0-9.-]{1,100})(\/[^\s"'<>\\^`{|}]{0,400})?$/;
/** Un segment de point, en clair ou encodé (`%2e` : un analyseur d'adresse le lit comme `.`). */
const DOT_SEGMENTS = new Set([".", "..", "%2e", ".%2e", "%2e.", "%2e%2e"]);

/** Un segment d'image sûr : non vide, jamais un point de remontée, ni un séparateur encodé, `%` suivi de deux chiffres hexadécimaux. */
const safeImageSegment = (segment: string): boolean =>
  segment !== "" && !DOT_SEGMENTS.has(segment.toLowerCase()) && !/%(2f|5c)/i.test(segment) && !/%(?![0-9a-f]{2})/i.test(segment);

/** Une image servie par l'extension (chemin relatif) ou par un hôte déclaré (`https`). */
export function readImageSource(
  value: unknown,
  pluginId: string,
  imageHosts: readonly string[],
): { url: string; auth: boolean } | null {
  if (typeof value !== "string") return null;
  if (value.startsWith("/")) {
    const path = value.split("?")[0] ?? "";
    const safe = IMAGE_PATH.test(value) && path.slice(1).split("/").every(safeImageSegment);
    return safe ? { url: `${pluginRoot(pluginId)}${value}`, auth: true } : null;
  }
  const match = HTTPS_IMAGE.exec(value);
  if (!match || !imageHosts.includes(match[1].toLowerCase())) return null;
  return { url: value, auth: false };
}

const EXTERNAL = /^https?:\/\/[A-Za-z0-9.-]{1,100}(:[0-9]{1,5})?(\/[^\s"'<>\\^`{|}]{0,400})?$/;

/** Une adresse que l'app ouvre dans le navigateur du système (geste de l'utilisateur) : http(s) seulement. */
export const readExternalUrl = (value: unknown): string | null =>
  typeof value === "string" && EXTERNAL.test(value) ? value : null;

const HOST = /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$/;

/** Un hôte d'images du manifeste : un nom en minuscules, au moins un point, sans joker. */
export const readImageHost = (value: unknown): string | null =>
  typeof value === "string" && value.length <= 100 && HOST.test(value) ? value : null;
