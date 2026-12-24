import { describe, expect, it } from "vitest";
import { readPluginViewsMeta, readViewDocument, type ViewNode } from "./index";

/** Une extension de recettes : rien ici ne parle de films ni de demandes. */
const source = { pluginId: "recettes", imageHosts: ["images.exemple.org"] };
const open = { id: "open", label: "Ouvrir", do: { kind: "view", path: "/views/recipe", params: { id: "7" } } };
const read = (node: Record<string, unknown>) =>
  readViewDocument({ contract: 1, title: "Recettes", body: [node] }, source)?.body[0] as ViewNode & Record<string, unknown>;

describe("les outils ajoutés au contrat des vues le 24/12", () => {
  it("un mur d'images, la part de couleurs et le parcours de chaque élément", () => {
    const list = read({
      kind: "list", thumb: "poster", look: "wall",
      items: [
        { id: "a", title: "Pain au levain", image: "/i/a.jpg", reveal: 0.4,
          journey: { steps: [{ label: "Pétrir", state: "done" }, { label: "Lever", state: "current" }, { label: "Cuire", state: "todo" }], hint: "Prêt vers 18 h" } },
        { id: "b", title: "Brioche", reveal: 7 },
      ],
    }) as Extract<ViewNode, { kind: "list" }>;
    expect(list.look).toBe("wall");
    expect(list.items[0].reveal).toBe(0.4);
    expect(list.items[0].journey?.steps.map((step) => step.state)).toEqual(["done", "current", "todo"]);
    expect(list.items[0].journey?.hint).toBe("Prêt vers 18 h");
    // Bornée ; et rien d'inventé pour un élément sans parcours.
    expect(list.items[1].reveal).toBe(1);
    expect(list.items[1]).not.toHaveProperty("journey");
  });

  it("un logo, une image de fond de sortie, des filtres en puces", () => {
    const carousel = read({ kind: "carousel", slides: [{ id: "a", title: "Noël", logo: "/i/logo.png" }] }) as Extract<ViewNode, { kind: "carousel" }>;
    expect(carousel.slides[0].logo?.url).toBe("/api/plugins/recettes/i/logo.png");
    const header = read({ kind: "header", title: "Noël", logo: { src: "https://images.exemple.org/l.png", alt: "Noël" } }) as Extract<ViewNode, { kind: "header" }>;
    expect(header.logo).toEqual({ url: "https://images.exemple.org/l.png", auth: false, alt: "Noël" });
    const calendar = read({ kind: "calendar", mode: "week", param: "d", value: "2026-12-24", title: "Semaine", events: [
      { id: "a", date: "2026-12-24", title: "Bûche", backdrop: "/i/fond.jpg", open },
    ] }) as Extract<ViewNode, { kind: "calendar" }>;
    expect(calendar.events[0].backdrop?.auth).toBe(true);
    const filters = read({ kind: "filters", look: "chips", sections: [{ title: "Durée", fields: [
      { key: "time", kind: "select", label: "Durée", options: [{ value: "short", label: "Courte" }] },
    ] }] }) as Extract<ViewNode, { kind: "filters" }>;
    expect(filters.look).toBe("chips");
  });

  it("un champ qui n'est pas posé, ou ne se lit pas, est ABSENT : un client d'avant lit la même vue qu'avant", () => {
    const list = read({ kind: "list", look: "mosaïque", items: [{ id: "a", title: "Tarte", reveal: "beaucoup", journey: { steps: [{ label: "Seule", state: "done" }] } }] });
    for (const key of ["look"]) expect(list).not.toHaveProperty(key);
    const [item] = (list as Extract<ViewNode, { kind: "list" }>).items;
    for (const key of ["reveal", "journey"]) expect(item).not.toHaveProperty(key);
    const header = read({ kind: "header", title: "Tarte", logo: "https://ailleurs.exemple.net/l.png", journey: "non" });
    for (const key of ["logo", "journey"]) expect(header).not.toHaveProperty(key);
    expect(read({ kind: "filters", look: "nuage", sections: [{ fields: [{ key: "q", kind: "search", label: "Chercher" }] }] })).not.toHaveProperty("look");
  });

  it("des emplacements hors de ses pages, et le compteur d'une ligne de navigation", () => {
    const meta = { contract: 1, pages: [{ nav: "/recettes", view: "/views/hub", badge: "/views/badge" }],
      slots: [{ place: "home", view: "/views/slot/home" }, { place: "home", view: "/views/autre" }, { place: "cuisine", view: "/views/x" }, { place: "title", view: "//ailleurs" }] };
    const read = readPluginViewsMeta(meta, ["/recettes"]);
    expect(read?.pages).toEqual([{ nav: "/recettes", view: "/views/hub", badge: "/views/badge" }]);
    expect(read?.slots).toEqual([{ place: "home", view: "/views/slot/home" }]);
    // Une extension d'avant : le bloc se lit comme avant, sans rien de plus.
    const before = readPluginViewsMeta({ contract: 1, pages: [{ nav: "/recettes", view: "/views/hub" }] }, ["/recettes"]);
    expect(before).toEqual({ contract: 1, pages: [{ nav: "/recettes", view: "/views/hub" }], imageHosts: [], generation: null });
  });
});
