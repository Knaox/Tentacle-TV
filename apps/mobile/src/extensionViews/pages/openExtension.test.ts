import { describe, expect, it, vi } from "vitest";
import { readState } from "../act/address";
import { openExtensionHref, openExtensionLink, originOfHref } from "./openExtension";

/** La navigation rend un paramètre décodé une fois : ce qu'on y met doit y survivre. */
const crossed = (value: string) => decodeURIComponent(encodeURIComponent(value));

describe("ouvrir une page d'extension", () => {
  it("y va dans l'état demandé, entier, même avec « & » ou « = » dans une valeur", () => {
    const goToRoot = vi.fn();
    openExtensionHref({ router: {} as never, goToRoot }, "/recettes", { q: "sel & poivre = 2", vue: "mois" });
    const { params } = goToRoot.mock.calls[0][0] as { params: Record<string, string> };
    expect(params.nav).toBe("/recettes");
    // `state` est à la navigation : elle le retirerait.
    expect(params.state).toBeUndefined();
    expect(readState(crossed(params.asked))).toEqual({ q: "sel & poivre = 2", vue: "mois" });
  });

  it("un lien avec une question ouvre une fiche, d'où part l'image de la carte ; sans, la page", () => {
    const push = vi.fn();
    openExtensionLink({ push } as never, "recettes", "/recettes?plat=sel%26poivre");
    const opened = push.mock.calls[0][0] as { pathname: string; params: Record<string, string> };
    expect(opened.pathname).toBe("/plugin/title");
    expect([opened.params.page, readState(opened.params.state)]).toEqual(["/recettes", { plat: "sel&poivre" }]);
    expect(originOfHref("recettes", "/recettes?plat=sel%26poivre")).toBe(`view:${opened.params.key}`);
    openExtensionLink({ push } as never, "recettes", "/recettes");
    expect(push.mock.calls[1][0]).toEqual({ pathname: "/plugin/[pluginId]", params: { pluginId: "recettes", path: "/recettes" } });
  });
});
