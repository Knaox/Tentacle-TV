/**
 * LA COQUILLE NAÎT COMME ELLE ÉTAIT : ce que ce compte y voyait la dernière fois sur cet appareil. Une ligne de la colonne,
 * un onglet de la barre attendent leur réponse à la place qu'ils avaient, au lieu d'arriver après coup et de tout pousser.
 *
 * Module pur ; le crochet est dans `useAsLastTime.ts`.
 */

/** Préférence d'appareil, au JavaScript : ni réglage, ni secret. */
export const LAST_SHELL_KEY = "tentacle_shell_last";

/** Une pièce qui peut manquer un instant au lancement. Les noms sont gardés sur l'appareil : ne pas les renommer. */
export type ShellPiece = "onDevice" | "extensions" | "profiles" | "thin";

/** Un téléphone de famille : les derniers comptes, pas tous ceux qui sont passés. */
const OWNERS_MOST = 6;

type Memory = Record<string, Partial<Record<ShellPiece, unknown>>>;

function parse(raw: string | null): Memory {
  if (raw === null) return {};
  try {
    const said: unknown = JSON.parse(raw);
    return typeof said === "object" && said !== null && !Array.isArray(said) ? (said as Memory) : {};
  } catch {
    return {};
  }
}

/** Ce que cette pièce était ; `undefined` : ce compte ne l'a jamais vue ici. */
export function lastOf(raw: string | null, owner: string, piece: ShellPiece): unknown {
  return parse(raw)[owner]?.[piece];
}

/** Le texte à garder ; `null` : rien n'a changé. */
export function withLast(raw: string | null, owner: string, piece: ShellPiece, value: unknown): string | null {
  const { [owner]: mine, ...others } = parse(raw);
  if (JSON.stringify(mine?.[piece]) === JSON.stringify(value)) return null;
  const kept = Object.entries(others).slice(-(OWNERS_MOST - 1));
  return JSON.stringify({ ...Object.fromEntries(kept), [owner]: { ...mine, [piece]: value } });
}
