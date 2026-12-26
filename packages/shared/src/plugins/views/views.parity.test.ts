/**
 * Parité du CONTRAT DES VUES avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/views/`) : mêmes entrées, même
 * lecture — cas communs `core/parity/extensions/view*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { readActionResult, readMorePage, readPluginViewsMeta, readViewDocument } from "./index";
import { isUnderPluginRoot, viewRequestUrl } from "./viewPath";
import { VIEW_ADDITIVES } from "./testing/viewAdditives";
import { ADMIN_VIEW, HUB_VIEW, REQUESTS_VIEW } from "./testing/viewFixtures";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));
const HOSTS = ["image.tmdb.org"];

/** Des variantes cassées, une à la fois, d'un petit document. */
const small = (node: unknown) => ({ contract: 1, title: "Vue", body: [node] });
const BROKEN_NODES: unknown[] = [
  { kind: "text", text: "  Bonjour\u0007  le\tmonde \n\n second ", style: "heading", tone: "danger", clamp: 3 },
  { kind: "text", text: "Repli", clamp: 21 },
  { kind: "text", text: "😀".repeat(2001) + "fin" },
  { kind: "text", text: "\u0000\u0001" },
  { kind: "section", title: "Titre", collapsed: true, children: [{ kind: "divider" }, { kind: "nope" }, 4] },
  { kind: "columns", children: [{ kind: "divider" }, { kind: "divider" }, { kind: "divider" }, { kind: "divider" }, { kind: "divider" }] },
  { kind: "tabs", param: "t", tabs: [{ value: "a", label: "A" }] },
  { kind: "tabs", param: "1t", tabs: [{ value: "a", label: "A" }, { value: "b", label: "B" }] },
  { kind: "tabs", param: "t", style: "segmented", selected: "z", tabs: [{ value: "a", label: "A" }, { value: "b", label: "B", badge: { label: "3", tone: "rose" } }] },
  { kind: "list", items: [{ id: "a", title: "A" }, { id: "a", title: "Doublon" }, { id: "b c", title: "Espace" }, { id: "c", title: "" }] },
  { kind: "list", items: [{ id: "a", title: "A", controls: [{ key: "k", kind: "toggle", label: "K" }], progress: { value: 2, etaSec: 10, at: 1.5 }, detail: [{ kind: "divider" }, { kind: "nope" }], primary: { id: "p", label: "P", do: { kind: "refresh" } }, subject: "tv:01" }] },
  { kind: "grid", layout: "wide", row: "oui", total: 1.5, items: [{ id: "x", title: "X", rating: 11, subject: "movie:0", image: "/a/../b.jpg", band: { label: "", tone: "info" } }] },
  { kind: "grid", layout: "round", row: true, total: 3, items: [{ id: "x", title: "X", rating: 0, subject: "tv:42", image: "/img/x.webp?w=300&h=450", band: { label: "En cours", value: 1.4 }, lines: ["a", "", "b", "c", "d"] }], select: { actions: [{ id: "r", label: "R", do: { kind: "refresh" } }] }, seeAll: { id: "all", label: "Tout", do: { kind: "view", path: "/all", as: "drawer" } } },
  { kind: "calendar", mode: "year", param: "m", value: "2026-11", title: "Novembre", events: [] },
  { kind: "calendar", mode: "month", param: "m", value: "2026-02", title: "Février", prev: "2026-01", next: "bad value!", events: [{ id: "e", date: "2026-02-31", time: "24:00", title: "E", tone: "danger" }, { id: "f", date: "2026-2-1", title: "F" }, { id: "g", date: "2026-02-03", time: "09:30", title: "G", logos: [{ label: "Netflix", image: "https://image.tmdb.org/n.png" }, { image: "/x.png" }] }] },
  { kind: "carousel", slides: [{ id: "s", title: "S", backdrop: "https://evil.com/b.jpg", poster: "/p.jpg", actions: [{ id: "a", label: "A", do: { kind: "title", act: "play", title: "tv:1" } }, { id: "b", label: "B", do: { kind: "title", act: "fly", title: "tv:1" } }] }, { id: "s", title: "Doublon" }] },
  { kind: "carousel", slides: [] },
  { kind: "table", columns: [{ key: "a", label: "A", align: "end" }, { key: "1b", label: "B" }], rows: [{ id: "r", cells: ["x", { text: "y", control: { key: "k", kind: "toggle", label: "K" } }] }, { id: "r", cells: [] }] },
  { kind: "table", columns: [] },
  { kind: "filters", resultCount: -1, live: true, sections: [{ fields: [{ key: "q", kind: "search", label: "Q", debounceMs: 2001 }] }, { fields: [{ key: "q", kind: "search", label: "Encore" }] }, { fields: [{ key: "r", kind: "range", label: "R", min: 5, max: 1, value: [1, 2] }] }] },
  { kind: "filters", sections: [{ title: "Note", fields: [{ key: "s", kind: "slider", label: "S", min: 0, max: 10, value: 11 }, { key: "y", kind: "range", label: "Y", min: 1900, max: 2030, value: [2020, 1990] }] }] },
  { kind: "rating", value: 3, min: 1, max: 5, step: 1, submit: { id: "s", label: "S", do: { kind: "call", method: "PUT", path: "/r" } } },
  { kind: "rating", value: 12, submit: { id: "s", label: "S", do: { kind: "view", path: "/v" } } },
  { kind: "rating", min: 5, max: 5, submit: { id: "s", label: "S", do: { kind: "call", method: "PUT", path: "/r" } } },
  { kind: "form", id: "f", fields: [{ key: "a", kind: "text", label: "A" }, { key: "a", kind: "text", label: "Doublon" }], submit: { id: "s", label: "S", do: { kind: "call", method: "POST", path: "/f" } } },
  { kind: "form", id: "f", fields: [{ key: "a", kind: "multiselect", label: "A", value: ["y", "zz"], options: [{ value: "x", label: "X" }, { value: "y", label: "Y" }] }], submit: { id: "s", label: "S", do: { kind: "call", method: "POST", path: "/f", body: { fixe: 1, liste: ["a"], objet: { a: 1 }, "1bad": true } } } },
  { kind: "filters", fields: [{ key: "q", kind: "text", label: "Q" }] },
  { kind: "notice", tone: "success", text: "Fait", actions: [{ id: "x", label: "X", do: { kind: "external", url: "javascript:alert(1)" } }] },
  { kind: "stats", items: [{ label: "A", value: "1" }, { label: "B" }] },
  { kind: "facts", rows: [] },
  { kind: "progress", value: 1.7, label: "Plus que plein" },
  { kind: "progress", value: "0.5" },
  { kind: "steps", items: [{ title: "Un", state: "done" }, { title: "Deux", state: "inconnu" }] },
  { kind: "code", text: "docker logs tentacle", copy: true },
  { kind: "image", image: { src: "https://evil.com/x.png" } },
  { kind: "image", image: "/music/art/wd/Foo%20Bar%28x%29.jpg/250?ar=Daft%20Punk&al=Discovery%20(Deluxe)" },
  { kind: "image", image: "/music/art/rg/a~b!c'd(e)*f/500" },
  { kind: "image", image: "/music/%2e%2e/admin" },
  { kind: "image", image: "/music/%2E./admin" },
  { kind: "image", image: "/music/.%2e/admin" },
  { kind: "image", image: "/a%2fb.jpg" },
  { kind: "image", image: "/a/%zz.jpg" },
  { kind: "image", image: "/a/b%2" },
  { kind: "image", image: "/a/b.jpg?x=<y>" },
  { kind: "image", image: { src: "https://image.tmdb.org/x.png", alt: "  Alt  " }, caption: "Légende" },
  { kind: "actions", items: [
    { id: "a", label: "A", do: { kind: "open", target: { kind: "item", id: "abc123" } } },
    { id: "b", label: "B", do: { kind: "open", target: { kind: "page", path: "/music/requests" } } },
    { id: "c", label: "C", do: { kind: "copy", text: "texte" } },
    { id: "d", label: "D", do: { kind: "state", set: { tab: "x" } } },
    { id: "g", label: "G", do: { kind: "open", target: { kind: "title", title: "movie:603" } } },
    { id: "h", label: "H", do: { kind: "open", target: { kind: "page", path: "/discover", params: { media: "movie:603" } } } },
    { id: "i", label: "I", confirm: { title: "Sûr ?", confirm: "Oui", fields: [{ key: "files", kind: "toggle", label: "Fichiers" }] }, do: { kind: "refresh" } },
    { id: "l", label: "L", confirm: { title: "Oublier ?", confirm: "Oublier", fields: [] }, do: { kind: "refresh" } },
    { id: "m", label: "M", confirm: { title: "Sûr ?", confirm: "Oui", fields: null }, do: { kind: "refresh" } },
    { id: "j", label: "J", confirm: { title: "Sûr ?", confirm: "Oui", fields: [{ key: "s", kind: "secret", label: "S" }] }, do: { kind: "refresh" } },
    { id: "k", label: "K", confirm: null, do: { kind: "call", method: "POST", path: "/k", body: { nums: [1, 2.5], mixed: [1, "a"], empty: [] } } },
    { id: "e", label: "E", do: { kind: "state", set: {} } },
    { id: "f", label: "F", do: { kind: "external", url: "http://lidarr:8686/settings" } },
    { id: "a", label: "Doublon", do: { kind: "refresh" } },
  ] },
  { kind: "empty", icon: "inexistante", title: "Rien" },
  { kind: "divider", extra: true },
  { kind: "header", title: "Un titre", image: "/p.jpg", meta: ["a", "", "b"], badges: [{ label: "x" }, { label: "y" }, { label: "z" }, { label: "w" }, { label: "v" }] },
];

/** L'administration d'une extension en lignes groupées (additif du 29/11 : `section.look`, `header.icon`, trois icônes). */
const SETTINGS_VIEW = {
  contract: 1, title: "Vigie", body: [
    { kind: "header", title: "Vigie", subtitle: "Demandes", icon: "compass", badges: [{ label: "Connecté", tone: "success" }] },
    { kind: "tabs", param: "tab", style: "segmented", tabs: [{ value: "settings", label: "Réglages", icon: "sliders" }, { value: "overview", label: "Vue", icon: "grid" }, { value: "services", label: "Services", icon: "plug" }] },
    { kind: "section", title: "Connexion", subtitle: "La phrase sous le groupe", look: "settings", children: [
      { kind: "list", items: [{ id: "a", title: "Jellyseerr", icon: "link", badges: [{ label: "Répond", tone: "success" }], open: { id: "o", label: "Ouvrir", do: { kind: "view", path: "/views/admin/connection", as: "sheet" } } }] },
    ] },
    { kind: "section", title: "Autre", look: "carte", children: [{ kind: "divider" }] },
    { kind: "section", title: "Lidarr", subtitle: "Quatre étapes", look: "card", children: [{ kind: "divider" }] },
  ],
};

const DEEP = (depth: number): unknown => (depth === 0 ? { kind: "divider" } : { kind: "section", children: [DEEP(depth - 1)] });

describe("contrat des vues — parité", () => {
  parityCases(
    "extensions/viewDocument.cases.json",
    [...named([
      { raw: REQUESTS_VIEW, pluginId: "sillon", imageHosts: HOSTS },
      { raw: REQUESTS_VIEW, pluginId: "sillon", imageHosts: [] },
      { raw: ADMIN_VIEW, pluginId: "sillon", imageHosts: HOSTS },
      { raw: HUB_VIEW, pluginId: "seer", imageHosts: HOSTS },
      { raw: { ...REQUESTS_VIEW, contract: 2 }, pluginId: "sillon", imageHosts: [] },
      { raw: { ...REQUESTS_VIEW, refreshMs: 1999 }, pluginId: "sillon", imageHosts: [] },
      { raw: { ...REQUESTS_VIEW, refreshMs: 7500.5, state: { ok: "x", "2bad": "y", long: "z".repeat(201), n: 3, client: "tv", tz: "Europe/Paris", origin: "https://tentacle.test" } }, pluginId: "sillon", imageHosts: [] },
      { raw: small(DEEP(5)), pluginId: "p", imageHosts: [] },
      { raw: small(DEEP(7)), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "list", items: Array.from({ length: 210 }, (_, index) => ({ id: `i${index}`, title: `T${index}` })) }), pluginId: "p", imageHosts: [] },
      ...BROKEN_NODES.map((node) => ({ raw: small(node), pluginId: "p", imageHosts: HOSTS })),
      { raw: null, pluginId: "p", imageHosts: [] },
      { raw: [REQUESTS_VIEW], pluginId: "p", imageHosts: [] },
      // `open` du document : la vue à ouvrir à l'arrivée (feuille par défaut), et la clé réservée `fresh`.
      { raw: { ...small({ kind: "divider" }), open: { path: "/views/title", params: { title: "movie:603", n: 3 } } }, pluginId: "p", imageHosts: [] },
      { raw: { ...small({ kind: "divider" }), open: { path: "/views/person", as: "page" }, state: { fresh: "1", ok: "x" } }, pluginId: "p", imageHosts: [] },
      { raw: { ...small({ kind: "divider" }), open: { path: "/../admin", as: "sheet" } }, pluginId: "p", imageHosts: [] },
      { raw: { ...small({ kind: "divider" }), open: "/views/title" }, pluginId: "p", imageHosts: [] },
      // `thumb` d'une liste et `style` d'un bloc de gestes : lus, sinon leur défaut.
      { raw: small({ kind: "list", thumb: "poster", items: [{ id: "a", title: "A" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "list", thumb: "ovale", items: [{ id: "a", title: "A" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "actions", style: "tiles", items: [{ id: "a", label: "A", icon: "film", do: { kind: "refresh" } }] }), pluginId: "p", imageHosts: [] },
      // L'icône d'un onglet et le surtitre d'une diapositive : lus, sinon rien (une icône inconnue, un surtitre trop long).
      // L'icône d'une section et celle du bandeau d'une case.
      { raw: small({ kind: "section", title: "Vos demandes", icon: "inbox", children: [{ kind: "divider" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "grid", items: [{ id: "a", title: "A", band: { label: "Demandé", tone: "info", icon: "clock" } }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "tabs", param: "tab", sticky: true, tabs: [{ value: "a", label: "A" }, { value: "b", label: "B" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "tabs", param: "tab", tabs: [{ value: "a", label: "A", icon: "compass" }, { value: "b", label: "B", icon: "fusee" }, { value: "c", label: "C", icon: "layers" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "carousel", slides: [{ id: "s", title: "S", eyebrow: "Tendance cette semaine" }, { id: "t", title: "T", eyebrow: "x".repeat(61) }] }), pluginId: "p", imageHosts: [] },
      // Vague 4G : pastilles et place d'un outil, icône d'une pastille, surtitre d'un en-tête, état d'une bascule,
      // fond d'une case, largeur d'un document, état vide servi sous la forme LUE.
      { raw: small({ kind: "tabs", param: "s", style: "pills", align: "end", tabs: [{ value: "a", label: "A", badge: { label: "3", tone: "info", icon: "clock" } }, { value: "b", label: "B", badge: { label: "0", icon: "fusee" } }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "tabs", param: "s", style: "puces", align: "milieu", tabs: [{ value: "a", label: "A" }, { value: "b", label: "B" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "filters", align: "end", live: false, sections: [{ title: "Tri", fields: [{ key: "sort", kind: "select", label: "Tri", options: [{ value: "a", label: "A" }] }] }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "header", eyebrow: "Meilleur résultat", title: "Dune", badges: [{ label: "Demandé", tone: "info", icon: "clock" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "header", eyebrow: "x".repeat(61), title: "Long" }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "grid", items: [{ id: "a", title: "A", image: "/p.jpg", backdrop: "/b.jpg", actions: [{ id: "w", label: "W", pressed: true, do: { kind: "title", act: "watchlist", title: "movie:1" } }, { id: "l", label: "L", pressed: "oui", do: { kind: "title", act: "like", title: "movie:1" } }, { id: "m", label: "M", pressed: false, do: { kind: "refresh" } }] }] }), pluginId: "p", imageHosts: [] },
      { raw: { ...small({ kind: "divider" }), width: "narrow" }, pluginId: "p", imageHosts: [] },
      { raw: { ...small({ kind: "divider" }), width: "geante" }, pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "empty", empty: { icon: "calendar", title: "Rien de prévu", text: "Plus tard.", action: { id: "all", label: "Tout", do: { kind: "refresh" } } } }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "empty", empty: "x", title: "À plat" }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "list", items: [{ id: "a", title: "A", badges: [{ label: "Demandé", tone: "brand", icon: "clock" }, { label: "Rose", tone: "rose" }] }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "columns", aside: true, children: [{ kind: "divider" }, { kind: "divider" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "columns", aside: true, children: [{ kind: "divider" }] }), pluginId: "p", imageHosts: [] },
      { raw: small({ kind: "columns", aside: "oui", children: [{ kind: "divider" }, { kind: "divider" }] }), pluginId: "p", imageHosts: [] },
      { raw: SETTINGS_VIEW, pluginId: "seer", imageHosts: [] },
      // La vignette 16:9 d'une liste.
      { raw: small({ kind: "list", thumb: "wide", items: [{ id: "a", title: "A" }] }), pluginId: "p", imageHosts: [] },
    ]), ...VIEW_ADDITIVES],
    ({ raw, pluginId, imageHosts }) => readViewDocument(raw, { pluginId, imageHosts }),
  );
  parityCases(
    "extensions/viewRequestUrl.cases.json",
    named([
      ["/views/requests", { lang: "fr", client: "web", status: "pending" }],
      ["/music/pending/{operationId}/retry", { operationId: "op-1" }],
      ["/music/pending/{operationId}", { operationId: "a:b.c_d-e", extra: "é è&=?" }],
      ["/x/{id}", { id: ".." }],
      ["/x/{id}", { id: "." }],
      ["/x/{id}", { id: "..." }],
      ["/x/{id}", { id: "a/b" }],
      ["/x/{id}", {}],
      ["/x/{a}/{b}", { a: "1", b: "2", c: "3" }],
      ["/a//b", {}],
      ["x", {}],
      ["/" + "a".repeat(200), {}],
      ["/a.b", {}],
    ].map(([template, params]) => ({ pluginId: "sillon", template, params }))),
    ({ pluginId, template, params }) => viewRequestUrl(pluginId, template as string, params as Record<string, string>),
  );
  parityCases(
    "extensions/viewUnderRoot.cases.json",
    named([
      "/api/plugins/sillon/views/requests?lang=fr", "/api/plugins/sillon/a%3Ab", "/api/plugins/sillon", "/api/plugins/sillon/",
      "/api/plugins/sillonx/a", "/api/plugins/seer/a", "/api/admin/users", "/api/plugins/sillon/../admin",
      "/api/plugins/sillon/a/%2E%2e/b", "/api/plugins/sillon/a%2fb", "/api/plugins/sillon//a", "/api/plugins/sillon/a\\b",
    ].map((url) => ({ pluginId: "sillon", url }))),
    ({ pluginId, url }) => isUnderPluginRoot(pluginId, url),
  );
  parityCases(
    "extensions/viewActionResult.cases.json",
    named([
      { raw: { ok: true, message: "Fait", after: "close" }, httpOk: true },
      { raw: { ok: true }, httpOk: false },
      { raw: { ok: false, error: "lidarr-unreachable", message: "Lidarr ne répond pas", open: { path: "/v" } }, httpOk: true },
      { raw: { ok: true, error: "ignored", tone: "warning", image: "https://image.tmdb.org/a.jpg", open: { path: "/views/x", params: { id: "1" }, as: "sheet" } }, httpOk: true },
      { raw: { ok: true, tone: "rose", image: "https://evil.com/a.jpg" }, httpOk: true },
      { raw: { ok: true, open: { path: "../x" }, after: "jamais" }, httpOk: true },
      { raw: { error: "Message Brut Interdit" }, httpOk: false },
      { raw: "texte", httpOk: true },
      { raw: null, httpOk: false },
    ]),
    ({ raw, httpOk }) => readActionResult(raw, httpOk, { pluginId: "sillon", imageHosts: HOSTS }),
  );
  parityCases(
    "extensions/viewMorePage.cases.json",
    named([
      { raw: { items: [{ id: "a", title: "A" }, { id: "b" }], more: { path: "/more", params: { cursor: "3" } } }, kind: "list" as const },
      { raw: { items: [{ id: "a", title: "A", rating: 5, image: "https://image.tmdb.org/a.jpg" }], more: null }, kind: "grid" as const },
      { raw: { items: "non" }, kind: "list" as const },
      { raw: { items: [] }, kind: "grid" as const },
    ]),
    ({ raw, kind }) => readMorePage(raw, kind, { pluginId: "sillon", imageHosts: HOSTS }),
  );
  parityCases(
    "extensions/viewsMeta.cases.json",
    named([
      { raw: { contract: 1, pages: [{ nav: "/music/requests", view: "/views/requests" }, { nav: "/music/requests", view: "/views/other" }, { nav: "/inconnue", view: "/v" }], imageHosts: ["image.tmdb.org", "*.x.org", "Image.tmdb.org", "localhost", "image.tmdb.org"], generation: "/sync/state" }, navPaths: ["/music/requests"] },
      { raw: { contract: 1, pages: [{ nav: "/music/requests", view: "views" }] }, navPaths: ["/music/requests"] },
      { raw: { contract: 1, pages: [{ nav: "/a", view: "/v" }], generation: "../x" }, navPaths: ["/a"] },
      { raw: { contract: 2, pages: [{ nav: "/a", view: "/v" }] }, navPaths: ["/a"] },
      { raw: null, navPaths: [] },
    ]),
    ({ raw, navPaths }) => readPluginViewsMeta(raw, navPaths),
  );
});
