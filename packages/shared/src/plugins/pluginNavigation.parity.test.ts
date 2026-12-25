/**
 * Parité de la NAVIGATION des extensions avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/navigation.rs`) — cas communs
 * `core/parity/extensions/*.cases.json`, posés au cœur par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  isPluginNavHidden, mergeNavigation, normalizeNavLabel, readNavigationDoc, readNavigationRoute,
  type PluginNavigationDoc,
} from "./pluginNavigation";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const NAV_ITEMS: unknown[] = [
  { path: "/guet", labels: { fr: "Catalogue", en: "Catalog" }, icon: "search" },
  { path: "/guet/demandes", label: "Demandes", hidden: true },
  { path: "/guet/admin", admin: true, labels: { fr: "Réglages" } },
  { path: "/guet/zero", admin: 0, label: "Zéro" },
  { path: "/guet/vide", admin: "", labels: { fr: "Vide" }, primary: true },
  { path: "/autre", label: "Autre" },
];

const DOCS: Array<PluginNavigationDoc | null> = [
  null,
  { items: [] },
  { items: [{ path: "/guet", label: "Mon catalogue", primary: true }] },
  { items: [{ path: "/guet", label: null, primary: false }, { path: "/guet/demandes", label: null, primary: true }] },
  { items: [{ path: "/guet", label: "Caché", primary: true, hidden: true }, { path: "/guet/admin", label: "Jamais", primary: false }] },
  { items: [{ path: "/guet", label: "Premier", primary: true }, { path: "/guet", label: "Dernier", primary: false }] },
  { items: [{ path: "/guet/zero", label: "Renommée", primary: false }, { path: "/guet/vide", label: null, primary: false, hidden: true }] },
  { items: [{ path: "/inconnue", label: "Fantôme", primary: true }] },
];

describe("navigation des extensions — parité", () => {
  parityCases(
    "extensions/readNavigationRoute.cases.json",
    named([
      { navigation: "/navigation" }, { navigation: "navigation" }, { navigation: "/a//b" }, { navigation: 4 }, {}, null,
      "manifeste", ["/navigation"],
    ].map((manifest) => ({ manifest }))),
    ({ manifest }) => readNavigationRoute(manifest),
  );
  parityCases(
    "extensions/normalizeNavLabel.cases.json",
    named([
      "Catalogue", "  Mes   demandes \n du mois ", "", "   ", "a".repeat(40), "a".repeat(41), "😀".repeat(40), "😀".repeat(41),
      "<b>Gras</b>", "a > b", "Sonnette\u0007", "Effacer\u007f", "Tab\tulation", "Insécable ici", "é".repeat(40), 12, null,
      ["Catalogue"], "\u0000",
    ].map((value) => ({ value }))),
    ({ value }) => normalizeNavLabel(value),
  );
  parityCases(
    "extensions/readNavigationDoc.cases.json",
    named<{ raw: unknown }>([
      { raw: { items: [] } },
      { raw: { items: [{ path: "/guet", label: "  Mon   catalogue ", primary: true }] } },
      { raw: { items: [{ path: "/guet", label: null, primary: false, hidden: true }, { path: "/b", primary: true, hidden: false }] } },
      { raw: { items: [{ path: "/guet", primary: true, hidden: null }] } },
      { raw: { items: [{ path: "/guet", primary: true, hidden: "true" }] } },
      { raw: { items: [{ path: "/guet", primary: "true" }] } },
      { raw: { items: [{ path: "/guet" }] } },
      { raw: { items: [{ path: "guet", primary: true }] } },
      { raw: { items: [{ path: "/guet", label: "<i>x</i>", primary: true }] } },
      { raw: { items: [{ path: "/guet", label: "", primary: true }] } },
      { raw: { items: [{ path: "/guet", label: 4, primary: true }] } },
      { raw: { items: [{ path: "/a", primary: true }, null] } },
      { raw: { items: [["/a", true]] } },
      { raw: { items: Array.from({ length: 21 }, (_, n) => ({ path: `/p${n}`, primary: true })) } },
      { raw: { items: Array.from({ length: 20 }, (_, n) => ({ path: `/p${n}`, primary: n % 2 === 0 })) } },
      { raw: { items: "liste" } }, { raw: {} }, { raw: null }, { raw: [] },
    ]),
    ({ raw }) => readNavigationDoc(raw),
  );
  parityCases(
    "extensions/isPluginNavHidden.cases.json",
    named([{ hidden: true }, { hidden: false }, { hidden: "true" }, { hidden: 1 }, {}, { hidden: null }].map((nav) => ({ nav }))),
    ({ nav }) => isPluginNavHidden(nav as { hidden?: unknown }),
  );
  parityCases(
    "extensions/mergeNavigation.cases.json",
    named(DOCS.map((doc) => ({ navItems: NAV_ITEMS, doc }))),
    ({ navItems, doc }) => mergeNavigation(navItems as Array<{ path: string }>, doc),
  );
});
