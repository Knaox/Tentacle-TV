/**
 * Ce que l'app demande au réseau et ce qui lui répond, compté à la source : une
 * page peut enchaîner plusieurs demandes avant d'aboutir, et un serveur qui
 * répond à chacune, lentement, n'est pas muet. Les images et la vidéo passent
 * par le natif : elles n'y sont pas.
 *
 * Chargé par `index.js`, avant toute requête : importé d'ailleurs seulement, il
 * ne serait évalué qu'au premier abonnement (Metro évalue un module à son
 * premier usage), et les premières demandes de l'app lui échapperaient. Celles
 * parties avant l'abonnement lui sont rejouées. `fetch` rend exactement ce
 * qu'il rendait.
 */
export interface ServerAnswersListener {
  /** Une demande est partie, à `at`. */
  asked(url: string, at: number): void;
  /** Elle est close — `answered` : par une réponse, bonne ou mauvaise ; sinon une coupure ou un abandon. */
  closed(url: string, answered: boolean): void;
}

interface OpenRequest {
  url: string;
  at: number;
  /** Lâche la demande ; absent d'une écriture, qu'on n'abandonne jamais. */
  abandon?: () => void;
}

const listeners = new Set<ServerAnswersListener>();
const open = new Set<OpenRequest>();

/** Le signal d'une LECTURE, qu'on puisse la lâcher — celui de l'appelant compte toujours. */
function abandonable(init: RequestInit | undefined): AbortController | null {
  if ((init?.method ?? "GET").toUpperCase() !== "GET") return null;
  const controller = new AbortController();
  const own = init?.signal;
  if (own?.aborted) controller.abort();
  else own?.addEventListener("abort", () => controller.abort());
  return controller;
}

const nativeFetch = globalThis.fetch;
globalThis.fetch = (input, init) => {
  const url = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
  const controller = abandonable(init);
  const request: OpenRequest = { url, at: Date.now(), abandon: controller ? () => controller.abort() : undefined };
  open.add(request);
  for (const listener of listeners) listener.asked(url, request.at);
  const close = (answered: boolean) => {
    open.delete(request);
    for (const listener of listeners) listener.closed(url, answered);
  };
  const answer = nativeFetch(input, controller ? { ...init, signal: controller.signal } : init);
  answer.then(() => close(true), () => close(false));
  return answer;
};

export function watchServerAnswers(listener: ServerAnswersListener): () => void {
  for (const request of open) listener.asked(request.url, request.at);
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/**
 * Lâche les lectures en cours que `match` désigne. Une demande pendue tient sa
 * connexion, et l'appareil n'en ouvre que six par serveur : au-delà, tout fait
 * la queue derrière elles — la sonde comprise —, même quand le serveur répond
 * de nouveau.
 */
export function abandonReads(match: (url: string) => boolean): void {
  for (const request of [...open]) if (match(request.url)) request.abandon?.();
}
