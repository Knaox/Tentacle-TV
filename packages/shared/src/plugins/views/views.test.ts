import { describe, expect, it } from "vitest";
import {
  isUnderPluginRoot, readActionResult, readPluginViewsMeta, readViewDocument, viewRequestUrl, type ViewNode,
} from "./index";
import { ADMIN_VIEW, HUB_VIEW, REQUESTS_VIEW } from "./testing/viewFixtures";

const sillon = { pluginId: "sillon", imageHosts: ["image.tmdb.org"] };
const kinds = (nodes: ViewNode[]) => nodes.map((node) => node.kind);
const nodeOf = <K extends ViewNode["kind"]>(nodes: ViewNode[] | undefined, kind: K) =>
  nodes?.find((node): node is Extract<ViewNode, { kind: K }> => node.kind === kind);

describe("une vue d'extension, lue", () => {
  it("« Mes demandes » se lit en entier ; ses images passent par la racine de l'extension", () => {
    const view = readViewDocument(REQUESTS_VIEW, sillon);
    expect(view?.refreshMs).toBe(10000);
    expect(view?.state).toEqual({ status: "pending" });
    expect(kinds(view?.body ?? [])).toEqual(["tabs", "list"]);
    const list = nodeOf(view?.body, "list");
    expect(list?.items[0].image).toEqual({ url: "/api/plugins/sillon/images/cover/op-1.jpg", auth: true, alt: null });
    expect(list?.items[1].image).toEqual({ url: "https://image.tmdb.org/t/p/w300/x.jpg", auth: false, alt: "Pochette" });
    expect(list?.items[0].progress).toEqual({ value: 0.4, label: "40 %", tone: "neutral", etaSec: 120, at: 1794600000000 });
    expect(list?.items[1].progress).toMatchObject({ value: null, etaSec: null, at: null });
    expect(list?.items[0].primary?.id).toBe("retry");
    expect(kinds(list?.items[0].detail ?? [])).toEqual(["facts"]);
    expect(list?.select?.actions.map((action) => action.id)).toEqual(["cancelAll"]);
    expect(list?.more).toEqual({ path: "/views/requests/more", params: { cursor: "c2" } });
  });

  it("une image d'un hôte que le manifeste ne déclare pas n'est pas dessinée", () => {
    const list = nodeOf(readViewDocument(REQUESTS_VIEW, { pluginId: "sillon", imageHosts: [] })?.body, "list");
    expect(list?.items[1].image).toBeNull();
  });

  it("un secret ne redescend jamais : seulement qu'il est posé", () => {
    const section = nodeOf(readViewDocument(ADMIN_VIEW, sillon)?.body, "section");
    const form = nodeOf(section?.children, "form");
    expect(form?.fields.find((field) => field.key === "apiKey")).toMatchObject({ kind: "secret", value: null, secretSet: true });
    expect(form?.fields.find((field) => field.key === "quality")?.options[1]).toMatchObject({ disabled: true, hint: "Déconseillé" });
  });

  it("un formulaire à qui un champ manque disparaît en entier ; le reste de la vue demeure", () => {
    const broken = structuredClone(ADMIN_VIEW) as { body: Array<{ kind: string; children?: Array<{ kind: string; fields?: unknown[] }> }> };
    broken.body[3].children?.[0].fields?.push({ key: "x", kind: "inconnu", label: "X" });
    const section = nodeOf(readViewDocument(broken, sillon)?.body, "section");
    expect(kinds(section?.children ?? [])).toEqual(["steps", "facts"]);
  });

  it("le tableau aligne une cellule par colonne ; un champ de cellule enregistre aussitôt", () => {
    const table = nodeOf(readViewDocument(ADMIN_VIEW, sillon)?.body, "table");
    expect(table?.columns.map((column) => column.align)).toEqual(["start", "start", "end"]);
    expect(table?.rows[0].cells).toHaveLength(3);
    expect(table?.rows[0].cells[1].control?.change?.do).toMatchObject({ kind: "call", path: "/admin/rights/{userId}" });
    expect(table?.rows[1].cells).toEqual([0, 1, 2].map(() => ({ text: null, badge: null, control: null })));
  });

  it("une confirmation en feuille garde ses champs ; illisible, elle retire le geste", () => {
    const grid = nodeOf(readViewDocument(HUB_VIEW, sillon)?.body, "grid");
    const remove = grid?.items[0].actions.find((action) => action.id === "delete");
    expect(remove?.confirm?.fields.map((field) => field.key)).toEqual(["seasons", "files"]);
    const view = readViewDocument(
      { contract: 1, title: "T", body: [{ kind: "actions", items: [{ id: "a", label: "A", confirm: { text: "sans titre" }, do: { kind: "refresh" } }, { id: "b", label: "B", do: { kind: "refresh" } }] }] },
      sillon,
    );
    expect(nodeOf(view?.body, "actions")?.items.map((action) => action.id)).toEqual(["b"]);
  });

  it("un geste dont un `{clé}` n'a pas de valeur n'existe pas", () => {
    const view = readViewDocument(
      { contract: 1, title: "T", body: [{ kind: "actions", items: [{ id: "a", label: "A", do: { kind: "call", method: "POST", path: "/x/{id}" } }, { id: "b", label: "B", do: { kind: "refresh" } }] }] },
      sillon,
    );
    expect(view?.body[0]).toMatchObject({ kind: "actions", items: [{ id: "b" }] });
  });

  it("le hub : carrousel, filtres en sections, grille à sujets, calendrier, note, en-tête, texte replié", () => {
    const view = readViewDocument(HUB_VIEW, { pluginId: "seer", imageHosts: ["image.tmdb.org"] });
    expect(kinds(view?.body ?? [])).toEqual(["carousel", "filters", "grid", "calendar", "rating", "header", "text"]);
    const filters = nodeOf(view?.body, "filters");
    expect(filters?.sections.map((section) => section.title)).toEqual([null, "Plateformes", "Note"]);
    expect(filters?.sections[0].fields[0].debounceMs).toBe(220);
    expect(filters?.sections[2].fields[1].value).toEqual([1990, 2020]);
    expect(filters?.sections[1].fields[0].options[0].image?.url).toBe("/api/plugins/seer/logos/8.png");
    const grid = nodeOf(view?.body, "grid");
    expect(grid?.items[0]).toMatchObject({ subject: "movie:603", rating: 8.2, band: { label: "Demandé", value: 0.5 } });
    expect(grid?.items[0].primary?.do).toEqual({ kind: "title", act: "trailer", title: "movie:603" });
    expect(nodeOf(view?.body, "calendar")).toMatchObject({ mode: "week", prev: "2026-W45", events: [{ time: "21:00" }] });
  });

  it("refuse un document d'un autre contrat, sans titre ou sans corps", () => {
    expect(readViewDocument({ ...REQUESTS_VIEW, contract: 2 }, sillon)).toBeNull();
    expect(readViewDocument({ ...REQUESTS_VIEW, title: "  " }, sillon)).toBeNull();
    expect(readViewDocument({ ...REQUESTS_VIEW, body: [{ kind: "html", html: "<script>" }] }, sillon)).toBeNull();
  });

  it("une liste trop longue s'arrête à 200 éléments ; le budget de 1 500 nœuds arrête tout", () => {
    const items = (count: number) => Array.from({ length: count }, (_, index) => ({ id: `i${index}`, title: `Titre ${index}` }));
    const view = readViewDocument({ contract: 1, title: "T", body: [{ kind: "list", items: items(300) }] }, sillon);
    expect(nodeOf(view?.body, "list")?.items).toHaveLength(200);
    const many = readViewDocument({ contract: 1, title: "T", body: Array.from({ length: 10 }, () => ({ kind: "list", items: items(200) })) }, sillon);
    const total = (many?.body ?? []).reduce((sum, node) => sum + (node.kind === "list" ? node.items.length + 1 : 1), 0);
    expect(total).toBe(1500);
  });
});

describe("la borne : rien ne sort de /api/plugins/<id>/", () => {
  it("remplit un gabarit par segments entiers, le reste en requête triée", () => {
    expect(viewRequestUrl("sillon", "/music/pending/{operationId}/retry", { operationId: "op:1", z: "2", a: "x y" }))
      .toBe("/api/plugins/sillon/music/pending/op%3A1/retry?a=x+y&z=2");
  });

  it.each([["."], [".."], ["a/b"], ["%2e%2e"], [""], ["a\\b"]])("refuse la valeur %j", (value) => {
    expect(viewRequestUrl("sillon", "/x/{id}", { id: value })).toBeNull();
  });

  it("refuse un gabarit qui n'est pas un chemin sûr", () => {
    for (const template of ["x", "/a//b", "/a/../b", "/a?b", "https://pirate/x", "//pirate", "/a/{1x}"]) {
      expect(viewRequestUrl("sillon", template, {})).toBeNull();
    }
  });

  it("la garde du serveur : sous la racine de SON extension, sans segment de remontée", () => {
    expect(isUnderPluginRoot("sillon", "/api/plugins/sillon/views/requests?lang=fr")).toBe(true);
    expect(isUnderPluginRoot("sillon", "/api/plugins/sillon/music/pending/op%3A1")).toBe(true);
    for (const url of [
      "/api/plugins/sillon", "/api/plugins/sillonx/a", "/api/plugins/seer/a", "/api/admin/users",
      "/api/plugins/sillon/../../admin", "/api/plugins/sillon/a/%2e%2e/b", "/api/plugins/sillon/a%2Fb", "/api/plugins/sillon//a",
    ]) {
      expect(isUnderPluginRoot("sillon", url), url).toBe(false);
    }
  });
});

describe("la réponse d'un geste, et le manifeste", () => {
  it("lit ok, message, ton, vignette, code d'échec, suite et vue à ouvrir", () => {
    expect(readActionResult({ ok: true, message: "C'est parti", tone: "info", image: "/p/1.jpg", after: "close", open: { path: "/views/x", params: { id: "1" } } }, true, sillon))
      .toEqual({ ok: true, message: "C'est parti", tone: "info", image: { url: "/api/plugins/sillon/p/1.jpg", auth: true, alt: null }, error: null, after: "close", open: { path: "/views/x", params: { id: "1" }, as: "page" } });
    expect(readActionResult({ ok: true }, false, sillon)).toMatchObject({ ok: false });
    expect(readActionResult("pas du json", true, sillon)).toEqual({ ok: true, message: null, tone: null, image: null, error: null, after: null, open: null });
  });

  it("une page de vue n'existe que si la navigation la porte ; la génération est une route sûre", () => {
    const meta = readPluginViewsMeta(
      { contract: 1, pages: [{ nav: "/music/requests", view: "/views/requests" }, { nav: "/inconnue", view: "/views/x" }], imageHosts: ["image.tmdb.org", "*.evil.com"], generation: "/sync/state" },
      ["/music/requests", "/admin/plugins/sillon"],
    );
    expect(meta).toEqual({ contract: 1, pages: [{ nav: "/music/requests", view: "/views/requests" }], imageHosts: ["image.tmdb.org"], generation: "/sync/state" });
    expect(readPluginViewsMeta({ contract: 1, pages: [] }, [])).toBeNull();
  });
});
