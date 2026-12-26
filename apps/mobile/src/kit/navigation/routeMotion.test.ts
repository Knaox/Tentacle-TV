import { readdirSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { octaveMotion, ROUTE_MOTION, routeOptions } from "./routeMotion";

const app = join(dirname(fileURLToPath(import.meta.url)), "../../../app");

/** Les écrans de la pile racine, tels qu'expo-router les nomme : un dossier à `_layout` n'en fait qu'un. */
function rootRoutes(dir = app): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) {
      return readdirSync(path).includes("_layout.tsx") ? [relative(app, path)] : rootRoutes(path);
    }
    if (name.startsWith("_") || (name.startsWith("+") && name !== "+not-found.tsx")) return [];
    return [relative(app, path).replace(/\.tsx$/, "")];
  });
}

describe("la table des mouvements", () => {
  it("connaît chaque écran de l'app, et aucun qui n'existe plus", () => {
    expect(Object.keys(ROUTE_MOTION).sort()).toEqual(rootRoutes().sort());
  });
  it("et chaque page d'Octave", () => {
    expect(Object.keys(octaveMotion).sort()).toEqual(rootRoutes(join(app, "octave")).map((name) => name.replace(/^octave\//, "")).sort());
  });
  it("nomme l'image d'où part une fiche", () => {
    expect(ROUTE_MOTION["media/[itemId]"].origin?.({ itemId: "42" })).toBe("media:42");
    expect(ROUTE_MOTION["media/[itemId]"].origin?.({})).toBeNull();
  });
  it("sur tablette, une page de la colonne fond au lieu de glisser", () => {
    expect(routeOptions(ROUTE_MOTION.watchlist, true).motion).toBe("fade");
    expect(routeOptions(ROUTE_MOTION.watchlist, false).motion).toBe("slide");
    expect(routeOptions(ROUTE_MOTION.about, true).motion).toBe("slide");
  });
});
