import { describe, expect, it, vi } from "vitest";
import type { ExtViewSlotEntry } from "@tentacle-tv/core/generated/ExtViewSlotEntry";
import type { HomeRowModel } from "@tentacle-tv/core/generated/HomeRowModel";

vi.mock("@tentacle-tv/api-client", () => ({ useCoreFeature: () => true, useCoreQuery: () => ({}) }));
vi.mock("../view/client", () => ({ useViewLanguage: () => "fr" }));
import { withUnsetExtensions } from "./homeRows";

const row = (key: string, extension?: string) => ({ key, source: extension ? "extension" : "resume", ...(extension ? { extension } : {}) }) as HomeRowModel;
const slot = (pluginId: string, place: ExtViewSlotEntry["place"] = "home"): ExtViewSlotEntry => ({ pluginId, pluginName: pluginId, place, view: "/v" });

describe("les rangées d'extension de l'accueil", () => {
  it("met au bout celle que personne n'a réglée, et laisse les autres où le compte les a mises", () => {
    const rows = [row("extension:a", "a"), row("resume")];
    const keys = withUnsetExtensions({ rows, extensionsOff: ["b"] }, [slot("a"), slot("b"), slot("c"), slot("d", "title")]).map(({ key }) => key);
    expect(keys).toEqual(["extension:a", "resume", "extension:c"]);
  });

  it("rend la même liste quand il n'y a rien à ajouter", () => {
    const rows = [row("resume")];
    expect(withUnsetExtensions({ rows, extensionsOff: ["b"] }, [slot("b")])).toBe(rows);
  });
});
