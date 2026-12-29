import { describe, expect, it } from "vitest";
import type { ExtensionList } from "@tentacle-tv/core/generated/ExtensionList";
import type { ViewPage } from "../types";
import { knownList, surfaceOf, type ListHeard } from "./pageSurface";

const view = (pluginId: string, nav: string): ViewPage => ({
  pluginId, pluginName: pluginId, nav, view: `/views${nav}`, label: nav, icon: null, admin: false, primary: true, hidden: false, platforms: [],
});
/** Une liste : `web` nomme les pages sans vue. */
const list = (pages: string[], web: string[] = [], established = true): ExtensionList => ({
  established, tab: { visible: true, label: null, icon: null, many: false }, plugins: [], webCode: [], titles: null,
  pages: [...pages, ...web].map((path) => ({ id: `recettes:${path}`, pluginId: "recettes", pluginName: "Recettes", path, label: path, icon: null, view: pages.includes(path) ? view("recettes", path) : null })),
});
const SILENT: ListHeard = { noEngine: false, fresh: undefined, refused: null, kept: undefined };
const shown = (heard: Partial<ListHeard>, pluginId = "recettes", nav: string | null = "/recettes") => surfaceOf(knownList({ ...SILENT, ...heard }), pluginId, nav);
const FRESH = list(["/recettes", "/atelier"], ["/avant"]);
const KEPT = list(["/recettes", "/atelier"], [], false);

describe("une page d'extension : la nôtre, l'attente, la panne ou la page web d'avant", () => {
  it("le serveur la sert en vue : l'app la dessine", () => {
    expect(shown({ fresh: FRESH })).toEqual({ kind: "native", page: view("recettes", "/recettes") });
    expect(shown({ fresh: FRESH }, "recettes", "/atelier")).toEqual({ kind: "native", page: view("recettes", "/atelier") });
    expect(shown({ fresh: FRESH }, "recettes", null)).toEqual({ kind: "native", page: view("recettes", "/recettes") });
  });

  it("un serveur d'avant, une extension sans vues, une page qu'elle ne sert pas : sa page web", () => {
    expect(shown({ fresh: list([]) })).toEqual({ kind: "web" });
    expect(shown({ fresh: FRESH }, "recettes", "/avant")).toEqual({ kind: "web" });
    expect(shown({ fresh: FRESH }, "ancienne", "/ancienne")).toEqual({ kind: "web" });
  });

  it("un serveur lent, puis muet, rien de gardé : on attend, puis on le dit, jamais la page web", () => {
    expect(shown({})).toEqual({ kind: "waiting" });
    expect(shown({ refused: "server_unavailable", kept: null })).toEqual({ kind: "trouble", code: "server_unavailable" });
  });

  it("page gardée sur l'appareil : elle se montre ; la liste gardée ne prouve pas une absence", () => {
    expect(shown({ kept: KEPT })).toMatchObject({ kind: "native" });
    expect(shown({ kept: KEPT, refused: "server_unavailable" })).toMatchObject({ kind: "native" });
    expect(shown({ kept: KEPT }, "ancienne", "/ancienne")).toEqual({ kind: "waiting" });
    expect(shown({ kept: KEPT, refused: "server_unavailable" }, "ancienne", "/ancienne")).toEqual({ kind: "trouble", code: "server_unavailable" });
  });

  it("ce que le serveur dit remplace ce qui était gardé, même s'il ne répond plus ensuite", () => {
    expect(shown({ kept: KEPT, fresh: list([]) })).toEqual({ kind: "web" });
    expect(shown({ fresh: FRESH, refused: "server_unavailable" })).toMatchObject({ kind: "native" });
  });
});
