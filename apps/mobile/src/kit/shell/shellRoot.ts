/**
 * Dans quelle coquille se trouve l'écran regardé : celle des films ou celle d'Octave. La plus proche sous lui
 * compte, pas la première de la pile : un lien reçu (`tentacle://octave/…`, un partage) pose Octave PAR-DESSUS les
 * films, et sa barre doit être la sienne.
 */
interface ShellRoute {
  name: string;
  state?: { index?: number; routes: readonly { name: string }[] };
}

export interface ShellRootInfo {
  mode: "films" | "music";
  /** L'onglet de la coquille des films, même quand une page le recouvre. */
  tab: string;
  /** Une page recouvre la racine de cette coquille. */
  stacked: boolean;
}

export function shellRootOf(state: { index: number; routes: readonly ShellRoute[] }): ShellRootInfo {
  let at = state.index;
  while (at > 0 && state.routes[at].name !== "octave" && state.routes[at].name !== "(tabs)") at -= 1;
  const root = state.routes[at];
  const tabs = root.name === "(tabs)" ? root.state : undefined;
  return {
    mode: root.name === "octave" ? "music" : "films",
    tab: tabs?.routes[tabs.index ?? 0]?.name ?? "index",
    stacked: state.index > at,
  };
}
