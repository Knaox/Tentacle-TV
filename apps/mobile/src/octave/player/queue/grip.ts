/**
 * QUI TIENT LA FILE. Tant qu'un doigt la touche, la fait défiler, balaie une ligne ou en range une, ce qu'il voit ne change
 * pas : ce qu'il a pris reste sous lui, du premier contact à la fin du geste. Ce qui est arrivé entre-temps se montre au
 * repos. Sans React ni horloge à soi : `grip.test.ts`.
 */
export type Hand = "touch" | "scroll" | "swipe" | "sort";

export interface Grip {
  take: (hand: Hand) => void;
  /** `moved` : un rangement vient de partir au moteur ; la file d'avant ne se montre pas, on attend sa réponse. */
  leave: (hand: Hand, moved?: boolean) => void;
  /** Une nouvelle file est là. */
  arrive: () => void;
  stop: () => void;
}

/** D'un geste à celui qui le continue (le toucher devient un balayage), personne ne tient la file un instant. */
export const REST_MS = 120;
/** La réponse du moteur à un rangement ; au-delà, on montre ce qu'on a. */
export const ANSWER_MS = 400;

export function createGrip(show: () => void, later: (run: () => void, ms: number) => () => void): Grip {
  const hands = new Set<Hand>();
  let pending = false;
  let answering = false;
  let cancel: (() => void) | null = null;
  const settle = () => {
    cancel?.();
    cancel = null;
    answering = false;
  };
  const flush = () => {
    settle();
    if (!pending) return;
    pending = false;
    show();
  };
  return {
    take: (hand) => {
      hands.add(hand);
      settle();
    },
    leave: (hand, moved = false) => {
      if (!hands.delete(hand) || hands.size > 0) return;
      settle();
      answering = moved;
      cancel = later(flush, moved ? ANSWER_MS : REST_MS);
    },
    arrive: () => {
      pending = true;
      if (hands.size === 0 && (cancel === null || answering)) flush();
    },
    stop: () => {
      hands.clear();
      pending = false;
      settle();
    },
  };
}
