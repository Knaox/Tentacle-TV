/**
 * Le PROFIL DE RENDU d'une plateforme de salon : ce que ses vues dessinent,
 * et comment, pour le même écran. Une table de données, lue une fois au
 * chargement par l'app (`apps/tv/src/redesign/render/renderProfile.ts`) —
 * jamais un `Platform.OS` épars dans les vues. La version allégée d'Android
 * TV (« Lite ») est une VARIANTE de son profil (`liteProfile.ts`), choisie par
 * le niveau de rendu de l'appareil : une ligne de plus, pas une chasse aux
 * conditions.
 *
 * Depuis « Mue TV » (30/12/2026), l'artefact dit ce que chaque téléviseur
 * dessine (`js/plateau.js`, le tableau des coûts), et la plupart de ses choix
 * valent partout : aucune ombre, aucun halo, un cadre blanc au focus, un seul
 * voile. Ne restent ici que les différences entre l'Apple TV et Android TV.
 */

export type RenderPlatform = "tvos" | "androidtv";

/** Comment se dessinent les lumières rondes (fond vivant, lueur d'un motif). */
export type LightRendering =
  /** Un disque SVG au dégradé radial, rastérisé petit puis agrandi. */
  | "svg"
  /** Un dégradé radial évalué par le GPU (vue native `TentacleGlowView`) :
   *  ni bitmap, ni rastérisation quand la couleur change. */
  | "shader";

/** Le style du mouvement (`motion` vrai) : les préréglages tels quels, ou
 *  BREFS — chaque ressort devient un fondu court, les durées sont bornées et
 *  ce qui accompagne seulement (une image qui se pose) se pose sans animer
 *  (`liteMotion`). */
export type MotionStyle = "full" | "brief";

/** Ce dont le fond prend la couleur. */
export type AmbientFollow =
  /** L'œuvre qui a le FOCUS : chaque pas d'une carte à l'autre change la
   *  lumière, en fondu. */
  | "focus"
  /** Rien : une seule lumière, la même sur tous les écrans, posée sans
   *  fondu — ni le focus, ni un chargement, ni l'arrivée des affiches, ni le
   *  passage d'un écran à l'autre ne la changent. */
  | "fixed";

/** Les dégradés doux (`SoftGradient`). */
export type GradientRendering =
  /** Tous les arrêts écrits. */
  | "smooth"
  /** Deux arrêts, calés sur le gros de la variation (`twoStopGradient`). */
  | "twoStop";

/** Le passage d'un écran à l'autre de la pile. */
export type PageTransition = "fade" | "cut";

/** Comment se dessine l'indicateur d'activité (`ActivityIndicator`). */
export type SpinnerRendering =
  /** Celui du système (UIActivityIndicatorView) : la référence. */
  | "system"
  /** Redessiné à l'identique de l'Apple TV (vue native `TentacleSpinnerView`,
   *  `activitySpinner`) : huit rayons, 20 images par seconde. */
  | "drawn";

export interface RenderProfile {
  /** Le mouvement de la refonte (ressorts, fondus) sur le fil d'interface.
   *  Faux : chaque animation se pose aussitôt. */
  motion: boolean;
  /** Les choses VIENNENT de quelque part (« Mue TV », `js/mouvement.js`) : un
   *  contenu monte morceau par morceau, un volet pousse la page en arrière, la
   *  barre la pousse à droite, l'affiche devient la fiche. Faux : un seul
   *  fondu, et rien ne se déplace. */
  travel: boolean;
  /** Les fondus suivent les IMAGES rendues : une image en retard (un montage
   *  qui retient le fil d'interface) n'avance la course que de deux images —
   *  le fondu se voit en entier au lieu d'être fini avant sa première image.
   *  Faux : l'horloge murale. */
  steadyMotion: boolean;
  /** Le verre natif du système (UIGlassEffect, tvOS 26) quand il existe.
   *  Faux : le verre dessiné, toujours. */
  nativeGlass: boolean;
  /** Le rendu des lumières rondes. */
  lights: LightRendering;
  /** Les images des CARTES demandées au serveur, en pixels : la largeur d'une
   *  vignette 16:9, la hauteur d'une affiche 2:3 (`CARD_ARTWORK`). */
  cardArtwork: CardArtworkSize;
  /** Les rangées d'une page montées par ÉCHELONS (`rowStaging`) : l'écran
   *  d'abord, le reste une part par image. Faux : tout d'un bloc. */
  stagedRows: boolean;
  /** Les cartes d'une liste qui change ENTIÈRE à chaque réponse (les
   *  résultats d'une frappe) gardent leurs vues : clées par leur PLACE, elles
   *  se redessinent avec le titre suivant au lieu d'être démontées et
   *  d'autres montées. Faux : clées par leur titre. */
  recycleResultCards: boolean;
  /** Ce qu'une liste en surimpression COUVRE (la grille sous les filtres)
   *  reste tel quel tant qu'elle est là, et se met à jour une fois effacée :
   *  chaque coche ne redessine que la liste. Mesuré sur la Shield : une coche
   *  refaisait toute la grille cachée (2 600 composants, fil JS bloqué
   *  jusqu'à 400 ms) — la coche tardait, et un second OK s'ajoutait au
   *  premier. Faux : le dessous suit chaque geste. */
  holdUnderPanels: boolean;
  /** Les pixels de l'interface par point : l'échelle à laquelle se demandent
   *  les images taillées « au double des points » (fiche, panneau, portraits).
   *  2 sur l'Apple TV 4K ; 1 sur Android TV, rendue en 1080p. */
  imageScale: number;
  /** L'indicateur d'activité. */
  spinner: SpinnerRendering;
  /** Ce qui est hors de l'écran sort de la liste d'affichage (pistes de cartes,
   *  sections — vues natives `TentacleCullTrack`, `TentacleFocusSection`) :
   *  monté et focalisable, le RenderThread ne le parcourt plus. */
  cullOffscreen: boolean;
  /** Le recul des voisines d'une carte joué par la piste native
   *  (`TentacleCullTrack` → `RowRecede`) plutôt que par Reanimated, carte par
   *  carte, sur le fil d'interface. */
  nativeRecede: boolean;
  /** Le style du mouvement. */
  motionStyle: MotionStyle;
  /** Ce que le fond suit : la carte focalisée, ou rien (fond fixe). */
  ambientFollow: AmbientFollow;
  /** Les dégradés doux. */
  gradients: GradientRendering;
  /** Le passage d'un écran à l'autre. */
  pageTransition: PageTransition;
}

export interface CardArtworkSize {
  landscapeWidth: number;
  posterHeight: number;
}

/**
 * La taille des images des cartes, par plateforme :
 * - Apple TV : les trois quarts des pixels de la dalle 4K (deux par point) —
 *   une affiche de rangée fait 420 points, une vignette 414 ;
 * - Android TV : l'interface y est rendue en 1080p (un pixel par point — la
 *   Shield agrandit l'image entière vers la dalle 4K) : la carte à un pixel par
 *   point, un vingtième de plus, et rien au-delà — rien n'y grossit au focus.
 *   Autant d'octets en moins à décoder, à garder en mémoire et à envoyer au
 *   GPU — l'envoi des textures est la part qui débordait d'une image au
 *   défilement (banc `android-perf`).
 * La taille « Grande » demande davantage (`cards/cardSize` `cardArtworkFor`).
 */
const CARD_ARTWORK: Readonly<Record<RenderPlatform, CardArtworkSize>> = {
  tvos: { landscapeWidth: 640, posterHeight: 640 },
  androidtv: { landscapeWidth: 432, posterHeight: 440 },
};

export const RENDER_PROFILES: Readonly<Record<RenderPlatform, Readonly<RenderProfile>>> = {
  tvos: {
    motion: true,
    travel: true,
    steadyMotion: false,
    nativeGlass: true,
    lights: "svg",
    cardArtwork: CARD_ARTWORK.tvos,
    stagedRows: false,
    recycleResultCards: false,
    holdUnderPanels: false,
    imageScale: 2,
    spinner: "system",
    cullOffscreen: false,
    nativeRecede: false,
    motionStyle: "full",
    ambientFollow: "focus",
    gradients: "smooth",
    pageTransition: "fade",
  },
  // Android 11 (Shield TV Pro, Tegra X1+) : rien ne floute, un volet est un aplat.
  androidtv: {
    motion: true,
    travel: false,
    // Monter ce qui paraît retient le fil d'interface de la Shield 100 à
    // 400 ms : à l'horloge murale, un fondu de 140 ms y était fini avant sa
    // première image (la pilule du décompte qui apparaît d'un coup).
    steadyMotion: true,
    nativeGlass: false,
    lights: "shader",
    cardArtwork: CARD_ARTWORK.androidtv,
    // Le fil UI de la Shield ne crée pas 2 400 vues dans une image (`rowStaging`).
    stagedRows: true,
    // Une frappe remplace ~25 cartes : les monter retenait le fil UI de la
    // Shield 100 à 150 ms (275 vues créées, banc « recherche-frappe »).
    recycleResultCards: true,
    // Une coche dans une liste de filtres refaisait la grille cachée dessous.
    holdUnderPanels: true,
    imageScale: 1,
    // L'indicateur système d'Android est un autre dessin (un arc Material) :
    // celui de l'Apple TV, redessiné (`activitySpinner`).
    spinner: "drawn",
    // Le RenderThread de la Shield parcourt tout l'arbre à chaque image
    // (React Native ne rogne rien) : ~16 ms à l'accueil, dont l'essentiel hors
    // de l'écran (trace Skia, 2026-10-05).
    cullOffscreen: true,
    // Une vingtaine de cartes reculent à chaque pas vertical : ~4 ms de fil
    // d'interface par image sur la Shield, quand Reanimated les animait.
    nativeRecede: true,
    motionStyle: "full",
    ambientFollow: "focus",
    gradients: "smooth",
    pageTransition: "fade",
  },
};

/** Le profil d'une plateforme ; une plateforme inconnue reçoit le plus sobre
 *  (celui d'Android TV, qui ne suppose aucun effet natif). */
export function renderProfileOf(platform: string): Readonly<RenderProfile> {
  return platform === "tvos" ? RENDER_PROFILES.tvos : RENDER_PROFILES.androidtv;
}
