/**
 * L'écran vraiment regardé sous une route : l'onglet actif d'une coquille d'onglets, la page d'une pile imbriquée.
 * `null` quand on ne le sait pas : une app fraîchement ouverte, dont les onglets n'ont encore jamais changé, n'a pas de
 * clé dans son état. On cherche alors l'image partout : la sienne d'abord.
 */
interface NestedState {
  index?: number;
  routes: readonly { key?: string; name: string; state?: NestedState }[];
}

export function focusedLeaf(route: { key: string; name: string; state?: unknown }): string | null {
  let key = route.key;
  let state = route.state as NestedState | undefined;
  while (state && state.routes.length > 0) {
    const next = state.routes[state.index ?? state.routes.length - 1];
    if (!next.key) return null;
    key = next.key;
    state = next.state;
  }
  return key;
}
