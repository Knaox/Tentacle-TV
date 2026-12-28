export type NavigationInkTone = "dark" | "light";

/** Qui parle pour les boutons : le dernier arrivé. Il change d'avis sans perdre sa place, et la rend en partant. */
export function createInkStack(tell: (ink: NavigationInkTone) => void) {
  const said = new Map<string, NavigationInkTone>();
  let told: NavigationInkTone | null = null;
  const settle = () => {
    const last = [...said.values()].at(-1);
    if (last === undefined || last === told) return;
    told = last;
    tell(last);
  };
  return {
    say(id: string, ink: NavigationInkTone) { said.set(id, ink); settle(); },
    leave(id: string) { said.delete(id); settle(); },
  };
}
