/**
 * Le moteur est-il lancé ? Avant (`bootCore`, une fois le stockage relu), la porte commune répond « il n'y a pas de moteur », et
 * la page d'un lien qui ouvre l'app est déjà montée : ce qui ne peut pas se passer de lui attend ici, puis `whenCoreDoorSettled`.
 */
let launched: () => void = () => undefined;
const launch = new Promise<void>((resolve) => { launched = resolve; });

let isLaunched = false;

/** Dit par `bootCore`, que le moteur soit parti ou non. */
export function markCoreLaunched(): void {
  isLaunched = true;
  launched();
}

export const isCoreLaunched = (): boolean => isLaunched;

export const whenCoreLaunched = (): Promise<void> => launch;
