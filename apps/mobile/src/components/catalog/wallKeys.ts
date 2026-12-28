/** L'ordre MONTRÉ d'un mur, et la part de lui que l'écran monte. Module PUR. */

/**
 * La bibliothèque entière vient d'arriver, ou un ordre plus juste, sous le doigt : ce qu'on regarde ne bouge pas, le reste
 * se pose après, dans son ordre.
 */
export function withTail(shown: readonly string[], order: readonly string[]): readonly string[] {
  // Le même ordre : le même tableau. Commencer à défiler ne redessine ni les affiches, ni leurs emplacements, ni le ruban.
  if (shown === order) return order;
  const here = new Set(order);
  const kept = shown.filter((key) => here.has(key));
  const seen = new Set(kept);
  return [...kept, ...order.filter((key) => !seen.has(key))];
}

interface KnownOrder {
  keys: readonly string[];
  wants: readonly string[];
}

/**
 * L'ordre le mieux informé des mêmes titres : celui de la réponse, ou celui redemandé depuis, à qui il manque moins de
 * couleurs. Un ordre d'avant un ajout ne range plus cette réponse.
 */
export function bestOrder<T extends KnownOrder>(own: T | null, later: T | null): T | null {
  if (!own || !later || later.keys.length !== own.keys.length || later.wants.length > own.wants.length) return own;
  const mine = new Set(own.keys);
  return later.keys.every((key) => mine.has(key)) ? later : own;
}

const alike = (a: object, b: object): boolean => {
  const [one, other] = [a as Record<string, unknown>, b as Record<string, unknown>];
  const names = Object.keys(one);
  return names.length === Object.keys(other).length && names.every((name) => one[name] === other[name]);
};

/** Ce qui n'a pas changé d'une réponse à l'autre reste le MÊME objet : une liste qui le regarde ne se redessine pas. */
export function createSteady<T extends { key: string }>() {
  let known: ReadonlyMap<string, T> = new Map();
  let order: readonly string[] = [];
  return {
    tiles(fresh: readonly T[]): ReadonlyMap<string, T> {
      const was = known.keys();
      let moved = fresh.length !== known.size;
      const next = new Map<string, T>();
      for (const tile of fresh) {
        const before = known.get(tile.key);
        const same = before !== undefined && alike(before, tile);
        if (!same || was.next().value !== tile.key) moved = true;
        next.set(tile.key, same ? before : tile);
      }
      if (moved) known = next;
      return known;
    },
    keys(fresh: readonly string[]): readonly string[] {
      if (fresh.length !== order.length || fresh.some((key, at) => key !== order[at])) order = fresh;
      return order;
    },
  };
}

export interface Rows {
  from: number;
  to: number;
}

/** Combien de rangées d'avance, au-dessus et au-dessous de l'écran, en hauteurs d'écran. */
const ABOVE = 0.8;
const BELOW = 1.6;

/** Les rangées à monter quand la page a défilé de `y` : `top` est le haut du mur, `row` la hauteur d'une rangée. */
export function rowsAt(y: number, top: number, screen: number, row: number, count: number): Rows {
  "worklet";
  if (count === 0 || row <= 0) return { from: 0, to: 0 };
  // Par pas de deux rangées : l'écran ne se refait pas à chaque affiche.
  const step = (value: number) => Math.floor(value / 2) * 2;
  const from = Math.min(count, Math.max(0, step((y - top - screen * ABOVE) / row)));
  const to = Math.min(count, Math.max(0, step((y - top + screen * (1 + BELOW)) / row) + 2));
  return { from: Math.min(from, to), to };
}

/** Le trait sous le doigt : `at` de 0 à 1 le long du ruban, dont `read` titres sur `total` sont lus. */
export function bandAt(at: number, read: number, total: number): number {
  "worklet";
  if (read <= 0) return -1;
  return Math.min(read - 1, Math.max(0, Math.floor(at * Math.max(total, 1))));
}

/** La rangée que tient l'emplacement `at` d'un lot de `pool`, quand l'écran commence à la rangée `first` : il n'en change que pour rentrer de l'autre côté. */
export function ghostRow(at: number, first: number, pool: number): number {
  "worklet";
  return first + ((((at - first) % pool) + pool) % pool);
}

/**
 * Le titre sous le doigt, sur un bord à repères (des lettres, des décennies) : chacun a la même place, si peu de titres
 * qu'il ait, et le doigt parcourt les siens de haut en bas. `starts` : le rang du premier titre de chacun.
 */
export function spotAt(at: number, starts: readonly number[], total: number): number {
  "worklet";
  const count = starts.length;
  if (count === 0 || total <= 0) return -1;
  const along = Math.min(0.99999, Math.max(0, at)) * count;
  const slot = Math.floor(along);
  const from = starts[slot];
  const to = slot + 1 < count ? starts[slot + 1] : total;
  return Math.min(total - 1, from + Math.floor((along - slot) * (to - from)));
}

/** Le repère d'un titre. */
export function slotOf(index: number, starts: readonly number[]): number {
  "worklet";
  let slot = 0;
  while (slot + 1 < starts.length && starts[slot + 1] <= index) slot += 1;
  return slot;
}
