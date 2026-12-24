/**
 * Le CONTRAT D'INTERFACE DÉCLARATIF des extensions — version 1 (capacité
 * serveur `plugins.views`). Mode d'emploi : `docs/EXTENSIONS-VUES.md`.
 *
 * Une extension ne livre plus de code d'interface : elle SERT des schémas
 * (des « vues »), et chaque app les dessine avec SON système de design — web
 * et bureau (Dioxus), mobile et TV (React Native). Aucune iframe, aucune
 * WebView, aucun code tiers chez un client.
 *
 *   manifeste  "views": { "contract": 1, "pages": [{ "nav": "/music/requests",
 *                         "view": "/views/requests" }], "imageHosts": [], "generation": null }
 *   une vue    GET /api/plugins/<id><view>?<état…>&lang=fr&client=web&tz=…&screen=wide&contract=1&origin=…
 *              → ViewDocument (`viewContractNodes.ts`)
 *   un geste   <method> /api/plugins/<id><chemin rempli> → ViewActionResult
 *
 * TOUTE requête d'une vue reste sous `/api/plugins/<id>/` : les chemins sont
 * relatifs à la racine de l'extension, sûrs par construction (`viewPath.ts`),
 * et les paramètres ne remplissent que des segments ENTIERS, jamais `.` ni
 * `..`. Le serveur le vérifie une seconde fois (en-tête `X-Tentacle-View`,
 * `pluginViewGuard`). C'est le trou du pont `postMessage` d'aujourd'hui, fermé.
 *
 * Les mots viennent de l'extension, déjà dans la langue demandée : des textes
 * NUS, rognés et bornés — jamais du HTML. Ce qui ne se lit pas disparaît ; un
 * document sans `contract: 1`, titre ni corps lisible est refusé. Le cœur Rust
 * (`extensions/views/`) lit À L'IDENTIQUE — parité prouvée
 * (`core/parity/extensions/view*.cases.json`).
 *
 * MIROIR : ce dossier est recopié octet pour octet dans
 * `apps/backend/src/plugins/views/` (sans les tests), tenu par
 * `viewsMirror.test.ts`. On le modifie ICI, puis on recopie. Une extension le
 * recopie de même pour éprouver ses vues dans ses tests.
 *
 * Les champs ajoutés APRÈS la première version (vague 4G : `badge.icon`, `action.pressed`, `backdrop` d'une case,
 * `eyebrow` d'un en-tête, `align`, `width`) sont FACULTATIFS dans ces types : une extension qui construit ses
 * documents avec eux n'a rien à ajouter ; la lecture les pose toujours (`null`, `start`).
 */

/** La version du contrat que lit ce code. */
export const VIEW_CONTRACT = 1;

/**
 * Les paramètres que l'APP pose sur chaque requête de vue (jamais l'extension) :
 * `lang` (fr | en), `client` (web | desktop | mobile | tv), `tz` (fuseau IANA),
 * `screen` (phone | wide), `contract` (la version que l'app sait dessiner),
 * `origin` (l'adresse du serveur Tentacle telle que l'app la joint : une adresse
 * à copier, un webhook à donner), `fresh` (`1` : la relecture SUIT un geste de
 * l'utilisateur — un `call` abouti, un geste d'app sur un titre, « Actualiser » :
 * ne servez pas une copie gardée ; jamais posé par une relecture de fond). Une
 * clé d'état de ce nom est ignorée.
 */
export const VIEW_RESERVED_PARAMS = ["lang", "client", "tz", "screen", "contract", "origin", "fresh"] as const;

/** L'en-tête de toute requête d'une vue : le serveur refuse qu'elle sorte de `/api/plugins/<id>/`. */
export const VIEW_REQUEST_HEADER = "x-tentacle-view";

/** `brand` : la couleur de la marque (un état « demandé », comme le violet de la référence) — une app d'avant le lit `neutral`. */
export type ViewTone = "neutral" | "info" | "success" | "warning" | "danger" | "brand";
/** Les tons d'un bouton. `primary` : le dégradé de la marque, une action par écran. */
export type ViewActionTone = "primary" | "secondary" | "danger" | "quiet";
/** Les icônes que l'app sait dessiner (liste fermée : une icône inconnue n'est pas dessinée). */
export const VIEW_ICONS = [
  "alert", "bell", "calendar", "check", "chevron-right", "clock", "copy", "edit", "external", "eye", "eye-off",
  "film", "filter", "folder", "heart", "info", "key", "link", "list", "lock", "music", "pause", "play", "plus",
  "refresh", "search", "server", "settings", "star", "trash", "tv", "user", "users", "x",
  // Ajouts additifs (24/11) : les onglets d'un hub (découvrir, catalogue), le titre d'une section (demandes).
  "compass", "layers", "inbox",
  // Ajout additif (vague 4G) : l'étincelle des animés (`SparkIcon` de l'extension de demandes).
  "sparkle",
  // Ajouts additifs (29/11) : l'administration des extensions (réglettes, grille, prise).
  "sliders", "grid", "plug",
] as const;
export type ViewIcon = (typeof VIEW_ICONS)[number];

/**
 * Une image : un chemin de l'extension (`/images/…`, servi sous sa racine, avec
 * le jeton du compte : `auth`), ou une adresse `https://` d'un hôte déclaré.
 */
export interface ViewImage {
  url: string;
  auth: boolean;
  alt: string | null;
}

export interface ViewBadge {
  label: string;
  tone: ViewTone;
  /** L'icône devant le libellé (« ⏱ Demandé »), de la liste fermée. */
  icon?: ViewIcon | null;
}

/** Un logo (une plateforme…) : son image, sinon ses initiales tirées de `label`. */
export interface ViewLogo {
  label: string;
  image: ViewImage | null;
}

/**
 * Une progression : 0 à 1, ou `null` (indéterminée). Avec `etaSec` et `at`
 * (millisecondes UTC du relevé), l'app la fait AVANCER seule chaque seconde
 * (jamais en recul, jamais au-delà de 0,995) jusqu'au relevé suivant.
 */
export interface ViewProgress {
  value: number | null;
  label: string | null;
  tone: ViewTone;
  etaSec: number | null;
  at: number | null;
}

/** Un titre de TMDB, comme le contrat `titles` le nomme : « movie:603 », « tv:1399 ». */
export type ViewTitleKey = string;

export type ViewMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
/** Ce que l'app fait après un geste réussi : relire la vue, fermer la feuille, revenir, rien. */
export type ViewAfter = "refresh" | "close" | "back" | "none";
export type ViewPresentation = "page" | "sheet";
export type ViewScalar = string | number | boolean | null;
/** Une valeur : scalaire, liste de textes (multi-choix), liste de nombres (plage). */
export type ViewValue = ViewScalar | string[] | number[];

/**
 * Les gestes de l'APP sur un titre TMDB — ceux du cœur, jamais des routes de
 * l'extension : la fiche de l'app (si le titre est en bibliothèque), la
 * lecture, la bande-annonce, la note, Ma liste, « j'aime ». L'app ne les offre
 * que si son serveur les sait faire.
 */
export type ViewTitleAct = "open" | "play" | "trailer" | "rate" | "watchlist" | "like";

/** Une destination de L'APP (jamais une adresse) : une fiche Jellyfin, une page d'extension. */
export type ViewOpenTarget =
  | { kind: "item"; id: string }
  | { kind: "page"; path: string; params: Record<string, string> };

/** Ce qu'un geste fait. `call` est la SEULE requête : vers une route de l'extension. */
export type ViewDo =
  | {
      kind: "call";
      method: ViewMethod;
      /** Chemin sous la racine de l'extension ; `{nom}` remplis par `params` (un segment entier chacun). */
      path: string;
      params: Record<string, string>;
      body: Record<string, ViewValue>;
      after: ViewAfter;
    }
  | { kind: "view"; path: string; params: Record<string, string>; as: ViewPresentation }
  | { kind: "state"; set: Record<string, string> }
  | { kind: "open"; target: ViewOpenTarget }
  | { kind: "title"; act: ViewTitleAct; title: ViewTitleKey }
  | { kind: "external"; url: string }
  | { kind: "copy"; text: string }
  | { kind: "refresh" };

/**
 * La confirmation qu'un geste demande avant de partir. Avec `fields`, c'est une
 * FEUILLE (« quelles saisons ? », « supprimer aussi les fichiers ») : leurs
 * valeurs partent dans le corps du geste. Une confirmation illisible retire le
 * geste — jamais un geste qui partirait sans elle.
 */
export interface ViewConfirm {
  title: string;
  text: string | null;
  confirm: string;
  fields: ViewField[];
}

export interface ViewAction {
  id: string;
  label: string;
  icon: ViewIcon | null;
  tone: ViewActionTone;
  confirm: ViewConfirm | null;
  disabled: boolean;
  /**
   * L'état d'une BASCULE (« Ma liste », « J'aime ») : vrai = allumée (signet plein, cœur plein),
   * faux = éteinte, `null` = l'extension ne le dit pas (dessinée éteinte).
   */
  pressed?: boolean | null;
  do: ViewDo;
}

export type ViewFieldKind =
  | "text" | "search" | "url" | "secret" | "number" | "slider" | "range" | "textarea" | "toggle" | "select"
  | "multiselect";

export interface ViewOption {
  value: string;
  label: string;
  hint: string | null;
  /** Un logo (plateforme…) devant le libellé. */
  image: ViewImage | null;
  /** Visible, pas choisissable (« déjà dans la bibliothèque »). */
  disabled: boolean;
}

/**
 * Un champ : d'un formulaire (sa valeur part avec l'envoi), d'une barre de
 * filtres (sa valeur EST l'état de la vue, en texte : multi-choix et plage
 * joints par des virgules, interrupteur « 1 » ou « »), d'une ligne (sa valeur
 * part aussitôt par `change`), d'une feuille de confirmation.
 */
export interface ViewField {
  key: string;
  kind: ViewFieldKind;
  label: string;
  hint: string | null;
  placeholder: string | null;
  required: boolean;
  /** La valeur posée ; jamais celle d'un secret (`secretSet` dit seulement qu'il y en a une). */
  value: ViewValue;
  secretSet: boolean;
  options: ViewOption[];
  min: number | null;
  max: number | null;
  step: number | null;
  /** Saisie libre d'une barre de filtres : l'app attend ce silence avant de relire la vue. */
  debounceMs: number | null;
  /** Ligne de liste, cellule : le geste qui enregistre la valeur dès qu'elle change (un `call`). */
  change: ViewAction | null;
}

/** La page suivante d'une liste ou d'une grille : un GET de l'extension → `{ items, more }`. */
export interface ViewMore {
  path: string;
  params: Record<string, string>;
}

/** Une vue de l'extension à ouvrir : sa route, son état, en page ou en feuille. */
export interface ViewOpen {
  path: string;
  params: Record<string, string>;
  as: ViewPresentation;
}

/** La réponse d'un `call` (un 2xx sans corps JSON vaut `{ ok: true }`). */
export interface ViewActionResult {
  ok: boolean;
  /** Les mots de l'extension (dans la langue demandée), dits par un avis. */
  message: string | null;
  /** Le ton de l'avis (sinon : succès si `ok`, danger sinon). */
  tone: ViewTone | null;
  /** Une vignette pour l'avis (l'affiche du titre demandé). */
  image: ViewImage | null;
  /** Son code d'échec (liste à elle, `^[a-z0-9_-]{1,40}$`). */
  error: string | null;
  /** Remplace le `after` du geste. */
  after: ViewAfter | null;
  /** Une vue à ouvrir ensuite (l'élément créé…). */
  open: ViewOpen | null;
}

/** Le bloc `views` du manifeste, LU. */
/**
 * Un EMPLACEMENT hors des pages d'une extension (additif, 24/12) : l'app demande la vue et la pose là, sans son
 * titre ni sa barre d'outils ; une vue sans rien à dire (404, corps vide) ne prend aucune place.
 * - `home` : sur l'accueil, avec ses rangées ;
 * - `title` : sur la fiche d'un titre (`title` = « movie:603 », `item` = son identifiant Jellyfin) ;
 * - `search` : sous les résultats d'une recherche (`q`).
 */
export type ViewSlotPlace = "home" | "title" | "search";

export interface ViewSlot {
  place: ViewSlotPlace;
  view: string;
}

export interface PluginViewsMeta {
  contract: typeof VIEW_CONTRACT;
  /**
   * Une page de la navigation (`nav` = le `path` d'une entrée `navItems`) dessinée par une vue. `badge` (additif,
   * 24/12) : une route bon marché qui rend `{ "badge": { "label": "3", "tone": "info" } }` (ou `null`) — le
   * compteur de sa ligne dans la navigation.
   */
  pages: Array<{ nav: string; view: string; badge?: string }>;
  /** Ses emplacements hors de ses pages, un par lieu ; absent : aucun. */
  slots?: ViewSlot[];
  /** Les hôtes `https` d'où une vue peut tirer ses images (sans joker). */
  imageHosts: string[];
  /**
   * Une route bon marché qui rend `{ generation }` : l'app la relit toutes les
   * 10 s tant qu'une vue de l'extension est à l'écran ; la génération change →
   * toutes ses vues ouvertes se relisent.
   */
  generation: string | null;
}

export type ViewClient = "web" | "desktop" | "mobile" | "tv";
export type ViewScreen = "phone" | "wide";
