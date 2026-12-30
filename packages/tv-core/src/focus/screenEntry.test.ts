import { describe, expect, it } from "vitest";
import {
  ARRIVAL_RAIL_IS_USER_MS,
  FOCUS_LOSS_MS,
  anchorHandsOver,
  closeArrival,
  closesArrival,
  holdsArrival,
  keepsAnchor,
  contentKeyOf,
  entryClaim,
  entryOrAnchor,
  focusHolderAfter,
  focusHolderGone,
  lastContentAfter,
  preferEntry,
  railHeldByArrival,
  railTakenByLoss,
  returnClaim,
  startArrival,
} from "./screenEntry";
import { forYouEntryKey, homeEntryKey, homeLoading, rowCardKey } from "./homeEntry";

describe("screenEntry — l'arrivée sur un écran", () => {
  it("la préférence suit l'entrée pendant l'arrivée : l'ancienne la perd, la nouvelle la reçoit", () => {
    let arrival = startArrival(0);
    const first = preferEntry(arrival, null);
    expect(first.change).toBeNull();
    arrival = first.arrival;
    const loaded = preferEntry(arrival, "status:primary");
    expect(loaded.change).toEqual({ unprefer: null, prefer: "status:primary" });
    const hero = preferEntry(loaded.arrival, "hero:primary");
    expect(hero.change).toEqual({ unprefer: "status:primary", prefer: "hero:primary" });
    expect(preferEntry(hero.arrival, "hero:primary").change).toBeNull();
  });

  it("une entrée nulle retire la préférence sans en poser", () => {
    const withHero = preferEntry(startArrival(0), "hero:primary").arrival;
    expect(preferEntry(withHero, null).change).toEqual({ unprefer: "hero:primary", prefer: null });
  });

  it("l'entrée se réclame pendant l'arrivée seulement, et si elle existe", () => {
    const arrival = startArrival(0);
    expect(entryClaim(arrival, "hero:primary")).toBe("hero:primary");
    expect(entryClaim(arrival, null)).toBeNull();
    expect(entryClaim(closeArrival(arrival).arrival, "hero:primary")).toBeNull();
  });

  it("le premier focus de contenu clôt l'arrivée, tout de suite", () => {
    expect(closesArrival(startArrival(1_000), false, 1_001)).toBe(true);
  });

  it("la navigation ne la clôt qu'après 600 ms depuis le PREMIER rendu", () => {
    const arrival = startArrival(1_000);
    expect(ARRIVAL_RAIL_IS_USER_MS).toBe(600);
    expect(closesArrival(arrival, true, 1_600)).toBe(false);
    expect(closesArrival(arrival, true, 1_601)).toBe(true);
  });

  it("un focus de la plateforme dans la navigation, pendant l'arrivée, ne l'ouvre pas", () => {
    const arrival = startArrival(1_000);
    expect(railHeldByArrival(arrival, 1_300)).toBe(true);
    expect(railHeldByArrival(arrival, 1_600)).toBe(true);
    // Passé le délai, c'est l'utilisateur : la navigation s'ouvre.
    expect(railHeldByArrival(arrival, 1_601)).toBe(false);
    // L'arrivée close (l'entrée atteinte), plus rien n'est retenu.
    expect(railHeldByArrival(closeArrival(arrival).arrival, 1_100)).toBe(false);
  });

  it("une arrivée close ne se clôt plus", () => {
    const closed = closeArrival(preferEntry(startArrival(0), "hero:primary").arrival);
    expect(closed.unprefer).toBe("hero:primary");
    expect(closesArrival(closed.arrival, false, 5)).toBe(false);
    expect(closeArrival(closed.arrival)).toEqual({ arrival: closed.arrival, unprefer: null });
    expect(preferEntry(closed.arrival, "resume:0").change).toBeNull();
  });

  it("l'élément qui tenait le focus disparaît : la navigation ne l'a pas gagné, la page le reprend", () => {
    const gone = () => false;
    // Le chargement qui rend la page, « Réessayer » qui laisse place au contenu, une carte retirée de sa liste.
    expect(railTakenByLoss({ key: "home:loading", releasedAt: 1_000 }, gone, 1_080)).toBe(true);
    expect(railTakenByLoss({ key: "status:primary", releasedAt: 1_000 }, gone, 1_000 + FOCUS_LOSS_MS)).toBe(true);
    // Démonté trop vite pour le dire : il le tenait encore.
    expect(railTakenByLoss({ key: "home:loading", releasedAt: null }, gone, 9_000)).toBe(true);
  });

  it("l'utilisateur parti dans la navigation y reste : ce qu'il a quitté est encore là", () => {
    // Pendant un chargement comme sur une page déjà là.
    expect(railTakenByLoss({ key: "home:loading", releasedAt: 1_000 }, (key) => key === "home:loading", 1_010)).toBe(false);
    expect(railTakenByLoss({ key: "resume:2", releasedAt: 1_000 }, () => true, 1_010)).toBe(false);
    // D'une entrée de la navigation à l'autre, pendant que la page change derrière.
    expect(railTakenByLoss({ key: "nav:Home", releasedAt: 1_000 }, (key) => key === "nav:Home", 1_010)).toBe(false);
    // Une entrée masquée depuis son menu s'en va : le focus passe à sa voisine, dans la navigation.
    expect(railTakenByLoss({ key: "nav:Library_1", releasedAt: 1_000 }, () => false, 1_010)).toBe(false);
  });

  it("lâché depuis longtemps (un panneau s'est ouvert entre-temps), ou jamais tenu : c'est l'utilisateur", () => {
    expect(railTakenByLoss({ key: "home:loading", releasedAt: 1_000 }, () => false, 1_001 + FOCUS_LOSS_MS)).toBe(false);
    expect(railTakenByLoss(null, () => false, 1_000)).toBe(false);
  });

  it("le voile hors ligne s'en va avec le focus : la page le reprend", () => {
    expect(railTakenByLoss(focusHolderGone(1_000), () => false, 1_090)).toBe(true);
  });

  it("le tenant suit le focus, et garde l'heure de son départ", () => {
    const held = focusHolderAfter(null, "hero:primary", true, 10);
    expect(held).toEqual({ key: "hero:primary", releasedAt: null });
    expect(focusHolderAfter(held, "hero:primary", false, 20)).toEqual({ key: "hero:primary", releasedAt: 20 });
    // Un départ annoncé après l'arrivée du suivant ne change rien.
    expect(focusHolderAfter({ key: "resume:0", releasedAt: null }, "hero:primary", false, 30)).toEqual({ key: "resume:0", releasedAt: null });
  });

  it("seul un focus hors de la navigation devient la dernière clé de contenu", () => {
    expect(lastContentAfter(null, "hero:primary", false)).toBe("hero:primary");
    expect(lastContentAfter("hero:primary", "nav:Home", true)).toBe("hero:primary");
  });

  it("la clé de contenu : la dernière si elle est montée, sinon l'entrée", () => {
    const mounted = new Set(["resume:2"]);
    const isMounted = (key: string) => mounted.has(key);
    expect(contentKeyOf("resume:2", "hero:primary", isMounted)).toBe("resume:2");
    expect(contentKeyOf("resume:9", "hero:primary", isMounted)).toBe("hero:primary");
    expect(contentKeyOf(null, null, isMounted)).toBeNull();
  });

  it("le retour réclame la clé de contenu, jamais au premier passage", () => {
    expect(returnClaim(true, "resume:2")).toBeNull();
    expect(returnClaim(false, "resume:2")).toBe("resume:2");
    expect(returnClaim(false, null)).toBeNull();
  });
});

describe("homeEntry — l'entrée de l'accueil et de « Pour vous »", () => {
  const home = { failed: false, loading: false, empty: false, hasHero: true, firstRowKey: "resume" };

  it("l'accueil : erreur → Réessayer, chargement ou vide → rien, héros → Lire, sinon la 1re carte", () => {
    expect(homeEntryKey({ ...home, failed: true, loading: true })).toBe("status:primary");
    // Le chargement tient le focus dans le contenu : la navigation ne se déplie pas.
    expect(homeEntryKey({ ...home, loading: true })).toBe("home:loading");
    expect(homeEntryKey({ ...home, empty: true })).toBe("status:anchor");
    expect(homeEntryKey(home)).toBe("hero:primary");
    expect(homeEntryKey({ ...home, hasHero: false })).toBe("resume:0");
    expect(homeEntryKey({ ...home, hasHero: false, firstRowKey: null })).toBeNull();
  });

  it("« Pour vous » : panneau avec bouton → lui, sans bouton → rien, tête → Lire, sinon la 1re carte", () => {
    const forYou = { status: null, hasHero: true, firstShelfKey: "shelf:a" };
    expect(forYouEntryKey({ ...forYou, status: { withAction: true } })).toBe("status:primary");
    expect(forYouEntryKey({ ...forYou, status: { withAction: false } })).toBe("status:anchor");
    expect(forYouEntryKey(forYou)).toBe("hero:primary");
    expect(forYouEntryKey({ ...forYou, hasHero: false })).toBe("shelf:a:0");
    expect(forYouEntryKey({ ...forYou, hasHero: false, firstShelfKey: null })).toBeNull();
  });

  it("la clé d'une carte de rangée", () => {
    expect(rowCardKey("library:abc", 3)).toBe("library:abc:3");
  });
});

describe("l'accueil se montre d'un bloc", () => {
  const ready = { failed: false, featuredSettled: true, resumeSettled: true, librariesSettled: true, heroPending: false, heroImagePending: false };

  it("charge tant qu'une source du héros, ou les bibliothèques, n'a pas répondu", () => {
    expect(homeLoading(ready)).toBe(false);
    // Les bibliothèques ont répondu, pas la reprise : avant, l'accueil se montrait — puis le héros s'insérait au-dessus.
    expect(homeLoading({ ...ready, resumeSettled: false })).toBe(true);
    expect(homeLoading({ ...ready, featuredSettled: false })).toBe(true);
    expect(homeLoading({ ...ready, librariesSettled: false })).toBe(true);
  });

  it("attend l'art du premier héros, mais jamais une erreur", () => {
    expect(homeLoading({ ...ready, heroPending: true })).toBe(true);
    expect(homeLoading({ ...ready, failed: true, featuredSettled: false, heroPending: true })).toBe(false);
  });

  it("attend aussi l'image du premier héros : son cadre ne paraît jamais vide", () => {
    expect(homeLoading({ ...ready, heroImagePending: true })).toBe(true);
    expect(homeLoading({ ...ready, failed: true, heroImagePending: true })).toBe(false);
  });
});

describe("les ancres : l'accueil qui se charge, une page sans rien à viser", () => {
  it("tient le focus sans clore l'arrivée ni compter comme contenu", () => {
    expect(holdsArrival("home:loading")).toBe(true);
    expect(holdsArrival("status:anchor")).toBe(true);
    expect(holdsArrival("status:primary")).toBe(false);
    expect(holdsArrival("hero:primary")).toBe(false);
    expect(holdsArrival("nav:Home")).toBe(false);
  });

  it("partie, elle rend l'arrivée au contenu ; mais qui a ouvert la barre entre-temps la garde", () => {
    const holder = focusHolderAfter(null, "status:anchor", true, 1_000);
    // Le contenu arrive, l'ancre se démonte : le focus tombé dans la barre n'est demandé par personne.
    expect(railTakenByLoss(holder, () => false, 5_000)).toBe(true);
    // L'ancre encore là : c'est GAUCHE qui y a mené.
    expect(railTakenByLoss(holder, (key) => key === "status:anchor", 5_000)).toBe(false);
    // La barre tenue par l'utilisateur : le contenu qui arrive ne reprend rien.
    expect(railTakenByLoss(focusHolderAfter(holder, "nav:Home", true, 6_000), () => false, 7_000)).toBe(false);
    const arrival = startArrival(1_000);
    expect(closesArrival(arrival, true, 6_000)).toBe(true);
  });
});

describe("une page à barre a toujours une cible", () => {
  const ANCHOR = "status:anchor";

  it("sans entrée, l'ancre ; l'arrivée la préfère et la réclame comme une entrée", () => {
    expect(entryOrAnchor(null)).toBe(ANCHOR);
    expect(entryOrAnchor("detail:primary")).toBe("detail:primary");
    expect(preferEntry(startArrival(0), entryOrAnchor(null)).change).toEqual({ unprefer: null, prefer: ANCHOR });
    expect(entryClaim(startArrival(0), entryOrAnchor(null))).toBe(ANCHOR);
  });

  it("reste tant qu'elle porte le focus, et part dès que le contenu l'a pris", () => {
    expect(keepsAnchor({ entryKey: ANCHOR, mounted: false, focusedKey: null })).toBe(true);
    expect(keepsAnchor({ entryKey: "detail:primary", mounted: true, focusedKey: ANCHOR })).toBe(true);
    expect(keepsAnchor({ entryKey: "detail:primary", mounted: true, focusedKey: "detail:primary" })).toBe(false);
    // La barre ouverte tient le focus : le contenu arrivé, l'ancre s'en va, on n'y monte jamais.
    expect(keepsAnchor({ entryKey: "detail:primary", mounted: true, focusedKey: "nav:Home" })).toBe(false);
    // Une page qui avait son contenu d'emblée n'en a jamais.
    expect(keepsAnchor({ entryKey: "detail:primary", mounted: false, focusedKey: null })).toBe(false);
  });

  it("passe la main au contenu, arrivée close ou non ; jamais à la place de la barre", () => {
    expect(anchorHandsOver("person:titles:0", ANCHOR)).toBe("person:titles:0");
    expect(anchorHandsOver("person:titles:0", "nav:Home")).toBeNull();
    expect(anchorHandsOver(ANCHOR, ANCHOR)).toBeNull();
  });
});
