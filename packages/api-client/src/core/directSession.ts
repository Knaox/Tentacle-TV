/**
 * TRANSITION — « y a-t-il un serveur Tentacle derrière cette session ? »
 *
 * Une session DIRECTE (un Jellyfin seul, jeton de l'utilisateur) n'a pas de
 * serveur Tentacle : tout ce que lui seul sait rendre (`<serveur>/api/*`) n'a
 * alors ni requête, ni erreur, ni bouton. La réponse vient du CŒUR — la liste
 * des fournisseurs de sa session (`SessionView.providers`) —, et, avant qu'il
 * ait relu la session au démarrage, de la marque qu'il a lui-même écrite dans
 * le stockage de l'app (`tentacle_direct_session`), que l'app prête ici.
 *
 * Ce fichier ne sert qu'à `functionHere.ts` et s'en ira avec lui : quand les
 * requêtes d'un domaine passeront par le cœur, c'est le cœur qui choisira le
 * fournisseur, et plus aucun crochet n'aura à savoir qui répond.
 */
/** Ce que le cœur a dit de sa session : `null` tant qu'il n'en tient pas (pas de session, pas de cœur, pas encore relue). */
let coreSaysDirect: boolean | null = null;
let readMark: () => boolean = () => false;
const listeners = new Set<() => void>();

function announce(): void {
  for (const listener of [...listeners]) listener();
}

/**
 * L'app prête sa lecture de la marque du direct (`tentacle_direct_session`
 * présente et lisible), une fois son stockage rempli. Sans elle (web, client
 * LG, bureau) : jamais de session directe avant que le cœur le dise.
 */
export function provideDirectMark(read: () => boolean): void {
  readMark = read;
  announce();
}

/** La marque a pu changer (une clé de session vient d'être écrite). */
export function directMarkWritten(): void {
  announce();
}

/**
 * Le cœur a (re)dit sa session — `coreSession.ts` le rapporte ici, pour que ce
 * module reste une FEUILLE : les crochets qui parlent au serveur le lisent sans
 * charger le suivi de session.
 */
export function noteCoreSessionProviders(providers: readonly string[] | null): void {
  const next = providers ? !providers.includes("tentacle") : null;
  if (next === coreSaysDirect) return;
  coreSaysDirect = next;
  announce();
}

/** La session en cours est-elle DIRECTE — sans serveur Tentacle ? */
export function inDirectSession(): boolean {
  // Le cœur a relu la session : sa liste de fournisseurs fait foi.
  if (coreSaysDirect !== null) return coreSaysDirect;
  try {
    return readMark();
  } catch {
    return false;
  }
}

export function subscribeDirectSession(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
