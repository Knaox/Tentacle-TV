import { describe, expect, it } from "vitest";
import type { ViewPage } from "../types";
import { knownPages, surfaceOf, type PagesHeard } from "./pageSurface";

const page = (pluginId: string, nav: string, more: Partial<ViewPage> = {}): ViewPage => ({
  pluginId, pluginName: pluginId, nav, view: `/views${nav}`, label: nav, icon: null, admin: false, primary: true, hidden: false, platforms: [], ...more,
});
const SILENT: PagesHeard = { noEngine: false, fresh: undefined, refused: null, kept: undefined };
const shown = (heard: Partial<PagesHeard>, pluginId = "recettes", nav: string | null = "/recettes") => surfaceOf(knownPages({ ...SILENT, ...heard }), pluginId, nav);
const LIST = [page("recettes", "/recettes"), page("recettes", "/atelier")];

describe("une page d'extension : la nôtre, l'attente, la panne ou la page web d'avant", () => {
  it("le serveur la sert en vue : l'app la dessine", () => {
    expect(shown({ fresh: LIST })).toEqual({ kind: "native", page: LIST[0] });
    expect(shown({ fresh: LIST }, "recettes", "/atelier")).toEqual({ kind: "native", page: LIST[1] });
    expect(shown({ fresh: LIST }, "recettes", null)).toEqual({ kind: "native", page: LIST[0] });
  });

  it("un serveur d'avant, qui ne relaie pas les vues : sa page web", () => {
    expect(shown({ fresh: [] })).toEqual({ kind: "web" });
  });

  it("une extension sans vues, ou une page qu'elle ne sert pas : sa page web", () => {
    expect(shown({ fresh: LIST }, "ancienne", "/ancienne")).toEqual({ kind: "web" });
    expect(shown({ fresh: LIST }, "recettes", "/autre")).toEqual({ kind: "web" });
    expect(shown({ fresh: [page("recettes", "/reglages", { admin: true })] }, "recettes", "/reglages")).toEqual({ kind: "web" });
  });

  it("un serveur lent, rien de gardé : on attend, jamais la page web", () => {
    expect(shown({})).toEqual({ kind: "waiting" });
  });

  it("un serveur muet, rien de gardé : on le dit, jamais la page web", () => {
    expect(shown({ refused: "server_unavailable" })).toEqual({ kind: "trouble", code: "server_unavailable" });
  });

  it("un serveur lent ou muet, page gardée sur l'appareil : elle se montre", () => {
    expect(shown({ kept: LIST })).toEqual({ kind: "native", page: LIST[0] });
    expect(shown({ kept: LIST, refused: "server_unavailable" })).toEqual({ kind: "native", page: LIST[0] });
  });

  it("la liste gardée ne prouve pas une absence : l'extension a pu apprendre les vues depuis", () => {
    expect(shown({ kept: LIST }, "ancienne", "/ancienne")).toEqual({ kind: "waiting" });
    expect(shown({ kept: [], refused: "server_unavailable" })).toEqual({ kind: "trouble", code: "server_unavailable" });
  });

  it("ce que le serveur dit remplace ce qui était gardé, même s'il ne répond plus ensuite", () => {
    expect(shown({ kept: LIST, fresh: [] })).toEqual({ kind: "web" });
    expect(shown({ fresh: LIST, refused: "server_unavailable" })).toEqual({ kind: "native", page: LIST[0] });
  });

  it("sans moteur, aucune vue ne se dessinera : la page web", () => {
    expect(shown({ noEngine: true, refused: "no_core" })).toEqual({ kind: "web" });
  });
});
