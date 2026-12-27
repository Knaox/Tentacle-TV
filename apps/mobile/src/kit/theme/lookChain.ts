import type { LookLike } from "./fromLook";

/**
 * DES IMAGES AUX COULEURS. Le moteur choisit et retient ; l'app lui prête des pixels, une fois par image. La marche :
 * demander les couleurs ; s'il lui manque une image, la lire, la lui donner, redemander. En attendant, l'écran GARDE ses
 * couleurs — 450 ms au plus, puis il porte ce qu'on a : jamais le thème entre deux films, jamais une couleur pâle suivie
 * aussitôt de la bonne. Module PUR : le moteur et la lecture des pixels sont passés.
 */
export type LookPlace = "page" | "own" | "frame" | "video";

export interface LookAsk {
  /** La page d'office ; `own` : la page qui porte le thème à pleine voix ; `frame` : la barre, la colonne ; `video`. */
  place?: LookPlace;
  /** Les images du titre, la meilleure d'abord (le fond, puis l'affiche), en PETIT (`maxWidth=96`). */
  pictures?: readonly string[];
}

export interface LookReply extends LookLike {
  /** Les images dont le moteur attend les pixels. Vide : ces couleurs sont les bonnes. */
  wants: readonly string[];
}

export interface LookSource {
  /** `appearance.looks`, dans l'ordre des demandes ; `null` : refusé, les couleurs ne bougent pas. */
  looks: (asks: readonly LookAsk[]) => Promise<readonly LookReply[] | null>;
  /** `appearance.learn`. Des pixels vides : l'image n'a pas pu se lire, le moteur passe à la suivante. */
  learn: (url: string, pixels: string) => Promise<unknown>;
  /** L'image entière étirée à `side` × `side`, en base64 ; vide si elle est illisible. */
  readPixels: (url: string, side: number) => Promise<string>;
}

/**
 * Sous quel nom se retiennent les couleurs d'un titre : le lieu, le titre, et l'image d'où elles viennent. Un film a une affiche
 * rouge et un décor bleu : rangées sous son seul identifiant, celles de sa fiche habillaient l'affiche de « Ma liste », et rien ne
 * les corrigeait. Ni la taille, ni l'adresse du serveur, ni le jeton : le même décor, petit ou grand, a les mêmes couleurs.
 */
export function lookKey({ id, place = "page", pictures }: LookAsk & { id: string }): string {
  const first = pictures?.[0]?.split(/[?#]/)[0] ?? "";
  const from = first.toLowerCase().lastIndexOf("/items/");
  return `${place}:${id}:${from < 0 ? first : first.slice(from)}`;
}

export const HOLD_MS = 450;
const SIDE = 64;
/** Une image illisible en appelle une autre : au plus autant de tours qu'un titre a d'images. */
const ROUNDS = 3;

/**
 * Cherche les couleurs, et les montre quand elles sont bonnes à porter : une fois, ou deux si les images traînent. Rend la
 * fonction qui arrête tout (l'écran a changé de titre).
 */
export function followLooks(source: LookSource, asks: readonly LookAsk[], show: (looks: readonly LookReply[]) => void): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let latest: readonly LookReply[] | null = null;
  const wear = () => {
    clearTimeout(timer);
    timer = undefined;
    if (!stopped && latest) show(latest);
  };

  const teach = async (url: string) => {
    const pixels = await source.readPixels(url, SIDE).catch(() => "");
    if (!stopped) await source.learn(url, pixels).catch(() => undefined);
  };

  const run = async () => {
    for (let round = 0; ; round++) {
      const looks = await source.looks(asks).catch(() => null);
      if (stopped || !looks) return;
      latest = looks;
      const wants = [...new Set(looks.flatMap((look) => look.wants))];
      if (wants.length === 0 || round === ROUNDS) return wear();
      if (round === 0) timer = setTimeout(wear, HOLD_MS);
      await Promise.all(wants.map(teach));
      if (stopped) return;
    }
  };
  void run();
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}
